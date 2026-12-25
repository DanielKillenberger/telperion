//! How a near tree's detail gets into a slot: into the spare pages, within
//! what a picture may write, then in one exchange into the slot.

use crate::{
    device::{Gpu, Result},
    foliage::{Foliage, FoliagePipelines},
    forest::{
        arena::{FoliageArena, FoliageSpan},
        curve_arena::{CurvePage, CurveSpan},
        hero_pool::{DetailFoliageMeta, HeroPool, HeroSlot, HeroSource, NearDetail},
    },
    scene::Scene,
};

/// What a slot is built with besides its tree's detail.
pub(crate) struct Placing<'a> {
    pub(crate) gpu: &'a Gpu,
    pub(crate) scene: &'a Scene,
    pub(crate) pipelines: &'a FoliagePipelines,
    pub(crate) arena: &'a mut FoliageArena,
}

impl HeroPool {
    /// Where tree `tree_id`'s detail would go: its own slot, an empty one, or
    /// that of the least recently used tree outside `protected` that
    /// `may_evict` lets go. `None` when no slot may be had.
    pub(crate) fn slot_for(
        &self,
        tree_id: usize,
        protected: &[usize],
        may_evict: impl Fn(usize) -> bool,
    ) -> Option<usize> {
        if self.capacity == 0 {
            return None;
        }
        let holds = |s: &Option<HeroSlot>| s.as_ref().is_some_and(|s| s.tree_id == tree_id);
        let own = self.slots.iter().position(holds);
        let empty = || self.slots.iter().position(Option::is_none);
        let further = || (self.slots.len() < self.capacity).then_some(self.slots.len());
        own.or_else(empty)
            .or_else(further)
            .or_else(|| self.victim(|id| !protected.contains(&id) && may_evict(id)))
    }

    /// Takes `item` as the one detail being written into the spare pages, in
    /// place of any before it.
    pub(crate) fn stage(&mut self, mut item: NearDetail) {
        item.restart();
        self.staged = Some(item);
    }

    /// Refuses, by name, a detail no buffer holds.
    pub(crate) fn fits(&self, gpu: &Gpu, item: &NearDetail) -> Result<()> {
        item.detail.validate(self.hard_limit(gpu))
    }

    /// Writes on at the staged detail, at most `budget` bytes, which it takes
    /// off. Whether the spare pages now hold all of it.
    pub(crate) fn send_staged(
        &mut self,
        gpu: &Gpu,
        pipelines: &FoliagePipelines,
        budget: &mut usize,
    ) -> bool {
        let Some(mut item) = self.staged.take() else {
            return false;
        };
        self.send((gpu, pipelines), &mut item, budget);
        let whole = item.whole();
        self.staged = Some(item);
        whole
    }

    fn send(
        &mut self,
        (gpu, pipelines): (&Gpu, &FoliagePipelines),
        item: &mut NearDetail,
        budget: &mut usize,
    ) {
        let limit = self.hard_limit(gpu);
        let detail = &item.detail;
        let [points, segments, leaves, _, _, nodes, ..] = detail.counts().map(|n| n as u64);
        let (curve, foliage) = &mut self.spare;
        if item.sent == 0 {
            curve.reserve(gpu, points, segments, limit);
            foliage.reserve(gpu, leaves, nodes, limit);
            item.organ = detail.organ.as_ref().map(|organ| {
                let mut sizes = detail.arrays().skip(6).map(|a| a.len() as u64);
                let sizes = std::array::from_fn(|_| sizes.next().unwrap_or(0));
                let mut on_card = Foliage::with_pipelines(gpu, pipelines, true);
                on_card.inspect(gpu, pipelines.inspecting);
                on_card.reserve_crown(gpu, &organ.element, &organ.head, sizes);
                on_card
            });
        }
        let organ = item.organ.as_ref().map(Foliage::crown_buffers);
        let [flowers, states, limbs, masses] = organ.unwrap_or_default();
        let buffers = [
            curve.points_buffer(),
            curve.segments_buffer(),
            foliage.placements_buffer(),
            foliage.limbs_buffer(),
            foliage.sky_vis_buffer(),
            foliage.clusters_buffer(),
            flowers,
            states,
            limbs,
            masses,
        ];
        for (array, buffer) in detail.arrays().zip(buffers) {
            let from = item.sent.max(array.start);
            // A write is of whole words.
            let to = array.end.min(from.saturating_add(*budget & !3));
            if from >= to {
                continue;
            }
            if let Some(buffer) = buffer {
                let at = (from - array.start) as u64;
                detail.with(from..to, &mut self.scratch, |bytes| {
                    gpu.queue.write_buffer(buffer, at, bytes);
                });
            }
            *budget -= to - from;
            item.sent = to;
        }
    }

    /// Puts `item` into slot `index`, writing now what the spare pages do not
    /// hold of it. One refused leaves the slot and its pages as they were.
    pub(crate) fn place(
        &mut self,
        with: &mut Placing<'_>,
        mut item: NearDetail,
        stalk: [f32; 4],
        index: usize,
    ) -> Result<()> {
        self.fits(with.gpu, &item)?;
        let leaves = item.detail.leaf_count();
        let bucket = match &item.element {
            _ if leaves == 0 => 0,
            Some(element) => with.arena.intern_element(element)?,
            None => item.detail.element.bucket(with.arena)?,
        };
        if !item.whole() {
            // The spare pages are this one's now; another starts over.
            if let Some(other) = &mut self.staged {
                other.restart();
            }
            item.restart();
            let mut budget = usize::MAX;
            self.send((with.gpu, with.pipelines), &mut item, &mut budget);
        }
        let NearDetail {
            tree_id,
            mut detail,
            wind,
            organ,
            ..
        } = item;
        let mut slot = HeroSlot::new(
            (with.gpu, with.scene),
            (tree_id, stalk),
            organ.zip(detail.organ.take()),
            wind,
            self.frame.wrapping_add(1),
        );
        let page = index as u32;
        slot.detail_curve = (detail.segment_count() > 0).then_some(CurveSpan {
            tree_id: tree_id as u32,
            page,
            first_segment: 0,
            segment_count: detail.segment_count(),
        });
        let of = detail.leaves;
        slot.detail_foliage = (leaves > 0).then_some(DetailFoliageMeta {
            reference: of.reference,
            span: FoliageSpan {
                bucket,
                page,
                first_placement: 0,
                resident_count: leaves,
                total_count: leaves,
                resident_share: 1.0,
                max_leaf_scale: of.max_leaf_scale,
                clusters: of.base_clusters,
            },
            base_count: detail.base_count,
            base_clusters: of.base_clusters,
            extra_clusters: of.extra_clusters,
        });
        while self.slots.len() <= index {
            self.slots.push(None);
            self.detail_curve_pages.push(CurvePage::new());
            self.detail_foliage_pages.push(Default::default());
        }
        std::mem::swap(&mut self.detail_curve_pages[index], &mut self.spare.0);
        std::mem::swap(&mut self.detail_foliage_pages[index], &mut self.spare.1);
        let before = self.slots[index].replace(slot);
        if before.is_some_and(|before| before.tree_id != tree_id) {
            self.evictions = self.evictions.saturating_add(1);
        }
        self.last_upload_bytes = detail.size() as u64;
        self.detail_revision = self.detail_revision.wrapping_add(1);
        Ok(())
    }

    /// Promotes all `wanted` Hero `tree_id`s up to `capacity`, touching already
    /// resident slots and evicting least-recently-used non-wanted slots when full.
    /// Returns the list of newly promoted `tree_id`s.
    pub(crate) fn ensure_heroes<'a, F>(
        &mut self,
        with: &mut Placing<'_>,
        wanted: &[usize],
        lookup: F,
    ) -> Result<Vec<usize>>
    where
        F: Fn(usize) -> Option<(&'a HeroSource, [f32; 4], Option<u32>)>,
    {
        self.frame = self.frame.wrapping_add(1);
        for slot in self.slots.iter_mut().flatten() {
            if wanted.contains(&slot.tree_id) {
                slot.last_used_frame = self.frame;
            }
        }
        let mut promoted = Vec::new();
        for &tree_id in wanted {
            if self.get(tree_id).is_some() {
                continue;
            }
            let Some((source, stalk, resident)) = lookup(tree_id) else {
                continue;
            };
            let Some(index) = self.slot_for(tree_id, wanted, |_| true) else {
                break;
            };
            let mesh = source.resolve()?;
            crate::submit::fits(&with.gpu.device.limits(), &mesh)?;
            let leaves = mesh.foliage.instances.len();
            let base = resident.map_or_else(
                || with.arena.resident_count_for_full(leaves),
                |count| count as usize,
            );
            let item = NearDetail::of(tree_id, &mesh, base)?;
            self.place(with, item, stalk, index)?;
            promoted.push(tree_id);
        }
        Ok(promoted)
    }
}
