//! Per-pass GPU foliage selection state (`FoliagePassState`) and scratch
//! buffers reused across steady, fading, and planar-mirror passes.

use std::collections::BTreeMap;

use super::{
    check_demand_limit,
    feedback::{FoliageFeedback, CURSOR_BYTES},
    frame_config, max_reachable_level,
    pipeline::FoliageSelectPipelines,
    slot::{
        FoliageSelectJob, FoliageSelectSlot, JOB_FLAG_HAS_L1, NO_PARENT_CLUSTER, PACKED_LEAF_BYTES,
    },
};
use crate::{
    buffer::{self, Held, Owned},
    device::{Gpu, Result},
    forest::{
        arena::{
            count_bins_above, ClusterSpan, FoliageArena, CLUSTER_FANOUT, CLUSTER_SPLIT_HI_PX,
            CLUSTER_SPLIT_LO_PX, DETAIL_PAGE_FLAG,
        },
        batch::ForestBatch,
        gpu_table::ForestGpuTable,
        hero_pool::HeroPool,
        tree::ForestTree,
        TierPolicy,
    },
    select::{slot_alignment, MAX_LEVELS},
    Camera,
};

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

#[derive(Clone, PartialEq)]
struct FoliagePassKey {
    revision: u64,
    detail_revision: u64,
    prefix_hash: u64,
    trees_gen: u64,
    camera: Camera,
    viewport: (u32, u32),
    policy: TierPolicy,
    heroes: Vec<usize>,
    fading: Vec<usize>,
    force_coarsest: bool,
    culling: bool,
}

/// Reusable GPU output buffer, atomic cursor, async feedback, and per-`(bucket, page)`
/// indirect slots for one vegetation pass (`steady`, `fade`, or `mirror`).
pub(crate) struct FoliagePassState {
    scratch: FoliageScratch,
    out_packed: Option<Owned>,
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
        }
    }

    pub(crate) fn invalidate(&mut self) {
        self.cache_key = None;
    }

    pub(crate) fn clear(&mut self) {
        self.slots.clear();
        self.scratch.clear();
        self.out_packed = None;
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
        let Some(trees_buf) = gpu_table.trees_buffer() else {
            self.mark_idle();
            return Ok(());
        };
        let trees_gen = gpu_table.generations().0;
        let max_trees = (gpu_table.trees().len() as u32).max(1);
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
            heroes: heroes.to_vec(),
            fading: fading.to_vec(),
            force_coarsest,
            culling,
        };
        if self.cache_key.as_ref() == Some(&key) {
            self.dirty = false;
            return Ok(());
        }

        let base_cfg = frame_config(camera, viewport, culling, force_coarsest);
        let mut jobs_map: BTreeMap<(u32, u32), (Vec<FoliageSelectJob>, u32, u32)> = BTreeMap::new();
        let mut total_candidates = 0u64;
        let mut max_surviving_out = 0u64;
        let mut max_slot_candidates = 0u32;
        let mut max_slot_levels = 1u32;

        let push_hierarchy = |entry: &mut (Vec<FoliageSelectJob>, u32, u32),
                              tree_id: u32,
                              first_placement: u32,
                              count: u32,
                              cs: ClusterSpan,
                              comp_scale: f32,
                              prefix_mod: f32,
                              max_pixels: f32|
         -> u64 {
            if count == 0 || comp_scale <= 1e-5 {
                return 0;
            }
            let comp_scale_bits = comp_scale.to_bits();
            let prefix_u16 = (prefix_mod.clamp(0.0, 1.0) * 65535.0).round() as u32;
            let has_l1 = cs.l1_count > 0;
            let has_l2 = cs.l2_count > 0;
            let has_l3 = cs.l3_count > 0;
            let base_flags = (prefix_u16 << 16) | (u32::from(has_l1) * JOB_FLAG_HAS_L1);
            let band_w = (CLUSTER_SPLIT_HI_PX - CLUSTER_SPLIT_LO_PX).max(1e-4);
            let max_err_l3 = if has_l3 {
                cs.max_l3_radius * max_pixels * prefix_mod
            } else {
                f32::INFINITY
            };
            let max_err_l2 = if has_l2 {
                (cs.max_l2_radius * max_pixels * prefix_mod).min(max_err_l3 - band_w)
            } else {
                max_err_l3
            };
            let max_err_l1 = if has_l1 {
                (cs.max_l1_radius * max_pixels * prefix_mod).min(max_err_l2 - band_w)
            } else {
                max_err_l2
            };
            let l3_can_split = !has_l3 || max_err_l3 > CLUSTER_SPLIT_LO_PX * 0.90;
            let l2_can_split = !has_l2 || max_err_l2 > CLUSTER_SPLIT_LO_PX * 0.90;
            let l1_can_split = !has_l1 || max_err_l1 > CLUSTER_SPLIT_LO_PX * 0.90;

            if has_l3 {
                entry.0.push(FoliageSelectJob {
                    node_base: cs.l3_base,
                    out_offset: entry.1,
                    count: cs.l3_count,
                    tree_id,
                    parent_base: NO_PARENT_CLUSTER,
                    _pad: 0,
                    level_flags: 3 | base_flags,
                    comp_scale_bits,
                });
                entry.1 = entry.1.saturating_add(cs.l3_count);
            }
            if has_l2 && l3_can_split {
                entry.0.push(FoliageSelectJob {
                    node_base: cs.l2_base,
                    out_offset: entry.1,
                    count: cs.l2_count,
                    tree_id,
                    parent_base: NO_PARENT_CLUSTER,
                    _pad: 0,
                    level_flags: 2 | base_flags,
                    comp_scale_bits,
                });
                entry.1 = entry.1.saturating_add(cs.l2_count);
            }
            if has_l1 && l2_can_split {
                entry.0.push(FoliageSelectJob {
                    node_base: cs.l1_base,
                    out_offset: entry.1,
                    count: cs.l1_count,
                    tree_id,
                    parent_base: NO_PARENT_CLUSTER,
                    _pad: 0,
                    level_flags: 1 | base_flags,
                    comp_scale_bits,
                });
                entry.1 = entry.1.saturating_add(cs.l1_count);
            }
            if l1_can_split {
                entry.0.push(FoliageSelectJob {
                    node_base: first_placement,
                    out_offset: entry.1,
                    count,
                    tree_id,
                    parent_base: if has_l1 {
                        cs.l1_base
                    } else {
                        NO_PARENT_CLUSTER
                    },
                    _pad: 0,
                    level_flags: base_flags,
                    comp_scale_bits,
                });
                entry.1 = entry.1.saturating_add(count);
            }
            // Proven conservative upper bound on surviving instances for this
            // tree (no frustum or centre-depth underestimation): at closest
            // `min_depth` (`max_pixels`), `eff_err(node) <= raw_err(node)` AND
            // `eff_err(child) <= raw_err(ancestor) - hop * band_w`, so:
            // - L3 splits iff `raw_L3 > LO`;
            // - L2 splits only if `raw_L2 > LO` AND its L3 parent has `raw_L3 > LO + band_w`;
            // - L1 splits only if `raw_L1 > LO`, its L2 parent has `raw_L2 > LO + band_w`,
            //   AND its L3 grandparent has `raw_L3 > LO + 2*band_w`.
            // Guarantees zero frame-0 clipping even when a tree's crown lies
            // inside the view and its trunk straddles a frustum plane, while
            // staying tight on distant valley stands.
            let q_prefix = prefix_u16 as f32 * (1.0 / 65535.0);
            let denom = max_pixels * q_prefix;
            let (r_cut_0, r_cut_1, r_cut_2) = if denom > 1e-6 {
                (
                    (CLUSTER_SPLIT_LO_PX * 0.99) / denom,
                    ((CLUSTER_SPLIT_LO_PX + band_w) * 0.99) / denom,
                    ((CLUSTER_SPLIT_LO_PX + 2.0 * band_w) * 0.99) / denom,
                )
            } else {
                (f32::INFINITY, f32::INFINITY, f32::INFINITY)
            };
            let fanout = CLUSTER_FANOUT as u32;
            let (unsplit_l3, active_l2, l3_allows_l2_split, l3_allows_l1_split) = if has_l3 {
                let split = if l3_can_split {
                    count_bins_above(&cs.l3_bins, r_cut_0).min(cs.l3_count)
                } else {
                    0
                };
                let allow_l2 = if l2_can_split {
                    count_bins_above(&cs.l3_bins, r_cut_1).min(split)
                } else {
                    0
                };
                let allow_l1 = if l1_can_split {
                    count_bins_above(&cs.l3_bins, r_cut_2).min(allow_l2)
                } else {
                    0
                };
                (
                    cs.l3_count - split,
                    split.saturating_mul(fanout).min(cs.l2_count),
                    allow_l2.saturating_mul(fanout).min(cs.l2_count),
                    allow_l1
                        .saturating_mul(fanout)
                        .saturating_mul(fanout)
                        .min(cs.l1_count),
                )
            } else {
                (0, cs.l2_count, cs.l2_count, cs.l1_count)
            };
            let (unsplit_l2, active_l1, l2_allows_l1_split) = if has_l2 {
                let split = if l2_can_split {
                    count_bins_above(&cs.l2_bins, r_cut_0)
                        .min(l3_allows_l2_split)
                        .min(active_l2)
                } else {
                    0
                };
                let allow_l1 = if l1_can_split {
                    count_bins_above(&cs.l2_bins, r_cut_1).min(split)
                } else {
                    0
                };
                (
                    active_l2 - split,
                    split.saturating_mul(fanout).min(cs.l1_count),
                    allow_l1
                        .saturating_mul(fanout)
                        .min(l3_allows_l1_split)
                        .min(cs.l1_count),
                )
            } else {
                (0, cs.l1_count, l3_allows_l1_split.min(cs.l1_count))
            };
            let (unsplit_l1, active_l0) = if has_l1 {
                let split = if l1_can_split {
                    count_bins_above(&cs.l1_bins, r_cut_0)
                        .min(l2_allows_l1_split)
                        .min(active_l1)
                } else {
                    0
                };
                (active_l1 - split, split.saturating_mul(fanout).min(count))
            } else {
                (0, count)
            };
            u64::from(
                unsplit_l3
                    .saturating_add(unsplit_l2)
                    .saturating_add(unsplit_l1)
                    .saturating_add(active_l0)
                    .min(count),
            )
        };

        // Coarse and full sprays are sampled independently. Keep each
        // page's seats, owners and quantization box through the glide.
        let pages = visible.iter().flat_map(|&(i, _)| {
            let row = &gpu_table.trees()[i];
            [
                (i, None, row.base_min_scale[3]),
                (i, hero_pool.detail_foliage_meta(i), row.base_ext_scale[3]),
            ]
        });
        for (i, detail_meta, scale) in pages {
            if scale <= 0. {
                continue;
            }
            let tree = &trees[i];
            let (span, page_key) = if let Some(meta) = detail_meta {
                (meta.span, meta.span.page | DETAIL_PAGE_FLAG)
            } else if let Some(bspan) = tree.foliage {
                (bspan, bspan.page)
            } else {
                continue;
            };
            if span.resident_count == 0 {
                continue;
            }
            let Some(bucket) = foliage_arena.bucket(span.bucket) else {
                continue;
            };
            // Conservative closest-depth upper bound on projected cluster error
            // using the selected page's foliage bounding box (`meta.reference`
            // for `DetailFoliagePage`, `tree.leaf_reference` for `FoliageArena`),
            // which strictly contains every leaf and cluster rest position
            // without bare lower-trunk inflation.
            let leaf_ref = detail_meta.map_or(tree.leaf_reference, |meta| meta.reference);
            let leaf_box = telperion_core::surface::Bounds {
                min: leaf_ref.min,
                max: leaf_ref.min + leaf_ref.extent,
            };
            let world_foliage = tree.placement.world_bounds(leaf_box);
            let centre = (world_foliage.min + world_foliage.max) * 0.5;
            let he = (world_foliage.max - world_foliage.min) * 0.5;
            if culling {
                // Match `forest_foliage_select.wgsl`'s worst-case sway + leaf-scale
                // cull padding against the exact AABB projection onto each plane so
                // a tree is skipped only when zero leaves can pass.
                let max_local_y = leaf_box.max.y.abs().max(leaf_box.min.y.abs()) as f32;
                let max_local_xz = (leaf_box.max.x.abs().max(leaf_box.min.x.abs()).powi(2)
                    + leaf_box.max.z.abs().max(leaf_box.min.z.abs()).powi(2))
                .sqrt() as f32;
                let max_sway = 0.30 * max_local_y + 0.50 * max_local_xz + 0.25;
                let max_comp = if let Some(meta) = detail_meta {
                    let total = meta.span.resident_count.max(1);
                    let base_count = meta.base_count.min(total).max(1);
                    (total as f32 / base_count as f32).sqrt()
                } else {
                    1.0 / span.resident_share.clamp(1e-4, 1.0).sqrt()
                };
                // Worst-case cluster scale is `<= 8 * max_leaf_scale * max_comp`.
                let sphere_reach = (bucket.sphere[0] * bucket.sphere[0]
                    + bucket.sphere[1] * bucket.sphere[1]
                    + bucket.sphere[2] * bucket.sphere[2])
                    .sqrt()
                    + bucket.sphere[3];
                let leaf_pad = sphere_reach * span.max_leaf_scale * max_comp * 8.0;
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
            let level =
                max_reachable_level(bucket, span.max_leaf_scale, max_pixels, force_coarsest);

            let entry = jobs_map
                .entry((span.bucket, page_key))
                .or_insert_with(|| (Vec::new(), 0, 0));

            // A storage buffer cannot hold 2^31 tree rows. Carry the page
            // bit through the job into the packed leaf for vertex decoding.
            let tree_id = i as u32 | (page_key & DETAIL_PAGE_FLAG);
            if let Some(meta) = detail_meta {
                let total = meta.span.resident_count;
                let base_count = meta.base_count.min(total);
                if base_count < total {
                    // Within the incoming page, its prefix and extra leaves
                    // go from the area a prefix needs to cover the crown
                    // (`foliage::enlarged`) to every leaf at its own size.
                    let base_share = (base_count as f32 / total as f32).clamp(1e-4, 1.0);
                    let raw_t =
                        ((tree.active_prefix - base_share) / (1.0 - base_share)).clamp(0.0, 1.0);
                    // In coarsest reflection passes (`force_coarsest == true`),
                    // keep Base (30%) on `DetailFoliagePage` so every reflected
                    // Hero leaf retains its exact per-limb wind ID without
                    // expanding `Extra (70%)` into the mirror selector buffer.
                    let t_hero = if force_coarsest {
                        0.0
                    } else {
                        raw_t.min(tree.detail_blend.clamp(0.0, 1.0))
                    };
                    let prefix_mod = (tree.active_prefix / base_share).clamp(1e-4, 1.0).sqrt();
                    let t2 = t_hero * t_hero;
                    let whole = base_share.powf(tree.leaf_overlap);
                    let whole = whole + (1.0 - whole) * t2;
                    let comp_base =
                        ((whole - (1.0 - base_share) * t2).max(0.0) / base_share).sqrt();
                    max_surviving_out = max_surviving_out.saturating_add(push_hierarchy(
                        entry,
                        tree_id,
                        meta.span.first_placement,
                        base_count,
                        meta.base_clusters,
                        comp_base * scale,
                        prefix_mod,
                        max_pixels,
                    ));
                    if t_hero > 1e-4 {
                        max_surviving_out = max_surviving_out.saturating_add(push_hierarchy(
                            entry,
                            tree_id,
                            meta.span.first_placement + base_count,
                            total - base_count,
                            meta.extra_clusters,
                            t_hero * scale,
                            prefix_mod,
                            max_pixels,
                        ));
                    }
                } else {
                    let prefix_mod = tree.active_prefix.clamp(1e-4, 1.0).sqrt();
                    max_surviving_out = max_surviving_out.saturating_add(push_hierarchy(
                        entry,
                        tree_id,
                        meta.span.first_placement,
                        total,
                        meta.base_clusters,
                        scale,
                        prefix_mod,
                        max_pixels,
                    ));
                }
            } else {
                let res_share = span.resident_share.clamp(1e-4, 1.0);
                let comp_scale =
                    scale * telperion_core::foliage::enlarged(res_share, tree.leaf_overlap);
                let prefix_mod = (tree.active_prefix / res_share).clamp(1e-4, 1.0).sqrt();
                max_surviving_out = max_surviving_out.saturating_add(push_hierarchy(
                    entry,
                    tree_id,
                    span.first_placement,
                    span.resident_count,
                    span.clusters,
                    comp_scale,
                    prefix_mod,
                    max_pixels,
                ));
            }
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
        // Exact per-tree hierarchy surviving bound guarantees fresh close views
        // never clip visible foliage before readback, while distant L3/L2 trees
        // contribute only their collapsed cluster counts.
        let est_out = max_surviving_out.max(1);
        #[cfg(test)]
        let est_out = self.test_speculative_cap.take().unwrap_or(est_out);
        let target_out = est_out
            .min(max_out_limit)
            .max(self.feedback.cap_instances().min(max_out_limit))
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
            // `est_out` is already a proven conservative upper bound, so allocate
            // directly without multiplying a second 1.25x headroom factor onto it.
            let alloc_bytes = needed_bytes.max(256).min(aligned_limit);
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

        let (scratch_meta, scratch_groups, scratch_gen) =
            self.scratch
                .reserve(gpu, max_slot_candidates, max_slot_levels, hard_limit)?;
        let out_packed: &wgpu::Buffer = self.out_packed.as_ref().unwrap();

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
            let (page_buf, clusters_buf, sky_vis_buf, limbs_buf, page_gen) = if is_detail {
                let Some(dpage) = hero_pool.detail_foliage_page(raw_page) else {
                    continue;
                };
                let (Some(pb), Some(cb), Some(svb), Some(lb)) = (
                    dpage.placements_buffer(),
                    dpage.clusters_buffer(),
                    dpage.sky_vis_buffer(),
                    dpage.limbs_buffer(),
                ) else {
                    continue;
                };
                (pb, cb, svb, lb, dpage.generation())
            } else {
                let Some(bpage) = foliage_arena.page(raw_page) else {
                    continue;
                };
                let (Some(pb), Some(cb), Some(svb), Some(lb)) = (
                    bpage.buffer(),
                    bpage.clusters_buffer(),
                    bpage.sky_vis_buffer(),
                    bpage.limbs.buffer(),
                ) else {
                    continue;
                };
                (pb, cb, svb, lb, bpage.generation())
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
                sky_vis_buf,
                limbs_buf,
                page_gen,
                trees_buf,
                trees_gen,
                scratch_meta,
                scratch_groups,
                scratch_gen,
                &self.global_cursor,
                out_packed,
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
