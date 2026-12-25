//! Streamed Hero refinement (R3) and the Hero crown's glide (R4).
//!
//! A streamed tree is placed from a coarse mesh grown at a generation-time
//! level of detail and keeps no full mesh or recipe. As the camera nears it,
//! `wanted_heroes` names it; the caller refines its full mesh off the render
//! thread and hands it in through `submit_hero_mesh`, and the frame uploads at
//! most one such mesh before the tree draws as Hero. Until its slot is ready
//! the tree draws as `Mid`, so `draw` never generates a tree and never waits.

use telperion_core::{mesh::TreeMesh, Family};

use crate::{
    device::{RenderError, Result},
    forest::{
        hero_pool::{HeroMesh, HeroSource},
        renderer::ForestRenderer,
        tree::ForestTree,
        ForestStats, ForestTier, TreePlacement,
    },
    material_atlas::{anatomy, Anatomy},
    Camera,
};

/// Streamed Hero meshes uploaded to the GPU in one frame while the camera
/// moves; a forced tier uploads every ready mesh at once, for tests.
pub(crate) const MAX_STREAMING_UPLOADS_PER_FRAME: usize = 1;
/// Share of `hero_px` from which a ready mesh is built into a spare Hero
/// slot ahead of its tier, so the slot is resident when the tree arrives.
pub(super) const PREWARM_UPLOAD: f64 = 0.55;
/// Share of the `prewarm` line below which a waiting mesh is let go.
const PREWARM_RELEASE: f64 = 0.8;
/// Most trees the pre-warm asks for beyond `max_heroes`, closest first.
const PREWARM_LEAD: usize = 2;
/// Frames a submitted Hero mesh stays queued even while its tree is still
/// approaching from a look-ahead camera query, preventing look-ahead thrash.
const PENDING_GRACE_FRAMES: u64 = 90;

impl ForestRenderer {
    pub(super) fn packed_bytes(&self, tree: &ForestTree) -> u64 {
        tree.wood_far.map_or(0, |s| s.packed_bytes())
            + tree
                .curve_span
                .map_or(0, |s| self.curve_arena.packed_bytes(s))
            + tree.foliage.as_ref().map_or(0, |s| s.packed_bytes())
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
    /// first: visible trees past the `prewarm` share of `hero_px` (every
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
        let mut candidates: Vec<(usize, f64)> = self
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
                (c.tier != ForestTier::Culled && near).then_some((id, rank))
            })
            .collect();
        candidates.sort_by(|a, b| a.1.total_cmp(&b.1));
        candidates.truncate(self.policy.max_heroes + PREWARM_LEAD);
        candidates
            .into_iter()
            .map(|(id, _)| id)
            .filter(|&id| {
                self.trees[id].hero_source.is_streaming()
                    && self.hero_pool.get(id).is_none()
                    && !self.pending_heroes.iter().any(|(p, _, _)| *p == id)
            })
            .collect()
    }

    /// Queues the full Hero `mesh` refined for streamed tree `tree_id`,
    /// replacing any mesh already queued for it. Nothing touches the GPU
    /// here; the next frames upload it within their budget, and without a
    /// long frame only where it came as `HeroMesh::packed`.
    pub fn submit_hero_mesh(&mut self, tree_id: usize, mesh: impl Into<HeroMesh>) -> Result<()> {
        let Some(tree) = self.trees.get(tree_id) else {
            return Err(RenderError::InvalidInput(format!(
                "tree {tree_id} is not placed; the forest holds {}",
                self.trees.len()
            )));
        };
        if !tree.hero_source.is_streaming() {
            return Err(RenderError::InvalidInput(format!(
                "tree {tree_id} was not added with add_tree_streaming"
            )));
        }
        self.pending_heroes.retain(|(id, _, _)| *id != tree_id);
        self.pending_heroes
            .push((tree_id, mesh.into(), self.frame_index));
        let max_pending = self.policy.max_heroes.saturating_add(PREWARM_LEAD).max(2);
        while self.pending_heroes.len() > max_pending {
            self.pending_heroes.remove(0);
        }
        Ok(())
    }

    /// Whether any submitted Hero mesh still waits for its upload.
    pub fn has_pending_heroes(&self) -> bool {
        !self.pending_heroes.is_empty()
    }

    /// Keeps each streamed Hero whose slot is resident, uploads at most the
    /// frame's budget of submitted meshes for the rest, and draws every other
    /// streamed Hero as `Mid` this frame. A spare upload pre-warms the
    /// closest submitted tree still short of its tier.
    pub(super) fn stage_streaming_heroes(
        &mut self,
        tiers: &mut [ForestTier],
        prefixes: &mut [Option<f32>],
        heroes: &mut Vec<usize>,
        stats: &mut ForestStats,
    ) {
        let replaced = std::mem::take(&mut self.replaced_hero);
        let streamed = |id: &usize| self.trees[*id].hero_source.is_streaming();
        if self.pending_heroes.is_empty() && !heroes.iter().any(streamed) {
            return;
        }
        self.release_pending(tiers);
        let mut budget = match self.policy.forced {
            Some(_) => usize::MAX,
            None => MAX_STREAMING_UPLOADS_PER_FRAME - usize::from(replaced),
        };
        let wanted = heroes.clone();
        heroes.retain(|&id| {
            if !self.trees[id].hero_source.is_streaming() || self.hero_pool.get(id).is_some() {
                return true;
            }
            if budget > 0 && self.upload_pending(id, &wanted, None) {
                budget -= 1;
                return true;
            }
            tiers[id] = ForestTier::Mid;
            prefixes[id] = Some(self.policy.coarse_prefix_at(self.trees[id].norm_px));
            self.trees[id].last_tier = ForestTier::Mid;
            self.trees[id].hero_blend = 0.0;
            self.trees[id].detail_blend = 0.0;
            self.trees[id].hero_wind_blend = 0.0;
            stats.hero_trees = stats.hero_trees.saturating_sub(1);
            stats.mid_trees += 1;
            false
        });
        if budget == 0 {
            return;
        }
        let line = self.policy.hero_px * self.policy.prewarm.min(PREWARM_UPLOAD);
        let mut early: Vec<(usize, f64)> = self
            .pending_heroes
            .iter()
            .map(|(id, _, _)| (*id, self.trees[*id].norm_px))
            .filter(|&(id, norm)| norm >= line && self.hero_pool.get(id).is_none())
            .collect();
        early.sort_by(|a, b| b.1.total_cmp(&a.1));
        for (id, norm) in early.into_iter().take(budget) {
            self.upload_pending(id, heroes, Some(norm));
        }
    }

    /// Builds tree `id`'s Hero slot from its submitted mesh. A slot of a
    /// tree in `protected` is never evicted, and with `ahead` (the tree's
    /// projected height when it is not yet Hero) only a smaller one is.
    fn upload_pending(&mut self, id: usize, protected: &[usize], ahead: Option<f64>) -> bool {
        let Some(at) = self.pending_heroes.iter().position(|(p, _, _)| *p == id) else {
            return false;
        };
        let hero = self.pending_heroes[at].1.clone();
        let trees = &self.trees;
        let placed = self.hero_pool.promote_mesh(
            &self.gpu,
            &self.scene,
            &self.shadow,
            &self.foliage_pipelines,
            &mut self.foliage_arena,
            &self.wind_layout,
            (id, &hero, trees[id].stalk),
            protected,
            |victim| {
                // A visible prewarm can still own the tail of a twig glide.
                trees[victim].detail_blend == 0.0
                    && ahead.is_none_or(|norm| trees[victim].norm_px < norm * self.policy.hero_hold)
            },
        );
        match placed {
            Ok(false) => false,
            Ok(true) => {
                self.pending_heroes.swap_remove(at);
                true
            }
            Err(err) => {
                self.pending_heroes.swap_remove(at);
                *self.frame_failed.lock().unwrap_or_else(|e| e.into_inner()) =
                    Some(err.to_string());
                self.last_detail_error = Some(err);
                false
            }
        }
    }

    /// Lets go of submitted meshes whose tree left the view, fell well short
    /// of the pre-warm line past the look-ahead grace window, or became
    /// resident another way.
    fn release_pending(&mut self, tiers: &[ForestTier]) {
        let forced = self.policy.forced;
        let line = self.policy.hero_px * self.policy.prewarm * PREWARM_RELEASE;
        let now = self.frame_index;
        let (trees, pool) = (&self.trees, &self.hero_pool);
        self.pending_heroes.retain(|(id, _, submitted)| {
            if pool.get(*id).is_some() {
                return false;
            }
            if now.saturating_sub(*submitted) < PENDING_GRACE_FRAMES {
                return true;
            }
            let near = match forced {
                Some(tier) => tier == ForestTier::Hero,
                None => trees[*id].norm_px >= line,
            };
            tiers[*id] != ForestTier::Culled && near
        });
    }

    /// Steps tree `id`'s continuous detail, foliage-prefix, and hierarchical-wind
    /// glides smoothly toward its distance-coupled target (`0` when retiring or
    /// at the prewarm edge, smoothly ramping to `1` as projected height grows,
    /// or `1` immediately when forced/unramped), rate-limited by `hero_ramp_rate`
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
            t * t * (3.0 - 2.0 * t)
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

#[cfg(all(test, not(target_arch = "wasm32")))]
#[path = "streaming/growth_tests.rs"]
mod growth_tests;

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use crate::{device::Gpu, STILL_FORMAT};
    use std::sync::Arc;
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

    pub(super) fn image(forest: &mut ForestRenderer) -> Vec<u8> {
        let camera = Camera {
            position: Vec3::new(0., 4., 24.),
            target: Vec3::new(0., 3., 0.),
            field_of_view: 48.,
            near: 0.1,
            far: 200.,
        };
        let still = forest.render(&camera, 512, 288).unwrap();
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
            family.material.exfoliation = if active { 0. } else { 1. };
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
        active.material.exfoliation = 1.;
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
        forest.compact_growth_arenas();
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
    let camera = Camera {
        position: Vec3::new(0., 6.8, 13.8),
        target: Vec3::new(0., 3.45, 0.),
        field_of_view: 44.,
        near: 0.1,
        far: 200.,
    };
    forest.set_tier_policy(crate::TierPolicy {
        hero_px: 1400.,
        hero_ramp: 0.25,
        hero_ramp_rate: 0.06,
        prewarm: 0.50,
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
