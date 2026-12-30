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
    foliage::{Element, Instances, Reference},
    mesh,
    steps::{blade_normals, crown_levels, CrownLevels, CrownRequest},
};

use super::{
    build_morph_bundle, cluster, fit, reserve, settle, ClusterNodeGpu, ClusterSpan, CrownLeaf,
    MorphTarget, Slot, Stream, CLUSTER_LEVELS, CLUSTER_NODE_BYTES, CROWN_LEAF_BYTES,
    DEFAULT_PAGE_BYTES,
};
use crate::{
    buffer::Owned,
    device::{Gpu, RenderError, Result},
    foliage,
    scene::BandShares,
};

/// The groups a crown is stored in, at most, as a share of its leaves. About
/// four leaves then stand in a group, and a spruce of 30 years has its
/// finest groups 0.17 m wide.
pub(crate) const RESIDENT_SHARE: f32 = 0.30;
/// A crown of so few leaves is stored leaf by leaf.
const FEW_LEAVES: usize = 2_048;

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
    pub(crate) face: f32,
    pub(crate) section: Option<[f32; 4]>,
    pub(crate) caster_shape: [f32; 4],
    pub(crate) band_shares: BandShares,
    /// Whether it is of petals or a fruit's skin, and not of a leaf.
    pub(crate) blossom: bool,
    pub(super) staging: Option<BucketStaging>,
    gpu: Option<BucketGpu>,
}

pub(super) struct BucketStaging {
    pub(super) positions: Vec<f32>,
    normals: Vec<f32>,
    pub(super) coords: Vec<f32>,
    pub(super) indices: Vec<u32>,
    pub(super) morph_targets: Vec<MorphTarget>,
}

struct BucketGpu {
    positions: Owned,
    normals: Owned,
    coords: Owned,
    indices: Owned,
    morph_targets: Owned,
}

/// Keep the sphere's margin. Scale its diameter by the square root of
/// face area relative to a 2:1 blade of the same length. A wider face
/// keeps full detail. The culling bound itself never shrinks.
fn group_diameter(element: &Element, drawn: &[u32], radius: f32) -> f32 {
    let aspect = match crate::select::frame::face_spans(element, drawn) {
        Some([_, width, length]) if length > 0. => (2. * width as f32 / length as f32).min(1.),
        _ => 1.,
    };
    2. * radius * aspect.sqrt()
}

#[test]
fn narrow_groups_split_by_area_with_the_same_margin() {
    use telperion_core::math::Vec3;
    let element = Element {
        positions: vec![
            Vec3::ZERO,
            Vec3::new(0., 8., 0.),
            Vec3::new(1., 0., 0.),
            Vec3::new(4., 0., 0.),
            Vec3::new(8., 0., 0.),
        ],
        ..Default::default()
    };
    let radius = crate::select::frame::cull_sphere(&element)[3];
    // The fourth and fifth vertices belong to other levels.
    assert_eq!(group_diameter(&element, &[0, 1, 2], radius), radius);
    assert_eq!(group_diameter(&element, &[0, 1, 3], radius), 2. * radius);
    assert_eq!(group_diameter(&element, &[0, 1, 4], radius), 2. * radius);
}

impl ElementBucket {
    pub(super) fn from_element(element: &Element, blossom: bool) -> Result<Self> {
        let (raw_levels, raw_index_data) = drawn_levels(element)?;
        let sphere = crate::select::frame::cull_sphere(element);
        let range = raw_levels[0].indices.clone();
        let drawn = raw_index_data
            .get(range.start as usize..range.end as usize)
            .unwrap_or_default();
        let face = group_diameter(element, drawn, sphere[3]);
        let vertex_count = element.positions.len() as u32;
        let (levels, disjoint_mask, staging) = if !raw_index_data.is_empty()
            && !element.positions.is_empty()
        {
            let positions = foliage::positions(element);
            let mut normals = foliage::normals(element);
            // A flower's petals lie as they are.
            let leaning = if blossom {
                Vec::new()
            } else {
                blade_normals(element)
            };
            for (v, n) in leaning {
                normals[3 * v as usize..][..3].copy_from_slice(&[n.x, n.y, n.z].map(|c| c as f32));
            }
            let coords = foliage::coordinates(element);
            let places = foliage::places(&coords);
            let sections = element.anatomy.as_ref().map_or(&[][..], |a| &a.sections);
            let bundle = build_morph_bundle(
                &positions,
                &normals,
                &places,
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
        Ok(Self {
            section: if blossom {
                None
            } else {
                super::section::section(element)
            },
            coarsest_tris: coarsest_range.len() as u32 / 3,
            coarsest_range,
            levels,
            vertex_count,
            disjoint_mask,
            sphere,
            face,
            caster_shape: foliage::caster_shape(element),
            band_shares: BandShares::of(element),
            blossom,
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

/// Where one tree's crown lies in the `FoliageArena`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct FoliageSpan {
    pub bucket: u32,
    pub page: u32,
    pub first_placement: u32,
    /// Its leaves, or the finest groups stored in their place.
    pub resident_count: u32,
    /// The leaves of the full crown.
    pub total_count: u32,
    /// The size of the largest single leaf, which bounds the finest level of
    /// the element any of it can need.
    pub max_leaf_scale: f32,
    /// How many common leaves each of its leaves counts as (`worth`).
    pub worth: f32,
    pub clusters: ClusterSpan,
}

impl FoliageSpan {
    pub(crate) fn packed_bytes(&self) -> u64 {
        u64::from(self.resident_count) * CROWN_LEAF_BYTES
            + u64::from(self.clusters.node_count()) * CLUSTER_NODE_BYTES
    }
}

/// One tree's crown as a page stores it, its groups' parents counted from
/// its first (`cluster`). Built wherever the tree was grown.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct PackedFoliage {
    pub(crate) leaves: Vec<CrownLeaf>,
    pub(crate) nodes: Vec<ClusterNodeGpu>,
    pub(crate) clusters: ClusterSpan,
    pub(crate) total_count: u32,
    pub(crate) max_leaf_scale: f32,
    /// How many common leaves each of its leaves counts as (`worth`).
    pub(crate) worth: f32,
    /// `Instances::overlap` of the full crown.
    pub(crate) overlap: f32,
    /// The box its leaves and groups are stored against.
    pub(crate) reference: Reference,
}

/// The groups of a crown, which the near and the far page of its tree share.
#[derive(Default)]
pub(crate) struct Groups {
    crown: CrownLevels,
    /// How many leaves the crown has, of which `foliage` may hold a share.
    total: usize,
    /// Whether they are kept leaf by leaf: `foliage` holds no more of them than
    /// a far tree keeps, or they divide.
    few: bool,
    /// The least width in metres the first level counts for being split.
    lost: f32,
    /// How many common leaves each leaf counts as.
    worth: f32,
}

impl Groups {
    /// They hide what the leaves of `foliage` do, or nearly so for a `passing`
    /// year.
    pub(crate) fn of(foliage: &mesh::Foliage, passing: bool) -> Result<Self> {
        let instances = &foliage.instances;
        let held = instances.len();
        if held == 0 {
            return Ok(Self::default());
        }
        let source = f64::from(instances.source_prefix.clamp(1e-4, 1.0));
        let total = ((held as f64 / source).round() as usize).max(held);
        let kept = |of: usize| (of as f64 * f64::from(RESIDENT_SHARE)).ceil() as usize;
        // Leaves that divide are all kept: groups in their place would read as
        // large plain leaves.
        let few = held <= kept(total).max(FEW_LEAVES) || blades(&foliage.element) > 1.;
        let (levels, indices) = drawn_levels(&foliage.element)?;
        let coarsest = levels[0].indices.start as usize..levels[0].indices.end as usize;
        let mut crown = crown_levels(
            &foliage.element,
            &indices[coarsest],
            instances,
            CrownRequest {
                most: kept(held).min(cluster::MOST_PARENTS),
                // A far page draws the first in the place of leaves.
                levels: CLUSTER_LEVELS + usize::from(!few),
                passing,
            },
        );
        // Groups of one leaf each are drawn better as those leaves.
        crown.levels.retain(|l| l.pieces.len() < held);
        Ok(Self {
            crown,
            total,
            few,
            lost: divided_width(&foliage.element, instances),
            worth: worth(&foliage.element, instances),
        })
    }
}

impl PackedFoliage {
    /// The crown of `foliage` in its `groups`, or leaf by leaf below them if
    /// `whole` or so small that groups would save little. `owners` holds the
    /// limb of each leaf.
    pub(crate) fn of(
        foliage: &mesh::Foliage,
        groups: &Groups,
        whole: bool,
        owners: &[u32],
    ) -> Self {
        let instances = &foliage.instances;
        let held = instances.len();
        if held == 0 {
            return Self {
                reference: instances.reference,
                ..Self::default()
            };
        }
        let whole = whole || groups.few;
        let mut packed = cluster::pack(instances, &groups.crown, owners, whole);
        packed.span.size = packed.span.size.max(groups.lost);
        let grown = telperion_core::foliage::enlarged(instances.source_prefix, instances.overlap);
        let sizes = instances
            .leaves
            .iter()
            .map(|l| f16_abs((l[2] >> 16) as u16));
        Self {
            leaves: packed.leaves,
            nodes: packed.nodes,
            clusters: packed.span,
            total_count: u32::try_from(groups.total).unwrap_or(u32::MAX),
            max_leaf_scale: grown * sizes.filter(|s| s.is_finite()).fold(0.0, f32::max),
            worth: groups.worth,
            overlap: instances.overlap,
            reference: packed.reference,
        }
    }
}

/// The leaves of many crowns in one GPU buffer, and their groups in another.
pub(crate) struct FoliagePage {
    pub(crate) placements: Stream<CrownLeaf>,
    pub(crate) clusters: Stream<ClusterNodeGpu>,
    /// Bound in the clusters' place while the page's trees are too small
    /// to have any.
    no_clusters: Option<Owned>,
    generation: u64,
}

impl FoliagePage {
    fn new() -> Self {
        Self {
            placements: Stream::new("foliage arena placements", wgpu::BufferUsages::STORAGE),
            clusters: Stream::new("foliage arena clusters", wgpu::BufferUsages::STORAGE),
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

    pub(crate) fn generation(&self) -> u64 {
        self.generation
    }

    pub(crate) fn bytes(&self) -> u64 {
        self.placements.bytes()
            + self.clusters.bytes()
            + self.no_clusters.as_ref().map_or(0, |b| b.size())
    }

    /// Writes a crown's leaves and groups into their slots and returns where
    /// each start. The groups name their parents from the first of them.
    fn place(
        &mut self,
        gpu: Option<&Gpu>,
        limit: u64,
        (leaves, groups): (Slot, Slot),
        packed: &PackedFoliage,
    ) -> (u32, u32) {
        let (first, new_leaves) = self.placements.place(gpu, limit, leaves, &packed.leaves);
        let (base, new_groups) = self.clusters.place(gpu, limit, groups, &packed.nodes);
        if let Some(gpu) = gpu {
            self.bind(gpu, limit, new_leaves || new_groups);
        }
        (first, base)
    }

    /// Has the card copy a crown `from` the page `old` to where it is `now`.
    fn copy(
        &mut self,
        gpu: &Gpu,
        encoder: &mut wgpu::CommandEncoder,
        limit: u64,
        old: &Self,
        (from, now): (&FoliageSpan, &FoliageSpan),
    ) {
        let run = (
            from.first_placement,
            now.first_placement,
            now.resident_count,
        );
        let leaves = self
            .placements
            .copy((gpu, encoder), limit, &old.placements, run);
        let run = (
            from.clusters.base,
            now.clusters.base,
            now.clusters.node_count(),
        );
        let groups = self
            .clusters
            .copy((gpu, encoder), limit, &old.clusters, run);
        self.bind(gpu, limit, leaves || groups);
    }

    /// Keeps something to bind for the groups, and names the page anew where
    /// one of its buffers is.
    fn bind(&mut self, gpu: &Gpu, limit: u64, mut fresh: bool) {
        if self.clusters.buffer().is_some() {
            fresh |= self.no_clusters.take().is_some();
        } else {
            let (label, usage) = ("foliage arena no clusters", wgpu::BufferUsages::STORAGE);
            let slot = &mut self.no_clusters;
            fresh |= reserve(gpu, slot, label, usage, CLUSTER_NODE_BYTES, limit);
        }
        if fresh {
            self.generation = next_foliage_page_gen();
        }
    }
}

/// Bit flag tagging a detail-pool foliage page key (`DETAIL_PAGE_FLAG | idx`)
/// so `FoliagePassState` and shadow packs distinguish base vs detail pages.
pub(crate) const DETAIL_PAGE_FLAG: u32 = 0x8000_0000;

/// One Hero's crown, leaf by leaf, on the GPU.
#[derive(Default)]
pub(crate) struct DetailFoliagePage {
    placements: Option<Owned>,
    clusters: Option<Owned>,
    generation: u64,
}

impl DetailFoliagePage {
    /// Makes room for `leaves` leaves under `nodes` groups, whose bytes the
    /// caller writes into the buffers after.
    pub(crate) fn reserve(&mut self, gpu: &Gpu, leaves: u64, nodes: u64, limit: u64) {
        if leaves == 0 {
            return;
        }
        let usage = wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST;
        #[cfg(test)]
        let usage = usage | wgpu::BufferUsages::COPY_SRC;
        let mut hold = |slot: &mut Option<Owned>, label, bytes| {
            if reserve(gpu, slot, label, usage, bytes, limit) {
                self.generation = next_foliage_page_gen();
            }
        };
        let bytes = leaves * CROWN_LEAF_BYTES;
        hold(&mut self.placements, "detail foliage placements", bytes);
        // A small crown has no groups, and its binding still one node.
        let bytes = nodes.max(1) * CLUSTER_NODE_BYTES;
        hold(&mut self.clusters, "detail foliage clusters", bytes);
    }

    pub(crate) fn placements_buffer(&self) -> Option<&wgpu::Buffer> {
        self.placements.as_deref()
    }

    pub(crate) fn clusters_buffer(&self) -> Option<&wgpu::Buffer> {
        self.clusters.as_deref()
    }

    pub(crate) fn generation(&self) -> u64 {
        self.generation
    }

    pub(crate) fn bytes(&self) -> u64 {
        self.placements.as_ref().map_or(0, |b| b.size())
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
}

impl FoliageArena {
    pub(crate) fn new(limits: &wgpu::Limits) -> Self {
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
        }
    }

    /// Deduplicates `element` by deterministic content hash and returns its bucket index.
    pub(crate) fn intern_element(&mut self, element: &Element) -> Result<u32> {
        self.intern(element, false)
    }

    /// The same for petals or a fruit's skin, which are drawn as such.
    pub(crate) fn intern_blossom(&mut self, element: &Element) -> Result<u32> {
        self.intern(element, true)
    }

    fn intern(&mut self, element: &Element, blossom: bool) -> Result<u32> {
        let (one, other) = element_hash(element);
        let key = (one ^ u64::from(blossom), other);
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
        let bucket = ElementBucket::from_element(element, blossom)?;
        let id = self.buckets.len() as u32;
        self.buckets.push(bucket);
        self.bucket_map.insert(key, id);
        Ok(id)
    }

    /// Packs a tree's crown into a page and its element into a bucket.
    #[cfg(test)]
    pub(crate) fn push_foliage(
        &mut self,
        gpu: Option<&Gpu>,
        foliage: &mesh::Foliage,
    ) -> Result<FoliageSpan> {
        let bucket = self.intern_element(&foliage.element)?;
        self.push_packed(
            gpu,
            bucket,
            &PackedFoliage::of(foliage, &Groups::of(foliage, false)?, false, &[]),
        )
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

    /// Places packed foliage of `bucket` in the tightest holes a replaced
    /// tree left, else at the end of a page with room, else on a new page.
    pub(crate) fn push_packed(
        &mut self,
        gpu: Option<&Gpu>,
        bucket: u32,
        packed: &PackedFoliage,
    ) -> Result<FoliageSpan> {
        let bytes = (packed.leaves.len() as u64)
            .checked_mul(CROWN_LEAF_BYTES)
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
            max_leaf_scale: packed.max_leaf_scale,
            worth: packed.worth,
            clusters: packed.clusters,
        };
        if !packed.leaves.is_empty() {
            let (page, l, c) = self.room(packed.leaves.len(), packed.nodes.len());
            span.page = page as u32;
            (span.first_placement, span.clusters.base) =
                self.pages[page].place(gpu, self.hard_limit, (l, c), packed);
        }
        Ok(span)
    }

    /// The page and slots a crown's leaves and groups go to.
    fn room(&mut self, leaves: usize, nodes: usize) -> (usize, Slot, Slot) {
        let cap = (
            (self.page_cap / CROWN_LEAF_BYTES).min(u64::from(u32::MAX / 3)),
            (self.page_cap / CLUSTER_NODE_BYTES).min(u64::from(u32::MAX)),
        );
        let pages = self.pages.iter().map(|p| (&p.placements, &p.clusters));
        fit(pages, (leaves, nodes), cap).unwrap_or_else(|| {
            self.pages.push(FoliagePage::new());
            (self.pages.len() - 1, Slot::End, Slot::End)
        })
    }

    /// Returns a replaced tree's foliage to its page for the next tree to reuse.
    pub(crate) fn release(&mut self, span: FoliageSpan) {
        if span.resident_count == 0 {
            return;
        }
        let page = &mut self.pages[span.page as usize];
        let range = span.first_placement..span.first_placement + span.resident_count;
        page.placements.release(range);
        let base = span.clusters.base;
        page.clusters
            .release(base..base + span.clusters.node_count());
    }

    /// Bytes held by holes: packed once, no longer referenced by a tree.
    pub(crate) fn spare_bytes(&self) -> u64 {
        self.pages
            .iter()
            .map(|p| {
                p.placements.spare() * CROWN_LEAF_BYTES + p.clusters.spare() * CLUSTER_NODE_BYTES
            })
            .sum()
    }

    /// Moves `spans` to where a fresh forest would place them, one after the
    /// other, and lets the rest go.
    pub(crate) fn compact<'a>(
        &mut self,
        gpu: Option<&Gpu>,
        spans: impl Iterator<Item = &'a mut FoliageSpan>,
    ) {
        let old = std::mem::take(&mut self.pages);
        let mut moves = Vec::new();
        for span in spans.filter(|span| span.resident_count > 0) {
            let from = *span;
            let leaves = from.resident_count as usize;
            let nodes = from.clusters.node_count() as usize;
            let (page, l, c) = self.room(leaves, nodes);
            span.page = page as u32;
            span.first_placement = self.pages[page].placements.seat(l, leaves);
            span.clusters.base = self.pages[page].clusters.seat(c, nodes);
            moves.push((from, *span));
        }
        let Some(gpu) = gpu else { return };
        let limit = self.hard_limit;
        let page = |span: &FoliageSpan| span.page;
        settle(gpu, old, &moves, page, |encoder, old, from, to| {
            self.pages[to.page as usize].copy(gpu, encoder, limit, old, (from, to));
        });
    }

    /// Hands the card the elements it has not seen yet.
    pub(crate) fn sync(&mut self, gpu: &Gpu) {
        for bucket in &mut self.buckets {
            bucket.sync(gpu);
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

/// How many blades one leaf of `element` bears.
fn blades(element: &Element) -> f32 {
    element.anatomy.as_ref().map_or(1., |a| a.blades)
}

/// The least width a group of a crown counts for: three times its leaves' mean
/// length, by how far they divide. A group is a plain leaf: where it stands for
/// divided ones it loses their blades over their whole length. And they stand
/// in rows, which turn into wedges with gaps between where a group takes over
/// before a leaf is about a pixel broad. At twice the length it does.
fn divided_width(element: &Element, instances: &Instances) -> f32 {
    const LENGTHS: f32 = 3.;
    let divides = (blades(element) - 1.).min(1.);
    let sizes = instances.leaves.iter();
    let sum: f32 = sizes.map(|l| f16_abs((l[2] >> 16) as u16)).sum();
    let length = element.positions.iter().fold(0., |l: f64, p| p.y.max(l)) as f32;
    LENGTHS * divides * length * sum / instances.leaves.len().max(1) as f32
}

/// How many common leaves of 25 cm² one leaf of a crown hides as much as, on
/// the mean, where it divides: from 1 to the blades it bears. Any other leaf
/// counts as one.
fn worth(element: &Element, instances: &Instances) -> f32 {
    const COMMON: f32 = 0.0025;
    let sizes = instances.leaves.iter();
    let squares = sizes.map(|l| f16_abs((l[2] >> 16) as u16).powi(2));
    let mean = squares.sum::<f32>() / instances.leaves.len().max(1) as f32;
    let most = blades(element).max(1.);
    (area(element) as f32 * mean / COMMON).clamp(1., most)
}

/// How many placements of `element` make the leaf area of one shoot, 75 cm²:
/// from one, where a leaf is that large, to five.
fn leaves_a_shoot(element: &Element) -> f32 {
    const SHOOT: f64 = 0.0075;
    (SHOOT / area(element).max(1e-9)).round().clamp(1., 5.) as f32
}

/// The area of the leaf's sheet at its own size, in square metres.
fn area(element: &Element) -> f64 {
    let corners = |t: &[u32; 3]| t.map(|i| element.positions[i as usize]);
    let sheet = |[a, b, c]: [telperion_core::math::Vec3; 3]| 0.5 * (b - a).cross(c - a).length();
    let triangles = element.indices.as_chunks::<3>().0.iter();
    triangles.map(corners).map(sheet).sum()
}

/// The levels a bucket draws an element at and the indices they share: its
/// own, and before them its blades as quads where that is coarser still.
fn drawn_levels(element: &Element) -> Result<(Vec<BucketLevel>, Vec<u32>)> {
    if element.levels.is_empty() || element.level_indices.is_empty() {
        let whole = BucketLevel {
            indices: 0..element.indices.len() as u32,
            deviation: 0.0,
        };
        return Ok((vec![whole], element.indices.clone()));
    }
    let most = crate::select::MAX_LEVELS;
    if element.levels.len() > most {
        return Err(RenderError::TooManyLevels {
            levels: element.levels.len(),
            limit: most,
        });
    }
    let level = |l: &telperion_core::foliage::Level| BucketLevel {
        indices: l.indices.clone(),
        deviation: l.deviation as f32,
    };
    let mut levels: Vec<_> = element.levels.iter().map(level).collect();
    let mut indices = element.level_indices.clone();
    if element.section_roundness < 0.5 && levels.len() < most && !element.positions.is_empty() {
        let positions = foliage::positions(element);
        let coords = crate::buffer::attributes(&element.coords, element.positions.len() * 2);
        let leaves = leaves_a_shoot(element);
        if let Some((quads, deviation)) =
            build_blade_quad_level(&positions, &coords, &levels[0], &indices, leaves)
        {
            let start = indices.len() as u32;
            indices.extend(quads);
            levels.insert(
                0,
                BucketLevel {
                    indices: start..indices.len() as u32,
                    deviation,
                },
            );
        }
    }
    Ok((levels, indices))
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
        mix(u64::from(a.blades.to_bits()));
    }
    (h1, h2)
}

#[cfg(test)]
mod tests {
    use super::*;
    use telperion_core::{foliage::ElementParams, math::Vec3, pipeline::executor};

    fn make_foliage(element: Element, count: usize) -> mesh::Foliage {
        let mut instances = Instances::new(Reference::spanning(
            Vec3::new(-2.0, 0.0, -2.0),
            Vec3::new(2.0, 4.0, 2.0),
        ));
        // Strewn evenly through the box (the R3 sequence).
        for i in 1..=count {
            let at = [0.8191725, 0.6710436, 0.5497005].map(|step: f64| (i as f64 * step).fract());
            let [x, y, z] = [at[0] - 0.5, 2.0 * at[1], at[2] - 0.5].map(|v| v as f32);
            instances.push(&[
                1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, x, y, z, 1.0,
            ]);
        }
        mesh::Foliage { element, instances }
    }

    #[test]
    fn a_leaf_too_large_for_its_pixels_to_look_up_is_refused_by_name() {
        let element = executor::element(ElementParams::default()).expect("an element");
        let bytes = (element.positions.len() * 52) as u64;
        let arena = |limit| {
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
            max_buffer_size: 72_000,
            max_storage_buffer_binding_size: 72_000,
            ..wgpu::Limits::default()
        };
        let mut arena = FoliageArena::new(&limits);
        let small = arena.push_foliage(None, &make_foliage(e1, 500)).unwrap();
        assert_eq!(
            (small.bucket, small.resident_count, small.total_count),
            (0, 500, 500)
        );

        let large = arena.push_foliage(None, &make_foliage(e2, 10_000)).unwrap();
        assert_eq!((large.bucket, large.total_count), (0, 10_000));
        assert!((2_000..=3_000).contains(&large.resident_count));
        assert_eq!((large.page, large.first_placement), (0, 500));

        // The first page has no 72,000 B left for the next tree's 3,000 or more.
        let other = arena
            .push_foliage(None, &make_foliage(e3.clone(), 12_000))
            .unwrap();
        assert_eq!((other.bucket, other.page, other.first_placement), (1, 1, 0));
        assert_eq!(arena.buckets().len(), 2);
        assert_eq!(arena.pages().len(), 2);

        let err = arena
            .push_foliage(None, &make_foliage(e3, 30_000))
            .expect_err("some 9_000 groups * 20 B > 72_000 B");
        assert!(matches!(
            err,
            RenderError::Oversize {
                buffer: "foliage arena placements",
                ..
            }
        ));
    }

    #[test]
    fn a_crown_is_stored_in_groups_only_where_that_saves_leaves() {
        let element = executor::element(ElementParams::default()).expect("element");
        let pack = |count, whole| {
            let crown = make_foliage(element.clone(), count);
            PackedFoliage::of(&crown, &Groups::of(&crown, false).unwrap(), whole, &[])
        };
        let small = pack(1_000, false);
        assert_eq!((small.leaves.len(), small.total_count), (1_000, 1_000));
        let large = pack(10_000, false);
        assert!((2_000..=3_000).contains(&large.leaves.len()));
        assert_eq!(large.total_count, 10_000);
        // The Hero's page holds every leaf, below the very groups the other
        // begins with.
        let hero = pack(10_000, true);
        assert_eq!((hero.leaves.len(), hero.total_count), (10_000, 10_000));
        assert_eq!(hero.clusters.counts[0] as usize, large.leaves.len());
        assert_eq!(hero.clusters.counts[1], large.clusters.counts[0]);
        assert_eq!(hero.clusters.size * 2.0, large.clusters.size);

        // A crown grown thinner is still counted in full.
        let mut thin = make_foliage(element.clone(), 2_800);
        thin.instances.source_prefix = 0.28;
        let thin = PackedFoliage::of(&thin, &Groups::of(&thin, false).unwrap(), false, &[]);
        assert_eq!((thin.leaves.len(), thin.total_count), (2_800, 10_000));
    }

    #[test]
    fn a_leaf_that_divides_is_kept_and_counts_by_its_area() {
        let whole = executor::element(ElementParams::default()).expect("element");
        let pack = |blades: f32, square_metres: f64| {
            let mut element = whole.clone();
            element.anatomy.as_mut().unwrap().blades = blades;
            let by = (square_metres / area(&whole)).sqrt();
            element.positions.iter_mut().for_each(|p| *p = *p * by);
            let crown = make_foliage(element, 10_000);
            PackedFoliage::of(&crown, &Groups::of(&crown, false).unwrap(), false, &[])
        };
        // Ten common leaves' area: undivided one leaf, and else no more than
        // it has blades.
        for (blades, worth) in [(1.0, 1.0), (4.0, 4.0), (50.0, 10.0)] {
            let packed = pack(blades, 0.025);
            assert!((packed.worth - worth).abs() < 0.01, "{}", packed.worth);
            assert_eq!(packed.leaves.len() == 10_000, blades > 1.0);
        }
        assert_eq!(pack(50.0, 0.001).worth, 1.0);
        // Its groups open where its own length shows, not where the space
        // between two leaves does.
        assert!(pack(50.0, 0.025).clusters.size > pack(1.0, 0.025).clusters.size);
    }

    #[test]
    fn bucket_caches_element_band_shares() {
        let element = executor::element(ElementParams::default()).expect("element");
        let limits = wgpu::Limits::default();
        let mut arena = FoliageArena::new(&limits);
        let b0 = arena.intern_element(&element).unwrap();
        let b1 = arena.intern_element(&element).unwrap();
        assert_eq!(b0, b1);
        let bucket = arena.bucket(b0).expect("interned bucket");
        assert_eq!(bucket.band_shares, BandShares::of(&element));
        assert_eq!(bucket.levels.len(), element.levels.len().max(1));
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
            let mut bare = elem.clone();
            bare.anatomy = None;
            for (tag, cur_elem) in [("with-anatomy", elem), ("without-anatomy", &bare)] {
                let bucket = ElementBucket::from_element(cur_elem, false).expect("element bucket");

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
                        let uv = [0, 1].map(|k| {
                            let own = staging.coords[v * foliage::COORD_FLOATS + k];
                            let slid = [4.0 * mt.pos[3], mt.nrm[3]][k];
                            (f64::from(own + slid) * 100_000.0).round() as i64
                        });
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
