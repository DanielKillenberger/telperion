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
        hero_pool::HeroSource, renderer::ForestRenderer, ForestStats, ForestTier, TreePlacement,
    },
    Camera,
};

/// Streamed Hero meshes uploaded to the GPU in one frame while the camera
/// moves; a forced tier uploads every ready mesh at once, for tests.
pub(crate) const MAX_STREAMING_UPLOADS_PER_FRAME: usize = 1;
/// Share of `hero_px` from which a ready mesh is built into a spare Hero
/// slot ahead of its tier, so the slot is resident when the tree arrives.
const PREWARM_UPLOAD: f64 = 0.62;
/// Share of the `prewarm` line below which a waiting mesh is let go.
const PREWARM_RELEASE: f64 = 0.8;
/// Most trees the pre-warm asks for beyond `max_heroes`, closest first.
const PREWARM_LEAD: usize = 3;
/// Frames a submitted Hero mesh stays queued even while its tree is still
/// approaching from a look-ahead camera query, preventing look-ahead thrash.
const PENDING_GRACE_FRAMES: u64 = 90;

impl ForestRenderer {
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
            self.trees[id].hero_wind_blend = 0.0;
            stats.hero_trees = stats.hero_trees.saturating_sub(1);
            stats.mid_trees += 1;
            false
        });
        if budget == 0 {
            return;
        }
        let line = self.policy.hero_px * PREWARM_UPLOAD;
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
            &self.wind_layout,
            (id, mesh.as_ref(), trees[id].stalk),
            protected,
            |victim| ahead.is_none_or(|norm| trees[victim].norm_px < norm),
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

    /// Steps tree `id`'s Hero crossfade blend toward `0` (retiring) or `1`
    /// (active Hero) at most `hero_ramp_rate` a frame (at once on the first
    /// frame), so every transition completes cleanly and never parks at a
    /// static stipple. Returns `None` so the Hero draws its full crown while
    /// the complementary Bayer 4x4 screen-door crossfade blends wood, foliage,
    /// shading, and wind seamlessly over `Mid`.
    pub(super) fn glide_hero(&mut self, id: usize, windy: bool) -> Option<f32> {
        let policy = self.policy;
        let first_frame = self.frame_index <= 1;
        let tree = &mut self.trees[id];
        let target = if tree.hero_retiring { 0.0 } else { 1.0 };
        if first_frame || policy.hero_ramp <= 0.0 || policy.hero_ramp_rate <= 0.0 {
            tree.hero_blend = target;
            tree.hero_wind_blend = target;
        } else {
            let rate = policy.hero_ramp_rate.max(0.0);
            if tree.hero_retiring {
                if windy && tree.hero_wind_blend > 1e-4 {
                    tree.hero_wind_blend =
                        (tree.hero_wind_blend - super::tree::HERO_WIND_RETIRE_RATE).max(0.0);
                } else {
                    tree.hero_wind_blend = 0.0;
                    tree.hero_blend = (tree.hero_blend - rate).max(0.0);
                }
            } else {
                tree.hero_blend = (tree.hero_blend + rate).min(1.0);
                if tree.hero_blend >= 0.999 {
                    tree.hero_wind_blend = if windy {
                        (tree.hero_wind_blend + super::tree::HERO_WIND_BLEND_RATE).min(1.0)
                    } else {
                        1.0
                    };
                } else {
                    tree.hero_wind_blend = 0.0;
                }
            }
        }
        None
    }
}
