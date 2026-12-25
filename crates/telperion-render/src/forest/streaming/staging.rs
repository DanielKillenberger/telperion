//! From a refined mesh to a resident slot, a picture's share at a time.
//!
//! A detail handed in (`submit_hero_mesh`, `submit_hero_packet`, or
//! `stage_next` for a growing tree's next year) waits its turn, is written
//! into the pool's spare pages within what a frame may write
//! (`set_upload_budget`), and goes resident in one exchange once all of it is
//! there and the tree's sway is known. The tree draws as `Mid` until then.
use std::sync::Arc;

use telperion_core::mesh::TreeMesh;

use super::{MAX_STREAMING_UPLOADS_PER_FRAME, PREWARM_LEAD, PREWARM_UPLOAD};
use crate::{
    device::{RenderError, Result},
    forest::{
        arena::resident_leaves,
        hero_pool::{NearDetail, Placing},
        renderer::ForestRenderer,
        tree::ForestTree,
        wire::{DetailPacket, PacketBytes},
        ForestStats, ForestTier,
    },
};

/// Share of the `prewarm` line below which a waiting detail is let go.
const PREWARM_RELEASE: f64 = 0.8;
/// Frames a submitted detail stays queued even while its tree is still
/// approaching from a look-ahead camera query, preventing look-ahead thrash,
/// and a next year's stays without being asked about.
const PENDING_GRACE_FRAMES: u64 = 90;

impl ForestRenderer {
    /// Bytes of near trees' detail a frame may write to the card: a detail
    /// larger than that is written over several frames, and drawn from the
    /// one that finished it. The card takes whole words, so four bytes is the
    /// least. `None`, as a renderer starts, writes each whole.
    pub fn set_upload_budget(&mut self, bytes: Option<usize>) {
        self.upload_budget = bytes.map(|bytes| bytes.max(4));
    }

    /// Queues the full Hero `mesh` refined for streamed tree `tree_id`,
    /// replacing any already queued for it. Nothing touches the GPU here; the
    /// next frames write it within their budget.
    pub fn submit_hero_mesh(&mut self, tree_id: usize, mesh: Arc<TreeMesh>) -> Result<()> {
        let shown = self.refinable(tree_id)?.foliage.map(|s| s.resident_count);
        crate::submit::fits(&self.gpu.device.limits(), &mesh)?;
        let prefix = self.foliage_arena.resident_prefix();
        let base = shown.map_or_else(
            || resident_leaves(prefix, &mesh.foliage.instances),
            |count| count as usize,
        );
        self.queue_detail(NearDetail::of(tree_id, &mesh, base)?)
    }

    /// `submit_hero_mesh` for a mesh a worker already made into a packet
    /// (`wire::refine_hero`): only the packet's head is read on this thread.
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    pub(crate) fn submit_hero_packet(&mut self, tree_id: usize, bytes: PacketBytes) -> Result<()> {
        self.refinable(tree_id)?;
        self.queue_detail(NearDetail::new(
            tree_id,
            DetailPacket::read(bytes)?,
            false,
            0,
        ))
    }

    fn queue_detail(&mut self, mut item: NearDetail) -> Result<()> {
        let shown = self.trees[item.tree_id].foliage.map(|s| s.resident_count);
        shares_leaves(&item.detail, shown)?;
        self.hero_pool.fits(&self.gpu, &item)?;
        self.forget_detail(item.tree_id);
        item.asked = self.frame_index;
        self.pending_heroes.push(item);
        let most = self.policy.max_heroes.saturating_add(PREWARM_LEAD).max(2);
        while self.pending_heroes.iter().filter(|p| !p.next).count() > most {
            let oldest = self.pending_heroes.iter().position(|p| !p.next);
            self.pending_heroes.remove(oldest.unwrap_or(0));
        }
        Ok(())
    }

    fn refinable(&self, tree_id: usize) -> Result<&ForestTree> {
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
        Ok(tree)
    }

    /// Readies the detail of near tree `tree_id`'s next year ahead of that
    /// year (`update_packed_tree`), which then takes both in one picture.
    /// Whether it is ready, or not needed: to be called with the same bytes
    /// before each frame until it is.
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    pub(crate) fn stage_next(&mut self, tree_id: usize, bytes: PacketBytes) -> Result<bool> {
        if !self.needs_hero_refresh(tree_id) {
            self.forget_detail(tree_id);
            return Ok(true);
        }
        let now = self.frame_index;
        let ready = self.next_is_ready(tree_id);
        let staged = self.hero_pool.staged.iter_mut();
        let mut waiting = staged.chain(&mut self.pending_heroes);
        let same = |p: &&mut NearDetail| p.next && p.tree_id == tree_id && p.detail.is(&bytes);
        if let Some(item) = waiting.find(same) {
            item.asked = now;
            return Ok(ready);
        }
        let item = NearDetail::new(tree_id, DetailPacket::read(bytes)?, true, now);
        self.hero_pool.fits(&self.gpu, &item)?;
        self.forget_detail(tree_id);
        self.pending_heroes.push(item);
        Ok(false)
    }

    fn next_is_ready(&self, tree_id: usize) -> bool {
        let staged = self.hero_pool.staged.as_ref();
        staged.is_some_and(|p| p.next && p.tree_id == tree_id && p.whole())
            && self.staged_is_posed()
    }

    /// The detail of `tree_id`'s next year, if it is ready.
    pub(super) fn take_next(&mut self, tree_id: usize) -> Option<NearDetail> {
        let ready = self.next_is_ready(tree_id);
        self.hero_pool.staged.take_if(|_| ready)
    }

    /// Drops whatever detail is on its way in for `tree_id`.
    pub(super) fn forget_detail(&mut self, tree_id: usize) {
        self.pending_heroes.retain(|p| p.tree_id != tree_id);
        self.hero_pool.staged.take_if(|p| p.tree_id == tree_id);
    }

    /// Whether a detail submitted for `tree_id` waits to go resident.
    pub(in crate::forest) fn awaits_detail(&self, tree_id: usize) -> bool {
        self.on_their_way().any(|p| p.tree_id == tree_id)
    }

    fn on_their_way(&self) -> impl Iterator<Item = &NearDetail> {
        self.hero_pool.staged.iter().chain(&self.pending_heroes)
    }

    /// Whether any submitted Hero mesh still waits to go resident.
    pub fn has_pending_heroes(&self) -> bool {
        self.on_their_way().next().is_some()
    }

    /// Keeps each streamed Hero whose slot is resident, brings submitted
    /// details in for the rest within the frame's budget, and draws every
    /// other streamed Hero as `Mid` this frame. What budget they leave
    /// pre-warms the closest submitted tree still short of its tier.
    pub(in crate::forest) fn stage_streaming_heroes(
        &mut self,
        tiers: &mut [ForestTier],
        prefixes: &mut [Option<f32>],
        heroes: &mut Vec<usize>,
        stats: &mut ForestStats,
    ) {
        let replaced = std::mem::take(&mut self.replaced_hero);
        let streamed = |id: &usize| self.trees[*id].hero_source.is_streaming();
        if !self.has_pending_heroes() && !heroes.iter().any(streamed) {
            return;
        }
        self.release_pending(tiers);
        let mut places = match self.policy.forced {
            Some(_) => usize::MAX,
            None => MAX_STREAMING_UPLOADS_PER_FRAME - usize::from(replaced),
        };
        let mut bytes = self.upload_budget.unwrap_or(usize::MAX);
        while places > 0 && self.bring_near(heroes, &mut bytes) {
            places -= 1;
        }
        heroes.retain(|&id| {
            if !self.trees[id].hero_source.is_streaming() || self.hero_pool.get(id).is_some() {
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
    }

    /// Writes on at the detail in the spare pages, or the next one's turn,
    /// within `bytes`; whether that brought one tree near.
    fn bring_near(&mut self, heroes: &[usize], bytes: &mut usize) -> bool {
        while self.hero_pool.staged.is_none() {
            let Some(at) = self.whose_turn(heroes) else {
                return false;
            };
            let item = self.pending_heroes.remove(at);
            self.hero_pool.stage(item);
            self.part_staged_wind();
        }
        let (gpu, pipelines) = (&self.gpu, &self.foliage_pipelines);
        let whole = self.hero_pool.send_staged(gpu, pipelines, bytes);
        let posed = self.staged_is_posed();
        let Some(item) = &self.hero_pool.staged else {
            return false;
        };
        if !whole || !posed || item.next {
            return false;
        }
        let tree_id = item.tree_id;
        let slot = self.slot_near(tree_id, heroes);
        let Some(mut item) = self.hero_pool.staged.take() else {
            return false;
        };
        let Some(index) = slot else {
            // Its slot went to another while it was written.
            item.restart();
            self.pending_heroes.push(item);
            return false;
        };
        let stalk = self.trees[tree_id].stalk;
        let mut with = Placing {
            gpu: &self.gpu,
            scene: &self.scene,
            pipelines: &self.foliage_pipelines,
            arena: &mut self.foliage_arena,
        };
        let placed = self.hero_pool.place(&mut with, item, stalk, index);
        placed.map_err(|err| self.refuse_detail(err)).is_ok()
    }

    /// Which waiting detail goes into the spare pages next: a growing near
    /// tree's next year, then the Heroes without a slot, then the closest
    /// tree short of its tier; only one a slot may be had for.
    fn whose_turn(&self, heroes: &[usize]) -> Option<usize> {
        let pending = &self.pending_heroes;
        if let Some(at) = pending.iter().position(|p| p.next) {
            return Some(at);
        }
        let line = self.policy.hero_px * self.policy.prewarm.min(PREWARM_UPLOAD);
        let norm = |id: usize| self.trees[id].norm_px;
        let mut early: Vec<usize> = pending.iter().map(|p| p.tree_id).collect();
        early.retain(|id| norm(*id) >= line && !heroes.contains(id));
        early.sort_by(|&a, &b| norm(b).total_cmp(&norm(a)));
        let mut ids = heroes.iter().chain(&early).copied();
        ids.find_map(|id| {
            let at = pending.iter().position(|p| p.tree_id == id)?;
            self.slot_near(id, heroes).map(|_| at)
        })
    }

    /// The slot tree `id` may take. No Hero's is evicted for it, nor, while
    /// it is short of its own tier, that of a tree about as close.
    fn slot_near(&self, id: usize, heroes: &[usize]) -> Option<usize> {
        let trees = &self.trees;
        let ahead = (!heroes.contains(&id)).then(|| trees[id].norm_px);
        self.hero_pool.slot_for(id, heroes, |victim| {
            // A visible prewarm can still own the tail of a twig glide.
            trees[victim].detail_blend == 0.0
                && ahead.is_none_or(|norm| trees[victim].norm_px < norm * self.policy.hero_hold)
        })
    }

    /// Reports a detail that could not go near; its tree stays `Mid`.
    pub(in crate::forest) fn refuse_detail(&mut self, err: RenderError) {
        *self.frame_failed.lock().unwrap_or_else(|e| e.into_inner()) = Some(err.to_string());
        self.last_detail_error = Some(err);
    }

    /// Lets go of submitted details whose tree left the view, fell well short
    /// of the pre-warm line past the look-ahead grace window, or became
    /// resident another way, and of next years nobody asked about again.
    fn release_pending(&mut self, tiers: &[ForestTier]) {
        let forced = self.policy.forced;
        let line = self.policy.hero_px * self.policy.prewarm * PREWARM_RELEASE;
        let now = self.frame_index;
        let trees = &self.trees;
        let near: Vec<usize> = self.hero_pool.slots().map(|s| s.tree_id).collect();
        let keeps = |p: &NearDetail| {
            let fresh = now.saturating_sub(p.asked) < PENDING_GRACE_FRAMES;
            let resident = near.contains(&p.tree_id);
            if p.next || resident {
                return p.next && resident && fresh;
            }
            let near = match forced {
                Some(tier) => tier == ForestTier::Hero,
                None => trees[p.tree_id].norm_px >= line,
            };
            fresh || (tiers[p.tree_id] != ForestTier::Culled && near)
        };
        self.pending_heroes.retain(keeps);
        self.hero_pool.staged.take_if(|p| !keeps(p));
    }
}

/// Refuses a `detail` that takes another number of its leaves for those the
/// tree also draws as `Mid` than the `shown` ones: through the glide they
/// would draw twice, or not at all.
pub(super) fn shares_leaves(detail: &DetailPacket, shown: Option<u32>) -> Result<()> {
    match shown {
        Some(shown) if shown.min(detail.leaf_count()) != detail.base_count => {
            Err(RenderError::InvalidInput(format!(
                "a detail sharing {} leaves with a tree that shows {shown}",
                detail.base_count
            )))
        }
        _ => Ok(()),
    }
}
