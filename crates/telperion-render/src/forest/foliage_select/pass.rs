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
            ClusterSpan, FoliageArena, CLUSTER_SPLIT_HI_PX, CLUSTER_SPLIT_LO_PX, DETAIL_PAGE_FLAG,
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
    out_packed: Option<Held>,
    out_gen: u64,
    global_cursor: Owned,
    feedback: FoliageFeedback,
    pub(crate) slots: BTreeMap<(u32, u32), FoliageSelectSlot>,
    cache_key: Option<FoliagePassKey>,
    active_candidates: u32,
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
        self.dirty = false;
        self.feedback.set_idle();
    }

    pub(crate) fn mark_idle(&mut self) {
        for slot in self.slots.values_mut() {
            slot.mark_idle();
        }
        self.active_candidates = 0;
        self.dirty = false;
        self.cache_key = None;
        self.feedback.set_idle();
    }

    pub(crate) fn dirty(&self) -> bool {
        self.dirty && self.active_candidates > 0
    }

    pub(crate) fn bytes(&self) -> u64 {
        self.scratch.bytes()
            + self.out_packed.as_ref().map_or(0, |h| h.buffer().size())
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
            .map_or(0, |h| h.region().capacity() / PACKED_LEAF_BYTES)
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
            .unwrap_or((self.active_candidates, fallback_tris))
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
        dummy_leaf_limbs: &wgpu::Buffer,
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

        let (base_cfg, forward, ppm) = frame_config(camera, viewport, culling, force_coarsest);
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
                              max_pixels: f32,
                              centre_pixels: f32,
                              vis_frac: f32|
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
            // Expected surviving instance count from centre-depth mean cluster
            // error, smoothly interpolated across each split band and scaled by
            // visible frustum fraction: reserves 100% L0 for close in-frustum
            // trees on frame 0 without bloating mid-valley selector VRAM.
            let est_err_l3 = if has_l3 {
                cs.mean_l3_radius * centre_pixels * prefix_mod
            } else {
                f32::INFINITY
            };
            let est_err_l2 = if has_l2 {
                (cs.mean_l2_radius * centre_pixels * prefix_mod).min(est_err_l3 - band_w)
            } else {
                est_err_l3
            };
            let est_err_l1 = if has_l1 {
                (cs.mean_l1_radius * centre_pixels * prefix_mod).min(est_err_l2 - band_w)
            } else {
                est_err_l2
            };
            let interp = |lo_cnt: u32, hi_cnt: u32, err: f32| -> f32 {
                let t = ((err - CLUSTER_SPLIT_LO_PX) / band_w).clamp(0.0, 1.0);
                lo_cnt as f32 + (hi_cnt as f32 - lo_cnt as f32) * t
            };
            let raw_bound = if l1_can_split && (!has_l1 || est_err_l1 > CLUSTER_SPLIT_LO_PX) {
                if !has_l1 {
                    count as f32
                } else {
                    interp(cs.l1_count, count, est_err_l1)
                }
            } else if l2_can_split && has_l1 && (!has_l2 || est_err_l2 > CLUSTER_SPLIT_LO_PX) {
                if !has_l2 {
                    cs.l1_count as f32
                } else {
                    interp(cs.l2_count, cs.l1_count, est_err_l2)
                }
            } else if l3_can_split && has_l2 && (!has_l3 || est_err_l3 > CLUSTER_SPLIT_LO_PX) {
                if !has_l3 {
                    cs.l2_count as f32
                } else {
                    interp(cs.l3_count, cs.l2_count, est_err_l3)
                }
            } else if has_l3 {
                cs.l3_count as f32
            } else {
                count as f32
            };
            let tree_bound = (raw_bound * vis_frac * 1.15).ceil().min(count as f32) as u64;
            tree_bound
        };

        for &(i, _) in visible {
            let tree = &trees[i];
            let detail_meta = hero_pool.detail_foliage_meta(i);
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
            let level = max_reachable_level(
                bucket,
                tree,
                span.max_leaf_scale,
                camera,
                forward,
                ppm,
                force_coarsest,
            );
            // Conservative closest-depth upper bound on projected cluster error
            // so distant trees skip L1/L0 compute threads completely.
            let centre = (tree.world_bounds.min + tree.world_bounds.max) * 0.5;
            let bound_r = ((tree.world_bounds.max - tree.world_bounds.min) * 0.5).length();
            let centre_depth = (centre - camera.position)
                .dot(forward)
                .max(camera.near.max(1e-4));
            let min_depth =
                ((centre - camera.position).dot(forward) - bound_r).max(camera.near.max(1e-4));
            let max_pixels = (ppm / min_depth) as f32;
            let centre_pixels = (ppm / centre_depth) as f32;
            let vis_frac = if culling && bound_r > 1e-4 {
                let mut min_signed = f32::INFINITY;
                for p in &base_cfg.planes {
                    let sd = p[0] * centre.x as f32
                        + p[1] * centre.y as f32
                        + p[2] * centre.z as f32
                        + p[3];
                    min_signed = min_signed.min(sd);
                }
                let r = bound_r as f32;
                ((min_signed + r) / (2.0 * r)).clamp(0.15, 1.0)
            } else {
                1.0
            };

            let entry = jobs_map
                .entry((span.bucket, page_key))
                .or_insert_with(|| (Vec::new(), 0, 0));

            if let Some(meta) = detail_meta {
                let total = meta.span.resident_count;
                let base_count = meta.base_count.min(total);
                if base_count < total {
                    // Seamless area-conserving Base (30%) -> Full (100%) promotion:
                    // gate by `tree.detail_blend` so installing a streamed detail
                    // page starts at `t_hero = 0` (exact match to FoliageArena even
                    // if `mid_prefix > base_share`) and glides smoothly to 1.0.
                    let base_share = (base_count as f32 / total as f32).clamp(1e-4, 1.0);
                    let raw_t =
                        ((tree.active_prefix - base_share) / (1.0 - base_share)).clamp(0.0, 1.0);
                    let t_hero = raw_t.min(tree.detail_blend.clamp(0.0, 1.0));
                    let prefix_mod = (tree.active_prefix / base_share).clamp(1e-4, 1.0).sqrt();
                    let t2 = t_hero * t_hero;
                    let comp_base =
                        (1.0 - (1.0 - base_share) * t2).max(0.0).sqrt() / base_share.sqrt();
                    max_surviving_out = max_surviving_out.saturating_add(push_hierarchy(
                        entry,
                        i as u32,
                        meta.span.first_placement,
                        base_count,
                        meta.base_clusters,
                        comp_base,
                        prefix_mod,
                        max_pixels,
                        centre_pixels,
                        vis_frac,
                    ));
                    if t_hero > 1e-4 {
                        max_surviving_out = max_surviving_out.saturating_add(push_hierarchy(
                            entry,
                            i as u32,
                            meta.span.first_placement + base_count,
                            total - base_count,
                            meta.extra_clusters,
                            t_hero,
                            prefix_mod,
                            max_pixels,
                            centre_pixels,
                            vis_frac,
                        ));
                    }
                } else {
                    let prefix_mod = tree.active_prefix.clamp(1e-4, 1.0).sqrt();
                    max_surviving_out = max_surviving_out.saturating_add(push_hierarchy(
                        entry,
                        i as u32,
                        meta.span.first_placement,
                        total,
                        meta.base_clusters,
                        1.0,
                        prefix_mod,
                        max_pixels,
                        centre_pixels,
                        vis_frac,
                    ));
                }
            } else {
                let res_share = span.resident_share.clamp(1e-4, 1.0);
                let comp_scale = 1.0 / res_share.sqrt();
                let prefix_mod = (tree.active_prefix / res_share).clamp(1e-4, 1.0).sqrt();
                max_surviving_out = max_surviving_out.saturating_add(push_hierarchy(
                    entry,
                    i as u32,
                    span.first_placement,
                    span.resident_count,
                    span.clusters,
                    comp_scale,
                    prefix_mod,
                    max_pixels,
                    centre_pixels,
                    vis_frac,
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

        let prev_out = self.out_packed.as_ref().map(|h| h.region().capacity());
        buffer::reserve_clamped(
            gpu,
            &mut self.out_packed,
            "forest foliage selected",
            wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
            target_out * PACKED_LEAF_BYTES,
            hard_limit,
        )?;
        if self.out_packed.as_ref().map(|h| h.region().capacity()) != prev_out {
            self.out_gen = self.out_gen.wrapping_add(1);
        }
        let max_output = (self.out_packed.as_ref().unwrap().region().capacity() / PACKED_LEAF_BYTES)
            .min(u64::from(u32::MAX)) as u32;
        self.feedback.record_limit(max_output);

        let (scratch_meta, scratch_groups, scratch_gen) =
            self.scratch
                .reserve(gpu, max_slot_candidates, max_slot_levels, hard_limit)?;
        let out_packed = self.out_packed.as_ref().unwrap().buffer();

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
            let (page_buf, clusters_buf, limbs_buf, page_gen) = if is_detail {
                let Some(dpage) = hero_pool.detail_foliage_page(raw_page) else {
                    continue;
                };
                let (Some(pb), Some(cb), Some(lb)) = (
                    dpage.placements_buffer(),
                    dpage.clusters_buffer(),
                    dpage.limbs_buffer(),
                ) else {
                    continue;
                };
                (pb, cb, lb, dpage.generation())
            } else {
                let Some(bpage) = foliage_arena.page(raw_page) else {
                    continue;
                };
                let (Some(pb), Some(cb)) = (bpage.buffer(), bpage.clusters_buffer()) else {
                    continue;
                };
                (pb, cb, dummy_leaf_limbs, bpage.generation())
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
                limbs_buf,
                is_detail,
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
