//! Shared paged GPU arenas for non-Hero forest wood and foliage.
//!
//! Packs unique seeded trees' static coarse wood (`WoodArena`) and stratified
//! resident foliage prefixes (`FoliageArena`) into shared GPU buffers paged
//! cleanly under device buffer/storage binding limits with zero artificial
//! tree or leaf limits.

mod cluster;
mod foliage;
mod morph;
mod stream;
pub(crate) use cluster::{
    ClusterNodeGpu, ClusterSpan, CrownLeaf, CLUSTER_LEVELS, CLUSTER_NODE_BYTES,
    CLUSTER_SPLIT_HI_PX, CLUSTER_SPLIT_LO_PX, CROWN_LEAF_BYTES, NO_PARENT_CLUSTER,
};
pub(crate) use foliage::{
    element_hash, f16_abs, BucketLevel, DetailFoliagePage, ElementBucket, FoliageArena,
    FoliageSpan, Groups, PackedFoliage, DETAIL_PAGE_FLAG, RESIDENT_SHARE,
};
pub(crate) use morph::{
    build_morph_bundle, handed_over, MorphTarget, GEOMORPH_HI_PX, GEOMORPH_LO_PX,
};
pub(in crate::forest) use stream::{by_page, settle};
pub(crate) use stream::{fit, Slot, Stream};

use telperion_core::surface::{CoarseWood, Curve, CurveRun};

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

/// One forest wood vertex as the GPU reads it; word 9 is the tree it belongs to.
pub(crate) type WoodVertex = [u32; VERTEX_WORDS];

/// One paged slice of static coarse wood vertices and source indices.
pub(crate) struct WoodPage {
    pub(crate) vertices: Stream<WoodVertex>,
    pub(crate) indices: Stream<u32>,
}

impl WoodPage {
    fn new() -> Self {
        Self {
            vertices: Stream::new("wood arena vertices", wgpu::BufferUsages::VERTEX),
            indices: Stream::new("wood arena indices", wgpu::BufferUsages::INDEX),
        }
    }

    pub(crate) fn vertices_buffer(&self) -> Option<&wgpu::Buffer> {
        self.vertices.buffer()
    }

    pub(crate) fn indices_buffer(&self) -> Option<&wgpu::Buffer> {
        self.indices.buffer()
    }

    pub(crate) fn bytes(&self) -> u64 {
        self.vertices.bytes() + self.indices.bytes()
    }
}

/// A tree's compact static Far (`0.085 m / 0.11 m`) wood as arena vertices
/// and indices, down to `thin` metres where no limb reaches `0.085 m`. The tree id
/// is written when the arena places it.
pub(crate) fn pack_far_wood(
    curve: &Curve,
    thin: f64,
    run_to_limb: &[u32],
) -> Result<(Vec<WoodVertex>, Vec<u32>, f64)> {
    if curve.clusters.is_empty() {
        return Ok((Vec::new(), Vec::new(), thin));
    }
    let mut least = WOOD_FAR_MIN_RADIUS;
    let mut coarse = curve.coarse_prefix(WOOD_FAR_MIN_RADIUS, WOOD_FAR_ERROR_M)?;
    if coarse.mesh.radii.is_empty() || coarse.mesh.indices.is_empty() {
        least = thin;
        coarse = curve.coarse_prefix(thin, WOOD_FAR_ERROR_M)?;
    }
    let vertices = wood_vertices(&coarse, &curve.runs, run_to_limb);
    Ok((vertices, coarse.mesh.indices, least))
}

/// `collar.wgsl`'s: a share of 127 in the low bits of a normal's component.
pub(crate) fn pack_low(x: f32, share: u32) -> u32 {
    let safe = if x < 0.0 {
        x.min(-0.000_976_562_5)
    } else {
        x.max(0.000_976_562_5)
    };
    safe.to_bits() & !127 | share
}

/// The radius wood carries to its bark, as `dead_wood` in `collar.wgsl` packs
/// it: a dead run's times 2^24, by which its bark is never read as young.
pub(crate) fn bark_radius(radius: f32, dead: bool) -> u32 {
    match dead {
        true => (radius.max(1e-4) * 16_777_216.0).to_bits(),
        false => radius.to_bits(),
    }
}

fn wood_vertices(coarse: &CoarseWood, runs: &[CurveRun], run_to_limb: &[u32]) -> Vec<WoodVertex> {
    let mesh = &coarse.mesh;
    let run = |i: usize| coarse.vertex_runs[i] as usize;
    let dead = |i: usize| runs.get(run(i)).is_some_and(|r| r.dead);
    (0..mesh.radii.len())
        .map(|i| {
            let p = &mesh.positions[i * 3..i * 3 + 3];
            let n = &mesh.normals[i * 3..i * 3 + 3];
            let c = &mesh.coords[i * 2..i * 2 + 2];
            let sky_u8 = u32::from(mesh.sky_visibility.get(i).copied().unwrap_or(255));
            [
                p[0].to_bits(),
                p[1].to_bits(),
                p[2].to_bits(),
                n[0].to_bits(),
                // Rings too few to carry the bark's relief: held still.
                pack_low(n[1], 127),
                pack_low(n[2], 0),
                c[0].to_bits(),
                c[1].to_bits(),
                bark_radius(mesh.radii[i], dead(i)),
                0,
                (sky_u8 << 16) | run_to_limb.get(run(i)).copied().unwrap_or(0),
            ]
        })
        .collect()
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
        let index_hard_limit = vertex_hard_limit;
        Self {
            pages: Vec::new(),
            vertex_page_cap: DEFAULT_PAGE_BYTES.min(vertex_hard_limit),
            index_page_cap: DEFAULT_PAGE_BYTES.min(index_hard_limit),
            vertex_hard_limit,
            index_hard_limit,
        }
    }

    /// Packs `coarse` for `tree_id` into the arena.
    #[cfg(test)]
    pub(crate) fn push_coarse(
        &mut self,
        gpu: Option<&Gpu>,
        tree_id: u32,
        coarse: &CoarseWood,
    ) -> Result<Option<WoodSpan>> {
        let mut vertices = wood_vertices(coarse, &[], &[]);
        self.push_packed(gpu, tree_id, &mut vertices, &coarse.mesh.indices)
    }

    /// Places packed wood for `tree_id` in the tightest hole a replaced tree
    /// left, else at the end of a page with room, else on a new page. The tree
    /// is named in each of its vertices.
    pub(crate) fn push_packed(
        &mut self,
        gpu: Option<&Gpu>,
        tree_id: u32,
        vertices: &mut [WoodVertex],
        indices: &[u32],
    ) -> Result<Option<WoodSpan>> {
        let v_count = vertices.len();
        let i_count = indices.len();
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
        vertices.iter_mut().for_each(|vertex| vertex[9] = tree_id);
        let (page, v, i) = self.room(v_count, i_count);
        let (max_v, max_i) = (self.vertex_page_cap, self.index_page_cap);
        let target = &mut self.pages[page];
        // Indices are relative to base_vertex, so they move unchanged.
        Ok(Some(WoodSpan {
            page: page as u32,
            base_vertex: target.vertices.place(gpu, max_v, v, vertices).0,
            vertex_count: v_count as u32,
            first_index: target.indices.place(gpu, max_i, i, indices).0,
            index_count: i_count as u32,
        }))
    }

    /// The page and slots a tree's vertices and indices go to.
    fn room(&mut self, vertices: usize, indices: usize) -> (usize, Slot, Slot) {
        let cap = (
            (self.vertex_page_cap / VERTEX_BYTES).min(u64::from(u32::MAX)),
            (self.index_page_cap / INDEX_BYTES).min(u64::from(u32::MAX)),
        );
        let pages = self.pages.iter().map(|p| (&p.vertices, &p.indices));
        fit(pages, (vertices, indices), cap).unwrap_or_else(|| {
            self.pages.push(WoodPage::new());
            (self.pages.len() - 1, Slot::End, Slot::End)
        })
    }

    /// Returns a replaced tree's wood to its page for the next tree to reuse.
    pub(crate) fn release(&mut self, span: WoodSpan) {
        let page = &mut self.pages[span.page as usize];
        page.vertices
            .release(span.base_vertex..span.base_vertex + span.vertex_count);
        page.indices
            .release(span.first_index..span.first_index + span.index_count);
    }

    /// Bytes held by holes: packed once, no longer referenced by a tree.
    pub(crate) fn spare_bytes(&self) -> u64 {
        self.pages
            .iter()
            .map(|p| p.vertices.spare() * VERTEX_BYTES + p.indices.spare() * INDEX_BYTES)
            .sum()
    }

    /// Whether the card holds more than a page for it, and more than half of
    /// that for no tree: holes, or room at a page's end. A repack leaves none,
    /// and a buffer that grows adds a quarter at most.
    pub(crate) fn is_mostly_spare(&self) -> bool {
        let taken =
            |p: &WoodPage| p.vertices.taken() * VERTEX_BYTES + p.indices.taken() * INDEX_BYTES;
        let held = self.bytes();
        held > self.vertex_page_cap && self.pages.iter().map(taken).sum::<u64>() * 2 < held
    }

    /// Moves `spans` close together, one after the other, and lets the rest
    /// go (`by_page`).
    pub(crate) fn compact<'a>(
        &mut self,
        gpu: Option<&Gpu>,
        spans: impl Iterator<Item = &'a mut WoodSpan>,
    ) {
        let old = std::mem::take(&mut self.pages);
        let mut moves = Vec::new();
        for span in by_page(spans, |span| span.page) {
            let from = *span;
            let (page, v, i) = self.room(from.vertex_count as usize, from.index_count as usize);
            let target = &mut self.pages[page];
            span.page = page as u32;
            span.base_vertex = target.vertices.seat(v, from.vertex_count as usize);
            span.first_index = target.indices.seat(i, from.index_count as usize);
            moves.push((from, *span));
        }
        let Some(gpu) = gpu else { return };
        let (max_v, max_i) = (self.vertex_page_cap, self.index_page_cap);
        let page = |span: &WoodSpan| span.page;
        settle(gpu, old, &moves, page, |encoder, old, from, to| {
            let new = &mut self.pages[to.page as usize];
            let run = (from.base_vertex, to.base_vertex, to.vertex_count);
            new.vertices.copy((gpu, encoder), max_v, &old.vertices, run);
            let run = (from.first_index, to.first_index, to.index_count);
            new.indices.copy((gpu, encoder), max_i, &old.indices, run);
        });
    }

    /// Generates and packs compact static Far wood spans for `tree_id`.
    #[cfg(test)]
    pub(crate) fn push_tree(
        &mut self,
        gpu: Option<&Gpu>,
        tree_id: u32,
        curve: &Curve,
    ) -> Result<Option<WoodSpan>> {
        let (mut vertices, indices, _) = pack_far_wood(curve, 0.0, &[])?;
        self.push_packed(gpu, tree_id, &mut vertices, &indices)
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
/// An arena's is what a page may hold: no tree takes room beyond it.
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

/// Makes `slot` hold a buffer of `needed` bytes or more: a new one, with
/// headroom clamped to `hard_limit`, where the one it has is too small.
/// Returns whether the buffer is new.
pub(in crate::forest) fn reserve(
    gpu: &Gpu,
    slot: &mut Option<Owned>,
    label: &'static str,
    usage: wgpu::BufferUsages,
    needed: u64,
    hard_limit: u64,
) -> bool {
    let needed = needed.max(4);
    if slot.as_ref().is_some_and(|buffer| needed <= buffer.size()) {
        return false;
    }
    *slot = Some(Owned::create(
        gpu,
        &wgpu::BufferDescriptor {
            label: Some(label),
            size: clamped_alloc_size(needed, hard_limit, slot.is_some()),
            usage,
            mapped_at_creation: false,
        },
    ));
    true
}

/// A buffer of `size` bytes into which the card copies `runs` of `old`, each
/// `(from, to, bytes)`. `old` may be let go at once.
pub(in crate::forest) fn enlarged(
    gpu: &Gpu,
    old: &wgpu::Buffer,
    label: &'static str,
    usage: wgpu::BufferUsages,
    size: u64,
    runs: &[(u64, u64, u64)],
) -> Owned {
    let new = Owned::create(
        gpu,
        &wgpu::BufferDescriptor {
            label: Some(label),
            size,
            usage,
            mapped_at_creation: false,
        },
    );
    let mut encoder = gpu.encoder(&Default::default());
    for &(from, to, bytes) in runs.iter().filter(|run| run.2 > 0) {
        encoder.copy_buffer_to_buffer(old, from, &new, to, bytes);
    }
    gpu.submit([encoder.finish()]);
    new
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
                sky_visibility: vec![255; verts],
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
        let gpu = pollster::block_on(Gpu::request(None)).ok();
        let card = gpu.as_ref();
        let mut arena = WoodArena::new(&limits);
        let coarse = synthetic_coarse(120, 40);
        let owners = [0, 2, 1, 2];
        let vertices = wood_vertices(&coarse, &[], &owners);
        for (v, run) in vertices.iter().zip(&coarse.vertex_runs) {
            assert_eq!(v[10], (255 << 16) | owners[*run as usize]);
        }
        let s0 = arena.push_coarse(card, 5, &coarse).unwrap().unwrap();
        let high_id = (1u32 << 20) + 42;
        let s1 = arena.push_coarse(card, high_id, &coarse).unwrap().unwrap();
        assert_eq!((s0.page, s0.base_vertex, s0.first_index), (0, 0, 0));
        assert_eq!((s1.page, s1.base_vertex, s1.first_index), (1, 0, 0));
        assert_eq!(arena.pages().len(), 2);
        if let Some(gpu) = card {
            let owner = |page: u32, v: usize| arena.page(page).unwrap().vertices.read(gpu)[v][9];
            assert_eq!((owner(0, 0), owner(1, 3)), (5, high_id));
        }

        let huge = synthetic_coarse(250, 10);
        let err = arena
            .push_coarse(card, 1, &huge)
            .expect_err("oversize single tree must fail");
        assert!(matches!(
            err,
            RenderError::Oversize {
                buffer: "wood arena vertices",
                ..
            }
        ));
    }

    /// Trees that leave the end of a page leave no hole there, yet the card
    /// still holds their room. It is given back once, and neither a packed page
    /// nor one that has just grown asks for more.
    #[test]
    fn emptied_pages_are_given_back_once() {
        let Ok(gpu) = pollster::block_on(Gpu::request(None)) else {
            return;
        };
        let (card, coarse) = (Some(&gpu), synthetic_coarse(60, 20));
        let mut arena = WoodArena::new(&wgpu::Limits {
            max_buffer_size: 8_000,
            ..wgpu::Limits::default()
        });
        let push = |arena: &mut WoodArena| arena.push_coarse(card, 0, &coarse).unwrap().unwrap();
        // Three trees a page.
        let mut spans: Vec<_> = (0..9).map(|_| push(&mut arena)).collect();
        assert_eq!((arena.pages().len(), arena.is_mostly_spare()), (3, false));
        for gone in spans.drain(4..) {
            arena.release(gone);
        }
        let held = arena.bytes();
        assert_eq!(arena.spare_bytes(), 0, "a hole within a page");
        assert!(arena.is_mostly_spare(), "{held} B for four trees");
        arena.compact(card, spans.iter_mut());
        let needed: u64 = spans.iter().map(|span| span.packed_bytes()).sum();
        assert_eq!(arena.bytes(), needed);
        assert!(!arena.is_mostly_spare(), "packed pages are packed again");
        push(&mut arena);
        assert!(arena.bytes() > needed + spans[0].packed_bytes());
        assert!(!arena.is_mostly_spare(), "a grown page is packed again");
    }

    #[test]
    fn arenas_hand_a_real_oak_to_the_card_and_report_bytes() {
        let Ok(gpu) = pollster::block_on(Gpu::request(None)) else {
            return;
        };
        let mut oak = Preset::OregonWhiteOak.parameters();
        oak.age = 16.0;
        let built = mesh::drawn(&oak).expect("oak drawn");
        let limits = gpu.device.limits();

        let mut wood = WoodArena::new(&limits);
        assert_eq!(wood.bytes(), 0);
        let far = wood.push_tree(Some(&gpu), 0, &built.curve);
        assert!(far.expect("wood pushed").is_some());
        assert!(wood.bytes() > 0);

        let mut foliage = FoliageArena::new(&limits);
        assert_eq!(foliage.bytes(), 0);
        let span = foliage
            .push_foliage(Some(&gpu), &built.foliage)
            .expect("foliage pushed");
        assert!(span.resident_count > 0);
        assert!(foliage.bytes() > 0);
    }
}
