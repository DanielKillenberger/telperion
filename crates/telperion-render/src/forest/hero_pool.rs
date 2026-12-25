//! Bounded LRU `HeroPool` holding compact streamed detail slots (`< 14 mm`
//! twigs, `100%` foliage placements + per-leaf limb indices, `WindSolver`,
//! and optional flowering `organ`).
//!
//! Each resident slot owns one recyclable `(CurvePage, DetailFoliagePage)` GPU
//! buffer pair. A tree's detail is written, whole or a picture's share at a
//! time, into one spare pair that no tree draws from, and the slot takes the
//! spare in exchange for its own once all of it is there (`place`): no other
//! resident slot is repacked or re-uploaded, and none is ever half written.
//! All slots still evaluate through the single shared `ForestCurveArena`
//! transient output pair, `ForestFoliageSelector`, and `ForestWindPool`.

use telperion_core::foliage::Reference;

use crate::{
    device::Gpu,
    foliage::Foliage,
    forest::{
        arena::{DetailFoliagePage, FoliageSpan},
        curve_arena::{CurvePage, CurveSpan},
        near_wind::SlotWind,
    },
};

mod place;
mod slot;
pub(crate) use place::Placing;
pub(crate) use slot::{DetailFoliageMeta, HeroSlot, HeroSource, NearDetail};

/// Default maximum number of concurrently resident full-detail tree slots.
pub(crate) const DEFAULT_HERO_CAPACITY: usize = 16;

/// LRU cache of compact full-detail `HeroSlot`s with O(1)-slot incremental GPU
/// uploads into recyclable per-slot curve and foliage pages.
pub(crate) struct HeroPool {
    capacity: usize,
    frame: u64,
    slots: Vec<Option<HeroSlot>>,
    detail_curve_pages: Vec<CurvePage>,
    detail_foliage_pages: Vec<DetailFoliagePage>,
    /// The pages the staged detail is written into; no tree draws from them.
    spare: (CurvePage, DetailFoliagePage),
    /// The one detail on its way into the spare pages.
    pub(crate) staged: Option<NearDetail>,
    /// Where a page's bytes pass on their way to the card.
    scratch: Vec<u8>,
    evictions: u64,
    detail_revision: u64,
    last_upload_bytes: u64,
    #[cfg(test)]
    test_storage_limit: Option<u64>,
}

impl Default for HeroPool {
    fn default() -> Self {
        Self::with_capacity(DEFAULT_HERO_CAPACITY)
    }
}

impl HeroPool {
    pub(crate) fn with_capacity(capacity: usize) -> Self {
        Self {
            capacity,
            frame: 0,
            slots: Vec::with_capacity(capacity),
            detail_curve_pages: Vec::with_capacity(capacity),
            detail_foliage_pages: Vec::with_capacity(capacity),
            spare: (CurvePage::new(), DetailFoliagePage::default()),
            staged: None,
            scratch: Vec::new(),
            evictions: 0,
            detail_revision: 0,
            last_upload_bytes: 0,
            #[cfg(test)]
            test_storage_limit: None,
        }
    }

    #[cfg(test)]
    pub(crate) fn set_storage_limit_for_test(&mut self, limit: Option<u64>) {
        self.test_storage_limit = limit.map(|l| l & !3);
    }

    #[cfg(test)]
    pub(crate) fn last_upload_bytes(&self) -> u64 {
        self.last_upload_bytes
    }

    fn hard_limit(&self, gpu: &Gpu) -> u64 {
        let device_limit = gpu
            .device
            .limits()
            .max_buffer_size
            .min(gpu.device.limits().max_storage_buffer_binding_size)
            & !3;
        #[cfg(test)]
        if let Some(limit) = self.test_storage_limit {
            return device_limit.min(limit);
        }
        device_limit
    }

    fn active_count(&self) -> usize {
        self.slots.iter().filter(|s| s.is_some()).count()
    }

    pub(crate) fn set_capacity(&mut self, capacity: usize) {
        self.capacity = capacity;
        let mut changed = false;
        while self.active_count() > self.capacity {
            if let Some(idx) = self.victim(|_| true) {
                self.slots[idx] = None;
                changed = true;
            } else {
                break;
            }
        }
        // Compact surviving slots into `0..capacity` by moving GPU buffer handles
        // in place (zero GPU re-upload) before releasing excess page buffers.
        if self.slots.len() > self.capacity {
            for src in self.capacity..self.slots.len() {
                if self.slots[src].is_none() {
                    continue;
                }
                if let Some(dst) = self.slots[..self.capacity].iter().position(Option::is_none) {
                    self.slots.swap(dst, src);
                    self.detail_curve_pages.swap(dst, src);
                    self.detail_foliage_pages.swap(dst, src);
                    if let Some(slot) = self.slots[dst].as_mut() {
                        if let Some(span) = slot.detail_curve.as_mut() {
                            span.page = dst as u32;
                        }
                        if let Some(fol) = slot.detail_foliage.as_mut() {
                            fol.span.page = dst as u32;
                        }
                    }
                }
            }
            self.slots.truncate(self.capacity);
            self.detail_curve_pages.truncate(self.capacity);
            self.detail_foliage_pages.truncate(self.capacity);
            changed = true;
        }
        if changed {
            self.detail_revision = self.detail_revision.wrapping_add(1);
        }
    }

    #[cfg(test)]
    pub(crate) fn len(&self) -> usize {
        self.active_count()
    }

    #[cfg(test)]
    pub(crate) fn is_empty(&self) -> bool {
        self.active_count() == 0
    }

    pub(crate) fn clear(&mut self) {
        self.slots.clear();
        self.detail_curve_pages.clear();
        self.detail_foliage_pages.clear();
        self.spare = (CurvePage::new(), DetailFoliagePage::default());
        self.staged = None;
        self.evictions = 0;
        self.last_upload_bytes = 0;
        self.detail_revision = self.detail_revision.wrapping_add(1);
    }

    pub(crate) fn remove(&mut self, tree_id: usize) {
        if let Some(slot) = self
            .slots
            .iter_mut()
            .find(|s| s.as_ref().is_some_and(|s| s.tree_id == tree_id))
        {
            *slot = None;
            self.detail_revision = self.detail_revision.wrapping_add(1);
        }
    }

    pub(crate) fn evictions(&self) -> u64 {
        self.evictions
    }

    pub(crate) fn detail_revision(&self) -> u64 {
        self.detail_revision
    }

    pub(crate) fn get(&self, tree_id: usize) -> Option<&HeroSlot> {
        self.slots.iter().flatten().find(|s| s.tree_id == tree_id)
    }

    pub(crate) fn get_mut(&mut self, tree_id: usize) -> Option<&mut HeroSlot> {
        self.slots
            .iter_mut()
            .flatten()
            .find(|s| s.tree_id == tree_id)
    }

    pub(crate) fn slots(&self) -> impl Iterator<Item = &HeroSlot> {
        self.slots.iter().flatten()
    }

    pub(crate) fn slots_mut(&mut self) -> impl Iterator<Item = &mut HeroSlot> {
        self.slots.iter_mut().flatten()
    }

    pub(crate) fn detail_curve_pages(&self) -> &[CurvePage] {
        &self.detail_curve_pages
    }

    pub(crate) fn detail_curve_span(&self, tree_id: usize) -> Option<CurveSpan> {
        self.get(tree_id).and_then(|s| s.detail_curve)
    }

    pub(crate) fn detail_foliage_page(&self, page: u32) -> Option<&DetailFoliagePage> {
        self.detail_foliage_pages.get(page as usize)
    }

    pub(crate) fn detail_foliage_span(&self, tree_id: usize) -> Option<(FoliageSpan, Reference)> {
        self.get(tree_id)
            .and_then(|s| s.detail_foliage.as_ref())
            .map(|f| (f.span, f.reference))
    }

    pub(crate) fn detail_foliage_meta(&self, tree_id: usize) -> Option<&DetailFoliageMeta> {
        self.get(tree_id).and_then(|s| s.detail_foliage.as_ref())
    }

    /// Every sway stepped in the wind worker, with the tree it is of: the
    /// resident trees' and the one's on its way in.
    pub(crate) fn away_winds(&mut self) -> impl Iterator<Item = (usize, &mut SlotWind)> {
        let resident = self.slots.iter_mut().flatten();
        let resident = resident.map(|slot| (slot.tree_id, &mut slot.wind));
        let coming = self.staged.iter_mut();
        let coming = coming.map(|item| (item.tree_id, &mut item.wind));
        resident.chain(coming).filter(|(_, wind)| wind.away())
    }

    /// Marks every sway that steps here, and stepped for wind `before`, as
    /// stepped for `now`, which changed only the others.
    pub(crate) fn keep_stepped(&mut self, before: u64, now: u64) {
        for slot in self.slots.iter_mut().flatten() {
            if !slot.wind.away() && slot.wind_revision == before {
                slot.wind_revision = now;
            }
        }
    }

    /// The least recently used slot whose tree `may_go`.
    fn victim(&self, may_go: impl Fn(usize) -> bool) -> Option<usize> {
        self.slots
            .iter()
            .enumerate()
            .filter_map(|(index, slot)| slot.as_ref().map(|slot| (index, slot)))
            .filter(|(_, slot)| may_go(slot.tree_id))
            .min_by_key(|(_, slot)| slot.last_used_frame)
            .map(|(index, _)| index)
    }

    /// The bytes a detail is written into before it is drawn: the spare
    /// pages, and the organs of the one on its way.
    pub(crate) fn spare_bytes(&self) -> u64 {
        let organ = self.staged.as_ref().and_then(|item| item.organ.as_ref());
        self.spare.0.resident_bytes() + self.spare.1.bytes() + organ.map_or(0, Foliage::bytes)
    }

    pub(crate) fn bytes(&self) -> u64 {
        let curves = self.detail_curve_pages.iter();
        let leaves = self.detail_foliage_pages.iter();
        curves.map(CurvePage::resident_bytes).sum::<u64>()
            + leaves.map(DetailFoliagePage::bytes).sum::<u64>()
            + self.slots().map(HeroSlot::bytes).sum::<u64>()
            + self.spare_bytes()
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests;
