//! Streamed Hero refinement (R3) and the Hero crown's glide (R4).
//!
//! A streamed tree is placed from a coarse mesh grown at a generation-time
//! level of detail and keeps no full mesh or recipe. As the camera nears it,
//! `wanted_heroes` names it; the caller refines its full mesh off the render
//! thread and hands it in through `submit_hero_mesh`, and the frame uploads at
//! most one such mesh before the tree draws as Hero. Until its slot is ready
//! the tree draws as `Mid`, so `draw` never generates a tree and never waits.
use std::sync::Arc;

use telperion_core::{mesh::TreeMesh, Family};

use crate::{
    device::{RenderError, Result},
    forest::{
        arena::{FoliageArena, WoodArena},
        curve_arena::ForestCurveArena,
        gpu_table::ForestGpuTable,
        hero_pool::HeroSource,
        renderer::{union_bounds, ForestRenderer},
        tree::ForestTree,
        ForestStats, ForestTier, TreePlacement,
    },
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

/// Pack off-screen while the previous cohort draws. Only the live arenas
/// sync their pages to the GPU. The two curve pipeline sets alternate.
pub(super) struct GrowthWave {
    trees: Vec<ForestTree>,
    wood: WoodArena,
    curves: ForestCurveArena,
    foliage: FoliageArena,
    table: ForestGpuTable,
}

impl ForestRenderer {
    /// Stage the next tree in placement order, leaving the live scene intact.
    pub fn stage_growth_tree(
        &mut self,
        mesh: &TreeMesh,
        family: &Family,
        placement: TreePlacement,
    ) -> Result<usize> {
        let wave = self.growth_wave.get_or_insert_with(|| {
            let limits = self.gpu.device.limits();
            Box::new(GrowthWave {
                trees: Vec::new(),
                wood: WoodArena::new(&limits),
                curves: ForestCurveArena::new(&self.gpu),
                foliage: FoliageArena::new(&limits),
                table: ForestGpuTable::new(&limits),
            })
        });
        let index = wave.trees.len();
        let tree = ForestTree::pack(
            &self.gpu,
            index as u32,
            mesh,
            family,
            placement,
            self.policy.mid_prefix,
            HeroSource::Streaming,
            &mut wave.curves,
            &mut wave.wood,
            &mut wave.foliage,
            &mut wave.table,
        )?;
        wave.trees.push(tree);
        Ok(index)
    }

    /// Replace the entire streamed cohort between frames. Clear the old
    /// pages and dependent packs once, reusing the empty arenas next wave.
    pub fn commit_growth_wave(&mut self, count: usize) -> Result<()> {
        use std::mem::swap;
        if count == 0 || self.growth_wave.as_ref().map(|w| w.trees.len()) != Some(count) {
            return Err(RenderError::InvalidInput("incomplete growth wave".into()));
        }
        let mut wave = self.growth_wave.take().unwrap();
        self.clear();
        swap(&mut self.trees, &mut wave.trees);
        swap(&mut self.wood_arena, &mut wave.wood);
        swap(&mut self.curve_arena, &mut wave.curves);
        swap(&mut self.foliage_arena, &mut wave.foliage);
        swap(&mut self.gpu_table, &mut wave.table);
        self.growth_wave = Some(wave);
        self.bounds = self
            .trees
            .iter()
            .map(|tree| tree.world_bounds)
            .reduce(union_bounds);
        self.set_wind_time(self.wind_time);
        Ok(())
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
        self.add_tree_inner(mesh, family, placement, HeroSource::Streaming)
    }

    /// The streamed trees whose full mesh should be refined now, closest
    /// first: visible trees past the `prewarm` share of `hero_px` (every
    /// visible one under a forced Hero tier) that are neither resident nor
    /// already submitted, at most `max_heroes + PREWARM_LEAD` of them.
    pub fn wanted_heroes(&self, camera: &Camera, viewport: (u32, u32)) -> Vec<usize> {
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
                let near = forced.is_some() || c.norm_px >= line;
                (c.tier != ForestTier::Culled && near).then_some((id, c.dist_sq))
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
    /// here; the next frames upload it within their budget.
    pub fn submit_hero_mesh(&mut self, tree_id: usize, mesh: Arc<TreeMesh>) -> Result<()> {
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
        self.pending_heroes.push((tree_id, mesh, self.frame_index));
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
        let streamed = |id: &usize| self.trees[*id].hero_source.is_streaming();
        if self.pending_heroes.is_empty() && !heroes.iter().any(streamed) {
            return;
        }
        self.release_pending(tiers);
        let mut budget = match self.policy.forced {
            Some(_) => usize::MAX,
            None => MAX_STREAMING_UPLOADS_PER_FRAME,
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
            prefixes[id] = Some(self.policy.mid_prefix_at(self.trees[id].norm_px));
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
        let mesh = Arc::clone(&self.pending_heroes[at].1);
        let trees = &self.trees;
        let placed = self.hero_pool.promote_mesh(
            &self.gpu,
            &self.scene,
            &self.shadow,
            &self.foliage_pipelines,
            &mut self.foliage_arena,
            &self.wind_layout,
            (
                id,
                mesh.as_ref(),
                trees[id].stalk,
                trees[id].foliage.map(|s| s.resident_count),
            ),
            protected,
            |victim| ahead.is_none_or(|norm| trees[victim].norm_px < norm * self.policy.hero_hold),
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
        if first_frame || policy.hero_ramp <= 0.0 || policy.hero_ramp_rate <= 0.0 {
            tree.hero_blend = target;
            tree.detail_blend = target;
            tree.hero_wind_blend = target;
        } else {
            let rate = policy.hero_ramp_rate.max(0.0);
            tree.hero_blend = step_toward(tree.hero_blend, target, rate);
            tree.detail_blend = step_toward(tree.detail_blend, target, rate);
            tree.hero_wind_blend = if windy {
                let wind_rate = if target < tree.hero_wind_blend {
                    super::tree::HERO_WIND_RETIRE_RATE
                } else {
                    super::tree::HERO_WIND_BLEND_RATE
                };
                step_toward(tree.hero_wind_blend, target, wind_rate)
            } else {
                target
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

#[test]
fn growth_waves_replace_streaming_spans_and_match_single_pass() {
    use crate::{device::Gpu, STILL_FORMAT};
    use telperion_core::{math::Vec3, mesh::GrowthSession, presets::Preset, Detail};

    let mut family = Preset::SilverBirch.parameters();
    family.age = 18.0;
    let detail = Detail {
        foliage_prefix: 0.3,
        min_wood_radius: 0.014,
    };
    let mut session = GrowthSession::begin(family.clone()).unwrap();
    let waves = [4., 10., 18.].map(|age| {
        session.grow_to(age).unwrap();
        session.drawn_with_detail(age, detail).unwrap()
    });
    let mature = telperion_core::mesh::drawn_with_detail(&family, detail).unwrap();
    let counts = |mesh: &TreeMesh| (mesh.foliage.instances.len(), mesh.curve.points.len());
    assert_ne!(counts(&waves[0]), counts(&mature));
    assert_eq!(counts(&waves[2]), counts(&mature));

    let gpu = match pollster::block_on(Gpu::request(None)) {
        Ok(gpu) => gpu,
        Err(RenderError::WebGpuUnavailable(_) | RenderError::FallbackOnly { .. }) => return,
        Err(err) => panic!("{err}"),
    };
    let mut forest = ForestRenderer::new(gpu, STILL_FORMAT);
    let places = [0., 8.].map(|x| TreePlacement::new(Vec3::new(x, 0., 0.), 0.));
    let spans = |forest: &ForestRenderer| {
        forest
            .trees
            .iter()
            .map(|t| {
                (
                    t.wood_far,
                    t.curve_span
                        .map(|s| (s.page, s.first_segment, s.segment_count)),
                    t.foliage
                        .map(|s| (s.page, s.first_placement, s.resident_count)),
                )
            })
            .collect::<Vec<_>>()
    };
    for place in places {
        forest.add_tree_streaming(&mature, &family, place).unwrap();
    }
    let expected = spans(&forest);
    for mesh in &waves {
        let before = spans(&forest);
        forest.stage_growth_tree(mesh, &family, places[0]).unwrap();
        assert!(forest.commit_growth_wave(2).is_err());
        assert_eq!(before, spans(&forest));
        forest.stage_growth_tree(mesh, &family, places[1]).unwrap();
        forest.commit_growth_wave(2).unwrap();
        assert_eq!(forest.len(), 2);
        assert_eq!(forest.gpu_table.trees().len(), 2);
        assert_ne!(before, spans(&forest));
    }
    assert_eq!(expected, spans(&forest));
    forest
        .stage_growth_tree(&mature, &family, places[0])
        .unwrap();
    forest.clear();
    assert!(forest.commit_growth_wave(1).is_err());
    assert!(forest.is_empty());
}
