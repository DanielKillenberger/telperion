//! Bounded LRU `HeroPool` holding compact streamed detail slots (`< 14 mm`
//! twigs, `100%` foliage placements + per-leaf limb indices, `WindSolver`,
//! and optional flowering `organ`).
//!
//! Each resident slot owns one recyclable `(CurvePage, DetailFoliagePage)` GPU
//! buffer pair uploaded **once** on promotion (`O(1 slot)` bytes), never
//! repacking or re-uploading other resident slots when one tree promotes or
//! evicts. All slots still evaluate through the single shared `ForestCurveArena`
//! transient output pair, `ForestFoliageSelector`, and `ForestWindPool`.

use std::sync::Arc;

use telperion_core::{
    foliage::Reference,
    mesh::{self, TreeMesh},
    Family,
};

use crate::{
    buffer::Owned,
    device::{Gpu, RenderError, Result},
    foliage::{Foliage, FoliagePipelines},
    forest::{
        arena::{ClusterSpan, DetailFoliagePage, FoliageArena, FoliageSpan, CLUSTER_NODE_BYTES},
        curve_arena::{CurvePage, CurveSpan, POINT_BYTES, SEGMENT_BYTES},
        hero_detail::{DetailCurve, DetailFoliage, HeroDetail, LEAF_BYTES},
    },
    scene::Scene,
    select::Level,
    wind::WindSolver,
};

/// Default maximum number of concurrently resident full-detail tree slots.
pub(crate) const DEFAULT_HERO_CAPACITY: usize = 16;

/// Backing source for detail promotion: a retained `Arc<TreeMesh>`, a
/// lightweight `Family` recipe regenerated on demand via `mesh::drawn`, or
/// nothing at all for a streamed tree, whose full mesh is refined off the
/// render thread and handed in through `ForestRenderer::submit_hero_mesh`.
#[derive(Clone)]
pub(crate) enum HeroSource {
    Mesh(Arc<TreeMesh>),
    Recipe(Box<Family>),
    Streaming { full_wood: bool },
}

enum ResolvedMesh<'a> {
    Borrowed(&'a TreeMesh),
    Owned(Box<TreeMesh>),
}

impl std::ops::Deref for ResolvedMesh<'_> {
    type Target = TreeMesh;
    fn deref(&self) -> &Self::Target {
        match self {
            Self::Borrowed(m) => m,
            Self::Owned(m) => m,
        }
    }
}

impl HeroSource {
    fn resolve(&self) -> Result<ResolvedMesh<'_>> {
        match self {
            Self::Mesh(arc) => Ok(ResolvedMesh::Borrowed(arc.as_ref())),
            Self::Recipe(family) => Ok(ResolvedMesh::Owned(Box::new(telperion_core::mesh::drawn(
                family,
            )?))),
            Self::Streaming { .. } => Err(RenderError::InvalidInput(
                "a streamed tree is promoted only from a submitted Hero mesh".into(),
            )),
        }
    }

    pub(crate) fn is_streaming(&self) -> bool {
        matches!(self, Self::Streaming { .. })
    }

    pub(crate) fn full_wood(&self) -> bool {
        matches!(self, Self::Streaming { full_wood: true })
    }
}

pub(crate) struct DetailFoliageMeta {
    pub(crate) reference: Reference,
    pub(crate) span: FoliageSpan,
    pub(crate) base_count: u32,
    pub(crate) base_clusters: ClusterSpan,
    pub(crate) extra_clusters: ClusterSpan,
}

/// Compact full-detail GPU/CPU state for one promoted forest tree.
pub(crate) struct HeroSlot {
    pub(crate) tree_id: usize,
    pub(crate) last_used_frame: u64,
    pub(crate) detail_curve: Option<CurveSpan>,
    pub(crate) detail_foliage: Option<DetailFoliageMeta>,
    pub(crate) organ: Option<Foliage>,
    pub(crate) organ_reference: Option<(Reference, f32)>,
    pub(crate) wind: WindSolver,
    pub(crate) wind_time: f32,
    pub(crate) wind_revision: u64,
    pub(crate) organ_uniform: Option<Owned>,
    pub(crate) organ_group: Option<wgpu::BindGroup>,
}

impl HeroSlot {
    /// A slot around `detail`, whose pages are not written yet: the tree's
    /// solver and, where it bears one, its organ on the card.
    #[allow(clippy::too_many_arguments)]
    fn new(
        gpu: &Gpu,
        scene: &Scene,
        foliage_pipelines: &FoliagePipelines,
        tree_id: usize,
        last_used_frame: u64,
        organ_mesh: Option<&mesh::Foliage>,
        organ_limbs: Option<Vec<u32>>,
        wind: WindSolver,
        stalk: [f32; 4],
    ) -> Self {
        let (organ, organ_reference, organ_uniform, organ_group) =
            match organ_mesh.filter(|o| !o.instances.is_empty()) {
                Some(organ_mesh) => {
                    let mut organ = Foliage::with_pipelines(gpu, foliage_pipelines, true);
                    organ.inspect(gpu, foliage_pipelines.inspecting);
                    organ.set_emerge_coeff(super::tree::HERO_EMERGE_BAND_COEFF);
                    organ.set_stalk(stalk[0], stalk[3], stalk[1]);
                    organ.submit(gpu, organ_mesh, Level::Chosen);
                    if let Some(limbs) = organ_limbs {
                        organ.set_limbs(gpu, &limbs);
                    }
                    let radius =
                        crate::select::frame::sphere(&crate::card::carded(&organ_mesh.element))[3];
                    let (buf, group) = scene.create_uniform_buffer(gpu, "hero organ uniforms");
                    (
                        Some(organ),
                        Some((organ_mesh.instances.reference, radius)),
                        Some(buf),
                        Some(group),
                    )
                }
                None => (None, None, None, None),
            };

        Self {
            tree_id,
            last_used_frame,
            detail_curve: None,
            detail_foliage: None,
            organ,
            organ_reference,
            wind,
            wind_time: 0.0,
            wind_revision: 0,
            organ_uniform,
            organ_group,
        }
    }

    pub(crate) fn bytes(&self) -> u64 {
        self.organ.as_ref().map_or(0, Foliage::bytes)
            + self.organ_uniform.as_ref().map_or(0, |b| b.size())
    }
}

/// LRU cache of compact full-detail `HeroSlot`s with O(1)-slot incremental GPU
/// uploads into recyclable per-slot curve and foliage pages.
pub(crate) struct HeroPool {
    capacity: usize,
    frame: u64,
    slots: Vec<Option<HeroSlot>>,
    detail_curve_pages: Vec<CurvePage>,
    detail_foliage_pages: Vec<DetailFoliagePage>,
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
            if let Some(idx) = select_eviction_victim(&self.slots, &[]) {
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

    pub(crate) fn bytes(&self) -> u64 {
        let curve_bytes: u64 = self
            .detail_curve_pages
            .iter()
            .map(CurvePage::resident_bytes)
            .sum();
        let foliage_bytes: u64 = self
            .detail_foliage_pages
            .iter()
            .map(DetailFoliagePage::bytes)
            .sum();
        let slot_bytes: u64 = self.slots().map(HeroSlot::bytes).sum();
        curve_bytes + foliage_bytes + slot_bytes
    }

    /// Makes `mesh` ready and puts it into slot `slot_idx`. A mesh refused
    /// leaves the slot and its pages as they were.
    fn build_slot(
        &mut self,
        gpu: &Gpu,
        scene: &Scene,
        foliage_pipelines: &FoliagePipelines,
        foliage_arena: &mut FoliageArena,
        (tree_id, mesh, stalk, base_resident): (usize, &TreeMesh, [f32; 4], Option<u32>),
        (slot_idx, stamp): (usize, u64),
    ) -> Result<()> {
        crate::submit::fits(&gpu.device.limits(), mesh)?;
        let base_count = base_resident.map_or_else(
            || foliage_arena.resident_count_for_full(mesh.foliage.instances.len()),
            |count| count as usize,
        );
        let detail = HeroDetail::of(mesh, base_count);
        let hard_limit = self.hard_limit(gpu);
        detail.validate(hard_limit)?;
        let bucket = match detail.foliage {
            Some(_) => foliage_arena.intern_element(&mesh.foliage.element)?,
            None => 0,
        };
        let slot = HeroSlot::new(
            gpu,
            scene,
            foliage_pipelines,
            tree_id,
            stamp,
            mesh.organ.as_ref(),
            detail.organ_limbs,
            detail.wind,
            stalk,
        );
        let pages = (detail.curve, detail.foliage);
        self.install_slot(gpu, slot_idx, slot, pages, bucket, hard_limit);
        Ok(())
    }

    /// Uploads one newly built slot into its dedicated recyclable page index
    /// (`O(1 slot)` upload bandwidth) and releases its CPU staging vectors.
    fn install_slot(
        &mut self,
        gpu: &Gpu,
        slot_idx: usize,
        mut slot: HeroSlot,
        (curve, foliage): (Option<DetailCurve>, Option<DetailFoliage>),
        bucket: u32,
        hard_limit: u64,
    ) {
        while self.slots.len() <= slot_idx {
            self.slots.push(None);
            self.detail_curve_pages.push(CurvePage::new());
            self.detail_foliage_pages.push(DetailFoliagePage::new());
        }
        let mut uploaded = 0u64;
        if let Some(curve) = curve {
            let page = &mut self.detail_curve_pages[slot_idx];
            page.clear_cpu();
            let (first_segment, segment_count) = page.push_packed(&curve.points, &curve.segments);
            uploaded = uploaded
                .saturating_add((curve.points.len() as u64) * POINT_BYTES)
                .saturating_add((curve.segments.len() as u64) * SEGMENT_BYTES);
            page.upload_full(gpu, hard_limit);
            page.clear_cpu();
            slot.detail_curve = Some(CurveSpan {
                tree_id: slot.tree_id as u32,
                page: slot_idx as u32,
                first_segment,
                segment_count,
            });
        }
        if let Some(fol) = foliage {
            let page = &mut self.detail_foliage_pages[slot_idx];
            page.clear_cpu();
            let (first_placement, first_cluster) = page.push_slice(
                &fol.placements,
                &fol.leaf_limbs,
                &fol.sky_vis,
                &fol.clusters,
            );
            debug_assert_eq!(first_cluster, 0);
            let total_count = fol.placements.len() as u32;
            let base_clusters = fol.base_clusters.offset_by(first_cluster);
            let extra_clusters = fol.extra_clusters.offset_by(first_cluster);
            uploaded = uploaded
                .saturating_add(u64::from(total_count) * LEAF_BYTES)
                .saturating_add(u64::from(total_count) * 4)
                .saturating_add(u64::from(total_count))
                .saturating_add((fol.clusters.len() as u64) * CLUSTER_NODE_BYTES);
            page.upload(gpu, hard_limit);
            page.clear_cpu();
            slot.detail_foliage = Some(DetailFoliageMeta {
                reference: fol.reference,
                span: FoliageSpan {
                    bucket,
                    page: slot_idx as u32,
                    first_placement,
                    resident_count: total_count,
                    total_count,
                    resident_share: 1.0,
                    max_leaf_scale: fol.max_leaf_scale,
                    clusters: base_clusters,
                },
                base_count: fol.base_count,
                base_clusters,
                extra_clusters,
            });
        }
        self.slots[slot_idx] = Some(slot);
        self.last_upload_bytes = uploaded;
        self.detail_revision = self.detail_revision.wrapping_add(1);
    }

    /// Promotes all `wanted` Hero `tree_id`s up to `capacity`, touching already
    /// resident slots and evicting least-recently-used non-wanted slots when full.
    /// Returns the list of newly promoted `tree_id`s.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn ensure_heroes<'a, F>(
        &mut self,
        gpu: &Gpu,
        scene: &Scene,
        foliage_pipelines: &FoliagePipelines,
        foliage_arena: &mut FoliageArena,
        wanted: &[usize],
        lookup: F,
    ) -> Result<Vec<usize>>
    where
        F: Fn(usize) -> Option<(&'a HeroSource, [f32; 4], Option<u32>)>,
    {
        self.frame = self.frame.wrapping_add(1);
        let now = self.frame;

        for slot in self.slots.iter_mut().flatten() {
            if wanted.contains(&slot.tree_id) {
                slot.last_used_frame = now;
            }
        }

        let mut promoted = Vec::new();
        for &tree_id in wanted {
            if self.get(tree_id).is_some() {
                continue;
            }
            if self.capacity == 0 {
                break;
            }
            let Some((source, stalk, base_resident)) = lookup(tree_id) else {
                continue;
            };
            let (slot_idx, evicted) =
                if let Some(empty) = self.slots.iter().position(Option::is_none) {
                    (empty, false)
                } else if self.slots.len() < self.capacity {
                    (self.slots.len(), false)
                } else {
                    let Some(victim) = select_eviction_victim(&self.slots, wanted) else {
                        break;
                    };
                    (victim, true)
                };
            let resolved = source.resolve()?;
            self.build_slot(
                gpu,
                scene,
                foliage_pipelines,
                foliage_arena,
                (tree_id, &resolved, stalk, base_resident),
                (slot_idx, now),
            )?;
            if evicted {
                self.evictions = self.evictions.saturating_add(1);
            }
            promoted.push(tree_id);
        }
        Ok(promoted)
    }

    /// Builds a slot for `tree_id` from a full mesh refined off the render
    /// thread. A full pool first evicts its least recently used slot outside
    /// `protected` that `may_evict` lets go; when none may go, nothing is
    /// built and `false` is returned.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn promote_mesh(
        &mut self,
        gpu: &Gpu,
        scene: &Scene,
        foliage_pipelines: &FoliagePipelines,
        foliage_arena: &mut FoliageArena,
        (tree_id, mesh, stalk, base_resident): (usize, &TreeMesh, [f32; 4], Option<u32>),
        protected: &[usize],
        may_evict: impl Fn(usize) -> bool,
    ) -> Result<bool> {
        if self.capacity == 0 {
            return Ok(false);
        }
        // Build a replacement before touching the old slot or its pages.
        let existing = self
            .slots
            .iter()
            .position(|s| s.as_ref().is_some_and(|s| s.tree_id == tree_id));
        let (slot_idx, evicted) =
            if let Some(index) = existing.or_else(|| self.slots.iter().position(Option::is_none)) {
                (index, false)
            } else if self.slots.len() < self.capacity {
                (self.slots.len(), false)
            } else {
                let victim = self
                    .slots
                    .iter()
                    .enumerate()
                    .filter_map(|(idx, s)| s.as_ref().map(|slot| (idx, slot)))
                    .filter(|(_, s)| !protected.contains(&s.tree_id) && may_evict(s.tree_id))
                    .min_by_key(|(_, s)| s.last_used_frame)
                    .map(|(idx, _)| idx);
                let Some(victim) = victim else {
                    return Ok(false);
                };
                (victim, true)
            };
        let stamp = self.frame.wrapping_add(1);
        self.build_slot(
            gpu,
            scene,
            foliage_pipelines,
            foliage_arena,
            (tree_id, mesh, stalk, base_resident),
            (slot_idx, stamp),
        )?;
        if evicted {
            self.evictions = self.evictions.saturating_add(1);
        }
        Ok(true)
    }

    #[cfg(test)]
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn promote<'a, F>(
        &mut self,
        gpu: &Gpu,
        scene: &Scene,
        foliage_pipelines: &FoliagePipelines,
        foliage_arena: &mut FoliageArena,
        wanted: &[usize],
        lookup: F,
    ) -> Result<usize>
    where
        F: Fn(usize) -> Option<(&'a HeroSource, [f32; 4])>,
    {
        Ok(self
            .ensure_heroes(gpu, scene, foliage_pipelines, foliage_arena, wanted, |id| {
                lookup(id).map(|(s, st)| (s, st, None))
            })?
            .len())
    }
}

/// Returns the index of the least-recently-used slot whose `tree_id` is not in `wanted`.
fn select_eviction_victim(slots: &[Option<HeroSlot>], wanted: &[usize]) -> Option<usize> {
    slots
        .iter()
        .enumerate()
        .filter_map(|(idx, s)| s.as_ref().map(|slot| (idx, slot)))
        .filter(|(_, s)| !wanted.contains(&s.tree_id))
        .min_by_key(|(_, s)| s.last_used_frame)
        .map(|(idx, _)| idx)
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests;
