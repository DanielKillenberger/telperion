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
    build_morph_bundle, build_morton_clusters, fit, sync_slice, ClusterNodeGpu, ClusterSpan,
    MorphTarget, Slot, Stream, CLUSTER_NODE_BYTES, DEFAULT_PAGE_BYTES,
};
use crate::{
    buffer::{self, Owned},
    device::{Gpu, RenderError, Result},
    foliage,
    scene::BandShares,
};

const LEAF_BYTES: u64 = size_of::<Leaf>() as u64;
const RESIDENT_BYTES: u64 = LEAF_BYTES + size_of::<u32>() as u64 + 1;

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
        let mut raw_levels = if !element.levels.is_empty() && !element.level_indices.is_empty() {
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
        let mut raw_index_data = if !element.level_indices.is_empty() {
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
                if element.section_roundness < 0.5 && raw_levels.len() < crate::select::MAX_LEVELS {
                    if let Some((quad_indices, quad_dev)) = build_blade_quad_level(
                        &positions,
                        &coords,
                        &raw_levels[0],
                        &raw_index_data,
                        leaves_a_shoot(element),
                    ) {
                        let start = raw_index_data.len() as u32;
                        raw_index_data.extend_from_slice(&quad_indices);
                        raw_levels.insert(
                            0,
                            BucketLevel {
                                indices: start..raw_index_data.len() as u32,
                                deviation: quad_dev,
                            },
                        );
                    }
                }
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
                    coords: foliage::coordinates(element),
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
        let sphere = crate::select::frame::cull_sphere(element);
        let elem_normal = element_mean_normal(element);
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
                wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::STORAGE,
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
        u64::from(self.resident_count) * RESIDENT_BYTES
            + u64::from(self.node_count()) * CLUSTER_NODE_BYTES
    }
}

/// One tree's resident foliage as the arena stores it: its resident leaves
/// in Morton order, compact limb IDs and optional quantized per-leaf `sky_visibility` in lockstep,
/// and the cluster hierarchy over them, whose bases and parent pointers index
/// `nodes`. Built wherever the tree was grown.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct PackedFoliage {
    pub(crate) leaves: Vec<Leaf>,
    pub(crate) limbs: Vec<u32>,
    pub(crate) sky_vis: Vec<u8>,
    pub(crate) nodes: Vec<ClusterNodeGpu>,
    pub(crate) clusters: ClusterSpan,
    pub(crate) total_count: u32,
    pub(crate) resident_share: f32,
    pub(crate) max_leaf_scale: f32,
    /// `Instances::overlap` of the full crown.
    pub(crate) overlap: f32,
}

impl PackedFoliage {
    /// The resident stratified prefix of `instances` at `resident_prefix`,
    /// clustered around the element's bounding `sphere` and mean `normal`.
    pub(crate) fn of(
        instances: &telperion_core::foliage::Instances,
        sphere: [f32; 4],
        normal: [f32; 3],
        resident_prefix: f32,
        ownership: impl FnOnce(usize) -> Vec<u32>,
    ) -> Self {
        let total = instances.leaves.len();
        if total == 0 {
            return Self {
                resident_share: 1.0,
                ..Self::default()
            };
        }
        let (resident, full) = resident_of(resident_prefix, total, instances.source_prefix);
        let mut leaves = instances.leaves[..resident].to_vec();
        let mut limbs = ownership(resident);
        let mut sky_vis = if instances.sky_visibility.len() >= resident {
            instances.sky_visibility[..resident].to_vec()
        } else {
            Vec::new()
        };
        let has_sky = sky_vis.len() == resident;
        let max_leaf_scale = leaves
            .iter()
            .map(|leaf| f16_abs((leaf[2] >> 16) as u16))
            .filter(|scale| scale.is_finite())
            .fold(0.0, f32::max);
        let mut nodes = Vec::new();
        let clusters = build_morton_clusters(
            &mut leaves,
            Some(&mut limbs),
            has_sky.then_some(&mut sky_vis[..]),
            instances.reference,
            sphere,
            normal,
            &mut nodes,
        );
        Self {
            leaves,
            limbs,
            sky_vis,
            nodes,
            clusters,
            total_count: u32::try_from(full).unwrap_or(u32::MAX),
            resident_share: if full == total {
                resident as f32 / total as f32
            } else {
                (resident as f64 / full as f64).clamp(1e-4, 1.0) as f32
            },
            max_leaf_scale,
            overlap: instances.overlap,
        }
    }
}

/// How many of a tree's `total` leaves stay resident, and how many leaves
/// its full crown holds. Leaves generated at a `source_prefix` below one
/// are already a prefix of that full crown, so the resident share is
/// taken of the full crown and none of them is thinned twice.
fn resident_of(resident_prefix: f32, total: usize, source_prefix: f32) -> (usize, usize) {
    let source = source_prefix.clamp(1e-4, 1.0);
    if source >= 1.0 {
        let resident = if total <= FULL_RESIDENT_THRESHOLD {
            total
        } else {
            ((total as f32 * resident_prefix).ceil() as usize).clamp(1, total)
        };
        return (resident, total);
    }
    let full = ((total as f64 / f64::from(source)).round() as usize).max(total);
    let resident = if full <= FULL_RESIDENT_THRESHOLD {
        total
    } else {
        ((full as f32 * resident_prefix).ceil() as usize).clamp(1, total)
    };
    (resident, full)
}

/// One paged GPU storage buffer of Morton-ordered 12-byte leaf placements
/// (`3 × u32`) paired with its bottom-up `ClusterNodeGpu` hierarchy buffer
/// and 1-byte-per-leaf quantized `sky_visibility` buffer.
pub(crate) struct FoliagePage {
    pub(crate) placements: Stream<Leaf>,
    pub(crate) limbs: Stream<u32>,
    pub(crate) sky_vis_cpu: Vec<u8>,
    sky_vis_buf: Option<Owned>,
    sky_vis_dirty: bool,
    pub(crate) clusters: Stream<ClusterNodeGpu>,
    /// Bound in the clusters' place while the page's trees are too small
    /// to have any.
    no_clusters: Option<Owned>,
    generation: u64,
}

impl FoliagePage {
    fn new() -> Self {
        Self {
            placements: Stream::new(),
            limbs: Stream::new(),
            sky_vis_cpu: Vec::new(),
            sky_vis_buf: None,
            sky_vis_dirty: false,
            clusters: Stream::new(),
            no_clusters: None,
            generation: 0,
        }
    }

    pub(crate) fn buffer(&self) -> Option<&wgpu::Buffer> {
        self.placements.buffer()
    }

    pub(crate) fn clusters_buffer(&self) -> Option<&wgpu::Buffer> {
        self.clusters.buffer().or(self.no_clusters.as_deref())
    }

    pub(crate) fn sky_vis_buffer(&self) -> Option<&wgpu::Buffer> {
        self.sky_vis_buf.as_deref()
    }

    pub(crate) fn generation(&self) -> u64 {
        self.generation
    }

    pub(crate) fn bytes(&self) -> u64 {
        self.placements.bytes()
            + self.limbs.bytes()
            + self.sky_vis_buf.as_ref().map_or(0, |b| b.size())
            + self.clusters.bytes()
            + self.no_clusters.as_ref().map_or(0, |b| b.size())
    }

    fn place_sky_vis(&mut self, first: u32, count: usize, sky_vis: &[u8]) {
        let start = first as usize;
        let end = start + count;
        if self.sky_vis_cpu.len() < end {
            self.sky_vis_cpu.resize(end, 255);
        }
        if sky_vis.len() == count {
            self.sky_vis_cpu[start..end].copy_from_slice(sky_vis);
        } else {
            self.sky_vis_cpu[start..end].fill(255);
        }
        self.sky_vis_dirty = true;
    }

    /// Writes a tree's cluster nodes into `slot`, moving their parent
    /// pointers and the span's bases from `span.l1_base` onto where they
    /// went. L1, L2 and L3 occupy one contiguous run; the anchor flag and
    /// the root sentinel are kept.
    fn place_nodes(
        &mut self,
        slot: Slot,
        nodes: &[ClusterNodeGpu],
        mut span: ClusterSpan,
    ) -> ClusterSpan {
        use super::cluster::{CLUSTER_ANCHOR_BIT, NO_PARENT_CLUSTER};
        if nodes.is_empty() {
            return span;
        }
        let base = span.l1_base;
        let next = self.clusters.place(slot, nodes);
        for node in &mut self.clusters.cpu[next as usize..next as usize + nodes.len()] {
            let parent = node.parent_anchor & NO_PARENT_CLUSTER;
            if parent != NO_PARENT_CLUSTER {
                node.parent_anchor =
                    (node.parent_anchor & CLUSTER_ANCHOR_BIT) | (parent - base + next);
            }
        }
        span.l1_base = next;
        if span.l2_count > 0 {
            span.l2_base = next + span.l1_count;
        }
        if span.l3_count > 0 {
            span.l3_base = next + span.l1_count + span.l2_count;
        }
        span
    }

    fn sync(&mut self, gpu: &Gpu, max_bytes: u64) {
        let usage = wgpu::BufferUsages::STORAGE;
        let mut changed = self
            .placements
            .sync(gpu, "foliage arena placements", usage, max_bytes);
        changed |= self
            .limbs
            .sync(gpu, "foliage arena limbs", usage, max_bytes);
        changed |= self
            .clusters
            .sync(gpu, "foliage arena clusters", usage, max_bytes);
        if self.clusters.buffer().is_some() {
            changed |= self.no_clusters.take().is_some();
        } else if self.no_clusters.is_none() && !self.placements.cpu.is_empty() {
            let mut slot = None;
            sync_slice(
                gpu,
                &mut slot,
                "foliage arena clusters",
                usage | wgpu::BufferUsages::COPY_DST,
                bytemuck::bytes_of(&ClusterNodeGpu::default()),
                0,
                max_bytes,
            );
            self.no_clusters = slot;
            changed = true;
        }
        if self.sky_vis_dirty || (self.sky_vis_buf.is_none() && !self.placements.cpu.is_empty()) {
            let raw_len = self.sky_vis_cpu.len();
            let padded_len = raw_len.max(4).div_ceil(4) * 4;
            self.sky_vis_cpu.resize(padded_len, 255);
            changed |= sync_slice(
                gpu,
                &mut self.sky_vis_buf,
                "foliage arena sky_vis",
                usage | wgpu::BufferUsages::COPY_DST,
                &self.sky_vis_cpu,
                0,
                max_bytes,
            );
            self.sky_vis_cpu.truncate(raw_len);
            self.sky_vis_dirty = false;
        }
        if changed {
            self.generation = next_foliage_page_gen();
        }
    }
}

/// Bit flag tagging a detail-pool foliage page key (`DETAIL_PAGE_FLAG | idx`)
/// so `FoliagePassState` and shadow packs distinguish base vs detail pages.
pub(crate) const DETAIL_PAGE_FLAG: u32 = 0x8000_0000;

/// One paged GPU storage tuple for streamed close-up `100%` foliage placements
/// (`3 × u32` per leaf), their parallel per-leaf `local_limb_id` (`u32`),
/// quantized `sky_visibility` (`u8`), and bottom-up `ClusterNodeGpu` hierarchy.
pub(crate) struct DetailFoliagePage {
    placements_cpu: Vec<Leaf>,
    limbs_cpu: Vec<u32>,
    sky_vis_cpu: Vec<u8>,
    clusters_cpu: Vec<ClusterNodeGpu>,
    placements: Option<Owned>,
    limbs: Option<Owned>,
    sky_vis: Option<Owned>,
    clusters: Option<Owned>,
    generation: u64,
}

impl DetailFoliagePage {
    pub(crate) fn new() -> Self {
        Self {
            placements_cpu: Vec::new(),
            limbs_cpu: Vec::new(),
            sky_vis_cpu: Vec::new(),
            clusters_cpu: Vec::new(),
            placements: None,
            limbs: None,
            sky_vis: None,
            clusters: None,
            generation: 0,
        }
    }

    pub(crate) fn clear_cpu(&mut self) {
        self.placements_cpu.clear();
        self.limbs_cpu.clear();
        self.sky_vis_cpu.clear();
        self.clusters_cpu.clear();
    }

    pub(crate) fn push_slice(
        &mut self,
        leaves: &[Leaf],
        limbs: &[u32],
        sky_vis: &[u8],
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
        if sky_vis.len() == leaves.len() {
            self.sky_vis_cpu.extend_from_slice(sky_vis);
        } else {
            self.sky_vis_cpu
                .extend((0..leaves.len()).map(|i| sky_vis.get(i).copied().unwrap_or(255)));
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
        let raw_sky = self.sky_vis_cpu.len();
        let padded_sky = raw_sky.max(4).div_ceil(4) * 4;
        self.sky_vis_cpu.resize(padded_sky, 255);
        let s_changed = sync_slice(
            gpu,
            &mut self.sky_vis,
            "detail foliage sky_vis",
            usage,
            &self.sky_vis_cpu,
            0,
            max_bytes,
        );
        self.sky_vis_cpu.truncate(raw_sky);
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
        if p_changed || l_changed || s_changed || c_changed {
            self.generation = next_foliage_page_gen();
        }
    }

    pub(crate) fn placements_buffer(&self) -> Option<&wgpu::Buffer> {
        self.placements.as_deref()
    }

    pub(crate) fn limbs_buffer(&self) -> Option<&wgpu::Buffer> {
        self.limbs.as_deref()
    }

    pub(crate) fn sky_vis_buffer(&self) -> Option<&wgpu::Buffer> {
        self.sky_vis.as_deref()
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
            + self.sky_vis.as_ref().map_or(0, |b| b.size())
            + self.clusters.as_ref().map_or(0, |b| b.size())
    }
}

/// Deduplicated element geometry buckets + paged resident foliage placements.
pub(crate) struct FoliageArena {
    buckets: Vec<ElementBucket>,
    bucket_map: HashMap<(u64, u64), u32>,
    wire_bucket_map: HashMap<((u64, u64), (u64, u64)), u32>,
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
            wire_bucket_map: HashMap::new(),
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
        // The leaves' pixels read the coordinates as storage.
        let bytes =
            element.positions.len() as u64 * (foliage::COORD_FLOATS * size_of::<f32>()) as u64;
        if bytes > self.hard_limit {
            return Err(RenderError::Oversize {
                buffer: "foliage bucket coords",
                bytes,
                limit: self.hard_limit,
            });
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

    /// The bucket a verified wire element with raw-bytes hash `wire_hash` and
    /// content hash `element_key` was interned as.
    pub(crate) fn bucket_of_wire(
        &self,
        wire_hash: (u64, u64),
        element_key: (u64, u64),
    ) -> Option<u32> {
        self.wire_bucket_map.get(&(wire_hash, element_key)).copied()
    }

    /// Records a verified wire element mapping so subsequent identical wire
    /// elements skip decoding without trusting an unverified header hash.
    pub(crate) fn cache_wire_bucket(
        &mut self,
        wire_hash: (u64, u64),
        element_key: (u64, u64),
        bucket: u32,
    ) {
        self.wire_bucket_map
            .insert((wire_hash, element_key), bucket);
    }

    /// The share of a full crown kept resident for trees past the threshold.
    pub(crate) fn resident_prefix(&self) -> f32 {
        self.resident_prefix
    }

    /// Packs resident stratified prefix placements for an already-interned `bucket`.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn push_foliage_bucket(
        &mut self,
        bucket: u32,
        instances: &telperion_core::foliage::Instances,
    ) -> Result<FoliageSpan> {
        let (sphere, normal) = self
            .buckets
            .get(bucket as usize)
            .map_or(([0.0, 0.0, 0.0, 0.05], [0.0; 3]), |b| {
                (b.sphere, b.elem_normal)
            });
        let packed = PackedFoliage::of(instances, sphere, normal, self.resident_prefix, |n| {
            vec![0; n]
        });
        self.push_packed(bucket, &packed)
    }

    /// Places packed foliage of `bucket` in the tightest holes a replaced
    /// tree left, else at the end of a page with room, else on a new page.
    pub(crate) fn push_packed(
        &mut self,
        bucket: u32,
        packed: &PackedFoliage,
    ) -> Result<FoliageSpan> {
        let bytes = (packed.leaves.len() as u64)
            .checked_mul(LEAF_BYTES)
            .unwrap_or(u64::MAX);
        if packed.leaves.len() > (u32::MAX / 3) as usize || bytes > self.hard_limit {
            return Err(RenderError::Oversize {
                buffer: "foliage arena placements",
                bytes,
                limit: self.hard_limit,
            });
        }
        let cluster_bytes = (packed.nodes.len() as u64)
            .checked_mul(CLUSTER_NODE_BYTES)
            .unwrap_or(u64::MAX);
        if packed.nodes.len() as u64 > u64::from(u32::MAX) || cluster_bytes > self.hard_limit {
            return Err(RenderError::Oversize {
                buffer: "foliage arena clusters",
                bytes: cluster_bytes,
                limit: self.hard_limit,
            });
        }
        let mut span = FoliageSpan {
            bucket,
            page: 0,
            first_placement: 0,
            resident_count: packed.leaves.len() as u32,
            total_count: packed.total_count,
            resident_share: packed.resident_share,
            max_leaf_scale: packed.max_leaf_scale,
            clusters: packed.clusters,
        };
        if !packed.leaves.is_empty() {
            self.place(
                &mut span,
                &packed.leaves,
                &packed.limbs,
                &packed.sky_vis,
                &packed.nodes,
            );
        }
        Ok(span)
    }

    /// Writes a span's leaves, sky visibility, and cluster nodes into one page
    /// and points the span at them.
    fn place(
        &mut self,
        span: &mut FoliageSpan,
        leaves: &[Leaf],
        limbs: &[u32],
        sky_vis: &[u8],
        nodes: &[ClusterNodeGpu],
    ) {
        let cap = (
            (self.page_cap / LEAF_BYTES).min(u64::from(u32::MAX / 3)),
            (self.page_cap / CLUSTER_NODE_BYTES).min(u64::from(u32::MAX)),
        );
        let pages = self.pages.iter().map(|p| (&p.placements, &p.clusters));
        let (page, l, c) = fit(pages, (leaves.len(), nodes.len()), cap).unwrap_or_else(|| {
            self.pages.push(FoliagePage::new());
            (self.pages.len() - 1, Slot::End, Slot::End)
        });
        let target = &mut self.pages[page];
        span.page = page as u32;
        span.first_placement = target.placements.place(l, leaves);
        // Both streams use the same holes and placement IDs.
        let limb_start = target.limbs.place(l, limbs);
        debug_assert_eq!(limb_start, span.first_placement);
        target.place_sky_vis(span.first_placement, leaves.len(), sky_vis);
        span.clusters = target.place_nodes(c, nodes, span.clusters);
    }

    /// Returns a replaced tree's foliage to its page for the next tree to reuse.
    pub(crate) fn release(&mut self, span: FoliageSpan) {
        if span.resident_count == 0 {
            return;
        }
        let page = &mut self.pages[span.page as usize];
        let range = span.first_placement..span.first_placement + span.resident_count;
        page.placements.release(range.clone());
        page.limbs.release(range);
        let base = span.clusters.l1_base;
        page.clusters.release(base..base + span.node_count());
    }

    /// Bytes held by holes: packed once, no longer referenced by a tree.
    pub(crate) fn spare_bytes(&self) -> u64 {
        self.pages
            .iter()
            .map(|p| {
                p.placements.spare() * RESIDENT_BYTES + p.clusters.spare() * CLUSTER_NODE_BYTES
            })
            .sum()
    }

    pub(crate) fn compact<'a>(&mut self, spans: impl Iterator<Item = &'a mut FoliageSpan>) {
        let old = std::mem::take(&mut self.pages);
        for span in spans.filter(|span| span.resident_count > 0) {
            let src = &old[span.page as usize];
            let first = span.first_placement as usize;
            let count = span.resident_count as usize;
            let base = span.clusters.l1_base as usize;
            let leaves = &src.placements.cpu[first..first + count];
            let sky_vis = src.sky_vis_cpu.get(first..first + count).unwrap_or(&[]);
            let nodes = &src.clusters.cpu[base..base + span.node_count() as usize];
            let limbs = &src.limbs.cpu[first..first + count];
            self.place(span, leaves, limbs, sky_vis, nodes);
        }
    }

    /// Resident leaf count that `FoliageArena` keeps for a full crown of `total` leaves.
    pub(crate) fn resident_count_for_full(&self, total: usize) -> usize {
        resident_of(self.resident_prefix, total, 1.0).0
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
        self.wire_bucket_map.clear();
        self.pages.clear();
    }
}

/// How many placements of `element` make the leaf area of one shoot, 75 cm²:
/// from one, where a leaf is that large, to five.
fn leaves_a_shoot(element: &Element) -> f32 {
    const SHOOT: f64 = 0.0075;
    let corners = |t: &[u32; 3]| t.map(|i| element.positions[i as usize]);
    let sheet = |[a, b, c]: [telperion_core::math::Vec3; 3]| 0.5 * (b - a).cross(c - a).length();
    let triangles = element.indices.as_chunks::<3>().0.iter();
    let area: f64 = triangles.map(corners).map(sheet).sum();
    (SHOOT / area.max(1e-9)).round().clamp(1., 5.) as f32
}

/// Builds a nested 2-triangle-per-blade coarsest level (`L_quad`) from a planar
/// element's coarsest 3-section level (`L0`), dropping sub-pixel connector/petiole
/// components and collapsing each blade's interior midrib vertices while keeping
/// exact boundary vertices `[base, left, right, tip]` and identical UV interpolation.
/// Returns `None` if the element is not composed of 3-section planar blades or
/// yields less than a 2× triangle reduction.
fn build_blade_quad_level(
    positions: &[f32],
    coords: &[f32],
    l0: &BucketLevel,
    indices: &[u32],
    leaves: f32,
) -> Option<(Vec<u32>, f32)> {
    let v_count = positions.len() / 3;
    if v_count == 0 || coords.len() < v_count * 2 || l0.deviation <= 0.0 {
        return None;
    }
    let start = (l0.indices.start as usize).min(indices.len());
    let end = (l0.indices.end as usize).min(indices.len());
    let l0_tris = &indices[start..end];
    // Only prepend a coarse blade-quad level where the coarsest authored
    // level still exceeds 16 triangles a shoot. Small leaves are placed one by
    // one, and it takes several to make the leaf area of a shoot.
    if l0_tris.len() as f32 * leaves < 48. || !l0_tris.len().is_multiple_of(3) {
        return None;
    }

    // Union-find connected components of l0_tris.
    let mut parent: Vec<usize> = (0..v_count).collect();
    let mut used = vec![false; v_count];
    fn find(parent: &mut [usize], mut x: usize) -> usize {
        while parent[x] != x {
            parent[x] = parent[parent[x]];
            x = parent[x];
        }
        x
    }
    for tri in l0_tris.chunks_exact(3) {
        let [a, b, c] = [tri[0] as usize, tri[1] as usize, tri[2] as usize];
        if a >= v_count || b >= v_count || c >= v_count {
            return None;
        }
        used[a] = true;
        used[b] = true;
        used[c] = true;
        let ra = find(&mut parent, a);
        let rb = find(&mut parent, b);
        let rc = find(&mut parent, c);
        if ra != rb {
            parent[rb] = ra;
        }
        let ra = find(&mut parent, a);
        if ra != rc {
            parent[rc] = ra;
        }
    }

    let mut comp_id = vec![usize::MAX; v_count];
    let mut comp_verts: Vec<Vec<usize>> = Vec::new();
    for v in 0..v_count {
        if !used[v] {
            continue;
        }
        let r = find(&mut parent, v);
        let id = if comp_id[r] == usize::MAX {
            let next = comp_verts.len();
            comp_id[r] = next;
            comp_verts.push(Vec::new());
            next
        } else {
            comp_id[r]
        };
        comp_id[v] = id;
        comp_verts[id].push(v);
    }

    // Accumulate area-weighted face normal per component to preserve winding.
    let mut comp_nrm = vec![[0.0_f64; 3]; comp_verts.len()];
    let pos = |v: usize| -> [f64; 3] {
        [
            f64::from(positions[v * 3]),
            f64::from(positions[v * 3 + 1]),
            f64::from(positions[v * 3 + 2]),
        ]
    };
    let sub = |a: [f64; 3], b: [f64; 3]| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    let cross = |a: [f64; 3], b: [f64; 3]| {
        [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ]
    };
    let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    for tri in l0_tris.chunks_exact(3) {
        let [a, b, c] = [tri[0] as usize, tri[1] as usize, tri[2] as usize];
        let id = comp_id[a];
        let n = cross(sub(pos(b), pos(a)), sub(pos(c), pos(a)));
        for k in 0..3 {
            comp_nrm[id][k] += n[k];
        }
    }

    let mut quad_indices = Vec::new();
    let mut max_mid_dev = 0.0_f64;
    let mut blade_bases: Vec<[f64; 3]> = Vec::new();
    let mut connector_comps: Vec<usize> = Vec::new();

    for (id, verts) in comp_verts.iter().enumerate() {
        let max_u = verts.iter().map(|&v| coords[v * 2]).fold(0.0_f32, f32::max);
        // Petiole/connector component: all vertices sit at u == 0. Handle after
        // blade bases are known so we can measure each connector's 3D reach.
        if max_u <= 1e-6 {
            connector_comps.push(id);
            continue;
        }
        let &v_base = verts
            .iter()
            .min_by(|&&a, &&b| coords[a * 2].total_cmp(&coords[b * 2]))?;
        let &v_tip = verts
            .iter()
            .max_by(|&&a, &&b| coords[a * 2].total_cmp(&coords[b * 2]))?;
        if v_base == v_tip || coords[v_base * 2] > 0.05 || coords[v_tip * 2] < 0.95 {
            return None;
        }
        let mut interior: Vec<usize> = verts
            .iter()
            .copied()
            .filter(|&v| v != v_base && v != v_tip)
            .collect();
        if interior.len() < 3 {
            return None;
        }
        let u0 = coords[interior[0] * 2];
        if interior.iter().any(|&v| (coords[v * 2] - u0).abs() > 1e-3) {
            return None;
        }
        interior.sort_by(|&a, &b| coords[a * 2 + 1].total_cmp(&coords[b * 2 + 1]));
        let v_left = interior[0];
        let v_right = *interior.last()?;
        if v_left == v_right || coords[v_left * 2 + 1] > -0.1 || coords[v_right * 2 + 1] < 0.1 {
            return None;
        }

        let pb = pos(v_base);
        let pl = pos(v_left);
        let pr = pos(v_right);
        let pt = pos(v_tip);
        blade_bases.push(pb);
        let qn = cross(sub(pr, pb), sub(pl, pb));
        if dot(qn, qn) <= 1e-18 {
            return None;
        }
        if dot(qn, comp_nrm[id]) >= 0.0 {
            quad_indices.extend_from_slice(&[
                v_base as u32,
                v_right as u32,
                v_left as u32,
                v_left as u32,
                v_right as u32,
                v_tip as u32,
            ]);
        } else {
            quad_indices.extend_from_slice(&[
                v_base as u32,
                v_left as u32,
                v_right as u32,
                v_right as u32,
                v_left as u32,
                v_tip as u32,
            ]);
        }

        // Perpendicular distance of dropped interior midrib vertices to the
        // chord (pl, pr) bounds the 3D V-fold deviation of the 2-triangle quad.
        let chord = sub(pr, pl);
        let chord_len_sq = dot(chord, chord).max(1e-18);
        for &m in &interior[1..interior.len() - 1] {
            let pm = pos(m);
            let t = (dot(sub(pm, pl), chord) / chord_len_sq).clamp(0.0, 1.0);
            let proj = [
                pl[0] + chord[0] * t,
                pl[1] + chord[1] * t,
                pl[2] + chord[2] * t,
            ];
            let d = sub(pm, proj);
            max_mid_dev = max_mid_dev.max(dot(d, d).sqrt());
        }
        let _ = pt;
    }

    if blade_bases.is_empty() {
        return None;
    }

    // Drop a connector component only when its 3D reach from the nearest blade
    // base stays within `l0.deviation`; otherwise preserve its full-length
    // body so long petioles never vanish from coarse views, shadows, or
    // reflections, pruning only degree-1 end-cap ear triangles whose height
    // above a kept body edge stays within `l0.deviation`. Fold every dropped
    // reach/ear height into `quad_dev`.
    let mut max_conn_dev = 0.0_f64;
    let mut keep_connector = vec![false; comp_verts.len()];
    for &id in &connector_comps {
        // Measure each connector's reach against one common blade base
        // (`min_b max_v ||v - b||`), so a connector spanning two blade bases
        // cannot look short by matching opposite ends to different bases.
        let comp_dev = blade_bases
            .iter()
            .map(|&b| {
                comp_verts[id]
                    .iter()
                    .map(|&v| {
                        let d = sub(pos(v), b);
                        dot(d, d)
                    })
                    .fold(0.0_f64, f64::max)
                    .sqrt()
            })
            .fold(f64::INFINITY, f64::min);
        if comp_dev > f64::from(l0.deviation) {
            keep_connector[id] = true;
        } else {
            max_conn_dev = max_conn_dev.max(comp_dev);
        }
    }
    if keep_connector.iter().any(|&k| k) {
        let mut conn_tri_deg = vec![0u32; comp_id.len()];
        for tri in l0_tris.chunks_exact(3) {
            if keep_connector[comp_id[tri[0] as usize]] {
                for &v in tri {
                    conn_tri_deg[v as usize] += 1;
                }
            }
        }
        let canon_edge = |a: u32, b: u32| if a < b { (a, b) } else { (b, a) };
        let mut body_edges = std::collections::HashSet::new();
        for tri in l0_tris.chunks_exact(3) {
            if keep_connector[comp_id[tri[0] as usize]]
                && tri.iter().all(|&v| conn_tri_deg[v as usize] >= 2)
            {
                body_edges.insert(canon_edge(tri[0], tri[1]));
                body_edges.insert(canon_edge(tri[1], tri[2]));
                body_edges.insert(canon_edge(tri[2], tri[0]));
            }
        }
        for tri in l0_tris.chunks_exact(3) {
            if !keep_connector[comp_id[tri[0] as usize]] {
                continue;
            }
            let d0 = conn_tri_deg[tri[0] as usize];
            let d1 = conn_tri_deg[tri[1] as usize];
            let d2 = conn_tri_deg[tri[2] as usize];
            let ear = match (d0 == 1, d1 == 1, d2 == 1) {
                (true, false, false) => Some((tri[0], tri[1], tri[2])),
                (false, true, false) => Some((tri[1], tri[2], tri[0])),
                (false, false, true) => Some((tri[2], tri[0], tri[1])),
                _ => None,
            };
            if let Some((e, p, q)) = ear {
                if body_edges.contains(&canon_edge(p, q)) {
                    let pe = pos(e as usize);
                    let pp = pos(p as usize);
                    let pq = pos(q as usize);
                    let seg = sub(pq, pp);
                    let seg_len_sq = dot(seg, seg).max(1e-18);
                    let t = (dot(sub(pe, pp), seg) / seg_len_sq).clamp(0.0, 1.0);
                    let proj = [pp[0] + seg[0] * t, pp[1] + seg[1] * t, pp[2] + seg[2] * t];
                    let diff = sub(pe, proj);
                    let ear_dev = dot(diff, diff).sqrt();
                    if ear_dev <= f64::from(l0.deviation) {
                        max_conn_dev = max_conn_dev.max(ear_dev);
                        continue;
                    }
                }
            }
            quad_indices.extend_from_slice(tri);
        }
    }

    if quad_indices.is_empty() || quad_indices.len() * 2 > l0_tris.len() {
        return None;
    }
    let max_drop_dev = max_mid_dev.max(max_conn_dev);
    let quad_dev = (l0.deviation + max_drop_dev as f32)
        .max(l0.deviation * 1.25)
        .max(l0.deviation + 1e-4);
    Some((quad_indices, quad_dev))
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
    fn a_leaf_too_large_for_its_pixels_to_look_up_is_refused_by_name() {
        let element = executor::element(ElementParams::default()).expect("an element");
        let bytes = (element.positions.len() * 52) as u64;
        let mut arena = |limit| {
            FoliageArena::new(&wgpu::Limits {
                max_storage_buffer_binding_size: limit,
                ..wgpu::Limits::default()
            })
            .intern_element(&element)
        };
        assert!(arena(bytes).is_ok());
        assert!(matches!(
            arena(bytes - 4),
            Err(RenderError::Oversize {
                buffer: "foliage bucket coords",
                ..
            })
        ));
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
    fn bucket_caches_element_band_shares_and_bounds_off_center_leaves() {
        let element = executor::element(ElementParams::default()).expect("element");
        let limits = wgpu::Limits::default();
        let mut arena = FoliageArena::new(&limits);
        let b0 = arena.intern_element(&element).unwrap();
        let b1 = arena.intern_element(&element).unwrap();
        assert_eq!(b0, b1);
        let bucket = arena.bucket(b0).expect("interned bucket");
        assert_eq!(bucket.band_shares, BandShares::of(&element));
        assert_eq!(bucket.levels.len(), element.levels.len().max(1));

        // Off-center blade extending y = 0..1: bounding sphere radius is 0.5,
        // but tips reach 1.0 m from the placement origin so
        // coincident unit-scale clusters must report >= 1.0 m.
        let blade = Element {
            positions: vec![
                Vec3::new(-0.05, 0.0, 0.0),
                Vec3::new(0.05, 0.0, 0.0),
                Vec3::new(0.0, 1.0, 0.0),
            ],
            indices: vec![0, 1, 2],
            ..Element::default()
        };
        let span = arena.push_foliage(&make_foliage(blade, 4)).unwrap();
        let page = arena.page(span.page).unwrap();
        let l1 = page.clusters.cpu[span.clusters.l1_base as usize];
        assert!(
            l1.radius >= 0.99,
            "coincident off-center y=0..1 blade cluster radius must be >= 1.0, got {}",
            l1.radius
        );
    }

    #[test]
    fn composite_broadleaf_sprays_prepend_continuous_blade_quad_level() {
        use telperion_core::{mesh, presets::Preset};

        for (preset, expect_quad) in [
            (Preset::SilverBirch, true),
            (Preset::EuropeanBeech, true),
            (Preset::OregonWhiteOak, false),
            (Preset::NorwaySpruce, false),
        ] {
            let mut f = preset.parameters();
            f.age = 8.0;
            let foliage = mesh::drawn(&f).expect("drawn preset").foliage;
            let elem = &foliage.element;
            let mut packed_elem = elem.clone();
            packed_elem.anatomy = None;
            for (tag, cur_elem) in [("with-anatomy", elem), ("packed-no-anatomy", &packed_elem)] {
                let bucket = ElementBucket::from_element(cur_elem).expect("element bucket");

                if expect_quad {
                    assert_eq!(
                        bucket.levels.len(),
                        cur_elem.levels.len() + 1,
                        "{preset:?} ({tag}) should prepend a nested 2-tri-per-blade coarsest level"
                    );
                    assert!(
                        bucket.levels[0].indices.len() * 2 <= bucket.levels[1].indices.len(),
                        "{preset:?} ({tag}) quad level ({}) should be at most half of L0 ({})",
                        bucket.levels[0].indices.len(),
                        bucket.levels[1].indices.len()
                    );
                    assert!(
                        bucket.levels[0].deviation > bucket.levels[1].deviation,
                        "{preset:?} ({tag}) deviations must strictly decrease: {} vs {}",
                        bucket.levels[0].deviation,
                        bucket.levels[1].deviation
                    );
                    assert_eq!(
                        bucket.disjoint_mask & (1 << 1),
                        0,
                        "{preset:?} ({tag}) L1 -> L_quad transition must be continuous (non-disjoint)"
                    );
                    // S2 regression: verify L1 at lod_morph=1.0 produces exact
                    // position, normal, and template UV parity with discrete L_quad.
                    let staging = bucket
                        .staging
                        .as_ref()
                        .expect("bucket staging present before GPU upload");
                    let v_count = bucket.vertex_count as usize;
                    let morphed_vtx = |v: usize| -> ([i64; 3], [i64; 3], [i64; 2]) {
                        let mt = staging.morph_targets[v_count + v];
                        let p = [
                            (f64::from(mt.pos[0]) * 100_000.0).round() as i64,
                            (f64::from(mt.pos[1]) * 100_000.0).round() as i64,
                            (f64::from(mt.pos[2]) * 100_000.0).round() as i64,
                        ];
                        let n = [
                            (f64::from(mt.nrm[0]) * 10_000.0).round() as i64,
                            (f64::from(mt.nrm[1]) * 10_000.0).round() as i64,
                            (f64::from(mt.nrm[2]) * 10_000.0).round() as i64,
                        ];
                        // `staging.coords` starts each vertex with its template UV.
                        let u = staging.coords[v * foliage::COORD_FLOATS];
                        let tv = staging.coords[v * foliage::COORD_FLOATS + 1] + mt.nrm[3];
                        let uv = [
                            (f64::from(u) * 100_000.0).round() as i64,
                            (f64::from(tv) * 100_000.0).round() as i64,
                        ];
                        (p, n, uv)
                    };
                    let discrete_vtx = |v: usize| -> ([i64; 3], [i64; 3], [i64; 2]) {
                        let p = [
                            (f64::from(staging.positions[v * 3]) * 100_000.0).round() as i64,
                            (f64::from(staging.positions[v * 3 + 1]) * 100_000.0).round() as i64,
                            (f64::from(staging.positions[v * 3 + 2]) * 100_000.0).round() as i64,
                        ];
                        let n = [
                            (f64::from(staging.normals[v * 3]) * 10_000.0).round() as i64,
                            (f64::from(staging.normals[v * 3 + 1]) * 10_000.0).round() as i64,
                            (f64::from(staging.normals[v * 3 + 2]) * 10_000.0).round() as i64,
                        ];
                        let uv = [
                            (f64::from(staging.coords[v * foliage::COORD_FLOATS]) * 100_000.0)
                                .round() as i64,
                            (f64::from(staging.coords[v * foliage::COORD_FLOATS + 1]) * 100_000.0)
                                .round() as i64,
                        ];
                        (p, n, uv)
                    };
                    let canon_tri = |mut t: [([i64; 3], [i64; 3], [i64; 2]); 3]| {
                        t.sort();
                        t
                    };
                    let l0_span = bucket.levels[0].indices.start as usize
                        ..bucket.levels[0].indices.end as usize;
                    let l1_span = bucket.levels[1].indices.start as usize
                        ..bucket.levels[1].indices.end as usize;
                    let mut expected_tris: Vec<_> = staging.indices[l0_span]
                        .chunks_exact(3)
                        .map(|t| {
                            canon_tri([
                                discrete_vtx(t[0] as usize),
                                discrete_vtx(t[1] as usize),
                                discrete_vtx(t[2] as usize),
                            ])
                        })
                        .collect();
                    expected_tris.sort();
                    let mut morphed_tris: Vec<_> = staging.indices[l1_span]
                        .chunks_exact(3)
                        .filter_map(|t| {
                            let a = morphed_vtx(t[0] as usize);
                            let b = morphed_vtx(t[1] as usize);
                            let c = morphed_vtx(t[2] as usize);
                            if a.0 == b.0 || b.0 == c.0 || a.0 == c.0 {
                                None
                            } else {
                                Some(canon_tri([a, b, c]))
                            }
                        })
                        .collect();
                    morphed_tris.sort();
                    assert_eq!(
                        morphed_tris, expected_tris,
                        "{preset:?} ({tag}): L1 at lod_morph=1.0 must match discrete L_quad positions, normals AND UVs identically"
                    );
                } else {
                    assert_eq!(
                        bucket.levels.len(),
                        cur_elem.levels.len().max(1),
                        "{preset:?} ({tag}) should keep its original level count"
                    );
                }
                for w in bucket.levels.windows(2) {
                    assert!(
                        w[0].deviation >= w[1].deviation,
                        "{preset:?} ({tag}) deviations must be non-increasing: {:?}",
                        bucket
                            .levels
                            .iter()
                            .map(|l| (l.indices.len() / 3, l.deviation))
                            .collect::<Vec<_>>()
                    );
                }
            }
        }
    }

    #[test]
    fn long_petiole_on_nearly_flat_blade_is_preserved_in_blade_quad_level() {
        // S1 regression: a long connector (0.04 m) on a nearly flat blade
        // (l0.deviation = 0.002 m) must never be dropped silently by L_quad.
        let mut positions = Vec::new();
        let mut coords = Vec::new();
        let mut indices = Vec::new();
        for b in 0..5u32 {
            let x0 = b as f32 * 0.2;
            let base = (positions.len() / 3) as u32;
            // 5-vertex 3-section flat blade (4 tris) starting at y = 0.04
            for &(x, y, z, u, v) in &[
                (x0, 0.04, 0.0, 0.0, 0.0),
                (x0 - 0.03, 0.08, 0.0, 0.5, -1.0),
                (x0, 0.08, 0.0005, 0.5, 0.0),
                (x0 + 0.03, 0.08, 0.0, 0.5, 1.0),
                (x0, 0.12, 0.0, 1.0, 0.0),
            ] {
                positions.extend_from_slice(&[x, y, z]);
                coords.extend_from_slice(&[u, v]);
            }
            indices.extend_from_slice(&[
                base,
                base + 2,
                base + 1,
                base,
                base + 3,
                base + 2,
                base + 2,
                base + 4,
                base + 1,
                base + 2,
                base + 3,
                base + 4,
            ]);
            // 4-tri long petiole connector (u == 0) reaching down to y = 0.0
            let cbase = (positions.len() / 3) as u32;
            for &(x, y) in &[
                (x0 - 0.002, 0.0),
                (x0 + 0.002, 0.0),
                (x0 - 0.002, 0.04),
                (x0 + 0.002, 0.04),
            ] {
                positions.extend_from_slice(&[x, y, 0.0]);
                coords.extend_from_slice(&[0.0, 0.0]);
            }
            indices.extend_from_slice(&[
                cbase,
                cbase + 1,
                cbase + 2,
                cbase + 1,
                cbase + 3,
                cbase + 2,
                cbase,
                cbase + 2,
                cbase + 1,
                cbase + 1,
                cbase + 2,
                cbase + 3,
            ]);
        }
        let l0 = BucketLevel {
            indices: 0..indices.len() as u32,
            deviation: 0.002,
        };
        // With 4-tri long connectors preserved beside 2-tri blades (30 vs 40 tris),
        // reduction is < 2x so L_quad declines instead of dropping the long petioles.
        assert!(
            build_blade_quad_level(&positions, &coords, &l0, &indices, 1.).is_none(),
            "long connectors exceeding l0.deviation must be preserved, preventing silent petiole loss"
        );

        // When each 4-tri long petiole has 2 ribbon tris + 2 sub-deviation end-cap
        // ears (as produced by core's `retain_petiole`), L_quad preserves the full
        // 0.04 m petiole ribbon (2 tris) and prunes only the sub-deviation caps.
        let mut r_pos = Vec::new();
        let mut r_uv = Vec::new();
        let mut r_idx = Vec::new();
        for b in 0..5u32 {
            let x0 = b as f32 * 0.2;
            let base = (r_pos.len() / 3) as u32;
            for &(x, y, z, u, v) in &[
                (x0, 0.04, 0.0, 0.0, 0.0),
                (x0 - 0.03, 0.08, 0.0, 0.5, -1.0),
                (x0, 0.08, 0.0005, 0.5, 0.0),
                (x0 + 0.03, 0.08, 0.0, 0.5, 1.0),
                (x0, 0.12, 0.0, 1.0, 0.0),
            ] {
                r_pos.extend_from_slice(&[x, y, z]);
                r_uv.extend_from_slice(&[u, v]);
            }
            r_idx.extend_from_slice(&[
                base,
                base + 2,
                base + 1,
                base,
                base + 3,
                base + 2,
                base + 2,
                base + 4,
                base + 1,
                base + 2,
                base + 3,
                base + 4,
            ]);
            let cbase = (r_pos.len() / 3) as u32;
            for &(x, y, z) in &[
                (x0 + 0.0006, 0.0, 0.0),
                (x0, 0.0, 0.0006),
                (x0 + 0.0006, 0.04, 0.0),
                (x0, 0.04, 0.0006),
                (x0, 0.0, 0.0), // bottom cap center (ear, height ~0.00042 m <= 0.002 m)
                (x0, 0.04, 0.0), // top cap center (ear, height ~0.00042 m <= 0.002 m)
            ] {
                r_pos.extend_from_slice(&[x, y, z]);
                r_uv.extend_from_slice(&[0.0, 0.0]);
            }
            r_idx.extend_from_slice(&[
                cbase,
                cbase + 2,
                cbase + 3,
                cbase,
                cbase + 3,
                cbase + 1,
                cbase + 4,
                cbase,
                cbase + 1,
                cbase + 5,
                cbase + 3,
                cbase + 2,
            ]);
        }
        let r_l0 = BucketLevel {
            indices: 0..r_idx.len() as u32,
            deviation: 0.002,
        };
        let (q_idx, q_dev) = build_blade_quad_level(&r_pos, &r_uv, &r_l0, &r_idx, 1.)
            .expect("2-tri blade + 2-tri full-length petiole ribbon halves 40 -> 20 tris");
        assert_eq!(
            q_idx.len() / 3,
            20,
            "5*(2 blade + 2 petiole ribbon) = 20 tris"
        );
        let min_y = q_idx
            .iter()
            .map(|&v| r_pos[v as usize * 3 + 1])
            .fold(f32::INFINITY, f32::min);
        assert!(
            min_y <= 1e-5,
            "full 0.04 m petiole ribbon down to y = 0 must be preserved, min_y={min_y}"
        );
        assert!(q_dev > r_l0.deviation);

        // S1 bridging regression: a 40 mm connector spanning between TWO blade
        // bases (at x=0.0 and x=0.04) has each end within 1 mm of a different
        // base, yet its reach from any single base is ~40 mm >> l0.deviation.
        // It must be preserved, never dropped as "short".
        let mut s_pos = Vec::new();
        let mut s_uv = Vec::new();
        let mut s_idx = Vec::new();
        for &x0 in &[0.0_f32, 0.04, 0.20, 0.24] {
            let base = (s_pos.len() / 3) as u32;
            for &(x, y, z, u, v) in &[
                (x0, 0.0, 0.0, 0.0, 0.0),
                (x0 - 0.015, 0.04, 0.0, 0.5, -1.0),
                (x0, 0.04, 0.0005, 0.5, 0.0),
                (x0 + 0.015, 0.04, 0.0, 0.5, 1.0),
                (x0, 0.08, 0.0, 1.0, 0.0),
            ] {
                s_pos.extend_from_slice(&[x, y, z]);
                s_uv.extend_from_slice(&[u, v]);
            }
            s_idx.extend_from_slice(&[
                base,
                base + 2,
                base + 1,
                base,
                base + 3,
                base + 2,
                base + 2,
                base + 4,
                base + 1,
                base + 2,
                base + 3,
                base + 4,
            ]);
        }
        // Two 2-tri 40 mm connectors spanning (0.0 -> 0.04) and (0.20 -> 0.24)
        for &x0 in &[0.0_f32, 0.20] {
            let cbase = (s_pos.len() / 3) as u32;
            for &(x, y) in &[
                (x0, -0.001),
                (x0, 0.001),
                (x0 + 0.04, -0.001),
                (x0 + 0.04, 0.001),
            ] {
                s_pos.extend_from_slice(&[x, y, 0.0]);
                s_uv.extend_from_slice(&[0.0, 0.0]);
            }
            s_idx.extend_from_slice(&[cbase, cbase + 2, cbase + 3, cbase, cbase + 3, cbase + 1]);
        }
        let s_l0 = BucketLevel {
            indices: 0..s_idx.len() as u32,
            deviation: 0.002,
        };
        // 4 blades * 4 tris + 2 bridges * 2 tris = 20 tris. Preserving the
        // 4 bridge tris beside 4 * 2 blade tris gives 12 tris (> 20 / 2), so
        // L_quad declines instead of dropping the 40 mm bridges.
        assert!(
            build_blade_quad_level(&s_pos, &s_uv, &s_l0, &s_idx, 1.).is_none(),
            "a 40 mm connector spanning two blade bases must not be misclassified as short"
        );
    }
}

/// Purely geometric area-weighted mean triangle normal of an `Element`.
/// Returns a unit vector when the element has a coherent planar face
/// (`||sum n_t|| / sum ||n_t|| >= 0.25`), else `[0; 3]` for isotropic 3D meshes.
pub(crate) fn element_mean_normal(element: &Element) -> [f32; 3] {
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
