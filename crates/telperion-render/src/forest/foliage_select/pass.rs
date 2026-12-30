//! Per-pass GPU foliage selection state (`FoliagePassState`) and scratch
//! buffers reused across steady, fading, and planar-mirror passes.

use std::collections::BTreeMap;

use super::{
    check_demand_limit,
    feedback::{FoliageFeedback, CURSOR_BYTES},
    frame_config, max_reachable_level,
    pipeline::FoliageSelectPipelines,
    slot::{
        FoliageSelectJob, FoliageSelectSlot, JOB_FLAG_FINEST, JOB_LEAVES_SHIFT, JOB_LEAVES_STEPS,
        PACKED_LEAF_BYTES, RECORD_BYTES,
    },
};
use crate::{
    buffer::{self, Held, Owned},
    device::{Gpu, Result},
    forest::{
        arena::{
            FoliageArena, FoliageSpan, CLUSTER_LEVELS, CLUSTER_SPLIT_HI_PX, CLUSTER_SPLIT_LO_PX,
            DETAIL_PAGE_FLAG, NO_PARENT_CLUSTER, RESIDENT_SHARE,
        },
        batch::ForestBatch,
        gpu_table::{ForestGpuTable, ForestTreeGpu},
        hero_pool::HeroPool,
        tree::{blossom_scales, ForestTree},
        TierPolicy,
    },
    select::{slot_alignment, MAX_LEVELS},
    Camera,
};
use telperion_core::foliage::Reference;

/// How the share of its leaves a far crown keeps enters the width of its
/// groups: as a power of it, by which the groups grow. Leaves over a square
/// would ask for the root; a crown is deep, and hides most of its own.
pub(super) const THINNED_TO_WIDTH: f32 = 0.25;

/// The leaves, or flowers, of a crown up to which it is drawn as finely as at a detail
/// factor of 1, and from which it is drawn as coarsely as the factor says.
const FEW_LEAVES: [f32; 2] = [2_000.0, 20_000.0];

/// The leaves a pass can hold records of before it knows how many it draws.
const FIRST_RECORDS: u64 = 1 << 16;
/// What the records may take of the card, some 1.4 million leaves: the leaves
/// past it are worked out where they are drawn.
const RECORDS_TOTAL: u64 = 95_000_000;

/// Compute scratch buffers owned by a pass state (`leaf_meta` and per-group
/// level counts) so concurrent passes never destroy each other's bound scratch.
pub(crate) struct FoliageScratch {
    meta: Option<Held>,
    groups: Option<Held>,
    gen: u64,
}

impl FoliageScratch {
    pub(crate) fn new() -> Self {
        Self {
            meta: None,
            groups: None,
            gen: 0,
        }
    }

    pub(crate) fn reserve(
        &mut self,
        gpu: &Gpu,
        max_candidates: u32,
        max_levels: u32,
        hard_limit: u64,
    ) -> Result<(&wgpu::Buffer, &wgpu::Buffer, u64)> {
        let cand = u64::from(max_candidates.max(1));
        let groups = u64::from(max_candidates.div_ceil(256).max(1));
        let levels = u64::from(max_levels.clamp(1, MAX_LEVELS as u32));
        let prev_m = self.meta.as_ref().map(|h| h.region().capacity());
        let prev_g = self.groups.as_ref().map(|h| h.region().capacity());
        buffer::reserve_clamped(
            gpu,
            &mut self.meta,
            "forest foliage select meta",
            wgpu::BufferUsages::STORAGE,
            cand * 4,
            hard_limit,
        )?;
        buffer::reserve_clamped(
            gpu,
            &mut self.groups,
            "forest foliage select groups",
            wgpu::BufferUsages::STORAGE,
            groups * levels * 4,
            hard_limit,
        )?;
        if self.meta.as_ref().map(|h| h.region().capacity()) != prev_m
            || self.groups.as_ref().map(|h| h.region().capacity()) != prev_g
        {
            self.gen = self.gen.wrapping_add(1);
        }
        Ok((
            self.meta.as_ref().unwrap().buffer(),
            self.groups.as_ref().unwrap().buffer(),
            self.gen,
        ))
    }

    pub(crate) fn clear(&mut self) {
        self.meta = None;
        self.groups = None;
        self.gen = self.gen.wrapping_add(1);
    }

    pub(crate) fn bytes(&self) -> u64 {
        self.meta.as_ref().map_or(0, |h| h.buffer().size())
            + self.groups.as_ref().map_or(0, |h| h.buffer().size())
    }
}

/// One slot's jobs, how many candidates they hold and the finest level of the
/// element any of them can need.
type SlotJobs = (Vec<FoliageSelectJob>, u32, u32);

/// A broad sheet can lose subdivisions before its neighbours merge.
/// Keep the ordinary thresholds on disjoint levels: a whole spray changing
/// to its envelope can otherwise turn a slender branch into a bar.
fn widths([thinned, share]: [f32; 2], simple: bool) -> [f32; 3] {
    let far = if simple { 1. - share } else { 0. };
    [thinned, share / (1. + 1.6 * far), share / (1. + 3.5 * far)]
}

#[cfg(test)]
#[test]
fn woodland_keeps_the_near_blade_and_disjoint_sprays() {
    assert_eq!(widths([0.7, 1.], true), [0.7, 1., 1.]);
    assert_eq!(widths([0.7, 0.5], false), [0.7, 0.5, 0.5]);
    let mut last = [0.; 3];
    for i in 0..=100 {
        let now = widths([0.7, 0.5 + i as f32 * 0.005], true);
        assert!(now[1] > last[1] && now[2] > last[2] && now[2] <= now[1]);
        last = now;
    }
}

/// Adds the levels of one tree's page that a view can draw, the widest
/// groups first and none finer than `floor`, and returns the most of its
/// nodes that can be drawn at once. The groups of a level nest in the next
/// and one level covers the crown, so that is the count of the finest.
/// The leaves come out of their groups only as far as `leaves`. `thinned`,
/// `group` and `share` scale the prefix, group and leaf widths respectively.
fn push_levels(
    entry: &mut SlotJobs,
    tree_id: u32,
    span: &FoliageSpan,
    floor: usize,
    leaves: f32,
    scale: f32,
    [thinned, group, share]: [f32; 3],
    (max_pixels, allow_projected): (f32, bool),
) -> u32 {
    let clusters = &span.clusters;
    let top = (1..=CLUSTER_LEVELS)
        .rev()
        .find(|&l| clusters.counts[l - 1] > 0)
        .unwrap_or(0);
    let floor = floor.min(top);
    let prefix_mod = (thinned.clamp(0.0, 1.0) * 65535.0).round() as u32;
    let leaves = (leaves.clamp(0.0, 1.0) * JOB_LEAVES_STEPS).round() as u32;
    let mut drawn = 0;
    for level in (floor..=top).rev() {
        let size = clusters.size * 0.5 * (1 << level) as f32 * group;
        // The shader clamps a group below those it lies in; a level is reached
        // only where the groups above it can split.
        let split =
            allow_projected || 2.0 * size * max_pixels * thinned > CLUSTER_SPLIT_LO_PX * 0.9;
        if level < top && !split {
            break;
        }
        let (node_base, count) = match level {
            0 => (span.first_placement, span.resident_count),
            _ => clusters.level(level),
        };
        entry.0.push(FoliageSelectJob {
            node_base,
            out_offset: entry.1,
            count,
            tree_id,
            parent_base: match top {
                0 => NO_PARENT_CLUSTER,
                _ => clusters.base,
            },
            size,
            level_flags: level as u32
                | u32::from(level == floor) * JOB_FLAG_FINEST
                | leaves << JOB_LEAVES_SHIFT
                | prefix_mod << 16,
            comp_scale_bits: scale.to_bits(),
            share,
        });
        entry.1 = entry.1.saturating_add(count);
        drawn = count;
    }
    drawn
}

/// The pages tree `i` is drawn from: which, how far its leaves come out of
/// their groups, and how large it is drawn. `metre` is how many pixels a metre
/// of it takes. Where the pages hold the same crown one of them draws it all:
/// each group opens in its place as the tree's detail glides in. Two crowns
/// that differ give way to each other by scale (`crown_scales`).
pub(crate) fn drawn_pages(
    i: usize,
    tree: &ForestTree,
    hero_pool: &HeroPool,
    row: &ForestTreeGpu,
    metre: f32,
    factor: (&TierPolicy, f32),
) -> [(usize, Option<(FoliageSpan, Reference)>, f32, f32); 2] {
    let near = hero_pool.detail_foliage_span(i);
    let far_alone = [(i, None, 1.0, 1.0), (i, near, 1.0, 0.0)];
    let given_way = [row.base_min_scale[3], row.base_ext_scale[3]];
    let given_way = [(i, None, 1.0, given_way[0]), (i, near, 1.0, given_way[1])];
    let Some(((near_span, _), far)) = near.zip(tree.foliage) else {
        return given_way;
    };
    let [fine, coarse] = [near_span.clusters, far.clusters];
    // Both hold every leaf, and only the near one knows which twig each is on.
    let twins = near_span.resident_count == far.resident_count;
    let same = fine.counts[0] == far.resident_count && 2.0 * fine.size == coarse.size;
    if !twins && !same {
        return given_way;
    }
    // Only the far page holds the widest groups. It draws until they have long
    // split, which is long before the first leaf comes out of its group.
    let widest = coarse.size * (1 << (CLUSTER_LEVELS - 1)) as f32;
    let [thinned, share] = seen(tree, leaves_of(tree), factor);
    let split = twins || widest * metre * thinned * share > 2.0 * CLUSTER_SPLIT_HI_PX;
    let leaves = if twins { 1.0 } else { tree.detail_blend };
    match split && tree.detail_blend > 0.0 {
        true => [(i, None, 1.0, 0.0), (i, near, leaves, 1.0)],
        false => far_alone,
    }
}

/// The finest level a view that asks for the coarsest draws of a page of
/// `tree`: the finest the far page has, so none changes as detail comes.
pub(crate) fn coarsest(tree: &ForestTree, page: &FoliageSpan) -> usize {
    let more = |far: FoliageSpan| page.resident_count > far.resident_count;
    usize::from(tree.foliage.is_none_or(more))
}

/// How many common leaves a tree's whole crown counts as.
fn leaves_of(tree: &ForestTree) -> f32 {
    let count = |far: FoliageSpan| far.total_count as f32 * far.worth;
    tree.foliage.map_or(0.0, count)
}

/// How large a tree's flowers and fruit are drawn by their groups. As its
/// detail glides in, those near by grow in their place, where they are drawn:
/// a tree that is none of the near ones yet may hold a place among them.
fn blossom_scale(tree: &ForestTree, near: bool) -> f32 {
    match near {
        true => blossom_scales(tree.detail_blend)[0],
        false => 1.0,
    }
}

/// One crown of a tree on a page of its own.
struct Page {
    tree: usize,
    /// The row it is drawn by.
    row: u32,
    span: FoliageSpan,
    reference: Reference,
    key: u32,
    leaves: f32,
    scale: f32,
    /// `seen` of it.
    seen: [f32; 2],
    /// The finest level drawn where the coarsest is asked for.
    coarsest: usize,
}

/// How much smaller a crown's groups count for being split, as it is thinned for
/// its distance by wider groups; and how much smaller they and the shapes of its
/// leaves or flowers count besides: `coarser` times, but less so the fewer the
/// crown `holds`, and the less the larger a near tree has grown on screen, from
/// the least height it is near at to twice that.
pub(super) fn seen(
    tree: &ForestTree,
    holds: f32,
    (policy, coarser): (&TierPolicy, f32),
) -> [f32; 2] {
    let grown = match policy.forced {
        Some(_) => 1.0,
        None => (tree.norm_px / policy.hero_px.max(1.0) - 1.0).clamp(0.0, 1.0) as f32,
    };
    let near = tree.detail_blend * grown;
    let [few, many] = FEW_LEAVES;
    let full = ((holds / few).ln() / (many / few).ln()).clamp(0.0, 1.0);
    let share = 1.0 / (1.0 + (coarser - 1.0) * full * (1.0 - near));

    // The far page may hold fewer than `RESIDENT_SHARE`. What the near page
    // holds beyond that comes in as the tree grows, not all as it arrives: at
    // 1 it does arrive at once, where groups are half as wide.
    let far = tree.active_prefix.min(tree.active_foliage_count(1.0).1);
    let late = (coarser - 1.0).clamp(0.0, 1.0) * (1.0 - near);
    let prefix = tree.active_prefix - (tree.active_prefix - far) * late;
    let thinned = (prefix / RESIDENT_SHARE).clamp(1e-4, 1.0);
    [thinned.powf(THINNED_TO_WIDTH), share]
}

#[derive(Clone, PartialEq)]
struct FoliagePassKey {
    revision: u64,
    detail_revision: u64,
    prefix_hash: u64,
    trees_gen: u64,
    camera: Camera,
    viewport: (u32, u32),
    policy: TierPolicy,
    coarser: f32,
    heroes: Vec<usize>,
    fading: Vec<usize>,
    force_coarsest: bool,
    culling: bool,
    woodland: bool,
    still_air: bool,
}

/// Reusable GPU output buffer, atomic cursor, async feedback, and per-`(bucket, page)`
/// indirect slots for one vegetation pass (`steady`, `fade`, or `mirror`).
pub(crate) struct FoliagePassState {
    scratch: FoliageScratch,
    out_packed: Option<Owned>,
    /// What is the same all over each of the first of them; those past its end
    /// are drawn without.
    records: Option<Owned>,
    /// Bytes for the record cache. Fading and mirrored leaves use none.
    record_budget: u64,
    out_gen: u64,
    global_cursor: Owned,
    feedback: FoliageFeedback,
    pub(crate) slots: BTreeMap<(u32, u32), FoliageSelectSlot>,
    cache_key: Option<FoliagePassKey>,
    active_candidates: u32,
    reported_fallback: u32,
    dirty: bool,
    slot_align: u64,
    #[cfg(test)]
    test_speculative_cap: Option<u64>,
    /// The most records it may hold, for a test of the leaves past them.
    #[cfg(test)]
    pub(crate) test_records: Option<u64>,
}

impl FoliagePassState {
    pub(crate) fn new(gpu: &Gpu) -> Self {
        let slot_align = slot_alignment(&gpu.device.limits());
        let global_cursor = Owned::create(
            gpu,
            &wgpu::BufferDescriptor {
                label: Some("forest foliage cursor"),
                size: CURSOR_BYTES,
                usage: wgpu::BufferUsages::STORAGE
                    | wgpu::BufferUsages::COPY_SRC
                    | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            },
        );
        Self {
            scratch: FoliageScratch::new(),
            out_packed: None,
            records: None,
            record_budget: 0,
            out_gen: 0,
            global_cursor,
            feedback: FoliageFeedback::new(gpu),
            slots: BTreeMap::new(),
            cache_key: None,
            active_candidates: 0,
            reported_fallback: 0,
            dirty: false,
            slot_align,
            #[cfg(test)]
            test_speculative_cap: None,
            #[cfg(test)]
            test_records: None,
        }
    }

    /// Only the multisampled view reuses the records across depth and
    /// colour. With a single draw keep half the cache. Every other leaf
    /// computes the same record in its vertex shader.
    pub(super) fn recorded(gpu: &Gpu, samples: u32) -> Self {
        Self {
            record_budget: if samples == 1 {
                RECORDS_TOTAL / 2
            } else {
                RECORDS_TOTAL
            },
            ..Self::new(gpu)
        }
    }

    pub(crate) fn invalidate(&mut self) {
        self.cache_key = None;
    }

    pub(crate) fn clear(&mut self) {
        self.slots.clear();
        self.scratch.clear();
        self.out_packed = None;
        self.records = None;
        self.out_gen = self.out_gen.wrapping_add(1);
        self.cache_key = None;
        self.active_candidates = 0;
        self.reported_fallback = 0;
        self.dirty = false;
        self.feedback.set_idle();
    }

    pub(crate) fn mark_idle(&mut self) {
        for slot in self.slots.values_mut() {
            slot.mark_idle();
        }
        self.active_candidates = 0;
        self.reported_fallback = 0;
        self.dirty = false;
        self.cache_key = None;
        self.feedback.set_idle();
    }

    pub(crate) fn dirty(&self) -> bool {
        self.dirty && self.active_candidates > 0
    }

    pub(crate) fn bytes(&self) -> u64 {
        self.scratch.bytes()
            + self.out_packed.as_ref().map_or(0, |b| b.size())
            + self.records.as_ref().map_or(0, |b| b.size())
            + self.global_cursor.size()
            + self.feedback.bytes()
            + self
                .slots
                .values()
                .map(FoliageSelectSlot::bytes)
                .sum::<u64>()
    }

    #[cfg(test)]
    pub(crate) fn set_test_speculative_cap(&mut self, cap: Option<u64>) {
        self.test_speculative_cap = cap;
        self.cache_key = None;
    }

    #[cfg(test)]
    pub(crate) fn out_packed_capacity(&self) -> u64 {
        self.out_packed
            .as_ref()
            .map_or(0, |b| b.size() / PACKED_LEAF_BYTES)
    }

    #[cfg(test)]
    pub(crate) fn read_unclamped_demand(&self, gpu: &Gpu) -> u32 {
        let staging = gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("test foliage cursor readback"),
            size: CURSOR_BYTES,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut enc = gpu.encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("test foliage cursor copy"),
        });
        enc.copy_buffer_to_buffer(&self.global_cursor, 0, &staging, 0, CURSOR_BYTES);
        gpu.submit([enc.finish()]);
        let slice = staging.slice(..);
        let (tx, rx) = std::sync::mpsc::channel();
        slice.map_async(wgpu::MapMode::Read, move |r| {
            let _ = tx.send(r);
        });
        let _ = gpu.device.poll(wgpu::PollType::wait_indefinitely());
        let mut total = 0u32;
        if rx.recv().ok().and_then(std::result::Result::ok).is_some() {
            let data = slice.get_mapped_range().expect("cursor staging mapped");
            let words: &[u32] = bytemuck::cast_slice(&data);
            total = words[0];
        }
        staging.unmap();
        total
    }

    #[cfg(test)]
    pub(crate) fn read_packed_leaves(&self, gpu: &Gpu, count: u32) -> Vec<[u32; 6]> {
        let Some(out) = self.out_packed.as_ref() else {
            return Vec::new();
        };
        let n = u64::from(count).min(out.size() / PACKED_LEAF_BYTES);
        if n == 0 {
            return Vec::new();
        }
        let bytes = n * PACKED_LEAF_BYTES;
        let staging = gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("test foliage out_packed readback"),
            size: bytes,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut enc = gpu.encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("test foliage out_packed copy"),
        });
        enc.copy_buffer_to_buffer(out, 0, &staging, 0, bytes);
        gpu.submit([enc.finish()]);
        let slice = staging.slice(..);
        let (tx, rx) = std::sync::mpsc::channel();
        slice.map_async(wgpu::MapMode::Read, move |r| {
            let _ = tx.send(r);
        });
        let _ = gpu.device.poll(wgpu::PollType::wait_indefinitely());
        let mut out_vec = Vec::new();
        if rx.recv().ok().and_then(std::result::Result::ok).is_some() {
            let data = slice.get_mapped_range().expect("out_packed staging mapped");
            let words: &[[u32; 6]] = bytemuck::cast_slice(&data);
            out_vec.extend_from_slice(words);
        }
        staging.unmap();
        out_vec
    }

    #[cfg(test)]
    pub(crate) fn active_slot_level_counts(&self) -> Vec<usize> {
        self.slots
            .values()
            .filter(|slot| slot.active())
            .map(FoliageSelectSlot::level_count)
            .collect()
    }

    #[cfg(test)]
    pub(crate) fn read_level_counts(&self, gpu: &Gpu) -> Vec<u32> {
        let mut totals = vec![0u32; MAX_LEVELS];
        for slot in self.slots.values() {
            if !slot.active() {
                continue;
            }
            let args_buf = slot.draw_args();
            let levels = slot.level_count().min(MAX_LEVELS);
            let bytes = (levels as u64) * super::DRAW_ARG_STRIDE;
            let staging = gpu.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("test foliage draw args readback"),
                size: bytes,
                usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
                mapped_at_creation: false,
            });
            let mut enc = gpu.encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("test foliage draw args copy"),
            });
            enc.copy_buffer_to_buffer(args_buf, 0, &staging, 0, bytes);
            gpu.submit([enc.finish()]);
            let slice = staging.slice(..);
            let (tx, rx) = std::sync::mpsc::channel();
            slice.map_async(wgpu::MapMode::Read, move |r| {
                let _ = tx.send(r);
            });
            let _ = gpu.device.poll(wgpu::PollType::wait_indefinitely());
            if rx.recv().ok().and_then(std::result::Result::ok).is_some() {
                let data = slice.get_mapped_range().expect("staging buffer mapped");
                let words: &[u32] = bytemuck::cast_slice(&data);
                for l in 0..levels {
                    // DrawIndexedIndirectArgs: [index_count, instance_count, first_index, base_vertex, first_instance]
                    totals[l] = totals[l].saturating_add(words[l * 5 + 1]);
                }
            }
            staging.unmap();
        }
        totals
    }

    pub(crate) fn reported_counts(&self, fallback_tris: u32) -> (u32, u32) {
        if self.active_candidates == 0 {
            return (0, 0);
        }
        self.feedback
            .last_drawn_counts()
            .unwrap_or((self.reported_fallback, fallback_tris))
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn read_drawn_blocking(
        &mut self,
        gpu: &Gpu,
        hard_limit: u64,
    ) -> Result<(u32, u32, bool)> {
        if self.active_candidates == 0 {
            return Ok((0, 0, false));
        }
        let (drawn, tris) = self.feedback.read_blocking(gpu, &self.global_cursor);
        if let Err(err) = check_demand_limit(self.feedback.demand_instances(), hard_limit) {
            self.mark_idle();
            return Err(err);
        }
        Ok((drawn, tris, self.feedback.has_pending_growth()))
    }

    /// How many leaves it can hold records of.
    pub(super) fn record_room(&self) -> u32 {
        match (&self.records, self.record_budget != 0) {
            (Some(records), true) => (records.size() / RECORD_BYTES) as u32,
            _ => 0,
        }
    }

    /// Makes room for the records of all the leaves last drawn, and some more,
    /// and says whether it had to. Until it is there, and where the device has
    /// none, the rest is drawn without them.
    fn make_room(&mut self, gpu: &Gpu, hard_limit: u64) -> bool {
        let drawn = self.feedback.demand_instances();
        if self.records.is_some()
            && (self.record_budget == 0 || drawn <= u64::from(self.record_room()))
        {
            return false;
        }
        let most = hard_limit.min(self.record_budget) / RECORD_BYTES;
        #[cfg(test)]
        let most = self.test_records.unwrap_or(most);
        let wanted = match self.record_budget != 0 {
            true => (drawn + drawn / 8).max(FIRST_RECORDS).min(most),
            // A binding holds one at least.
            false => 1,
        };
        let short = self.records.is_none() || wanted > u64::from(self.record_room());
        if short {
            self.records = Some(Owned::create(
                gpu,
                &wgpu::BufferDescriptor {
                    label: Some("forest leaf records"),
                    size: wanted * RECORD_BYTES,
                    usage: wgpu::BufferUsages::STORAGE,
                    mapped_at_creation: false,
                },
            ));
            self.out_gen = self.out_gen.wrapping_add(1);
        }
        short
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn prepare(
        &mut self,
        gpu: &Gpu,
        pipelines: &FoliageSelectPipelines,
        batch: &ForestBatch,
        foliage_arena: &FoliageArena,
        hero_pool: &HeroPool,
        gpu_table: &ForestGpuTable,
        trees: &[ForestTree],
        visible: &[(usize, f64)],
        heroes: &[usize],
        fading: &[usize],
        revision: u64,
        camera: &Camera,
        viewport: (u32, u32),
        policy: TierPolicy,
        coarser: f32,
        culling: bool,
        force_coarsest: bool,
        hard_limit: u64,
    ) -> Result<()> {
        let _ = self.feedback.read(gpu);
        if self.feedback.take_growth() {
            self.cache_key = None;
        }
        if let Err(err) = check_demand_limit(self.feedback.demand_instances(), hard_limit) {
            self.mark_idle();
            return Err(err);
        }
        let more_records = self.make_room(gpu, hard_limit);
        let Some(trees_buf) = gpu_table.trees_buffer() else {
            self.mark_idle();
            return Ok(());
        };
        let trees_gen = gpu_table.generations().0;
        let max_trees = (gpu_table.rows() as u32).max(1);
        let mut prefix_hash = 0u64;
        for &(i, _) in visible {
            let bits = trees[i].active_prefix.to_bits() as u64;
            let detail_bits = trees[i].detail_blend.to_bits() as u64;
            prefix_hash = prefix_hash
                .wrapping_mul(0x9e37_79b9_7f4a_7c15)
                .wrapping_add((i as u64) ^ (bits << 17) ^ (detail_bits << 3));
        }
        let key = FoliagePassKey {
            revision,
            detail_revision: hero_pool.detail_revision(),
            prefix_hash,
            trees_gen,
            camera: *camera,
            viewport,
            policy,
            coarser,
            heroes: heroes.to_vec(),
            fading: fading.to_vec(),
            force_coarsest,
            culling,
            woodland: gpu_table.woodland,
            still_air: gpu_table.still_air,
        };
        let same = self.cache_key.as_ref() == Some(&key);
        if same && !more_records {
            self.dirty = false;
            return Ok(());
        }
        self.cache_key = None;

        let mut base_cfg = frame_config(camera, viewport, culling, force_coarsest);
        if gpu_table.woodland {
            base_cfg.counts_b[3] |= super::FLAG_WOODLAND;
        }
        if gpu_table.still_air {
            base_cfg.counts_b[3] |= super::FLAG_STILL_AIR;
        }
        let mut jobs_map: BTreeMap<(u32, u32), SlotJobs> = BTreeMap::new();
        let mut total_candidates = 0u64;
        let mut max_surviving_out = 0u64;
        let mut max_slot_candidates = 0u32;
        let mut max_slot_levels = 1u32;

        let [eye, forward] = [base_cfg.eye, base_cfg.forward];
        let metre = |tree: &ForestTree| {
            let at = tree.placement.position;
            let at = [at.x as f32, at.y as f32, at.z as f32];
            let depth = (0..3).map(|k| (at[k] - eye[k]) * forward[k]).sum::<f32>();
            forward[3] / depth.max(eye[3])
        };
        let factor = (&policy, coarser);
        let crowns = visible.iter().flat_map(|&(i, _)| {
            let (tree, row) = (&trees[i], &gpu_table.trees()[i]);
            let pages = drawn_pages(i, tree, hero_pool, row, metre(tree), factor);
            pages.into_iter().filter_map(|(i, detail, leaves, scale)| {
                let tree = &trees[i];
                let (span, reference, key) = match detail {
                    Some((span, reference)) => (span, reference, span.page | DETAIL_PAGE_FLAG),
                    None => tree.foliage.map(|s| (s, tree.leaf_reference, s.page))?,
                };
                Some(Page {
                    tree: i,
                    row: i as u32,
                    span,
                    reference,
                    key,
                    leaves,
                    scale,
                    seen: seen(tree, leaves_of(tree), factor),
                    coarsest: coarsest(tree, &span),
                })
            })
        });
        let blossoms = visible.iter().flat_map(|&(i, _)| {
            let (tree, row) = (&trees[i], &gpu_table.trees()[i]);
            // As `record_colour` draws them: a cut tree's never.
            let near = heroes.contains(&i)
                && row.fell[3] == 0.0
                && hero_pool.get(i).is_some_and(|slot| slot.organ.is_some());
            tree.blossoms.iter().map(move |blossom| Page {
                tree: i,
                row: gpu_table.blossom_id(blossom.row),
                span: blossom.span,
                reference: blossom.reference,
                key: blossom.span.page,
                leaves: 1.0,
                // The mirror draws none of those near by.
                scale: match force_coarsest {
                    true => 1.0,
                    false => blossom_scale(tree, near),
                },
                seen: seen(tree, blossom.span.total_count as f32, factor),
                coarsest: 0,
            })
        });
        let drawn = |page: &Page| page.scale > 0. && page.span.resident_count > 0;
        for page in crowns.chain(blossoms).filter(drawn) {
            let Page {
                span,
                reference: leaf_ref,
                key: page_key,
                leaves,
                scale,
                seen,
                ..
            } = page;
            let tree = &trees[page.tree];
            let Some(bucket) = foliage_arena.bucket(span.bucket) else {
                continue;
            };
            // The page's box holds the seat of every leaf and group, so its
            // nearest depth bounds how wide any of them is on screen.
            let leaf_box = telperion_core::surface::Bounds {
                min: leaf_ref.min,
                max: leaf_ref.min + leaf_ref.extent,
            };
            let world_foliage = tree.placement.world_bounds(leaf_box);
            let centre = (world_foliage.min + world_foliage.max) * 0.5;
            let he = (world_foliage.max - world_foliage.min) * 0.5;
            let sphere_reach = (bucket.sphere[0] * bucket.sphere[0]
                + bucket.sphere[1] * bucket.sphere[1]
                + bucket.sphere[2] * bucket.sphere[2])
                .sqrt()
                + bucket.sphere[3];
            if culling {
                // Match `forest_foliage_select.wgsl`'s worst-case sway + leaf-scale
                // cull padding against the exact AABB projection onto each plane so
                // a tree is skipped only when zero leaves can pass.
                let max_local_y = leaf_box.max.y.abs().max(leaf_box.min.y.abs()) as f32;
                let max_local_xz = (leaf_box.max.x.abs().max(leaf_box.min.x.abs()).powi(2)
                    + leaf_box.max.z.abs().max(leaf_box.min.z.abs()).powi(2))
                .sqrt() as f32;
                let max_sway = if gpu_table.still_air {
                    0.25
                } else {
                    0.30 * max_local_y + 0.50 * max_local_xz + 0.25
                };
                let leaf_pad = sphere_reach * span.clusters.reach;
                let pad = max_sway + leaf_pad;
                let mut outside = false;
                for p in &base_cfg.planes {
                    let sd = p[0] * centre.x as f32
                        + p[1] * centre.y as f32
                        + p[2] * centre.z as f32
                        + p[3];
                    let proj = he.x as f32 * p[0].abs()
                        + he.y as f32 * p[1].abs()
                        + he.z as f32 * p[2].abs();
                    if sd < -(proj + pad) {
                        outside = true;
                        break;
                    }
                }
                if outside {
                    continue;
                }
            }
            // Exact minimum depth of the foliage AABB along `forward` computed in
            // the shader's `f32` world coordinate representation (`tree_pos_f32`,
            // `base_cfg.eye`, `base_cfg.forward`) with an `f32` ULP margin so CPU
            // job pruning and survivor bounds can never underestimate GPU depth
            // even at large world coordinates (e.g. `x = 16_777_217`).
            let sin_y = tree.placement.yaw_rad.sin() as f32;
            let cos_y = tree.placement.yaw_rad.cos() as f32;
            let tpos = [
                tree.placement.position.x as f32,
                tree.placement.position.y as f32,
                tree.placement.position.z as f32,
            ];
            let lmin = [
                leaf_box.min.x as f32,
                leaf_box.min.y as f32,
                leaf_box.min.z as f32,
            ];
            let lmax = [
                leaf_box.max.x as f32,
                leaf_box.max.y as f32,
                leaf_box.max.z as f32,
            ];
            let lcen = [
                0.5 * (lmin[0] + lmax[0]),
                0.5 * (lmin[1] + lmax[1]),
                0.5 * (lmin[2] + lmax[2]),
            ];
            let lhe = [
                0.5 * (lmax[0] - lmin[0]),
                0.5 * (lmax[1] - lmin[1]),
                0.5 * (lmax[2] - lmin[2]),
            ];
            let rcen = [
                lcen[0] * cos_y + lcen[2] * sin_y + tpos[0],
                lcen[1] + tpos[1],
                -lcen[0] * sin_y + lcen[2] * cos_y + tpos[2],
            ];
            let whe = [
                lhe[0] * cos_y.abs() + lhe[2] * sin_y.abs(),
                lhe[1],
                lhe[0] * sin_y.abs() + lhe[2] * cos_y.abs(),
            ];
            let eye_f32 = [base_cfg.eye[0], base_cfg.eye[1], base_cfg.eye[2]];
            let fwd_f32 = [
                base_cfg.forward[0],
                base_cfg.forward[1],
                base_cfg.forward[2],
            ];
            let max_coord = tpos[0]
                .abs()
                .max(tpos[1].abs())
                .max(tpos[2].abs())
                .max(eye_f32[0].abs())
                .max(eye_f32[1].abs())
                .max(eye_f32[2].abs());
            let ulp_pad = max_coord * f32::EPSILON * 4.0;
            let depth_extent =
                whe[0] * fwd_f32[0].abs() + whe[1] * fwd_f32[1].abs() + whe[2] * fwd_f32[2].abs();
            let cen_depth = (rcen[0] - eye_f32[0]) * fwd_f32[0]
                + (rcen[1] - eye_f32[1]) * fwd_f32[1]
                + (rcen[2] - eye_f32[2]) * fwd_f32[2];
            let min_depth = (cen_depth - depth_extent - ulp_pad).max(base_cfg.eye[3]);
            let max_pixels = base_cfg.forward[3] / min_depth;
            let simple = gpu_table.woodland && !bucket.blossom && bucket.disjoint_mask == 0;
            let seen = widths(seen, simple);
            let level = max_reachable_level(
                bucket,
                span.max_leaf_scale,
                max_pixels * seen[2],
                force_coarsest,
            );

            let entry = jobs_map
                .entry((span.bucket, page_key))
                .or_insert_with(|| (Vec::new(), 0, 0));

            // A storage buffer cannot hold 2^31 tree rows. Carry the page
            // bit through the job into the packed leaf for vertex decoding.
            let tree_id = page.row | (page_key & DETAIL_PAGE_FLAG);
            let floor = usize::from(force_coarsest) * page.coarsest;
            // The woodland can open a large representative even when all
            // its seats lie together. Keep child jobs whenever the nearest
            // possible face could reach 12 px. Allow for the half float
            // scale and rounded eighth-stop stretch stored by the page.
            let reach = span.clusters.reach * scale * 1.05;
            let nearest = (min_depth - sphere_reach * reach).max(base_cfg.eye[3]);
            let projected = 2. * bucket.sphere[3] * reach * base_cfg.forward[3] / nearest;
            let allow_projected = gpu_table.woodland && !force_coarsest && projected >= 12.;
            let drawn = push_levels(
                entry,
                tree_id,
                &span,
                floor,
                leaves,
                scale,
                seen,
                (max_pixels, allow_projected),
            );
            max_surviving_out = max_surviving_out.saturating_add(u64::from(drawn));
            entry.2 = entry.2.max(level);
        }

        for &(ref _jobs, count, _) in jobs_map.values() {
            total_candidates = total_candidates.saturating_add(u64::from(count));
            max_slot_candidates = max_slot_candidates.max(count);
        }
        for &(bucket_id, _) in jobs_map.keys() {
            if let Some(bucket) = foliage_arena.bucket(bucket_id) {
                max_slot_levels = max_slot_levels.max(bucket.levels.len().min(MAX_LEVELS) as u32);
            }
        }

        if total_candidates == 0 {
            self.mark_idle();
            self.cache_key = Some(key);
            return Ok(());
        }

        let max_out_limit = (hard_limit / PACKED_LEAF_BYTES).min(u64::from(u32::MAX));
        // The bound holds for every tree, so a fresh close view is never
        // clipped before its readback.
        let est_out = max_surviving_out.max(1);
        #[cfg(test)]
        let est_out = self.test_speculative_cap.take().unwrap_or(est_out);
        // The same picture again, for its records, fits where it is.
        let measured = if same {
            0
        } else {
            self.feedback.cap_instances()
        };
        let target_out = est_out
            .min(max_out_limit)
            .max(measured.min(max_out_limit))
            .max(1);

        let needed_bytes = target_out.saturating_mul(PACKED_LEAF_BYTES).div_ceil(256) * 256;
        let aligned_limit = (hard_limit / 256) * 256;
        if needed_bytes > aligned_limit {
            return Err(crate::device::RenderError::Oversize {
                buffer: "forest foliage selected",
                bytes: needed_bytes,
                limit: hard_limit,
            });
        }
        let cur_cap = self.out_packed.as_ref().map_or(0, |b| b.size());
        if needed_bytes > cur_cap {
            // Reserve once for the first wave of streamed crowns. A fixed
            // mesh already has its leaves when the first picture is drawn.
            let reserve = if self.record_budget != 0
                && cur_cap == 0
                && trees.iter().any(|tree| tree.hero_source.is_streaming())
            {
                (needed_bytes * 2 / 5).div_ceil(256) * 256
            } else {
                0
            };
            let alloc_bytes = (needed_bytes + reserve).min(aligned_limit);
            self.out_packed = Some(Owned::create(
                gpu,
                &wgpu::BufferDescriptor {
                    label: Some("forest foliage selected"),
                    size: alloc_bytes,
                    usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
                    mapped_at_creation: false,
                },
            ));
            self.out_gen = self.out_gen.wrapping_add(1);
        }
        let max_output = (self.out_packed.as_ref().unwrap().size() / PACKED_LEAF_BYTES)
            .min(u64::from(u32::MAX)) as u32;
        self.feedback.record_limit(max_output);

        let record_room = self.record_room();
        let (scratch_meta, scratch_groups, scratch_gen) =
            self.scratch
                .reserve(gpu, max_slot_candidates, max_slot_levels, hard_limit)?;
        let out_packed: &wgpu::Buffer = self.out_packed.as_ref().unwrap();
        let records: (&wgpu::Buffer, u32) = (self.records.as_ref().unwrap(), record_room);

        for (&bp, slot) in &mut self.slots {
            if !jobs_map.contains_key(&bp) {
                slot.mark_idle();
            }
        }
        let mut cfg = base_cfg;
        cfg.counts_b[0] = max_output;
        cfg.counts_b[1] = max_trees;

        for (&bp, (jobs, cand_count, max_level)) in &jobs_map {
            let Some(bucket) = foliage_arena.bucket(bp.0) else {
                continue;
            };
            let is_detail = (bp.1 & DETAIL_PAGE_FLAG) != 0;
            let raw_page = bp.1 & !DETAIL_PAGE_FLAG;
            let (page_buf, clusters_buf, page_gen) = if is_detail {
                let Some(dpage) = hero_pool.detail_foliage_page(raw_page) else {
                    continue;
                };
                let (Some(pb), Some(cb)) = (dpage.placements_buffer(), dpage.clusters_buffer())
                else {
                    continue;
                };
                (pb, cb, dpage.generation())
            } else {
                let Some(bpage) = foliage_arena.page(raw_page) else {
                    continue;
                };
                let (Some(pb), Some(cb)) = (bpage.buffer(), bpage.clusters_buffer()) else {
                    continue;
                };
                (pb, cb, bpage.generation())
            };
            let slot_align = self.slot_align;
            let slot = self
                .slots
                .entry(bp)
                .or_insert_with(|| FoliageSelectSlot::new(gpu, slot_align));
            slot.prepare(
                gpu,
                pipelines,
                batch,
                bucket,
                page_buf,
                clusters_buf,
                page_gen,
                trees_buf,
                trees_gen,
                scratch_meta,
                scratch_groups,
                scratch_gen,
                &self.global_cursor,
                out_packed,
                records,
                self.out_gen,
                jobs,
                *cand_count,
                *max_level,
                cfg,
                hard_limit,
            )?;
        }

        self.cache_key = Some(key);
        let next_candidates = total_candidates.min(u64::from(u32::MAX)) as u32;
        if next_candidates != self.active_candidates {
            self.feedback.invalidate_counts();
        }
        self.active_candidates = next_candidates;
        self.reported_fallback = max_surviving_out.min(u64::from(u32::MAX)) as u32;
        self.dirty = true;
        Ok(())
    }

    pub(crate) fn clear_cursor(&self, encoder: &mut wgpu::CommandEncoder) {
        if self.dirty() {
            encoder.clear_buffer(&self.global_cursor, 0, None);
        }
    }

    pub(crate) fn dispatch(
        &self,
        pipelines: &FoliageSelectPipelines,
        pass: &mut wgpu::ComputePass<'_>,
    ) {
        if !self.dirty() {
            return;
        }
        for slot in self.slots.values() {
            slot.dispatch(pipelines, pass);
        }
    }

    pub(super) fn records(&self) -> bool {
        self.record_budget != 0 && self.active_candidates > 0
    }

    pub(super) fn record(&self, pass: &mut wgpu::ComputePass<'_>) {
        for slot in self.slots.values() {
            slot.record(pass);
        }
    }

    pub(crate) fn finish(&mut self, encoder: &mut wgpu::CommandEncoder) {
        if self.dirty && self.active_candidates > 0 {
            self.feedback.request_copy();
            self.dirty = false;
        }
        if self.active_candidates > 0 {
            self.feedback.copy(encoder, &self.global_cursor);
        }
    }

    pub(crate) fn submitted(&mut self) {
        self.feedback.map();
    }
}
