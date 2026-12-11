//! Bounded LRU `HeroPool` holding compact streamed detail data (full curves
//! with `< 14 mm` twigs, `100%` foliage placements + per-leaf limb indices,
//! `WindSolver`, compact `StaticWood` shadows, and optional flowering `organ`)
//! packed into shared paged GPU detail buffers fed straight into
//! `ForestCurveArena`, `ForestFoliageSelector`, and `ForestWindPool`.

use std::sync::Arc;

use telperion_core::{
    foliage::{Leaf, Reference},
    mesh::TreeMesh,
    surface::POINT_WORDS,
    Family,
};

use crate::{
    buffer::Owned,
    curve::StaticWood,
    device::{Gpu, RenderError, Result},
    foliage::{Foliage, FoliagePipelines},
    forest::{
        arena::{f16_abs, DetailFoliagePage, FoliageArena, FoliageSpan},
        curve_arena::{
            pack_detail_tree_curve, CurvePage, CurveSegmentGpu, CurveSpan, CURVE_PAGE_BYTES,
            PAGE_SEGMENT_CEILING, POINT_BYTES, SEGMENT_BYTES,
        },
    },
    scene::Scene,
    select::Level,
    shadow::Shadow,
    wind::{WindGpu, WindSolver},
};

const HERO_SHADOW_MIN_RADIUS: f64 = 0.045;
const HERO_SHADOW_ERROR_M: f64 = 0.055;
const DETAIL_FOLIAGE_PAGE_BYTES: u64 = 64 * 1024 * 1024;
const LEAF_BYTES: u64 = size_of::<Leaf>() as u64;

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
    Streaming,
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
            Self::Streaming => Err(RenderError::InvalidInput(
                "a streamed tree is promoted only from a submitted Hero mesh".into(),
            )),
        }
    }

    pub(crate) fn is_streaming(&self) -> bool {
        matches!(self, Self::Streaming)
    }
}

pub(crate) struct DetailCurveData {
    points: Vec<[u32; POINT_WORDS]>,
    segments: Vec<CurveSegmentGpu>,
    pub(crate) span: Option<CurveSpan>,
}

pub(crate) struct DetailFoliageData {
    pub(crate) bucket: u32,
    placements: Vec<Leaf>,
    leaf_limbs: Vec<u32>,
    pub(crate) reference: Reference,
    pub(crate) max_leaf_scale: f32,
    pub(crate) span: Option<FoliageSpan>,
}

/// Compact full-detail GPU/CPU state for one promoted forest tree.
pub(crate) struct HeroSlot {
    pub(crate) tree_id: usize,
    pub(crate) last_used_frame: u64,
    pub(crate) detail_curve: Option<DetailCurveData>,
    pub(crate) detail_foliage: Option<DetailFoliageData>,
    pub(crate) wood_mid_shadow: Option<StaticWood>,
    pub(crate) organ: Option<Foliage>,
    pub(crate) organ_reference: Option<(Reference, f32)>,
    pub(crate) wind: WindSolver,
    pub(crate) wind_gpu: WindGpu,
    pub(crate) wind_time: f32,
    pub(crate) wind_revision: u64,
    pub(crate) organ_uniform: Option<Owned>,
    pub(crate) organ_group: Option<wgpu::BindGroup>,
    pub(crate) light_uniform: Owned,
    pub(crate) light_group: wgpu::BindGroup,
    pub(crate) near_light_uniform: Owned,
    pub(crate) near_light_group: wgpu::BindGroup,
}

impl HeroSlot {
    #[allow(clippy::too_many_arguments)]
    fn build(
        gpu: &Gpu,
        scene: &Scene,
        shadow: &Shadow,
        foliage_pipelines: &FoliagePipelines,
        foliage_arena: &mut FoliageArena,
        wind_layout: &wgpu::BindGroupLayout,
        tree_id: usize,
        last_used_frame: u64,
        mesh: &TreeMesh,
        stalk: [f32; 4],
        hard_limit: u64,
    ) -> Result<Self> {
        crate::submit::fits(&gpu.device.limits(), mesh)?;

        let mut wind = WindSolver::default();
        wind.set_tree(
            &mesh.curve,
            mesh.motion,
            mesh.bounds,
            Some(&mesh.foliage.instances),
            mesh.organ.as_ref().map(|o| &o.instances),
        );
        let run_to_limb = wind.run_to_limb().to_vec();
        let (foliage_map, organ_map) = wind.take_lazy_maps();

        let detail_curve = if !mesh.curve.runs.is_empty() {
            let (points, segments) =
                pack_detail_tree_curve(tree_id as u32, &mesh.curve, &run_to_limb);
            (!points.is_empty() && !segments.is_empty()).then_some(DetailCurveData {
                points,
                segments,
                span: None,
            })
        } else {
            None
        };

        let detail_foliage = if !mesh.foliage.instances.is_empty() {
            let bucket = foliage_arena.intern_element(&mesh.foliage.element)?;
            let placements = mesh.foliage.instances.leaves.clone();
            let max_leaf_scale = placements
                .iter()
                .map(|w| f16_abs((w[2] >> 16) as u16))
                .filter(|s| s.is_finite())
                .fold(0.0_f32, f32::max);
            Some(DetailFoliageData {
                bucket,
                placements,
                leaf_limbs: foliage_map.unwrap_or_default(),
                reference: mesh.foliage.instances.reference,
                max_leaf_scale,
                span: None,
            })
        } else {
            None
        };
        validate_detail_payload(detail_curve.as_ref(), detail_foliage.as_ref(), hard_limit)?;

        let wood_mid_shadow = if !mesh.curve.clusters.is_empty() {
            let coarse = mesh
                .curve
                .coarse_prefix(HERO_SHADOW_MIN_RADIUS, HERO_SHADOW_ERROR_M)?;
            match StaticWood::from_coarse(gpu, &coarse, &run_to_limb)? {
                Some(wood) => Some(wood),
                None => {
                    let full = mesh.curve.coarse_prefix(0.0, HERO_SHADOW_ERROR_M)?;
                    StaticWood::from_coarse(gpu, &full, &run_to_limb)?
                }
            }
        } else {
            None
        };

        let (organ, organ_reference, organ_uniform, organ_group) =
            match mesh.organ.as_ref().filter(|o| !o.instances.is_empty()) {
                Some(organ_mesh) => {
                    let mut organ = Foliage::with_pipelines(gpu, foliage_pipelines, true);
                    organ.set_emerge_coeff(super::tree::HERO_EMERGE_BAND_COEFF);
                    organ.set_stalk(stalk[0], stalk[3], stalk[1]);
                    organ.submit(gpu, organ_mesh, Level::Chosen);
                    if let Some(limbs) = organ_map {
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

        let wind_gpu = WindGpu::with_layout(gpu, wind_layout.clone());
        let (light_uniform, light_group) =
            shadow.create_light_buffer(gpu, "hero tree light uniforms");
        let (near_light_uniform, near_light_group) =
            shadow.create_light_buffer(gpu, "hero tree near light uniforms");

        Ok(Self {
            tree_id,
            last_used_frame,
            detail_curve,
            detail_foliage,
            wood_mid_shadow,
            organ,
            organ_reference,
            wind,
            wind_gpu,
            wind_time: 0.0,
            wind_revision: 0,
            organ_uniform,
            organ_group,
            light_uniform,
            light_group,
            near_light_uniform,
            near_light_group,
        })
    }

    pub(crate) fn bytes(&self) -> u64 {
        self.wood_mid_shadow.as_ref().map_or(0, StaticWood::bytes)
            + self.organ.as_ref().map_or(0, Foliage::bytes)
            + self.wind_gpu.bytes()
            + self.organ_uniform.as_ref().map_or(0, |b| b.size())
            + self.light_uniform.size()
            + self.near_light_uniform.size()
    }
}

/// LRU cache of compact full-detail `HeroSlot`s packed into shared paged GPU
/// detail curve and foliage storage buffers.
pub(crate) struct HeroPool {
    capacity: usize,
    frame: u64,
    slots: Vec<HeroSlot>,
    evictions: u64,
    detail_curve_pages: Vec<CurvePage>,
    detail_foliage_pages: Vec<DetailFoliagePage>,
    detail_revision: u64,
    pages_dirty: bool,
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
            evictions: 0,
            detail_curve_pages: Vec::new(),
            detail_foliage_pages: Vec::new(),
            detail_revision: 0,
            pages_dirty: false,
            #[cfg(test)]
            test_storage_limit: None,
        }
    }

    #[cfg(test)]
    pub(crate) fn set_storage_limit_for_test(&mut self, limit: Option<u64>) {
        self.test_storage_limit = limit.map(|l| l & !3);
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

    pub(crate) fn set_capacity(&mut self, capacity: usize) {
        self.capacity = capacity;
        let mut evicted = false;
        while self.slots.len() > self.capacity {
            if let Some(idx) = select_eviction_victim(&self.slots, &[]) {
                self.slots.swap_remove(idx);
                evicted = true;
            } else {
                break;
            }
        }
        if evicted {
            self.pages_dirty = true;
        }
    }

    #[cfg(test)]
    pub(crate) fn len(&self) -> usize {
        self.slots.len()
    }

    #[cfg(test)]
    pub(crate) fn is_empty(&self) -> bool {
        self.slots.is_empty()
    }

    pub(crate) fn clear(&mut self) {
        self.slots.clear();
        self.evictions = 0;
        self.detail_curve_pages.clear();
        self.detail_foliage_pages.clear();
        self.detail_revision = self.detail_revision.wrapping_add(1);
        self.pages_dirty = false;
    }

    pub(crate) fn evictions(&self) -> u64 {
        self.evictions
    }

    pub(crate) fn detail_revision(&self) -> u64 {
        self.detail_revision
    }

    pub(crate) fn get(&self, tree_id: usize) -> Option<&HeroSlot> {
        self.slots.iter().find(|s| s.tree_id == tree_id)
    }

    pub(crate) fn get_mut(&mut self, tree_id: usize) -> Option<&mut HeroSlot> {
        self.slots.iter_mut().find(|s| s.tree_id == tree_id)
    }

    pub(crate) fn slots(&self) -> &[HeroSlot] {
        &self.slots
    }

    pub(crate) fn slots_mut(&mut self) -> &mut [HeroSlot] {
        &mut self.slots
    }

    pub(crate) fn detail_curve_pages(&self) -> &[CurvePage] {
        &self.detail_curve_pages
    }

    pub(crate) fn detail_curve_span(&self, tree_id: usize) -> Option<CurveSpan> {
        self.get(tree_id)
            .and_then(|s| s.detail_curve.as_ref())
            .and_then(|c| c.span)
    }

    pub(crate) fn detail_foliage_page(&self, page: u32) -> Option<&DetailFoliagePage> {
        self.detail_foliage_pages.get(page as usize)
    }

    pub(crate) fn detail_foliage_span(&self, tree_id: usize) -> Option<(FoliageSpan, Reference)> {
        self.get(tree_id)
            .and_then(|s| s.detail_foliage.as_ref())
            .and_then(|f| f.span.map(|span| (span, f.reference)))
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
        let slot_bytes: u64 = self.slots.iter().map(HeroSlot::bytes).sum();
        curve_bytes + foliage_bytes + slot_bytes
    }

    /// Repacks and uploads shared GPU detail curve & foliage pages whenever
    /// slot membership changed since the last sync.
    pub(crate) fn sync_detail_pages(&mut self, gpu: &Gpu) -> Result<()> {
        if !self.pages_dirty {
            return Ok(());
        }
        let hard_limit = self.hard_limit(gpu);
        let curve_cap = CURVE_PAGE_BYTES.min(hard_limit);
        let fol_cap = DETAIL_FOLIAGE_PAGE_BYTES.min(hard_limit);

        for page in &mut self.detail_curve_pages {
            page.clear_cpu();
        }
        let mut active_curve_pages = 0usize;
        for slot in &mut self.slots {
            let Some(curve) = slot.detail_curve.as_mut() else {
                continue;
            };
            let p_bytes = (curve.points.len() as u64)
                .checked_mul(POINT_BYTES)
                .unwrap_or(u64::MAX);
            let s_bytes = (curve.segments.len() as u64)
                .checked_mul(SEGMENT_BYTES)
                .unwrap_or(u64::MAX);
            if curve.points.len() > u32::MAX as usize || p_bytes > hard_limit {
                return Err(RenderError::Oversize {
                    buffer: "forest detail curve points",
                    bytes: p_bytes,
                    limit: hard_limit,
                });
            }
            if curve.segments.len() as u64 > PAGE_SEGMENT_CEILING || s_bytes > hard_limit {
                return Err(RenderError::Oversize {
                    buffer: "forest detail curve segments",
                    bytes: s_bytes,
                    limit: hard_limit.min(PAGE_SEGMENT_CEILING * SEGMENT_BYTES),
                });
            }
            let needs_new = active_curve_pages == 0 || {
                let p = &self.detail_curve_pages[active_curve_pages - 1];
                let next_p = p.point_len() as u64 + curve.points.len() as u64;
                let next_s = p.segment_len() as u64 + curve.segments.len() as u64;
                p.point_len() > 0
                    && (next_p > u64::from(u32::MAX)
                        || next_s > PAGE_SEGMENT_CEILING
                        || next_p.saturating_mul(POINT_BYTES) > curve_cap
                        || next_s.saturating_mul(SEGMENT_BYTES) > curve_cap)
            };
            if needs_new {
                active_curve_pages += 1;
                if self.detail_curve_pages.len() < active_curve_pages {
                    self.detail_curve_pages.push(CurvePage::new());
                }
            }
            let page_idx = (active_curve_pages - 1) as u32;
            let (first_segment, segment_count) = self.detail_curve_pages[page_idx as usize]
                .push_packed(&curve.points, &curve.segments);
            curve.span = Some(CurveSpan {
                page: page_idx,
                first_segment,
                segment_count,
            });
        }
        self.detail_curve_pages.truncate(active_curve_pages);
        for page in &mut self.detail_curve_pages {
            page.upload_full(gpu, hard_limit);
        }

        for page in &mut self.detail_foliage_pages {
            page.clear_cpu();
        }
        let mut active_fol_pages = 0usize;
        for slot in &mut self.slots {
            let Some(fol) = slot.detail_foliage.as_mut() else {
                continue;
            };
            let count = fol.placements.len() as u64;
            let p_bytes = count.checked_mul(LEAF_BYTES).unwrap_or(u64::MAX);
            if count > u64::from(u32::MAX) || p_bytes > hard_limit {
                return Err(RenderError::Oversize {
                    buffer: "detail foliage placements",
                    bytes: p_bytes,
                    limit: hard_limit,
                });
            }
            let needs_new = active_fol_pages == 0 || {
                let p = &self.detail_foliage_pages[active_fol_pages - 1];
                let next = p.len() as u64 + count;
                p.len() > 0
                    && (next > u64::from(u32::MAX) || next.saturating_mul(LEAF_BYTES) > fol_cap)
            };
            if needs_new {
                active_fol_pages += 1;
                if self.detail_foliage_pages.len() < active_fol_pages {
                    self.detail_foliage_pages.push(DetailFoliagePage::new());
                }
            }
            let page_idx = (active_fol_pages - 1) as u32;
            let first_placement = self.detail_foliage_pages[page_idx as usize]
                .push_slice(&fol.placements, &fol.leaf_limbs);
            let total_count = fol.placements.len() as u32;
            fol.span = Some(FoliageSpan {
                bucket: fol.bucket,
                page: page_idx,
                first_placement,
                resident_count: total_count,
                total_count,
                resident_share: 1.0,
                max_leaf_scale: fol.max_leaf_scale,
            });
        }
        self.detail_foliage_pages.truncate(active_fol_pages);
        for page in &mut self.detail_foliage_pages {
            page.upload(gpu, hard_limit);
        }

        self.detail_revision = self.detail_revision.wrapping_add(1);
        self.pages_dirty = false;
        Ok(())
    }

    /// Promotes all `wanted` Hero `tree_id`s up to `capacity`, touching already
    /// resident slots and evicting least-recently-used non-wanted slots when full.
    /// Returns the list of newly promoted `tree_id`s.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn ensure_heroes<'a, F>(
        &mut self,
        gpu: &Gpu,
        scene: &Scene,
        shadow: &Shadow,
        foliage_pipelines: &FoliagePipelines,
        foliage_arena: &mut FoliageArena,
        wind_layout: &wgpu::BindGroupLayout,
        wanted: &[usize],
        lookup: F,
    ) -> Result<Vec<usize>>
    where
        F: Fn(usize) -> Option<(&'a HeroSource, [f32; 4])>,
    {
        self.frame = self.frame.wrapping_add(1);
        let now = self.frame;

        for slot in &mut self.slots {
            if wanted.contains(&slot.tree_id) {
                slot.last_used_frame = now;
            }
        }

        let mut promoted = Vec::new();
        for &tree_id in wanted {
            if self.slots.iter().any(|s| s.tree_id == tree_id) {
                continue;
            }
            if self.capacity == 0 {
                break;
            }
            let Some((source, stalk)) = lookup(tree_id) else {
                continue;
            };
            let victim = if self.slots.len() >= self.capacity {
                let Some(victim) = select_eviction_victim(&self.slots, wanted) else {
                    break;
                };
                Some(victim)
            } else {
                None
            };
            let resolved = source.resolve()?;
            let hard_limit = self.hard_limit(gpu);
            let slot = HeroSlot::build(
                gpu,
                scene,
                shadow,
                foliage_pipelines,
                foliage_arena,
                wind_layout,
                tree_id,
                now,
                &resolved,
                stalk,
                hard_limit,
            )?;
            if let Some(victim) = victim {
                self.slots.swap_remove(victim);
                self.evictions = self.evictions.saturating_add(1);
            }
            self.slots.push(slot);
            self.pages_dirty = true;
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
        shadow: &Shadow,
        foliage_pipelines: &FoliagePipelines,
        foliage_arena: &mut FoliageArena,
        wind_layout: &wgpu::BindGroupLayout,
        (tree_id, mesh, stalk): (usize, &TreeMesh, [f32; 4]),
        protected: &[usize],
        may_evict: impl Fn(usize) -> bool,
    ) -> Result<bool> {
        if self.get(tree_id).is_some() {
            return Ok(true);
        }
        if self.capacity == 0 {
            return Ok(false);
        }
        let victim = if self.slots.len() >= self.capacity {
            let victim = self
                .slots
                .iter()
                .enumerate()
                .filter(|(_, s)| !protected.contains(&s.tree_id) && may_evict(s.tree_id))
                .min_by_key(|(_, s)| s.last_used_frame)
                .map(|(idx, _)| idx);
            let Some(victim) = victim else {
                return Ok(false);
            };
            Some(victim)
        } else {
            None
        };
        let stamp = self.frame.wrapping_add(1);
        let hard_limit = self.hard_limit(gpu);
        let slot = HeroSlot::build(
            gpu,
            scene,
            shadow,
            foliage_pipelines,
            foliage_arena,
            wind_layout,
            tree_id,
            stamp,
            mesh,
            stalk,
            hard_limit,
        )?;
        if let Some(victim) = victim {
            self.slots.swap_remove(victim);
            self.evictions = self.evictions.saturating_add(1);
        }
        self.slots.push(slot);
        self.pages_dirty = true;
        Ok(true)
    }

    #[cfg(test)]
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn promote<'a, F>(
        &mut self,
        gpu: &Gpu,
        scene: &Scene,
        shadow: &Shadow,
        foliage_pipelines: &FoliagePipelines,
        foliage_arena: &mut FoliageArena,
        wind_layout: &wgpu::BindGroupLayout,
        wanted: &[usize],
        lookup: F,
    ) -> Result<usize>
    where
        F: Fn(usize) -> Option<(&'a HeroSource, [f32; 4])>,
    {
        Ok(self
            .ensure_heroes(
                gpu,
                scene,
                shadow,
                foliage_pipelines,
                foliage_arena,
                wind_layout,
                wanted,
                lookup,
            )?
            .len())
    }
}

fn validate_detail_payload(
    curve: Option<&DetailCurveData>,
    foliage: Option<&DetailFoliageData>,
    hard_limit: u64,
) -> Result<()> {
    if let Some(curve) = curve {
        let p_bytes = (curve.points.len() as u64)
            .checked_mul(POINT_BYTES)
            .unwrap_or(u64::MAX);
        if curve.points.len() > u32::MAX as usize || p_bytes > hard_limit {
            return Err(RenderError::Oversize {
                buffer: "forest detail curve points",
                bytes: p_bytes,
                limit: hard_limit,
            });
        }
        let s_bytes = (curve.segments.len() as u64)
            .checked_mul(SEGMENT_BYTES)
            .unwrap_or(u64::MAX);
        if curve.segments.len() as u64 > PAGE_SEGMENT_CEILING || s_bytes > hard_limit {
            return Err(RenderError::Oversize {
                buffer: "forest detail curve segments",
                bytes: s_bytes,
                limit: hard_limit.min(PAGE_SEGMENT_CEILING * SEGMENT_BYTES),
            });
        }
    }
    if let Some(fol) = foliage {
        let count = fol.placements.len() as u64;
        let p_bytes = count.checked_mul(LEAF_BYTES).unwrap_or(u64::MAX);
        if count > u64::from(u32::MAX) || p_bytes > hard_limit {
            return Err(RenderError::Oversize {
                buffer: "detail foliage placements",
                bytes: p_bytes,
                limit: hard_limit,
            });
        }
        let l_bytes = count.checked_mul(4).unwrap_or(u64::MAX);
        if l_bytes > hard_limit {
            return Err(RenderError::Oversize {
                buffer: "detail foliage limbs",
                bytes: l_bytes,
                limit: hard_limit,
            });
        }
    }
    Ok(())
}

/// Returns the index of the least-recently-used slot whose `tree_id` is not in `wanted`.
fn select_eviction_victim(slots: &[HeroSlot], wanted: &[usize]) -> Option<usize> {
    slots
        .iter()
        .enumerate()
        .filter(|(_, s)| !wanted.contains(&s.tree_id))
        .min_by_key(|(_, s)| s.last_used_frame)
        .map(|(idx, _)| idx)
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests;
