//! Streamed Hero refinement (R3) and the Hero crown's glide (R4).
//!
//! A streamed tree is placed from a coarse mesh grown at a generation-time
//! level of detail and keeps no full mesh or recipe. As the camera nears it,
//! `wanted_heroes` names it; the caller refines its full mesh off the render
//! thread and hands it in through `submit_hero_mesh`, and the frames write it
//! to the card before the tree draws as Hero (`staging`). Until its slot is
//! ready the tree draws as `Mid`, so `draw` never generates a tree and never
//! waits.

use telperion_core::{mesh::TreeMesh, Family};

use crate::{
    device::Result,
    forest::{
        hero_pool::HeroSource, renderer::ForestRenderer, tree::ForestTree, ForestTier,
        TreePlacement,
    },
    material_atlas::{anatomy, Anatomy},
    Camera,
};

/// Streamed Hero details that go resident in one frame while the camera
/// moves; a forced tier brings every ready one in at once, for tests.
pub(crate) const MAX_STREAMING_UPLOADS_PER_FRAME: usize = 1;
/// Share of `hero_px` from which a ready mesh is built into a spare Hero
/// slot ahead of its tier, so the slot is resident when the tree arrives.
pub(super) const PREWARM_UPLOAD: f64 = 0.55;
/// Most trees the pre-warm asks for beyond `max_heroes`, closest first.
const PREWARM_LEAD: usize = 2;

impl ForestRenderer {
    pub(super) fn packed_bytes(&self, tree: &ForestTree) -> u64 {
        tree.wood_far.map_or(0, |s| s.packed_bytes())
            + tree.curve_span.map_or(0, |s| s.packed_bytes())
            + tree.crowns().map(|s| s.packed_bytes()).sum::<u64>()
    }

    pub(crate) fn needs_hero_refresh(&self, id: usize) -> bool {
        // The LRU can still hold trees far behind the camera. Let their
        // outdated slots go instead of re-meshing every year off screen.
        self.trees.get(id).is_some_and(|tree| {
            (tree.last_tier == ForestTier::Hero
                || tree.detail_blend > 0.0
                || (tree.last_tier != ForestTier::Culled
                    && tree.norm_px >= self.policy.hero_px * self.policy.prewarm))
                && self.hero_pool.get(id).is_some()
        })
    }

    /// Adds a tree from a coarse `mesh` (for instance one built with
    /// `GrowthSession::drawn_with_detail`), packing it as `add_tree` does but
    /// keeping neither the mesh nor its recipe: its Hero mesh streams in
    /// through `wanted_heroes` and `submit_hero_mesh`.
    pub fn add_tree_streaming(
        &mut self,
        mesh: &TreeMesh,
        family: &Family,
        placement: TreePlacement,
    ) -> Result<usize> {
        self.add_streamed(
            mesh,
            family,
            placement,
            anatomy(&mesh.foliage.element)?,
            false,
        )
    }

    pub(crate) fn add_streamed(
        &mut self,
        mesh: &TreeMesh,
        family: &Family,
        placement: TreePlacement,
        blade: Anatomy,
        full_wood: bool,
    ) -> Result<usize> {
        self.add_tree_inner(
            mesh,
            family,
            placement,
            HeroSource::Streaming { full_wood },
            blade,
        )
    }

    /// The streamed trees whose full mesh should be refined now, closest
    /// first, but where nothing glides those past `hero_px` before the rest:
    /// visible trees past the `prewarm` share of `hero_px` (every
    /// visible one under a forced Hero tier) that are neither resident nor
    /// already submitted, at most `max_heroes + PREWARM_LEAD` of them.
    pub fn wanted_heroes(&self, camera: &Camera, viewport: (u32, u32)) -> Vec<usize> {
        let (pose, viewport) = self.lod.selection(camera, viewport);
        let camera = &pose;
        let forced = self.policy.forced;
        if forced.is_some_and(|tier| tier != ForestTier::Hero) {
            return Vec::new();
        }
        let aspect = crate::pass::aspect_of(viewport);
        let planes = crate::select::frame::planes(&camera.view_projection(aspect));
        let ppm = crate::select::frame::pixels_per_metre(
            f64::from(viewport.1.max(1)),
            camera.field_of_view,
        );
        let line = self.policy.hero_px * self.policy.prewarm;
        let glides = self.policy.hero_ramp > 0.0;
        let mut candidates: Vec<(usize, bool, f64)> = self
            .trees
            .iter()
            .enumerate()
            .filter_map(|(id, tree)| {
                let c = self.policy.classify_with(
                    tree.world_bounds,
                    camera,
                    viewport,
                    &planes,
                    ppm,
                    ForestTier::Culled,
                );
                // A tree in a falling one's reach is wanted first (`felling`).
                let pressed = self.under_fall(id);
                let near = forced.is_some() || pressed || c.norm_px >= line;
                let rank = if pressed { 0.0 } else { c.dist_sq };
                // Without a glide only a tree past the near line draws its
                // detail, so it comes before a closer one that is short of it.
                let early = !glides && !pressed && c.tier != ForestTier::Hero;
                (c.tier != ForestTier::Culled && near).then_some((id, early, rank))
            })
            .collect();
        candidates.sort_by(|a, b| a.1.cmp(&b.1).then(a.2.total_cmp(&b.2)));
        candidates.truncate(self.policy.max_heroes + PREWARM_LEAD);
        candidates
            .into_iter()
            .map(|(id, ..)| id)
            .filter(|&id| {
                self.trees[id].hero_source.is_streaming()
                    && self.hero_pool.get(id).is_none()
                    && !self.awaits_detail(id)
            })
            .collect()
    }

    /// Steps tree `id`'s continuous detail, foliage-prefix, and hierarchical-wind
    /// glides smoothly toward its distance-coupled target (`0` when retiring or
    /// at the prewarm edge, smoothly ramping to `1` as projected height grows,
    /// or `1` immediately when forced/unramped) and no further than the tree's
    /// place among the slots lets it (`slot_edge`), rate-limited by `hero_ramp_rate`
    /// so late arrivals never burst and stopping the camera never triggers a pop.
    pub(super) fn glide_hero(&mut self, id: usize, windy: bool) {
        let policy = self.policy;
        let first_frame = self.frame_index <= 1;
        let pressed = self.under_fall(id);
        let tree = &mut self.trees[id];
        let target = if tree.hero_retiring {
            0.0
        } else if policy.forced.is_some() || policy.hero_ramp <= 0.0 || policy.hero_ramp_rate <= 0.0
        {
            1.0
        } else {
            let (start, end) = if tree.hero_source.is_streaming() {
                (
                    policy.hero_px * PREWARM_UPLOAD,
                    policy.hero_px * (1.0 + policy.hero_ramp),
                )
            } else {
                (
                    policy.hero_px * policy.hero_hold,
                    policy.hero_px * (policy.hero_hold + policy.hero_ramp),
                )
            };
            let t = ((tree.norm_px - start) / (end - start).max(1.0)).clamp(0.0, 1.0) as f32;
            (t * t * (3.0 - 2.0 * t)).min(tree.slot_share)
        };
        // A tree a fall bears on sways in full wherever it stands: the
        // distance that holds its detail back must not hide the blow.
        let wind_target = if pressed && !tree.hero_retiring {
            1.0
        } else {
            target
        };
        if first_frame || policy.hero_ramp <= 0.0 || policy.hero_ramp_rate <= 0.0 {
            tree.hero_blend = target;
            tree.detail_blend = target;
            tree.hero_wind_blend = wind_target;
        } else {
            let rate = policy.hero_ramp_rate.max(0.0);
            tree.hero_blend = step_toward(tree.hero_blend, target, rate);
            tree.detail_blend = step_toward(tree.detail_blend, target, rate);
            tree.hero_wind_blend = if windy {
                let wind_rate = if wind_target < tree.hero_wind_blend {
                    super::tree::HERO_WIND_RETIRE_RATE
                } else {
                    super::tree::HERO_WIND_BLEND_RATE
                };
                step_toward(tree.hero_wind_blend, wind_target, wind_rate)
            } else {
                wind_target
            };
        }
    }
}

fn step_toward(current: f32, target: f32, max_delta: f32) -> f32 {
    if current < target {
        (current + max_delta).min(target)
    } else {
        (current - max_delta).max(target)
    }
}

mod growth;
mod staging;

#[cfg(all(test, not(target_arch = "wasm32")))]
#[path = "streaming/growth_tests.rs"]
mod growth_tests;

#[cfg(all(test, not(target_arch = "wasm32")))]
#[path = "streaming/staging_tests.rs"]
mod staging_tests;

#[cfg(all(test, not(target_arch = "wasm32")))]
#[path = "streaming/slot_tests.rs"]
mod slot_tests;

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::{
        device::{Gpu, RenderError},
        forest::{
            hero_pool::HeroMesh,
            wire::{encode_detail, PacketBytes},
        },
        STILL_FORMAT,
    };
    use telperion_core::{
        math::Vec3,
        mesh::{self, GrowthSession},
        Detail,
    };

    pub(super) fn forest() -> Option<ForestRenderer> {
        let gpu = match pollster::block_on(Gpu::request(None)) {
            Ok(gpu) => gpu,
            Err(RenderError::WebGpuUnavailable(_) | RenderError::FallbackOnly { .. }) => {
                return None
            }
            Err(err) => panic!("{err}"),
        };
        let mut forest = ForestRenderer::new(gpu, STILL_FORMAT);
        forest.policy.forced = Some(ForestTier::Mid);
        Some(forest)
    }

    pub(super) fn place(id: usize) -> TreePlacement {
        TreePlacement::new(Vec3::new((id as f64 - 3.5) * 4., 0., 0.), 0.)
    }

    pub(super) const CAMERA: Camera = Camera {
        position: Vec3::new(0., 4., 24.),
        target: Vec3::new(0., 3., 0.),
        field_of_view: 48.,
        near: 0.1,
        far: 200.,
    };

    pub(super) fn image(forest: &mut ForestRenderer) -> Vec<u8> {
        let still = forest.render(&CAMERA, 512, 288).unwrap();
        assert!(still.has_subject());
        still.rgba
    }

    #[test]
    fn aerial_roots_stream_into_eight_tree_grove() {
        let Some(mut forest) = forest() else { return };
        let mut f = telperion_core::presets::Preset::DatePalm.parameters();
        f.age = 11.;
        let plain = mesh::drawn(&f).unwrap();
        for i in 0..8 {
            forest.add_tree_streaming(&plain, &f, place(i)).unwrap();
        }
        let before = image(&mut forest);
        f.traits.roots.adventitious_rooting = 1.;
        let props = mesh::drawn(&f).unwrap();
        assert!(props.curve.runs.iter().any(|r| r.aerial));
        for i in 0..8 {
            forest
                .update_tree_streaming(i, &props, &f, place(i))
                .unwrap();
        }
        assert_ne!(before, image(&mut forest));
    }

    #[test]
    fn a_tree_that_blossoms_and_sheds_leaves_the_others_where_they_are() {
        let Some(mut forest) = forest() else { return };
        let mut family = telperion_core::presets::Preset::YoshinoCherry.parameters();
        family.age = 12.;
        let season = |phase| {
            let mut family = family.clone();
            family.bloom.display_phase = phase;
            mesh::drawn(&family).unwrap()
        };
        let (bare, open) = (season(0.6), season(0.275));
        let borne = |mesh| crate::forest::tree::blossoms(mesh).len();
        assert_eq!([&bare, &open].map(borne), [0, 1]);
        for (i, tree) in [&open, &bare, &open].into_iter().enumerate() {
            let at = place(i + 2);
            forest.add_tree_streaming(tree, &family, at).unwrap();
        }
        let before = image(&mut forest);
        let rows = |forest: &ForestRenderer| {
            let table = &forest.gpu_table;
            let held = |i: usize| -> Vec<_> {
                let own = forest.trees[i].blossoms.iter();
                own.map(|b| table.blossom_id(b.row)).collect()
            };
            (table.trees().len(), table.rows(), [0, 1, 2].map(held))
        };
        let (trees, first, ids) = rows(&forest);
        assert_eq!((trees, ids[1].len()), (3, 0));
        assert!(ids[0][0] as usize >= trees && ids[2][0] != ids[0][0]);
        let year = |forest: &mut ForestRenderer, tree| {
            forest
                .update_tree_streaming(1, tree, &family, place(3))
                .unwrap();
            image(forest)
        };
        assert_ne!(year(&mut forest, &open), before);
        let (_, more, blossomed) = rows(&forest);
        assert!(more > first && blossomed[1].len() == 1);
        assert_eq!([&blossomed[0], &blossomed[2]], [&ids[0], &ids[2]]);
        assert_eq!(year(&mut forest, &bare), before);
        assert_eq!(rows(&forest), (trees, first, ids));
    }

    #[test]
    fn fruit_survives_studio_and_forest_streaming() {
        use crate::studio_wire::{decode_studio_packet, encode_studio_packet};
        let mut family = telperion_core::presets::Preset::YoshinoCherry.parameters();
        family.age = 12.;
        family.supernatural.enabled = false;
        family.bloom.old_wood_flowering = 1.;
        family.bloom.season_advance = 0.55;
        family.bloom.fruit_set = 1.;
        family.bloom.rachis = 0.;
        family.bloom.pedicel = 0.;
        family.bloom.florets = 1.;
        family.bloom.spread = 0.;
        let mesh = mesh::drawn(&family).unwrap();
        let organ = mesh.organ.as_ref().unwrap();
        assert!(!organ.instances.is_empty());
        assert!(organ
            .instances
            .development
            .iter()
            .all(|s| s[1] == 255 && s[2] == 255));
        let bytes = encode_studio_packet(&mesh, 0., true).unwrap();
        let decoded = decode_studio_packet(&bytes).unwrap();
        assert_eq!(
            decoded.mesh.organ.as_ref().unwrap().instances,
            organ.instances
        );
        let bytes = crate::forest::wire::encode_tree_mesh(&mesh).unwrap();
        assert!(crate::forest::wire::decode_tree_mesh(&bytes[..bytes.len() - 1]).is_err());
        let (refined, _) = crate::forest::wire::decode_tree_mesh(&bytes).unwrap();
        assert_eq!(refined.organ.as_ref().unwrap().instances, organ.instances);
        let Some(mut forest) = forest() else { return };
        let id = forest.add_tree_streaming(&mesh, &family, place(3)).unwrap();
        image(&mut forest);
        forest.policy.forced = Some(ForestTier::Hero);
        forest.submit_hero_mesh(id, Arc::new(refined)).unwrap();
        image(&mut forest);
        assert!(forest
            .hero_pool
            .get(id)
            .unwrap()
            .organ
            .as_ref()
            .unwrap()
            .developing());
    }

    /// A page asks for a frame's programs and draws it once they are there.
    /// One the draw is the first to state would be made in the middle of it,
    /// on the thread every window of the browser draws through.
    #[test]
    fn a_frame_states_no_program_a_page_was_not_told_to_expect() {
        let Some(mut forest) = forest() else { return };
        let mut family = telperion_core::presets::Preset::YoshinoCherry.parameters();
        family.age = 12.;
        family.material.bark_shedding = 1.;
        family.material.leaf_back_pubescence = 1.;
        let mesh = mesh::drawn(&family).unwrap();
        let valley = crate::forest::landscape::landscape_terrain(&[]);
        let mut floor = crate::forest::UndergrowthData::default();
        floor.reeds.push(crate::forest::UndergrowthInstance {
            pos_scale: [0., 0., 0., 1.],
            rot_tint: [0., 1., 0.5, 0.],
        });
        let made = |forest: &ForestRenderer| forest.gpu.made.lock().unwrap().clone();
        forest.expect();
        forest.render(&CAMERA, 256, 144).unwrap();
        for step in ["trees", "ground", "floor", "fog", "near trees"] {
            match step {
                "trees" => drop(forest.add_tree_streaming(&mesh, &family, place(3)).unwrap()),
                "ground" => forest.set_terrain(Some(&valley)).unwrap(),
                "floor" => forest.set_undergrowth(Some(&floor)).unwrap(),
                "fog" => forest.set_scene(crate::SceneRow {
                    volumetric_fog: 0.2,
                    ..Default::default()
                }),
                _ => {
                    forest.policy.forced = Some(ForestTier::Hero);
                    forest.submit_hero_mesh(0, Arc::new(mesh.clone())).unwrap();
                }
            }
            forest.expect();
            let expected = made(&forest);
            forest.render(&CAMERA, 256, 144).unwrap();
            let unasked: Vec<_> = made(&forest)
                .difference(&expected)
                .map(|program| program.0)
                .collect();
            assert!(
                unasked.is_empty(),
                "{step}: {unasked:?} first stated by a draw"
            );
        }
    }

    /// A recipe's near tree is grown by the draw itself, so what its flowers
    /// need is foreseen from its parameters alone: here forked stalks, the
    /// one trait that gives these their own state.
    #[test]
    fn a_recipe_s_forked_flowers_are_expected_before_the_draw_that_grows_them() {
        let Some(mut forest) = forest() else { return };
        let mut family = telperion_core::presets::Preset::YoshinoCherry.parameters();
        family.age = 12.;
        let bloom = &mut family.bloom;
        (bloom.old_wood_flowering, bloom.lateral_flowering) = (0., 0.);
        (bloom.axillary_share, bloom.pedicel_variation) = (0., 0.);
        (bloom.fruit_set, bloom.flowering) = (0., 1.);
        (bloom.stalk_branching, bloom.pedicel, bloom.spread) = (1., 0.03, 0.6);
        let mesh = mesh::drawn(&family).unwrap();
        let organ = &mesh.organ.as_ref().unwrap().instances;
        assert!(
            crate::select::CrownHead::of(organ).develops
                == telperion_core::foliage::Develops::Stage
        );
        forest.policy.forced = Some(ForestTier::Hero);
        forest
            .add_tree_with_recipe(&mesh, family, place(3))
            .unwrap();
        forest.expect();
        let expected = forest.gpu.made.lock().unwrap().clone();
        forest.render(&CAMERA, 256, 144).unwrap();
        assert!(!forest.hero_pool.is_empty());
        assert_eq!(*forest.gpu.made.lock().unwrap(), expected);
    }

    #[test]
    fn failed_hero_replacement_rolls_back_exfoliation_in_both_directions() {
        let Some(mut forest) = forest() else { return };
        let mut family = telperion_core::presets::Preset::SilverBirch.parameters();
        family.age = 16.;
        let mesh = mesh::drawn(&family).unwrap();
        let id = forest.add_tree_streaming(&mesh, &family, place(3)).unwrap();
        forest.policy.forced = Some(ForestTier::Hero);
        forest.submit_hero_mesh(id, Arc::new(mesh.clone())).unwrap();
        image(&mut forest);
        for active in [false, true] {
            let row = forest.gpu_table.trees()[id];
            assert_eq!(forest.gpu_table.exfoliating(), active);
            family.material.bark_shedding = if active { 0. } else { 1. };
            let replace = |forest: &mut ForestRenderer| {
                forest.update_streamed(
                    id,
                    &mesh,
                    &family,
                    place(3),
                    anatomy(&mesh.foliage.element).unwrap(),
                    true,
                    None,
                )
            };
            forest.hero_pool.set_storage_limit_for_test(Some(4));
            assert!(matches!(
                replace(&mut forest),
                Err(RenderError::Oversize { .. })
            ));
            assert_eq!(forest.gpu_table.trees()[id], row);
            assert_eq!(forest.gpu_table.exfoliating(), active);
            forest.hero_pool.set_storage_limit_for_test(None);
            replace(&mut forest).unwrap();
            assert_eq!(forest.gpu_table.exfoliating(), !active);
        }
    }

    #[test]
    fn streamed_felt_tracks_live_undersides() {
        let Some(mut forest) = forest() else { return };
        let mut f = telperion_core::presets::Preset::SilverBirch.parameters();
        f.age = 16.;
        let mesh = mesh::drawn(&f).unwrap();
        let id = forest.add_tree_streaming(&mesh, &f, place(3)).unwrap();
        let plain = image(&mut forest);
        for density in [1., 0.] {
            f.material.leaf_back_pubescence = density;
            forest
                .update_tree_streaming(id, &mesh, &f, place(3))
                .unwrap();
            assert_eq!(forest.gpu_table.pubescent(), density > 0.);
            assert_eq!(plain != image(&mut forest), density > 0.);
        }
    }

    #[test]
    fn streamed_exfoliation_tracks_live_materials_only() {
        let Some(mut forest) = forest() else { return };
        let mut family = telperion_core::presets::Preset::SilverBirch.parameters();
        family.age = 16.;
        let mesh = mesh::drawn(&family).unwrap();
        for id in 0..8 {
            forest
                .add_tree_streaming(&mesh, &family, place(id))
                .unwrap();
        }
        let before = image(&mut forest);
        let atlas = forest.gpu_bytes().material_atlas;
        assert!(!forest.gpu_table.exfoliating());
        forest.set_diagnostic_mode(crate::DiagnosticMode::LodTier);
        let tier = image(&mut forest);
        forest.set_diagnostic_mode(crate::DiagnosticMode::Off);
        let mut active = family.clone();
        active.material.bark_shedding = 1.;
        active.material.peel_early_red = 1.;
        active.material.peel_late_green = 1.;
        for id in [3, 4] {
            forest
                .update_tree_streaming(id, &mesh, &active, place(id))
                .unwrap();
            assert!(forest.gpu_table.exfoliating());
        }
        assert_ne!(before, image(&mut forest));
        forest.set_diagnostic_mode(crate::DiagnosticMode::LodTier);
        assert_eq!(tier, image(&mut forest));
        forest.set_diagnostic_mode(crate::DiagnosticMode::Off);
        assert_eq!(forest.gpu_bytes().material_atlas, atlas);
        for id in [4, 3] {
            forest
                .update_tree_streaming(id, &mesh, &family, place(id))
                .unwrap();
            assert_eq!(forest.gpu_table.exfoliating(), id == 4);
        }
        assert_eq!(before, image(&mut forest));
    }

    #[test]
    fn announced_compound_leaf_reserves_its_own_surface() {
        let Some(mut forest) = forest() else { return };
        let mut simple = telperion_core::presets::Preset::SilverBirch.parameters();
        simple.age = 8.;
        let mut compound = simple.clone();
        compound.canopy.leaflet_count = 5.;
        compound.canopy.rachis_length = 0.1;
        let stand = [simple, compound];
        forest.reserve_materials(&stand);
        let before = forest.gpu_bytes().material_atlas;
        for (i, family) in stand.iter().enumerate() {
            let built = mesh::drawn(family).unwrap();
            forest.add_tree_streaming(&built, family, place(i)).unwrap();
        }
        assert_eq!(forest.material_atlas_layers(), [1, 2]);
        assert_eq!(forest.gpu_bytes().material_atlas, before);
    }

    #[test]
    fn reserving_streamed_surfaces_keeps_pixels_and_only_allocates_distinct_layers() {
        let Some(mut forest) = forest() else { return };
        let mut family = Family::default();
        family.age = 8.;
        let mesh = mesh::drawn(&family).unwrap();
        let families = (0..8)
            .map(|i| {
                let mut f = family.clone();
                f.material.ridge_scale += (i % 3) as f64 * 0.01;
                f.material.vein_scale += (i % 2) as f64 * 0.01;
                f
            })
            .collect::<Vec<_>>();
        let mut reserved = ForestRenderer::new(forest.gpu.clone(), STILL_FORMAT);
        reserved.policy.forced = forest.policy.forced;
        // On a reused renderer the trees fade in, even immediately after
        // clear. Compare the same frame of the fade on both renderers too.
        for _ in 0..2 {
            forest.clear();
            reserved.clear();
            reserved.reserve_materials(&families);
            let bytes = reserved.gpu_bytes().material_atlas;
            assert_eq!(bytes, 5 * 11_184_808);
            assert_eq!(reserved.material_atlas_layers(), [0, 0]);
            for (i, f) in families.iter().enumerate() {
                forest.add_tree_streaming(&mesh, f, place(i)).unwrap();
                reserved.add_tree_streaming(&mesh, f, place(i)).unwrap();
                assert_eq!(reserved.gpu_bytes().material_atlas, bytes);
            }
            assert_eq!(reserved.material_atlas_layers(), [3, 2]);
            assert!(image(&mut forest) == image(&mut reserved));
        }
        family.material.ridge_scale += 0.04;
        reserved
            .add_tree_streaming(&mesh, &family, place(8))
            .unwrap();
        assert_eq!(reserved.material_atlas_layers(), [4, 2]);
    }

    #[test]
    fn streamed_atlas_shares_reuses_and_releases_layers() {
        let Some(mut forest) = forest() else { return };
        let mut family = Family::default();
        family.age = 6.;
        let mesh = mesh::drawn(&family).unwrap();
        let bark = 11_184_808;
        let leaf = 11_184_808;
        assert_eq!(forest.gpu_bytes().material_atlas, bark + leaf);
        forest.add_tree_streaming(&mesh, &family, place(0)).unwrap();
        family.material.bark_red += 0.01;
        let bytes = crate::forest::wire::encode_tree_mesh(&mesh).unwrap();
        let (decoded, blade) = crate::forest::wire::decode_tree_mesh(&bytes).unwrap();
        forest
            .add_streamed(&decoded, &family, place(1), blade, false)
            .unwrap();
        assert_eq!(forest.trees[1].atlas_layers, [0, 0]);
        assert_eq!(forest.gpu_bytes().material_atlas, bark + leaf);
        family.material.ridge_scale += 0.01;
        forest
            .update_tree_streaming(1, &mesh, &family, place(1))
            .unwrap();
        assert_eq!(forest.trees[1].atlas_layers, [1, 0]);
        assert_eq!(forest.material_atlas_layers(), [2, 1]);
        assert_eq!(forest.gpu_bytes().material_atlas, 2 * bark + leaf);
        for _ in 0..4 {
            family.material.vein_scale += 0.01;
            forest
                .update_tree_streaming(1, &mesh, &family, place(1))
                .unwrap();
            assert_eq!(forest.trees[1].atlas_layers, [1, 1]);
            assert_eq!(forest.trees[0].atlas_layers, [0, 0]);
            assert_eq!(forest.material_atlas_layers(), [2, 2]);
            assert_eq!(forest.gpu_bytes().material_atlas, 2 * (bark + leaf));
        }
        image(&mut forest);
        forest.clear();
        assert_eq!(forest.material_atlas_layers(), [0, 0]);
        assert_eq!(forest.gpu_bytes().material_atlas, bark + leaf);
        forest.add_tree_streaming(&mesh, &family, place(0)).unwrap();
        assert_eq!(forest.trees[0].atlas_layers, [0, 0]);
        image(&mut forest);
    }

    #[test]
    fn update_tree_streaming_preserves_neighbors_and_matches_single_pass() {
        let Some(mut forest) = forest() else { return };
        let mut family = Family::default();
        family.age = 12.;
        let mut session = GrowthSession::begin(family.clone()).unwrap();
        session.grow_to(1.).unwrap();
        let sprout = session.drawn_with_detail(1., Detail::default()).unwrap();
        let mature = mesh::drawn(&family).unwrap();
        for i in 0..8 {
            let m = if i == 3 { &sprout } else { &mature };
            assert_eq!(forest.add_tree_streaming(m, &family, place(i)).unwrap(), i);
        }
        let neighbor = forest.trees[4].curve_span;
        let initial = image(&mut forest);
        for year in 2..=12 {
            let age = f64::from(year);
            session.grow_to(age).unwrap();
            let next = session.drawn_with_detail(age, Detail::default()).unwrap();
            forest
                .update_tree_streaming(3, &next, &family, place(3))
                .unwrap();
            assert_eq!(forest.len(), 8);
            assert_eq!(forest.gpu_table.trees().len(), 8);
            assert_eq!(forest.trees[4].curve_span, neighbor);
            assert_eq!(forest.trees[3].spawn_blend, 1.);
        }
        let grown = image(&mut forest);
        assert!(grown != initial);
        forest
            .update_tree_streaming(3, &mature, &family, place(3))
            .unwrap();
        assert!(image(&mut forest) == grown);
    }

    #[test]
    fn shrinking_tree_releases_shadow_bounds_before_compaction() {
        let Some(mut forest) = forest() else { return };
        let mut family = Family::default();
        family.age = 2.;
        let small = mesh::drawn(&family).unwrap();
        for i in 0..8 {
            // Spread two casters far enough apart to enable the near cascade.
            let placement = if i == 7 {
                TreePlacement::new(Vec3::new(220., 0., 0.), 0.)
            } else {
                place(i)
            };
            forest
                .add_tree_streaming(&small, &family, placement)
                .unwrap();
        }
        let original = forest.bounds().unwrap();
        let mut taller = family.clone();
        taller.age = 16.;
        let large = mesh::drawn(&taller).unwrap();
        forest
            .update_tree_streaming(3, &large, &taller, place(3))
            .unwrap();
        assert!(forest.bounds().unwrap().max.y > original.max.y);
        forest
            .update_tree_streaming(3, &small, &family, place(3))
            .unwrap();
        assert_eq!(forest.bounds(), Some(original));
        let before = image(&mut forest);
        forest.compact_growth_arenas();
        assert_eq!(forest.bounds(), Some(original));
        assert!(image(&mut forest) == before);
    }

    #[test]
    fn woodland_compaction_returns_spare_layers_and_keeps_the_picture() {
        let Some(mut forest) = forest() else { return };
        forest.scene.bank_side = 1.;
        let mut family = Family::default();
        family.age = 12.;
        let mesh = mesh::drawn(&family).unwrap();
        for i in 0..3 {
            family.material.plate_scale += 0.01;
            family.material.vein_scale += 0.01;
            forest.add_tree_streaming(&mesh, &family, place(i)).unwrap();
        }
        let before = image(&mut forest);
        let bytes = forest.atlas.bytes();
        forest.compact_growth_arenas();
        assert!(forest.atlas.bytes() < bytes);
        assert_eq!(forest.atlas.live_layers(), [3, 3]);
        assert!(image(&mut forest) == before);
        assert!(!forest.atlas.trim(&forest.gpu));
    }

    #[test]
    fn compact_growth_arenas_closes_holes_without_changing_pixels() {
        let Some(mut forest) = forest() else { return };
        let mut family = Family::default();
        family.age = 12.;
        let mesh = mesh::drawn(&family).unwrap();
        for i in 0..8 {
            forest.add_tree_streaming(&mesh, &family, place(i)).unwrap();
        }
        let live = forest.live_bytes;
        for i in [5, 7, 2, 3, 2, 1, 7, 0] {
            forest
                .update_tree_streaming(i, &mesh, &family, place(i))
                .unwrap();
        }
        // Each replacement took the hole the one before it left: eight
        // updates cost the arenas one tree's room, not eight.
        assert_eq!(forest.live_bytes, live);
        assert_eq!(forest.growth_spare_bytes() * 8, live);
        assert_eq!(forest.growth_compactions(), 0);
        let before = image(&mut forest);
        let bytes = forest.gpu_bytes().total;
        assert!(!forest.compact_if_fragmented());
        assert!(forest.curve_arena.workspace_bytes() > 0);
        forest.compact_growth_arenas();
        assert_eq!(forest.curve_arena.workspace_bytes(), 0);
        assert_eq!(forest.growth_compactions(), 1);
        assert_eq!(forest.live_bytes, live);
        assert_eq!(forest.growth_spare_bytes(), 0);
        assert!(image(&mut forest) == before);
        assert!(forest.gpu_bytes().total < bytes);
    }

    #[test]
    fn growing_hero_replaces_one_slot_and_keeps_its_glide() {
        let Some(mut forest) = forest() else { return };
        let mut family = Family::default();
        family.age = 60.;
        let mut session = GrowthSession::begin(family.clone()).unwrap();
        session.grow_to(8.).unwrap();
        let first = session.drawn(8.).unwrap();
        let id = forest
            .add_tree_streaming(&first, &family, place(3))
            .unwrap();
        forest.policy.forced = Some(ForestTier::Hero);
        forest.submit_hero_mesh(id, Arc::new(first)).unwrap();
        image(&mut forest);
        let initial = forest.hero_pool.detail_curve_span(id).unwrap();
        for year in 9..=14 {
            let age = f64::from(year);
            session.grow_to(age).unwrap();
            let full = session.drawn(age).unwrap();
            let coarse = session
                .drawn_with_detail(
                    age,
                    Detail {
                        min_wood_radius: 0.014,
                        foliage_prefix: 0.3,
                    },
                )
                .unwrap();
            let young = year <= 12;
            if year == 13 {
                // The stored glide can be low even though the sapling drew
                // its real twig radii before the annual handoff.
                forest.trees[id].detail_blend = 0.05;
            }
            let mesh = if young { &full } else { &coarse };
            let expected = crate::forest::curve_arena::pack_detail_tree_curve(&full.curve, &[])
                .1
                .len();
            forest
                .update_streamed(
                    id,
                    mesh,
                    &family,
                    place(3),
                    anatomy(&mesh.foliage.element).unwrap(),
                    young,
                    (!young).then(|| Arc::new(full.clone()).into()),
                )
                .unwrap();
            let span = forest.hero_pool.detail_curve_span(id).unwrap();
            assert_eq!(span.page, initial.page);
            assert_eq!(span.segment_count as usize, expected);
            assert_eq!(forest.hero_pool.len(), 1);
            assert_eq!(forest.trees[id].detail_blend, 1.);
            assert!(!forest.has_pending_heroes());
            if year == 13 {
                forest.policy.forced = None;
                forest.policy.hero_ramp = 0.25;
                forest.policy.hero_ramp_rate = 0.06;
                forest.trees[id].norm_px = 0.;
                forest.glide_hero(id, false);
                assert!((forest.trees[id].detail_blend - 0.94).abs() < 1e-5);
                forest.policy.forced = Some(ForestTier::Hero);
            }
            image(&mut forest);
        }
        let before = forest.hero_pool.detail_curve_span(id);
        let row = forest.gpu_table.trees()[id];
        forest.hero_pool.set_storage_limit_for_test(Some(4));
        session.grow_to(15.).unwrap();
        let next = session.drawn(15.).unwrap();
        let failed = forest.update_streamed(
            id,
            &next,
            &family,
            place(3),
            anatomy(&next.foliage.element).unwrap(),
            true,
            None,
        );
        assert!(matches!(failed, Err(RenderError::Oversize { .. })));
        assert_eq!(forest.hero_pool.detail_curve_span(id), before);
        assert_eq!(forest.gpu_table.trees()[id], row);
        assert!(forest.needs_hero_refresh(id));
        // A real cull retires both the visible tier and the remaining glide.
        forest.policy.forced = None;
        let away = Camera {
            position: Vec3::new(0., 4., 24.),
            target: Vec3::new(0., 4., 48.),
            field_of_view: 48.,
            near: 0.1,
            far: 200.,
        };
        forest.render(&away, 512, 288).unwrap();
        assert_eq!(forest.trees[id].last_tier, ForestTier::Culled);
        assert_eq!(forest.trees[id].detail_blend, 0.);
        assert!(!forest.needs_hero_refresh(id));
        assert_ne!(
            forest
                .hero_pool
                .detail_curve_span(id)
                .unwrap()
                .segment_count,
            initial.segment_count
        );
    }

    /// Where detail does not glide in, a tree a worker packed is the picture
    /// the same tree grown by the page is: short of the near line, where its
    /// detail is already resident, and past it.
    #[test]
    fn a_packed_tree_is_the_picture_its_recipe_is_far_near_and_leaf_by_leaf() {
        let mut family = telperion_core::presets::Preset::OregonWhiteOak.parameters();
        family.age = 14.;
        let mesh = mesh::drawn(&family).unwrap();
        // From beside the crown, its leaves are on their way between shapes.
        let beside = Camera {
            position: Vec3::new(0., 4., 7.),
            ..CAMERA
        };
        let seen = |streamed: bool, near: f64, camera: Camera| {
            let mut forest = forest()?;
            let image = |forest: &mut ForestRenderer| {
                let still = forest.render(&camera, 1024, 576).unwrap();
                assert!(still.has_subject());
                still.rgba
            };
            forest.policy.forced = None;
            let id = if streamed {
                let packed = ForestRenderer::pack_tree(&mesh, false).unwrap();
                let id = forest.add_packed_tree(&packed, &family, place(3)).unwrap();
                assert_eq!(forest.leaf_count(id), mesh.foliage.instances.len() as u32);
                id
            } else {
                let id = forest.add_tree_with_recipe(&mesh, family.clone(), place(3));
                id.unwrap()
            };
            image(&mut forest);
            forest.policy.hero_px = forest.trees[id].norm_px / near;
            forest.policy.mid_px = forest.policy.hero_px / 3.;
            if streamed {
                assert_eq!(forest.wanted_heroes(&camera, (1024, 576)), [id]);
                let detail = HeroMesh::packed(Arc::new(mesh.clone())).unwrap();
                let detail = PacketBytes::Here(encode_detail(&detail).unwrap().into());
                forest.submit_hero_packet(id, detail).unwrap();
                image(&mut forest);
                assert!(forest.hero_pool.get(id).is_some());
            }
            let picture = image(&mut forest);
            Some((forest.trees[id].last_tier, picture))
        };
        for (near, camera, tier) in [
            (0.8, CAMERA, ForestTier::Mid),
            (1.2, CAMERA, ForestTier::Hero),
            (3.0, beside, ForestTier::Hero),
        ] {
            let packed = seen(true, near, camera);
            let (Some(recipe), Some(packed)) = (seen(false, near, camera), packed) else {
                return;
            };
            assert_eq!((recipe.0, packed.0), (tier, tier), "at {near}");
            assert!(recipe.1 == packed.1, "another picture at {near}");
        }
    }

    #[test]
    fn a_tall_tree_past_the_near_line_is_wanted_before_closer_short_ones() {
        let Some(mut forest) = forest() else { return };
        forest.policy.forced = None;
        let mut family = Family::default();
        family.age = 14.;
        let tall = mesh::drawn(&family).unwrap();
        family.age = 7.;
        let short = mesh::drawn(&family).unwrap();
        let at = |x: f64, z: f64| TreePlacement::new(Vec3::new(x, 0., z), 0.);
        let far = forest.add_tree_streaming(&tall, &family, at(0., 0.));
        let far = far.unwrap();
        for i in 0..6 {
            let near = at(f64::from(i) - 2.5, 4.);
            forest.add_tree_streaming(&short, &family, near).unwrap();
        }
        image(&mut forest);
        let norms: Vec<f64> = forest.trees.iter().map(|t| t.norm_px).collect();
        let next = norms[1..].iter().copied().fold(0., f64::max);
        assert!(norms[far] > next, "{norms:?}");
        forest.policy.hero_px = (norms[far] + next) / 2.;
        forest.policy.prewarm = 0.1;
        let wanted = |forest: &ForestRenderer| forest.wanted_heroes(&CAMERA, (512, 288));
        assert_eq!(wanted(&forest)[0], far);
        assert_eq!(wanted(&forest).len(), 6);
        // Where detail glides in from well short of the line, the closest lead.
        forest.policy.hero_ramp = 0.25;
        assert!(!wanted(&forest).contains(&far));
    }

    #[test]
    fn prewarmed_sapling_glides_only_when_full_packing_ends() {
        let Some(mut forest) = forest() else { return };
        forest.policy.forced = None;
        forest.policy.hero_px = 220.;
        forest.policy.mid_px = 150.;
        forest.policy.prewarm = 0.5;
        forest.policy.hero_ramp = 0.25;
        forest.policy.hero_ramp_rate = 0.06;
        let mut family = Family::default();
        family.age = 60.;
        let mut session = GrowthSession::begin(family.clone()).unwrap();
        session.grow_to(11.).unwrap();
        let first = session.drawn(11.).unwrap();
        let placement = TreePlacement::default();
        let blade = anatomy(&first.foliage.element).unwrap();
        let id = forest
            .add_streamed(&first, &family, placement, blade, true)
            .unwrap();
        forest.submit_hero_mesh(id, Arc::new(first)).unwrap();
        for age in 11..=13 {
            if age > 11 {
                session.grow_to(age as f64).unwrap();
                let full = session.drawn(age as f64).unwrap();
                let coarse = session
                    .drawn_with_detail(
                        age as f64,
                        Detail {
                            min_wood_radius: 0.014,
                            foliage_prefix: 0.3,
                        },
                    )
                    .unwrap();
                let mesh = if age == 12 { &full } else { &coarse };
                forest
                    .update_streamed(
                        id,
                        mesh,
                        &family,
                        placement,
                        anatomy(&mesh.foliage.element).unwrap(),
                        age == 12,
                        (age == 13).then(|| Arc::new(full.clone()).into()),
                    )
                    .unwrap();
            }
            let bounds = forest.trees[id].world_bounds;
            let target = (bounds.max + bounds.min) * 0.5;
            let z = (bounds.max.y - bounds.min.y)
                * crate::select::frame::pixels_per_metre(1080., 48.)
                / 112.;
            let camera = Camera {
                position: target + Vec3::new(0., 0., z),
                target,
                field_of_view: 48.,
                near: 0.1,
                far: 500.,
            };
            forest.render(&camera, 512, 288).unwrap();
            assert!(forest.needs_hero_refresh(id));
            assert_ne!(forest.trees[id].last_tier, ForestTier::Hero);
            let expected = if age == 13 { 0.94 } else { 1. };
            assert!((forest.gpu_table.trees()[id].wind_meta[3] - expected).abs() < 1e-5);
            if age < 13 {
                assert_eq!(forest.trees[id].detail_blend, 0.);
                continue;
            }
            // A closer arrival competes for the last occupied page.
            forest.hero_pool.set_capacity(1);
            forest.policy.max_heroes = 1;
            let near = TreePlacement::new(Vec3::new(0., 0., z * 0.65), 0.);
            let detail = session.drawn(13.).unwrap();
            let other = forest.add_tree_streaming(&detail, &family, near).unwrap();
            forest.trees[other].spawn_blend = 1.;
            forest.submit_hero_mesh(other, Arc::new(detail)).unwrap();
            forest.render(&camera, 512, 288).unwrap();
            assert!(forest.hero_pool.get(id).is_some());
            assert!(forest.has_pending_heroes());
            for _ in 0..16 {
                forest.render(&camera, 512, 288).unwrap();
            }
            assert!(forest.hero_pool.get(other).is_some());
            assert!(!forest.has_pending_heroes());
        }
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
#[test]
fn prewarming_hero_keeps_mid_foliage_and_shadow_seats() {
    use telperion_core::{math::Vec3, mesh::GrowthSession, presets::Preset, Detail};

    let Some(mut forest) = tests::forest() else {
        return;
    };
    let mut family = Preset::OregonWhiteOak.parameters();
    family.skeleton.seed = 102;
    family.age = 24.;
    let mut session = GrowthSession::begin(family.clone()).unwrap();
    session.grow_to(family.age).unwrap();
    let coarse = session
        .drawn_with_detail(
            family.age,
            Detail {
                min_wood_radius: 0.014,
                foliage_prefix: 0.30,
            },
        )
        .unwrap();
    let full = session.drawn_with_detail(family.age, Detail::FULL).unwrap();
    assert_ne!(
        coarse.foliage.instances.reference,
        full.foliage.instances.reference
    );
    let id = forest
        .add_tree_streaming(&coarse, &family, TreePlacement::new(Vec3::ZERO, 0.7))
        .unwrap();
    // Stood off until the tree is as tall in the view as a page is built ahead
    // for and none is drawn yet, whatever its height: at one fixed place 17 of
    // 24 oaks were too tall or too small for that.
    let (hero_px, prewarm) = (1400., 0.50);
    let wanted = 0.5 * (prewarm + PREWARM_UPLOAD) * hero_px;
    let bounds = forest.trees[id].world_bounds;
    let tall = bounds.max.y - bounds.min.y;
    let half = (0.5 * 44_f64).to_radians().tan();
    let away = tall * crate::forest::tier::REF_VIEWPORT_HEIGHT / (2. * half * wanted);
    let middle = (bounds.min + bounds.max) * 0.5;
    let camera = Camera {
        position: middle + Vec3::new(0., 0., away),
        target: middle,
        field_of_view: 44.,
        near: 0.1,
        far: 200.,
    };
    forest.set_tier_policy(crate::TierPolicy {
        hero_px,
        hero_ramp: 0.25,
        hero_ramp_rate: 0.06,
        prewarm,
        mid_prefix: 0.30,
        ..Default::default()
    });
    forest.set_scene(crate::SceneRow {
        sun_azimuth: 155.,
        sun_elevation: 42.,
        wind_strength: 0.4,
        wind_direction: 0.,
        ..Default::default()
    });
    forest.add_wind_emitter(-8. / 6., 0., 12., 1.);
    forest.set_wind_time(1. / 6.);
    let before = forest.render(&camera, 500, 500).unwrap();
    assert!(before.has_subject() && before.stats.instances > 0);
    assert_eq!(forest.last_stats().mid_trees, 1);
    forest
        .submit_hero_mesh(id, std::sync::Arc::new(full))
        .unwrap();
    let after = forest.render(&camera, 500, 500).unwrap();
    assert!(forest.hero_pool.get(id).is_some());
    assert_eq!(forest.last_stats().mid_trees, 1);
    assert_eq!(forest.trees[id].detail_blend, 0.);
    let changed = before
        .rgba
        .chunks_exact(4)
        .zip(after.rgba.chunks_exact(4))
        .filter(|(a, b)| a != b)
        .count();
    assert_eq!(
        changed, 0,
        "uploading a hidden page moved the visible canopy or shadow"
    );
}
