//! Shared paged GPU arenas for non-Hero forest wood and foliage.
//!
//! Packs unique seeded trees' static coarse wood (`WoodArena`) and stratified
//! resident foliage prefixes (`FoliageArena`) into shared GPU buffers paged
//! cleanly under device buffer/storage binding limits with zero artificial
//! tree or leaf limits.

mod cluster;
mod foliage;
mod morph;
pub(crate) use cluster::{
    build_morton_clusters, count_bins_above, estimated_cluster_count, ClusterNodeGpu, ClusterSpan,
    CLUSTER_FANOUT, CLUSTER_NODE_BYTES, CLUSTER_SPLIT_HI_PX, CLUSTER_SPLIT_LO_PX,
};
pub(crate) use foliage::{
    f16_abs, BucketLevel, DetailFoliagePage, ElementBucket, FoliageArena, FoliageSpan,
    DETAIL_PAGE_FLAG,
};
pub(crate) use morph::{build_morph_bundle, MorphTarget, GEOMORPH_HI_PX, GEOMORPH_LO_PX};

use telperion_core::surface::{CoarseWood, Curve};

use crate::{
    buffer::{Owned, Region},
    device::{Gpu, RenderError, Result},
};

/// Floats per forest wood vertex (`44` bytes): position(3), normal(3),
/// along/angle(2), radius(1), tree_id(1), local_limb(1).
pub(crate) const FOREST_WOOD_VERTEX_FLOATS: u64 = 11;

pub(super) const DEFAULT_PAGE_BYTES: u64 = 64 * 1024 * 1024;
const VERTEX_WORDS: usize = FOREST_WOOD_VERTEX_FLOATS as usize;
const VERTEX_BYTES: u64 = FOREST_WOOD_VERTEX_FLOATS * 4;
const INDEX_BYTES: u64 = 4;

/// Cutoff radius and tessellation tolerance (m) for compact static Far wood
/// retained solely for cached shadow maps and planar creek reflections.
pub(crate) const WOOD_FAR_MIN_RADIUS: f64 = 0.085;
pub(crate) const WOOD_FAR_ERROR_M: f64 = 0.11;

/// Location of one tree's coarse wood mesh inside a `WoodArena` page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct WoodSpan {
    pub page: u32,
    pub base_vertex: u32,
    pub vertex_count: u32,
    pub first_index: u32,
    pub index_count: u32,
}

impl WoodSpan {
    pub(crate) fn packed_bytes(self) -> u64 {
        u64::from(self.vertex_count) * VERTEX_BYTES + u64::from(self.index_count) * INDEX_BYTES
    }
}

/// One paged slice of static coarse wood vertices and source indices.
pub(crate) struct WoodPage {
    vertices_cpu: Vec<[u32; VERTEX_WORDS]>,
    indices_cpu: Vec<u32>,
    vertices: Option<Owned>,
    indices: Option<Owned>,
    uploaded_vertices: usize,
    uploaded_indices: usize,
    generation: u64,
}

impl WoodPage {
    fn new() -> Self {
        Self {
            vertices_cpu: Vec::new(),
            indices_cpu: Vec::new(),
            vertices: None,
            indices: None,
            uploaded_vertices: 0,
            uploaded_indices: 0,
            generation: 0,
        }
    }

    pub(crate) fn vertices_buffer(&self) -> Option<&wgpu::Buffer> {
        self.vertices.as_deref()
    }

    pub(crate) fn indices_buffer(&self) -> Option<&wgpu::Buffer> {
        self.indices.as_deref()
    }

    pub(crate) fn bytes(&self) -> u64 {
        self.vertices.as_ref().map_or(0, |b| b.size())
            + self.indices.as_ref().map_or(0, |b| b.size())
    }

    fn sync(&mut self, gpu: &Gpu, max_v: u64, max_i: u64) {
        if self.uploaded_vertices < self.vertices_cpu.len() {
            let changed = sync_slice(
                gpu,
                &mut self.vertices,
                "wood arena vertices",
                wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                bytemuck::cast_slice(&self.vertices_cpu),
                self.uploaded_vertices as u64 * VERTEX_BYTES,
                max_v,
            );
            self.uploaded_vertices = self.vertices_cpu.len();
            self.generation = self.generation.wrapping_add(u64::from(changed));
        }
        if self.uploaded_indices < self.indices_cpu.len() {
            let changed = sync_slice(
                gpu,
                &mut self.indices,
                "wood arena indices",
                wgpu::BufferUsages::STORAGE
                    | wgpu::BufferUsages::INDEX
                    | wgpu::BufferUsages::COPY_DST,
                bytemuck::cast_slice(&self.indices_cpu),
                self.uploaded_indices as u64 * INDEX_BYTES,
                max_i,
            );
            self.uploaded_indices = self.indices_cpu.len();
            self.generation = self.generation.wrapping_add(u64::from(changed));
        }
    }
}

/// Paged static coarse wood arena shared across all trees in a forest.
pub(crate) struct WoodArena {
    pages: Vec<WoodPage>,
    vertex_page_cap: u64,
    index_page_cap: u64,
    vertex_hard_limit: u64,
    index_hard_limit: u64,
}

impl WoodArena {
    pub(crate) fn new(limits: &wgpu::Limits) -> Self {
        let vertex_hard_limit = limits.max_buffer_size & !3;
        let index_hard_limit = limits
            .max_buffer_size
            .min(limits.max_storage_buffer_binding_size)
            & !3;
        Self {
            pages: Vec::new(),
            vertex_page_cap: DEFAULT_PAGE_BYTES.min(vertex_hard_limit),
            index_page_cap: DEFAULT_PAGE_BYTES.min(index_hard_limit),
            vertex_hard_limit,
            index_hard_limit,
        }
    }

    /// Packs `coarse` for `tree_id` into the arena, creating a new page when
    /// the current page would exceed its byte cap.
    pub(crate) fn push_coarse(
        &mut self,
        tree_id: u32,
        coarse: &CoarseWood,
    ) -> Result<Option<WoodSpan>> {
        let mesh = &coarse.mesh;
        let v_count = mesh.radii.len();
        let i_count = mesh.indices.len();
        if v_count == 0 || i_count == 0 {
            return Ok(None);
        }
        let v_bytes = (v_count as u64)
            .checked_mul(VERTEX_BYTES)
            .unwrap_or(u64::MAX);
        if v_count > u32::MAX as usize || v_bytes > self.vertex_hard_limit {
            return Err(RenderError::Oversize {
                buffer: "wood arena vertices",
                bytes: v_bytes,
                limit: self.vertex_hard_limit,
            });
        }
        let i_bytes = (i_count as u64)
            .checked_mul(INDEX_BYTES)
            .unwrap_or(u64::MAX);
        if i_count > u32::MAX as usize || i_bytes > self.index_hard_limit {
            return Err(RenderError::Oversize {
                buffer: "wood arena indices",
                bytes: i_bytes,
                limit: self.index_hard_limit,
            });
        }

        self.make_room(v_count, i_count);
        let page_idx = (self.pages.len() - 1) as u32;
        let page = self.pages.last_mut().unwrap();
        let base_vertex = page.vertices_cpu.len() as u32;
        let first_index = page.indices_cpu.len() as u32;

        page.vertices_cpu.reserve(v_count);
        for i in 0..v_count {
            let p = &mesh.positions[i * 3..i * 3 + 3];
            let n = &mesh.normals[i * 3..i * 3 + 3];
            let c = &mesh.coords[i * 2..i * 2 + 2];
            let r = mesh.radii[i];
            page.vertices_cpu.push([
                p[0].to_bits(),
                p[1].to_bits(),
                p[2].to_bits(),
                n[0].to_bits(),
                n[1].to_bits(),
                n[2].to_bits(),
                c[0].to_bits(),
                c[1].to_bits(),
                r.to_bits(),
                tree_id,
                0,
            ]);
        }
        page.indices_cpu.extend_from_slice(&mesh.indices);

        Ok(Some(WoodSpan {
            page: page_idx,
            base_vertex,
            vertex_count: v_count as u32,
            first_index,
            index_count: i_count as u32,
        }))
    }

    fn make_room(&mut self, v_count: usize, i_count: usize) {
        let needs_new_page = self.pages.last().is_none_or(|p| {
            let next_v = p.vertices_cpu.len() as u64 + v_count as u64;
            let next_i = p.indices_cpu.len() as u64 + i_count as u64;
            !p.vertices_cpu.is_empty()
                && (next_v > u64::from(u32::MAX)
                    || next_i > u64::from(u32::MAX)
                    || next_v.saturating_mul(VERTEX_BYTES) > self.vertex_page_cap
                    || next_i.saturating_mul(INDEX_BYTES) > self.index_page_cap)
        });
        if needs_new_page {
            self.pages.push(WoodPage::new());
        }
    }

    pub(crate) fn compact<'a>(&mut self, spans: impl Iterator<Item = &'a mut WoodSpan>) {
        let old = std::mem::take(&mut self.pages);
        for span in spans {
            let src = &old[span.page as usize];
            let v = span.base_vertex as usize;
            let i = span.first_index as usize;
            let nv = span.vertex_count as usize;
            let ni = span.index_count as usize;
            self.make_room(nv, ni);
            span.page = (self.pages.len() - 1) as u32;
            let dst = self.pages.last_mut().unwrap();
            span.base_vertex = dst.vertices_cpu.len() as u32;
            span.first_index = dst.indices_cpu.len() as u32;
            dst.vertices_cpu
                .extend_from_slice(&src.vertices_cpu[v..v + nv]);
            // Indices are relative to base_vertex.
            dst.indices_cpu
                .extend_from_slice(&src.indices_cpu[i..i + ni]);
        }
    }

    /// Generates and packs compact static Far (`0.085 m / 0.11 m`) wood spans
    /// for `tree_id`, falling back to full radius when no limb reaches `0.085 m`.
    pub(crate) fn push_tree(&mut self, tree_id: u32, curve: &Curve) -> Result<Option<WoodSpan>> {
        if curve.clusters.is_empty() {
            return Ok(None);
        }
        let far_coarse = curve.coarse_prefix(WOOD_FAR_MIN_RADIUS, WOOD_FAR_ERROR_M)?;
        match self.push_coarse(tree_id, &far_coarse)? {
            Some(span) => Ok(Some(span)),
            None => {
                let full = curve.coarse_prefix(0.0, WOOD_FAR_ERROR_M)?;
                self.push_coarse(tree_id, &full)
            }
        }
    }

    pub(crate) fn sync(&mut self, gpu: &Gpu) {
        let (max_v, max_i) = (self.vertex_hard_limit, self.index_hard_limit);
        for page in &mut self.pages {
            page.sync(gpu, max_v, max_i);
        }
    }

    pub(crate) fn pages(&self) -> &[WoodPage] {
        &self.pages
    }
    pub(crate) fn page(&self, page: u32) -> Option<&WoodPage> {
        self.pages.get(page as usize)
    }
    pub(crate) fn bytes(&self) -> u64 {
        self.pages.iter().map(WoodPage::bytes).sum()
    }
    pub(crate) fn clear(&mut self) {
        self.pages.clear();
    }
}

/// Computes an aligned buffer size for `needed` bytes, adding 25% headroom when
/// `with_headroom` is set while strictly clamping to `hard_limit` (aligned down to 4 B).
pub(crate) fn clamped_alloc_size(needed: u64, hard_limit: u64, with_headroom: bool) -> u64 {
    let aligned_needed = needed.max(4).div_ceil(4) * 4;
    let aligned_limit = hard_limit & !3;
    let desired = if with_headroom {
        Region::capacity_for(aligned_needed)
    } else {
        aligned_needed
    };
    desired.min(aligned_limit).max(aligned_needed)
}

/// Uploads `all_bytes` into `slot`, doing an incremental `write_buffer` when the
/// existing GPU buffer has room or reallocating with headroom clamped to `hard_limit`.
/// Returns `true` when the underlying `wgpu::Buffer` was newly allocated.
pub(in crate::forest) fn sync_slice(
    gpu: &Gpu,
    slot: &mut Option<Owned>,
    label: &'static str,
    usage: wgpu::BufferUsages,
    all_bytes: &[u8],
    uploaded_bytes: u64,
    hard_limit: u64,
) -> bool {
    let needed = (all_bytes.len() as u64).max(4);
    if let Some(buf) = slot.as_ref() {
        if needed <= buf.size() {
            let start = uploaded_bytes as usize;
            if start < all_bytes.len() {
                gpu.queue
                    .write_buffer(buf, uploaded_bytes, &all_bytes[start..]);
            }
            return false;
        }
    }
    let alloc = clamped_alloc_size(needed, hard_limit, slot.is_some());
    let buf = Owned::create(
        gpu,
        &wgpu::BufferDescriptor {
            label: Some(label),
            size: alloc,
            usage,
            mapped_at_creation: false,
        },
    );
    if !all_bytes.is_empty() {
        gpu.queue.write_buffer(&buf, 0, all_bytes);
    }
    *slot = Some(buf);
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use telperion_core::{mesh, presets::Preset, surface::Tessellation};

    fn synthetic_coarse(verts: usize, tris: usize) -> CoarseWood {
        CoarseWood {
            mesh: Tessellation {
                positions: vec![0.0; verts * 3],
                normals: vec![0.0; verts * 3],
                coords: vec![0.0; verts * 2],
                radii: vec![0.1; verts],
                indices: (0..tris as u32 * 3).map(|i| i % verts as u32).collect(),
                ribbons: Vec::new(),
                rings: 0,
                scale: 1.0,
            },
            vertex_runs: (0..verts as u32).map(|i| i % 4).collect(),
        }
    }

    #[test]
    fn wood_arena_packs_tree_id_pages_and_refuses_oversize() {
        let limits = wgpu::Limits {
            max_buffer_size: 8_000,
            max_storage_buffer_binding_size: 8_000,
            ..wgpu::Limits::default()
        };
        let mut arena = WoodArena::new(&limits);
        let coarse = synthetic_coarse(120, 40);
        let s0 = arena.push_coarse(5, &coarse).unwrap().unwrap();
        let high_id = (1u32 << 20) + 42;
        let s1 = arena.push_coarse(high_id, &coarse).unwrap().unwrap();
        assert_eq!((s0.page, s0.base_vertex, s0.first_index), (0, 0, 0));
        assert_eq!((s1.page, s1.base_vertex, s1.first_index), (1, 0, 0));
        assert_eq!(arena.pages().len(), 2);
        assert_eq!(arena.page(0).unwrap().vertices_cpu[0][9], 5);
        assert_eq!(arena.page(1).unwrap().vertices_cpu[3][9], high_id);

        let huge = synthetic_coarse(250, 10);
        let err = arena
            .push_coarse(1, &huge)
            .expect_err("oversize single tree must fail");
        assert!(matches!(
            err,
            RenderError::Oversize {
                buffer: "wood arena vertices",
                ..
            }
        ));
    }

    #[test]
    fn arenas_sync_real_oak_to_gpu_and_report_bytes() {
        let Ok(gpu) = pollster::block_on(Gpu::request(None)) else {
            return;
        };
        let mut oak = Preset::OregonWhiteOak.parameters();
        oak.age = 16.0;
        let built = mesh::drawn(&oak).expect("oak drawn");
        let limits = gpu.device.limits();

        let mut wood = WoodArena::new(&limits);
        let far = wood.push_tree(0, &built.curve).expect("wood pushed");
        assert!(far.is_some());
        assert_eq!(wood.bytes(), 0);
        wood.sync(&gpu);
        assert!(wood.bytes() > 0);

        let mut foliage = FoliageArena::new(&limits);
        let span = foliage
            .push_foliage(&built.foliage)
            .expect("foliage pushed");
        assert!(span.resident_count > 0);
        assert_eq!(foliage.bytes(), 0);
        foliage.sync(&gpu);
        assert!(foliage.bytes() > 0);
    }
}
