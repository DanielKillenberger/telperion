//! Deduplicated element geometry buckets (`ElementBucket`) and paged resident
//! stratified foliage placement storage (`FoliageArena`).

use std::{
    collections::HashMap,
    ops::Range,
    sync::atomic::{AtomicU64, Ordering},
};

static NEXT_FOLIAGE_PAGE_GEN: AtomicU64 = AtomicU64::new(1);

fn next_foliage_page_gen() -> u64 {
    NEXT_FOLIAGE_PAGE_GEN.fetch_add(1, Ordering::Relaxed)
}

use telperion_core::{
    foliage::{Element, Leaf},
    mesh,
};

use super::{
    build_morph_bundle, build_morton_clusters, sync_slice, ClusterNodeGpu, ClusterSpan,
    MorphTarget, CLUSTER_NODE_BYTES, DEFAULT_PAGE_BYTES,
};
use crate::{
    buffer::{self, Owned},
    device::{Gpu, RenderError, Result},
    foliage,
    scene::BandShares,
};

const LEAF_BYTES: u64 = size_of::<Leaf>() as u64;

/// Default resident stratified foliage prefix share for trees over `FULL_RESIDENT_THRESHOLD`.
pub(crate) const DEFAULT_RESIDENT_PREFIX: f32 = 0.30;
/// Trees with at most this many placements keep 100% resident placements in `FoliageArena`.
pub(crate) const FULL_RESIDENT_THRESHOLD: usize = 2_048;

/// One LOD index range and geometric deviation of an `ElementBucket`.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct BucketLevel {
    pub(crate) indices: Range<u32>,
    pub(crate) deviation: f32,
}

/// Deduplicated element geometry shared across all trees using the same element.
pub(crate) struct ElementBucket {
    pub(crate) coarsest_range: Range<u32>,
    pub(crate) coarsest_tris: u32,
    pub(crate) levels: Vec<BucketLevel>,
    pub(crate) vertex_count: u32,
    pub(crate) disjoint_mask: u32,
    pub(crate) sphere: [f32; 4],
    /// Unit area-weighted face normal for planar/sheet elements (or `[0; 3]` for
    /// isotropic 3D clusters whose triangle normals cancel out).
    pub(crate) elem_normal: [f32; 3],
    pub(crate) caster_shape: [f32; 4],
    pub(crate) band_shares: BandShares,
    pub(crate) leaf_radius: f32,
    staging: Option<BucketStaging>,
    gpu: Option<BucketGpu>,
}

struct BucketStaging {
    positions: Vec<f32>,
    normals: Vec<f32>,
    coords: Vec<f32>,
    indices: Vec<u32>,
    morph_targets: Vec<MorphTarget>,
}

struct BucketGpu {
    positions: Owned,
    normals: Owned,
    coords: Owned,
    indices: Owned,
    morph_targets: Owned,
}

impl ElementBucket {
    fn from_element(element: &Element) -> Result<Self> {
        let raw_levels = if !element.levels.is_empty() && !element.level_indices.is_empty() {
            if element.levels.len() > crate::select::MAX_LEVELS {
                return Err(RenderError::TooManyLevels {
                    levels: element.levels.len(),
                    limit: crate::select::MAX_LEVELS,
                });
            }
            element
                .levels
                .iter()
                .map(|l| BucketLevel {
                    indices: l.indices.clone(),
                    deviation: l.deviation as f32,
                })
                .collect()
        } else {
            vec![BucketLevel {
                indices: 0..element.indices.len() as u32,
                deviation: 0.0,
            }]
        };
        let raw_index_data = if !element.level_indices.is_empty() {
            element.level_indices.clone()
        } else {
            element.indices.clone()
        };
        let vertex_count = element.positions.len() as u32;
        let (levels, disjoint_mask, staging) =
            if !raw_index_data.is_empty() && !element.positions.is_empty() {
                let positions = foliage::positions(element);
                let normals = foliage::normals(element);
                let coords =
                    buffer::attributes(&element.coords, element.positions.len() * 2).into_owned();
                let sections = element.anatomy.as_ref().map_or(&[][..], |a| &a.sections);
                let bundle = build_morph_bundle(
                    &positions,
                    &normals,
                    &coords,
                    sections,
                    &raw_levels,
                    &raw_index_data,
                );
                let levels = bundle.levels;
                let disjoint_mask = bundle.disjoint_mask;
                let staging = BucketStaging {
                    positions,
                    normals,
                    coords,
                    indices: bundle.indices,
                    morph_targets: bundle.targets,
                };
                (levels, disjoint_mask, Some(staging))
            } else {
                (raw_levels, 0, None)
            };
        let coarsest_range = levels
            .first()
            .map_or(0..element.indices.len() as u32, |l| l.indices.clone());
        let sphere = crate::select::frame::sphere(element);
        let elem_normal = element_mean_normal(element);
        // Origin-centered bounding radius (`max_v ||v||`) bounds off-center
        // blades/sprays (e.g. extending `y = 0..1` -> `1.0 m` vs sphere radius `0.5 m`).
        let leaf_radius = element
            .positions
            .iter()
            .map(|p| (p.x * p.x + p.y * p.y + p.z * p.z).sqrt() as f32)
            .filter(|r| r.is_finite())
            .fold(0.0_f32, f32::max)
            .max(1e-4);
        Ok(Self {
            coarsest_tris: coarsest_range.len() as u32 / 3,
            coarsest_range,
            levels,
            vertex_count,
            disjoint_mask,
            sphere,
            elem_normal,
            caster_shape: foliage::caster_shape(element),
            band_shares: BandShares::of(element),
            leaf_radius,
            staging,
            gpu: None,
        })
    }

    fn sync(&mut self, gpu: &Gpu) {
        let Some(s) = self.staging.take() else { return };
        let make = |label, usage, bytes: &[u8]| {
            let size = (bytes.len() as u64).max(4);
            let buf = Owned::create(
                gpu,
                &wgpu::BufferDescriptor {
                    label: Some(label),
                    size,
                    usage: usage | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                },
            );
            gpu.queue.write_buffer(&buf, 0, bytes);
            buf
        };
        let fallback_morph = MorphTarget::default();
        let morph_bytes: &[u8] = if s.morph_targets.is_empty() {
            bytemuck::bytes_of(&fallback_morph)
        } else {
            bytemuck::cast_slice(&s.morph_targets)
        };
        self.gpu = Some(BucketGpu {
            positions: make(
                "foliage bucket positions",
                wgpu::BufferUsages::VERTEX,
                bytemuck::cast_slice(&s.positions),
            ),
            normals: make(
                "foliage bucket normals",
                wgpu::BufferUsages::VERTEX,
                bytemuck::cast_slice(&s.normals),
            ),
            coords: make(
                "foliage bucket coords",
                wgpu::BufferUsages::VERTEX,
                bytemuck::cast_slice(&s.coords),
            ),
            indices: make(
                "foliage bucket indices",
                wgpu::BufferUsages::INDEX,
                bytemuck::cast_slice(&s.indices),
            ),
            morph_targets: make(
                "foliage bucket morph targets",
                wgpu::BufferUsages::STORAGE,
                morph_bytes,
            ),
        });
    }

    pub(crate) fn buffers(
        &self,
    ) -> Option<(&wgpu::Buffer, &wgpu::Buffer, &wgpu::Buffer, &wgpu::Buffer)> {
        let g = self.gpu.as_ref()?;
        Some((&g.positions, &g.normals, &g.coords, &g.indices))
    }

    pub(crate) fn morph_buffer(&self) -> Option<&wgpu::Buffer> {
        self.gpu.as_ref().map(|g| &*g.morph_targets)
    }

    pub(crate) fn bytes(&self) -> u64 {
        self.gpu.as_ref().map_or(0, |g| {
            g.positions.size()
                + g.normals.size()
                + g.coords.size()
                + g.indices.size()
                + g.morph_targets.size()
        })
    }
}

/// Location of one tree's resident stratified foliage prefix inside `FoliageArena`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct FoliageSpan {
    pub bucket: u32,
    pub page: u32,
    pub first_placement: u32,
    pub resident_count: u32,
    pub total_count: u32,
    pub resident_share: f32,
    /// Largest per-placement scale across resident leaves, used for conservative
    /// per-slot LOD reachability bounds.
    pub max_leaf_scale: f32,
    /// Bottom-up Morton spatial cluster hierarchy (`L1`/`L2`) for this span.
    pub clusters: ClusterSpan,
}

impl FoliageSpan {
    fn node_count(&self) -> u32 {
        self.clusters.l1_count + self.clusters.l2_count + self.clusters.l3_count
    }

    pub(crate) fn packed_bytes(&self) -> u64 {
        u64::from(self.resident_count) * LEAF_BYTES
            + u64::from(self.node_count()) * CLUSTER_NODE_BYTES
    }
}

/// One paged GPU storage buffer of Morton-ordered 12-byte leaf placements
/// (`3 × u32`) paired with its bottom-up `ClusterNodeGpu` hierarchy buffer.
pub(crate) struct FoliagePage {
    placements_cpu: Vec<Leaf>,
    clusters_cpu: Vec<ClusterNodeGpu>,
    buffer: Option<Owned>,
    clusters: Option<Owned>,
    uploaded: usize,
    uploaded_clusters: usize,
    generation: u64,
}

impl FoliagePage {
    fn new() -> Self {
        Self {
            placements_cpu: Vec::new(),
            clusters_cpu: Vec::new(),
            buffer: None,
            clusters: None,
            uploaded: 0,
            uploaded_clusters: 0,
            generation: 0,
        }
    }

    pub(crate) fn buffer(&self) -> Option<&wgpu::Buffer> {
        self.buffer.as_deref()
    }

    pub(crate) fn clusters_buffer(&self) -> Option<&wgpu::Buffer> {
        self.clusters.as_deref()
    }

    pub(crate) fn generation(&self) -> u64 {
        self.generation
    }

    pub(crate) fn bytes(&self) -> u64 {
        self.buffer.as_ref().map_or(0, |b| b.size())
            + self.clusters.as_ref().map_or(0, |b| b.size())
    }

    fn sync(&mut self, gpu: &Gpu, max_bytes: u64) {
        let mut changed = false;
        let usage = wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST;
        if self.uploaded < self.placements_cpu.len() {
            changed |= sync_slice(
                gpu,
                &mut self.buffer,
                "foliage arena placements",
                usage,
                bytemuck::cast_slice(&self.placements_cpu),
                self.uploaded as u64 * LEAF_BYTES,
                max_bytes,
            );
            self.uploaded = self.placements_cpu.len();
        }
        if self.uploaded_clusters < self.clusters_cpu.len()
            || (self.clusters.is_none() && !self.placements_cpu.is_empty())
        {
            let dummy = [ClusterNodeGpu::default()];
            let (slice, offset) = if self.clusters_cpu.is_empty() {
                (&dummy[..], 0u64)
            } else {
                (
                    &self.clusters_cpu[..],
                    self.uploaded_clusters as u64 * CLUSTER_NODE_BYTES,
                )
            };
            changed |= sync_slice(
                gpu,
                &mut self.clusters,
                "foliage arena clusters",
                usage,
                bytemuck::cast_slice(slice),
                offset,
                max_bytes,
            );
            self.uploaded_clusters = self.clusters_cpu.len();
        }
        if changed {
            self.generation = next_foliage_page_gen();
        }
    }
}

/// Bit flag tagging a detail-pool foliage page key (`DETAIL_PAGE_FLAG | idx`)
/// so `FoliagePassState` and shadow packs distinguish base vs detail pages.
pub(crate) const DETAIL_PAGE_FLAG: u32 = 0x8000_0000;

/// One paged GPU storage triple for streamed close-up `100%` foliage placements
/// (`3 × u32` per leaf), their parallel per-leaf `local_limb_id` (`u32`), and
/// their bottom-up `ClusterNodeGpu` spatial hierarchy.
pub(crate) struct DetailFoliagePage {
    placements_cpu: Vec<Leaf>,
    limbs_cpu: Vec<u32>,
    clusters_cpu: Vec<ClusterNodeGpu>,
    placements: Option<Owned>,
    limbs: Option<Owned>,
    clusters: Option<Owned>,
    generation: u64,
}

impl DetailFoliagePage {
    pub(crate) fn new() -> Self {
        Self {
            placements_cpu: Vec::new(),
            limbs_cpu: Vec::new(),
            clusters_cpu: Vec::new(),
            placements: None,
            limbs: None,
            clusters: None,
            generation: 0,
        }
    }

    pub(crate) fn clear_cpu(&mut self) {
        self.placements_cpu.clear();
        self.limbs_cpu.clear();
        self.clusters_cpu.clear();
    }

    pub(crate) fn push_slice(
        &mut self,
        leaves: &[Leaf],
        limbs: &[u32],
        clusters: &[ClusterNodeGpu],
    ) -> (u32, u32) {
        let first = self.placements_cpu.len() as u32;
        let first_cluster = self.clusters_cpu.len() as u32;
        self.placements_cpu.extend_from_slice(leaves);
        if limbs.len() == leaves.len() {
            self.limbs_cpu.extend_from_slice(limbs);
        } else {
            self.limbs_cpu
                .extend((0..leaves.len()).map(|i| limbs.get(i).copied().unwrap_or(0)));
        }
        self.clusters_cpu.extend_from_slice(clusters);
        (first, first_cluster)
    }

    pub(crate) fn upload(&mut self, gpu: &Gpu, max_bytes: u64) {
        if self.placements_cpu.is_empty() {
            return;
        }
        let usage = wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST;
        let p_changed = sync_slice(
            gpu,
            &mut self.placements,
            "detail foliage placements",
            usage,
            bytemuck::cast_slice(&self.placements_cpu),
            0,
            max_bytes,
        );
        let l_changed = sync_slice(
            gpu,
            &mut self.limbs,
            "detail foliage limbs",
            usage,
            bytemuck::cast_slice(&self.limbs_cpu),
            0,
            max_bytes,
        );
        let dummy = [ClusterNodeGpu::default()];
        let c_slice = if self.clusters_cpu.is_empty() {
            &dummy[..]
        } else {
            &self.clusters_cpu[..]
        };
        let c_changed = sync_slice(
            gpu,
            &mut self.clusters,
            "detail foliage clusters",
            usage,
            bytemuck::cast_slice(c_slice),
            0,
            max_bytes,
        );
        if p_changed || l_changed || c_changed {
            self.generation = next_foliage_page_gen();
        }
    }

    pub(crate) fn placements_buffer(&self) -> Option<&wgpu::Buffer> {
        self.placements.as_deref()
    }

    pub(crate) fn limbs_buffer(&self) -> Option<&wgpu::Buffer> {
        self.limbs.as_deref()
    }

    pub(crate) fn clusters_buffer(&self) -> Option<&wgpu::Buffer> {
        self.clusters.as_deref()
    }

    pub(crate) fn generation(&self) -> u64 {
        self.generation
    }

    pub(crate) fn bytes(&self) -> u64 {
        self.placements.as_ref().map_or(0, |b| b.size())
            + self.limbs.as_ref().map_or(0, |b| b.size())
            + self.clusters.as_ref().map_or(0, |b| b.size())
    }
}

/// Deduplicated element geometry buckets + paged resident foliage placements.
pub(crate) struct FoliageArena {
    buckets: Vec<ElementBucket>,
    bucket_map: HashMap<(u64, u64), u32>,
    pages: Vec<FoliagePage>,
    page_cap: u64,
    hard_limit: u64,
    resident_prefix: f32,
}

impl FoliageArena {
    pub(crate) fn new(limits: &wgpu::Limits) -> Self {
        Self::with_resident_prefix(limits, DEFAULT_RESIDENT_PREFIX)
    }

    pub(crate) fn with_resident_prefix(limits: &wgpu::Limits, resident_prefix: f32) -> Self {
        let hard_limit = limits
            .max_buffer_size
            .min(limits.max_storage_buffer_binding_size)
            & !3;
        Self {
            buckets: Vec::new(),
            bucket_map: HashMap::new(),
            pages: Vec::new(),
            page_cap: DEFAULT_PAGE_BYTES.min(hard_limit),
            hard_limit,
            resident_prefix: resident_prefix.clamp(1e-4, 1.0),
        }
    }

    /// Deduplicates `element` by deterministic content hash and returns its bucket index.
    pub(crate) fn intern_element(&mut self, element: &Element) -> Result<u32> {
        let key = element_hash(element);
        if let Some(&id) = self.bucket_map.get(&key) {
            return Ok(id);
        }
        let bucket = ElementBucket::from_element(element)?;
        let id = self.buckets.len() as u32;
        self.buckets.push(bucket);
        self.bucket_map.insert(key, id);
        Ok(id)
    }

    /// Packs a tree's resident stratified prefix placements into a page and
    /// deduplicates its `Element` into an `ElementBucket`.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn push_foliage(&mut self, foliage: &mesh::Foliage) -> Result<FoliageSpan> {
        let bucket = self.intern_element(&foliage.element)?;
        self.push_foliage_bucket(bucket, &foliage.instances)
    }

    /// Packs resident stratified prefix placements for an already-interned `bucket`.
    pub(crate) fn push_foliage_bucket(
        &mut self,
        bucket: u32,
        instances: &telperion_core::foliage::Instances,
    ) -> Result<FoliageSpan> {
        let leaves = &instances.leaves;
        let total = leaves.len();
        if total == 0 {
            return Ok(FoliageSpan {
                bucket,
                page: 0,
                first_placement: 0,
                resident_count: 0,
                total_count: 0,
                resident_share: 1.0,
                max_leaf_scale: 0.0,
                clusters: ClusterSpan::default(),
            });
        }
        let (resident_count, full) = self.resident_of(total, instances.source_prefix);
        let bytes = (resident_count as u64)
            .checked_mul(LEAF_BYTES)
            .unwrap_or(u64::MAX);
        let max_leaves = (u32::MAX / 3) as usize;
        if resident_count > max_leaves || bytes > self.hard_limit {
            return Err(RenderError::Oversize {
                buffer: "foliage arena placements",
                bytes,
                limit: self.hard_limit,
            });
        }
        let est_clusters = super::estimated_cluster_count(resident_count);
        let cluster_bytes = est_clusters
            .checked_mul(CLUSTER_NODE_BYTES)
            .unwrap_or(u64::MAX);
        if est_clusters > u64::from(u32::MAX) || cluster_bytes > self.hard_limit {
            return Err(RenderError::Oversize {
                buffer: "foliage arena clusters",
                bytes: cluster_bytes,
                limit: self.hard_limit,
            });
        }

        self.make_room(resident_count, est_clusters);
        let (elem_sphere, elem_normal) = self
            .buckets
            .get(bucket as usize)
            .map_or(([0.0, 0.0, 0.0, 0.05], [0.0; 3]), |b| {
                (b.sphere, b.elem_normal)
            });
        let page_idx = (self.pages.len() - 1) as u32;
        let page = self.pages.last_mut().unwrap();
        let first_placement = page.placements_cpu.len() as u32;
        let slice = &leaves[..resident_count];
        let mut max_leaf_scale = 0.0f32;
        for leaf in slice {
            let s = f16_abs((leaf[2] >> 16) as u16);
            if s.is_finite() && s > max_leaf_scale {
                max_leaf_scale = s;
            }
        }
        page.placements_cpu.extend_from_slice(slice);
        let clusters = build_morton_clusters(
            &mut page.placements_cpu[first_placement as usize..],
            None,
            instances.reference,
            elem_sphere,
            elem_normal,
            &mut page.clusters_cpu,
        );

        Ok(FoliageSpan {
            bucket,
            page: page_idx,
            first_placement,
            resident_count: resident_count as u32,
            total_count: u32::try_from(full).unwrap_or(u32::MAX),
            resident_share: if full == total {
                resident_count as f32 / total as f32
            } else {
                (resident_count as f64 / full as f64).clamp(1e-4, 1.0) as f32
            },
            max_leaf_scale,
            clusters,
        })
    }

    fn make_room(&mut self, resident_count: usize, est_clusters: u64) {
        let max_leaves = (u32::MAX / 3) as usize;
        let needs_new_page = self.pages.last().is_none_or(|p| {
            let next = p.placements_cpu.len() as u64 + resident_count as u64;
            let next_c = p.clusters_cpu.len() as u64 + est_clusters;
            !p.placements_cpu.is_empty()
                && (next > max_leaves as u64
                    || next.saturating_mul(LEAF_BYTES) > self.page_cap
                    || next_c > u64::from(u32::MAX)
                    || next_c.saturating_mul(CLUSTER_NODE_BYTES) > self.page_cap)
        });
        if needs_new_page {
            self.pages.push(FoliagePage::new());
        }
    }

    pub(crate) fn compact<'a>(&mut self, spans: impl Iterator<Item = &'a mut FoliageSpan>) {
        use super::cluster::{CLUSTER_ANCHOR_BIT, NO_PARENT_CLUSTER};
        let old = std::mem::take(&mut self.pages);
        for span in spans {
            let src = &old[span.page as usize];
            let n = span.resident_count as usize;
            let start = span.first_placement as usize;
            let count = span.node_count();
            self.make_room(n, u64::from(count));
            span.page = (self.pages.len() - 1) as u32;
            let dst = self.pages.last_mut().unwrap();
            span.first_placement = dst.placements_cpu.len() as u32;
            dst.placements_cpu
                .extend_from_slice(&src.placements_cpu[start..start + n]);
            if count == 0 {
                continue;
            }
            // L1, L2 and L3 occupy one contiguous run. Preserve the anchor
            // flag and the root sentinel while moving page-relative parents.
            let c = &mut span.clusters;
            let base = c.l1_base;
            let next = dst.clusters_cpu.len() as u32;
            let nodes = &src.clusters_cpu[base as usize..(base + count) as usize];
            dst.clusters_cpu
                .extend(nodes.iter().copied().map(|mut node| {
                    let parent = node.parent_anchor & NO_PARENT_CLUSTER;
                    if parent != NO_PARENT_CLUSTER {
                        node.parent_anchor =
                            (node.parent_anchor & CLUSTER_ANCHOR_BIT) | (parent - base + next);
                    }
                    node
                }));
            c.l1_base = next;
            if c.l2_count > 0 {
                c.l2_base = next + c.l1_count;
            }
            if c.l3_count > 0 {
                c.l3_base = next + c.l1_count + c.l2_count;
            }
        }
    }

    /// Resident leaf count that `FoliageArena` keeps for a full crown of `total` leaves.
    pub(crate) fn resident_count_for_full(&self, total: usize) -> usize {
        self.resident_of(total, 1.0).0
    }

    /// How many of a tree's `total` leaves stay resident, and how many leaves
    /// its full crown holds. Leaves generated at a `source_prefix` below one
    /// are already a prefix of that full crown, so the resident share is
    /// taken of the full crown and none of them is thinned twice.
    fn resident_of(&self, total: usize, source_prefix: f32) -> (usize, usize) {
        let source = source_prefix.clamp(1e-4, 1.0);
        if source >= 1.0 {
            let resident = if total <= FULL_RESIDENT_THRESHOLD {
                total
            } else {
                ((total as f32 * self.resident_prefix).ceil() as usize).clamp(1, total)
            };
            return (resident, total);
        }
        let full = ((total as f64 / f64::from(source)).round() as usize).max(total);
        let resident = if full <= FULL_RESIDENT_THRESHOLD {
            total
        } else {
            ((full as f32 * self.resident_prefix).ceil() as usize).clamp(1, total)
        };
        (resident, full)
    }

    pub(crate) fn sync(&mut self, gpu: &Gpu) {
        for bucket in &mut self.buckets {
            bucket.sync(gpu);
        }
        let hard = self.hard_limit;
        for page in &mut self.pages {
            page.sync(gpu, hard);
        }
    }

    pub(crate) fn buckets(&self) -> &[ElementBucket] {
        &self.buckets
    }

    pub(crate) fn bucket(&self, id: u32) -> Option<&ElementBucket> {
        self.buckets.get(id as usize)
    }

    #[cfg(test)]
    pub(crate) fn pages(&self) -> &[FoliagePage] {
        &self.pages
    }

    pub(crate) fn page(&self, id: u32) -> Option<&FoliagePage> {
        self.pages.get(id as usize)
    }

    pub(crate) fn bytes(&self) -> u64 {
        let b: u64 = self.buckets.iter().map(ElementBucket::bytes).sum();
        let p: u64 = self.pages.iter().map(FoliagePage::bytes).sum();
        b + p
    }

    pub(crate) fn clear(&mut self) {
        self.buckets.clear();
        self.bucket_map.clear();
        self.pages.clear();
    }
}

/// Deterministic 128-bit FNV-1a content hash of `Element` geometry & levels.
pub(crate) fn element_hash(element: &Element) -> (u64, u64) {
    let mut h1: u64 = 0xcbf2_9ce4_8422_2325;
    let mut h2: u64 = 0x8422_2325_cbf2_9ce4;
    let mut mix = |word: u64| {
        h1 = (h1 ^ word).wrapping_mul(0x0100_0000_01b3);
        h2 = (h2 ^ word.rotate_left(23)).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    };
    mix(element.section_roundness.to_bits());
    mix(element.positions.len() as u64);
    for p in &element.positions {
        mix(p.x.to_bits());
        mix(p.y.to_bits());
        mix(p.z.to_bits());
    }
    mix(element.indices.len() as u64);
    for &i in &element.indices {
        mix(u64::from(i));
    }
    mix(element.coords.len() as u64);
    for &c in &element.coords {
        mix(u64::from(c.to_bits()));
    }
    mix(element.level_indices.len() as u64);
    for &i in &element.level_indices {
        mix(u64::from(i));
    }
    mix(element.levels.len() as u64);
    for l in &element.levels {
        mix(u64::from(l.indices.start));
        mix(u64::from(l.indices.end));
        mix(l.deviation.to_bits());
    }
    if let Some(a) = element.anatomy.as_ref() {
        mix(a.sections.len() as u64);
        for s in &a.sections {
            mix(s.start as u64);
            mix(s.end as u64);
        }
    }
    (h1, h2)
}

#[cfg(test)]
mod tests {
    use super::*;
    use telperion_core::{
        foliage::{ElementParams, Instances, Reference},
        math::Vec3,
        pipeline::executor,
    };

    fn make_foliage(element: Element, count: usize) -> mesh::Foliage {
        let mut instances = Instances::new(Reference::spanning(
            Vec3::new(-2.0, 0.0, -2.0),
            Vec3::new(2.0, 4.0, 2.0),
        ));
        let id = [
            1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 1.0,
        ];
        for _ in 0..count {
            instances.push(&id);
        }
        mesh::Foliage { element, instances }
    }

    #[test]
    fn foliage_arena_deduplicates_elements_pages_prefixes_and_refuses_oversize() {
        let e1 = executor::element(ElementParams::default()).expect("element 1");
        let e2 = executor::element(ElementParams::default()).expect("element 2");
        let alt = ElementParams {
            section_roundness: 0.8,
            ..ElementParams::default()
        };
        let e3 = executor::element(alt).expect("element 3");
        assert_eq!(element_hash(&e1), element_hash(&e2));
        assert_ne!(element_hash(&e1), element_hash(&e3));

        let limits = wgpu::Limits {
            max_buffer_size: 48_000,
            max_storage_buffer_binding_size: 48_000,
            ..wgpu::Limits::default()
        };
        let mut arena = FoliageArena::new(&limits);
        let small = arena.push_foliage(&make_foliage(e1, 500)).unwrap();
        assert_eq!(
            (small.bucket, small.resident_count, small.total_count),
            (0, 500, 500)
        );
        assert_eq!(small.resident_share, 1.0);

        let large = arena.push_foliage(&make_foliage(e2, 10_000)).unwrap();
        assert_eq!(
            (large.bucket, large.resident_count, large.total_count),
            (0, 3000, 10_000)
        );
        assert!((large.resident_share - DEFAULT_RESIDENT_PREFIX).abs() < 1e-5);

        // 3,500 resident leaves fill 42,000 B of the first 48,000 B page, so
        // the next tree's 3,600 open a second page.
        let other = arena
            .push_foliage(&make_foliage(e3.clone(), 12_000))
            .unwrap();
        assert_eq!((other.bucket, other.page, other.first_placement), (1, 1, 0));
        assert_eq!(arena.buckets().len(), 2);
        assert_eq!(arena.pages().len(), 2);

        let err = arena
            .push_foliage(&make_foliage(e3, 30_000))
            .expect_err("9000 resident leaves * 12 B = 108_000 B > 48_000 B");
        assert!(matches!(
            err,
            RenderError::Oversize {
                buffer: "foliage arena placements",
                ..
            }
        ));
    }

    #[test]
    fn generation_time_prefix_is_kept_whole_and_shared_of_the_full_crown() {
        let element = executor::element(ElementParams::default()).expect("element");
        let limits = wgpu::Limits::default();
        let mut arena = FoliageArena::new(&limits);

        // 2,800 leaves generated as 28 % of a 10,000-leaf crown: within the
        // 30 % resident share, so every one stays and none is thinned again.
        let mut coarse = make_foliage(element.clone(), 2_800);
        coarse.instances.source_prefix = 0.28;
        let span = arena.push_foliage(&coarse).unwrap();
        assert_eq!((span.resident_count, span.total_count), (2_800, 10_000));
        assert!((span.resident_share - 0.28).abs() < 1e-5);

        // A 60 % crown of the same tree is cut back to the 30 % resident share.
        let mut rich = make_foliage(element.clone(), 6_000);
        rich.instances.source_prefix = 0.60;
        let span = arena.push_foliage(&rich).unwrap();
        assert_eq!((span.resident_count, span.total_count), (3_000, 10_000));
        assert!((span.resident_share - DEFAULT_RESIDENT_PREFIX).abs() < 1e-5);

        // A full crown keeps the threshold and share it always had.
        let full = arena.push_foliage(&make_foliage(element, 1_000)).unwrap();
        assert_eq!((full.resident_count, full.total_count), (1_000, 1_000));
        assert_eq!(full.resident_share, 1.0);
    }

    #[test]
    fn bucket_caches_element_band_shares_and_leaf_radius() {
        let element = executor::element(ElementParams::default()).expect("element");
        let limits = wgpu::Limits::default();
        let mut arena = FoliageArena::new(&limits);
        let b0 = arena.intern_element(&element).unwrap();
        let b1 = arena.intern_element(&element).unwrap();
        assert_eq!(b0, b1);
        let bucket = arena.bucket(b0).expect("interned bucket");
        assert_eq!(bucket.band_shares, BandShares::of(&element));
        let expected_origin_r = element
            .positions
            .iter()
            .map(|p| (p.x * p.x + p.y * p.y + p.z * p.z).sqrt() as f32)
            .fold(0.0_f32, f32::max);
        assert!(
            (bucket.leaf_radius - expected_origin_r).abs() < 1e-6,
            "leaf_radius {} != origin-centered bound {expected_origin_r}",
            bucket.leaf_radius
        );
        assert_eq!(bucket.levels.len(), element.levels.len().max(1));

        // Off-center blade extending y = 0..1: bounding sphere radius is 0.5,
        // but tips reach 1.0 m from the placement origin so both bucket.leaf_radius
        // and coincident unit-scale clusters must report >= 1.0 m.
        let blade = Element {
            positions: vec![
                Vec3::new(-0.05, 0.0, 0.0),
                Vec3::new(0.05, 0.0, 0.0),
                Vec3::new(0.0, 1.0, 0.0),
            ],
            indices: vec![0, 1, 2],
            ..Element::default()
        };
        let b_blade = arena.intern_element(&blade).unwrap();
        let blade_bucket = arena.bucket(b_blade).unwrap();
        assert!(
            (blade_bucket.leaf_radius - 1.0).abs() < 1e-5,
            "off-center y=0..1 blade leaf_radius must be 1.0, got {}",
            blade_bucket.leaf_radius
        );
        let span = arena.push_foliage(&make_foliage(blade, 4)).unwrap();
        let page = arena.page(span.page).unwrap();
        let l1 = page.clusters_cpu[span.clusters.l1_base as usize];
        assert!(
            l1.radius >= 0.99,
            "coincident off-center y=0..1 blade cluster radius must be >= 1.0, got {}",
            l1.radius
        );
    }
}

/// Purely geometric area-weighted mean triangle normal of an `Element`.
/// Returns a unit vector when the element has a coherent planar face
/// (`||sum n_t|| / sum ||n_t|| >= 0.25`), else `[0; 3]` for isotropic 3D meshes.
fn element_mean_normal(element: &Element) -> [f32; 3] {
    let mut sum = [0.0_f64; 3];
    let mut area_sum = 0.0_f64;
    let mut ref_n: Option<[f64; 3]> = None;
    for tri in element.indices.chunks_exact(3) {
        let (Some(a), Some(b), Some(c)) = (
            element.positions.get(tri[0] as usize),
            element.positions.get(tri[1] as usize),
            element.positions.get(tri[2] as usize),
        ) else {
            continue;
        };
        let ab = [b.x - a.x, b.y - a.y, b.z - a.z];
        let ac = [c.x - a.x, c.y - a.y, c.z - a.z];
        let mut n = [
            ab[1] * ac[2] - ab[2] * ac[1],
            ab[2] * ac[0] - ab[0] * ac[2],
            ab[0] * ac[1] - ab[1] * ac[0],
        ];
        let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
        if len <= 1e-12 || !len.is_finite() {
            continue;
        }
        if let Some(rn) = ref_n {
            if n[0] * rn[0] + n[1] * rn[1] + n[2] * rn[2] < 0.0 {
                n = [-n[0], -n[1], -n[2]];
            }
        } else {
            ref_n = Some(n);
        }
        sum[0] += n[0];
        sum[1] += n[1];
        sum[2] += n[2];
        area_sum += len;
    }
    let norm = (sum[0] * sum[0] + sum[1] * sum[1] + sum[2] * sum[2]).sqrt();
    if area_sum > 1e-12 && norm / area_sum >= 0.25 {
        [
            (sum[0] / norm) as f32,
            (sum[1] / norm) as f32,
            (sum[2] / norm) as f32,
        ]
    } else {
        [0.0; 3]
    }
}

/// Decodes the unsigned magnitude of an IEEE-754 binary16 value (matching WGSL
/// `abs(unpack2x16float(word).y)` for packed leaf scale).
pub(crate) fn f16_abs(bits: u16) -> f32 {
    let exp = ((bits >> 10) & 0x1f) as u32;
    let mant = u32::from(bits & 0x03ff);
    if exp == 0 {
        (mant as f32) * (1.0 / 16_777_216.0)
    } else if exp == 31 {
        f32::INFINITY
    } else {
        f32::from_bits(((exp + 112) << 23) | (mant << 13))
    }
}
