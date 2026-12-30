//! Transient GPU tessellation buffers and dispatch helpers for `ForestCurveArena`.
//!
//! The base and detail `TessellateSlot`s of one `WoodOutput` share ONE
//! `SharedCurveOutput` (`out_vertices`, `out_indices`, and atomic `cursor`), so
//! its trees' wood goes into a single transient vertex/index buffer pair.

use bytemuck::{Pod, Zeroable};

use super::{
    feedback::{CurveFeedback, DRAW_ARGS_BYTES},
    pack::{CurveJobGpu, CurvePage},
    pipeline::{build_groups, BindKey, CurvePipelines, PassGroups},
};
use crate::{
    buffer::{self, Held, Owned},
    device::{Gpu, RenderError, Result},
    forest::arena::FOREST_WOOD_VERTEX_FLOATS,
    Camera,
};

const VERTEX_BYTES: u64 = FOREST_WOOD_VERTEX_FLOATS * 4;
const INDEX_BYTES: u64 = 4;
const SEGMENT_WORK_BYTES: u64 = 16;
const BLOCK_BYTES: u64 = 32;
/// The slices of dense segments listed after the segments' own records, and
/// the indirect dispatch that emits them.
const DENSE_SLICES: u64 = 4096;
const DENSE_ARGS: [u32; 3] = [0, 1, 1];
const CURSOR_BYTES: u64 = 8;
const SMALL_ACTIVE_SEGS: u64 = 25_000;
/// The vertices and indices of trunks carved by the eye, which take a thousand
/// times a twig's: an old oak's at arm's length are 0.4 and 1.8 million.
const CARVED_ROOM: (u64, u64) = (500_000, 3_000_000);

/// Uniform parameters read by `forest_curve.wgsl` (16-byte aligned).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
pub(super) struct CurveFrameConfig {
    pub eye: [f32; 4],
    pub forward: [f32; 4],
    pub planes: [[f32; 4]; 6],
    pub segment_count: u32,
    pub block_count: u32,
    pub row_groups: u32,
    pub job_count: u32,
    pub max_vertices: u32,
    pub max_indices: u32,
    pub max_trees: u32,
    pub slack: f32,
    pub strips: [u32; 4],
    pub bands: [[f32; 4]; crate::carving::MAX_CARVINGS],
}

#[derive(Clone, PartialEq)]
pub(super) struct SlotCacheKey {
    pub revision: u64,
    pub points_gen: u64,
    pub segments_gen: u64,
    pub trees_gen: u64,
    pub detail_hash: u64,
    pub camera: Camera,
    pub viewport: (u32, u32),
    pub slack: f32,
    pub jobs: Vec<CurveJobGpu>,
}

/// Single shared transient vertex/index output pair + atomic write cursor for
/// the base and detail curve pages of one `WoodOutput`.
pub(super) struct SharedCurveOutput {
    pub(super) packed: bool,
    pub(super) read: Option<wgpu::BindGroup>,
    cursor: Owned,
    out_vertices: Option<Held>,
    out_indices: Option<Held>,
    out_gen: u64,
    cap_vertices: u64,
    cap_indices: u64,
    last_max_v: u32,
    last_max_i: u32,
    pending_growth: bool,
    #[cfg(test)]
    test_speculative_vert_cap: Option<u64>,
}

impl SharedCurveOutput {
    pub(super) fn new(gpu: &Gpu) -> Self {
        let cursor = Owned::create(
            gpu,
            &wgpu::BufferDescriptor {
                label: Some("forest curve shared cursor"),
                size: CURSOR_BYTES,
                usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            },
        );
        Self {
            packed: false,
            read: None,
            cursor,
            out_vertices: None,
            out_indices: None,
            out_gen: 0,
            cap_vertices: 0,
            cap_indices: 0,
            last_max_v: 0,
            last_max_i: 0,
            pending_growth: false,
            #[cfg(test)]
            test_speculative_vert_cap: None,
        }
    }

    pub(super) fn clear_cursor(&self, encoder: &mut wgpu::CommandEncoder) {
        encoder.clear_buffer(&self.cursor, 0, None);
    }

    pub(super) fn cursor_buffer(&self) -> &wgpu::Buffer {
        &self.cursor
    }

    pub(super) fn buffers(&self) -> Option<(&wgpu::Buffer, &wgpu::Buffer)> {
        Some((
            self.out_vertices.as_ref()?.buffer(),
            self.out_indices.as_ref()?.buffer(),
        ))
    }

    pub(super) fn out_gen(&self) -> u64 {
        self.out_gen
    }

    pub(super) fn max_counts(&self) -> (u32, u32) {
        (self.last_max_v, self.last_max_i)
    }

    #[cfg(test)]
    pub(super) fn caps(&self) -> (u64, u64) {
        (self.cap_vertices, self.cap_indices)
    }

    #[cfg(test)]
    pub(super) fn set_test_speculative_vert_cap(&mut self, cap: Option<u64>) {
        self.test_speculative_vert_cap = cap;
    }

    pub(super) fn bytes(&self) -> u64 {
        let held = |h: &Option<Held>| h.as_ref().map_or(0, |b| b.buffer().size());
        self.cursor.size() + held(&self.out_vertices) + held(&self.out_indices)
    }

    pub(super) fn take_pending_growth(&mut self) -> bool {
        std::mem::take(&mut self.pending_growth)
    }

    /// Incorporates aggregate vertex/index demand across all active slots,
    /// returning `true` if the combined demand overflowed the last dispatched
    /// shared capacity.
    pub(super) fn note_demand(
        &mut self,
        total_demand_v: u64,
        total_demand_i: u64,
        storage_hard_limit: u64,
    ) -> Result<bool> {
        check_demand_limits(total_demand_v, total_demand_i, storage_hard_limit)?;
        let overflowed = total_demand_v > u64::from(self.last_max_v)
            || total_demand_i > u64::from(self.last_max_i);
        // Region already reserves growth space on allocation. Keep the
        // measured high water here so the margin is applied just once.
        self.cap_vertices = self.cap_vertices.max(total_demand_v);
        self.cap_indices = self.cap_indices.max(total_demand_i);
        if overflowed {
            self.pending_growth = true;
        }
        Ok(overflowed)
    }

    /// Ensures the shared transient vertex/index buffer pair fits the frame's
    /// active segment estimate and feedback high-water marks. Returns `true`
    /// if either buffer reallocated.
    pub(super) fn reserve(
        &mut self,
        gpu: &Gpu,
        total_active_segments: u64,
        view: &super::output::WoodView<'_>,
        storage_hard_limit: u64,
        woodland: bool,
    ) -> Result<bool> {
        // The near output also casts the tight shadow. Only a carved
        // portrait needs the larger reserve of densely spaced rings.
        let plain_near =
            woodland && view.carved_near && view.bands.iter().all(|band| band[3] <= 0.);
        let (est_verts, est_indices) = if plain_near {
            (
                (total_active_segments / 2).max(500_000),
                (total_active_segments * 2).max(1_500_000),
            )
        } else if total_active_segments <= 4_096 {
            (total_active_segments * 48, total_active_segments * 144)
        } else if total_active_segments <= SMALL_ACTIVE_SEGS {
            (total_active_segments * 24, total_active_segments * 72)
        } else {
            (
                ((total_active_segments / 2).saturating_add(500_000))
                    .min(total_active_segments * 24),
                (total_active_segments.saturating_add(900_000)).min(total_active_segments * 72),
            )
        };
        let least = if view.carved_near && !plain_near {
            CARVED_ROOM
        } else {
            (0, 0)
        };
        let (est_verts, est_indices) = (est_verts.max(least.0), est_indices.max(least.1));
        let max_v_limit = (storage_hard_limit / VERTEX_BYTES).min(u64::from(u32::MAX));
        let max_i_limit = (storage_hard_limit / INDEX_BYTES).min(u64::from(u32::MAX));
        #[cfg(test)]
        let est_verts = self.test_speculative_vert_cap.take().unwrap_or(est_verts);
        let target_verts = est_verts
            .min(max_v_limit)
            .max(self.cap_vertices.min(max_v_limit))
            .max(1);
        let target_indices = est_indices
            .min(max_i_limit)
            .max(self.cap_indices.min(max_i_limit))
            .max(6);

        let prev_v_cap = self.out_vertices.as_ref().map(|h| h.region().capacity());
        let prev_i_cap = self.out_indices.as_ref().map(|h| h.region().capacity());
        // In a dense wood the spare space of each standing group adds up.
        // Keep 3% spare on these allocations. Never shrink an existing
        // buffer, and let demand grow past this reserve as usual.
        let room = |bytes: u64, held: Option<u64>| {
            if woodland {
                (bytes + bytes / 32)
                    .max(held.unwrap_or(0))
                    .min(storage_hard_limit)
            } else {
                storage_hard_limit
            }
        };
        buffer::reserve_clamped(
            gpu,
            &mut self.out_vertices,
            "forest curve out_vertices",
            wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_SRC,
            target_verts * VERTEX_BYTES,
            room(target_verts * VERTEX_BYTES, prev_v_cap),
        )?;
        buffer::reserve_clamped(
            gpu,
            &mut self.out_indices,
            "forest curve out_indices",
            wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_SRC,
            target_indices * INDEX_BYTES,
            room(target_indices * INDEX_BYTES, prev_i_cap),
        )?;
        let changed = self.out_vertices.as_ref().map(|h| h.region().capacity()) != prev_v_cap
            || self.out_indices.as_ref().map(|h| h.region().capacity()) != prev_i_cap;
        if changed {
            self.read = Some(
                gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("wood vertices and strip ends"),
                    layout: &crate::forest::batch::wood_layout(gpu),
                    entries: &[wgpu::BindGroupEntry {
                        binding: 0,
                        resource: self
                            .out_vertices
                            .as_ref()
                            .unwrap()
                            .buffer()
                            .as_entire_binding(),
                    }],
                }),
            );
            self.out_gen = self.out_gen.wrapping_add(1);
        }
        self.last_max_v = (self.out_vertices.as_ref().unwrap().region().capacity() / VERTEX_BYTES)
            .min(u64::from(u32::MAX)) as u32;
        self.last_max_i = ((self.out_indices.as_ref().unwrap().region().capacity() / INDEX_BYTES)
            .min(u64::from(u32::MAX)) as u32
            / 6)
            * 6;
        Ok(changed)
    }

    pub(super) fn reset_caps(&mut self) {
        self.read = None;
        self.out_vertices = None;
        self.out_indices = None;
        self.out_gen = self.out_gen.wrapping_add(1);
        self.cap_vertices = 0;
        self.cap_indices = 0;
        self.last_max_v = 0;
        self.last_max_i = 0;
        self.pending_growth = false;
    }
}

/// Per-page scan scratch and indirect draw arguments targeting the shared
/// `SharedCurveOutput` vertex/index buffer pair.
pub(crate) struct TessellateSlot {
    config: Owned,
    jobs: Option<Held>,
    scan_blocks: Option<Held>,
    dense: Owned,
    draw_args: Owned,
    feedback: CurveFeedback,
    jobs_gen: u64,
    scan_gen: u64,
    groups: Option<PassGroups>,
    cache_key: Option<SlotCacheKey>,
    active_segments: u32,
    row_groups: u32,
    groups_total: u32,
    dirty: bool,
}

impl TessellateSlot {
    pub(super) fn new(gpu: &Gpu) -> Self {
        let config = Owned::create(
            gpu,
            &wgpu::BufferDescriptor {
                label: Some("forest curve config"),
                size: size_of::<CurveFrameConfig>() as u64,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            },
        );
        let draw_args = Owned::create(
            gpu,
            &wgpu::BufferDescriptor {
                label: Some("forest curve draw_args"),
                size: DRAW_ARGS_BYTES,
                usage: wgpu::BufferUsages::STORAGE
                    | wgpu::BufferUsages::INDIRECT
                    | wgpu::BufferUsages::COPY_SRC
                    | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            },
        );
        let dense = Owned::create(
            gpu,
            &wgpu::BufferDescriptor {
                label: Some("forest curve dense slices"),
                size: size_of_val(&DENSE_ARGS) as u64,
                usage: wgpu::BufferUsages::STORAGE
                    | wgpu::BufferUsages::INDIRECT
                    | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            },
        );
        Self {
            config,
            dense,
            jobs: None,
            scan_blocks: None,
            draw_args,
            feedback: CurveFeedback::new(gpu),
            jobs_gen: 0,
            scan_gen: 0,
            groups: None,
            cache_key: None,
            active_segments: 0,
            row_groups: 0,
            groups_total: 0,
            dirty: false,
        }
    }

    pub(super) fn invalidate(&mut self) {
        self.cache_key = None;
    }

    pub(super) fn mark_idle(&mut self) {
        self.active_segments = 0;
        self.dirty = false;
        self.cache_key = None;
        self.feedback.set_idle();
    }

    pub(super) fn dirty(&self) -> bool {
        self.dirty && self.active_segments > 0
    }

    pub(super) fn complete(&self) -> bool {
        !self.is_active() || (!self.dirty && self.feedback.complete())
    }

    pub(super) fn is_active(&self) -> bool {
        self.active_segments > 0
    }

    #[cfg(test)]
    pub(super) fn active_segments(&self) -> u32 {
        self.active_segments
    }

    pub(super) fn last_triangles(&self) -> u32 {
        if self.active_segments == 0 {
            0
        } else {
            self.feedback.last_drawn_indices() / 3
        }
    }

    pub(super) fn poll_feedback(&mut self, gpu: &Gpu) -> (bool, u64, u64) {
        let _ = self.feedback.read(gpu);
        let grew = self.feedback.take_growth();
        if grew {
            self.cache_key = None;
        }
        (
            grew,
            self.feedback.demand_vertices(),
            self.feedback.demand_indices(),
        )
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn read_drawn_triangles_blocking(&mut self, gpu: &Gpu) -> (u32, bool, u64, u64) {
        if self.active_segments == 0 {
            return (0, false, 0, 0);
        }
        let indices = self.feedback.read_blocking(gpu, &self.draw_args);
        (
            indices / 3,
            self.feedback.has_pending_growth(),
            self.feedback.demand_vertices(),
            self.feedback.demand_indices(),
        )
    }

    pub(super) fn draw_args(&self) -> Option<&wgpu::Buffer> {
        (self.active_segments > 0).then_some(&self.draw_args)
    }

    pub(super) fn bytes(&self) -> u64 {
        let held = |h: &Option<Held>| h.as_ref().map_or(0, |b| b.buffer().size());
        self.config.size()
            + held(&self.jobs)
            + held(&self.scan_blocks)
            + self.dense.size()
            + self.draw_args.size()
            + self.feedback.bytes()
    }

    pub(super) fn matches_cache(&self, key: &SlotCacheKey, active_segments: u32) -> bool {
        self.cache_key.as_ref() == Some(key) && self.active_segments == active_segments
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn prepare(
        &mut self,
        gpu: &Gpu,
        pipelines: &mut CurvePipelines,
        page: &CurvePage,
        trees_buf: &wgpu::Buffer,
        trees_gen: u64,
        max_trees: u32,
        jobs: &[CurveJobGpu],
        active_segments: u32,
        mut cfg: CurveFrameConfig,
        key: SlotCacheKey,
        shared: &SharedCurveOutput,
        storage_hard_limit: u64,
    ) -> Result<()> {
        if jobs.is_empty() || active_segments == 0 {
            self.mark_idle();
            return Ok(());
        }
        let (Some(points_buf), Some(segs_buf)) = (page.points_buffer(), page.segments_buffer())
        else {
            self.mark_idle();
            return Ok(());
        };
        let Some((out_vertices, out_indices)) = shared.buffers() else {
            self.mark_idle();
            return Ok(());
        };

        let segs_u64 = u64::from(active_segments);
        let block_count = active_segments.div_ceil(256).max(1);
        let reserve_or_write = |slot: &mut Option<Held>, label, bytes: u64, data: Option<&[u8]>| {
            let prev = slot.as_ref().map(|h| h.region().capacity());
            match data {
                Some(raw) => buffer::write_clamped(
                    gpu,
                    slot,
                    label,
                    wgpu::BufferUsages::STORAGE,
                    raw,
                    storage_hard_limit,
                )?,
                None => buffer::reserve_clamped(
                    gpu,
                    slot,
                    label,
                    wgpu::BufferUsages::STORAGE,
                    bytes,
                    storage_hard_limit,
                )?,
            }
            Ok::<bool, crate::device::RenderError>(
                slot.as_ref().map(|h| h.region().capacity()) != prev,
            )
        };
        if reserve_or_write(
            &mut self.jobs,
            "forest curve jobs",
            0,
            Some(bytemuck::cast_slice(jobs)),
        )? {
            self.jobs_gen = self.jobs_gen.wrapping_add(1);
        }
        let c1 = reserve_or_write(
            &mut pipelines.workspace,
            "forest curve segment_work",
            ((segs_u64 + DENSE_SLICES) * SEGMENT_WORK_BYTES)
                .min(storage_hard_limit.max(segs_u64 * SEGMENT_WORK_BYTES)),
            None,
        )?;
        let c2 = reserve_or_write(
            &mut self.scan_blocks,
            "forest curve scan_blocks",
            u64::from(block_count) * BLOCK_BYTES,
            None,
        )?;
        // Each slot emits its last slice before the next slot counts. Bind
        // the largest workspace once at dispatch, so growing it while preparing
        // a later slot cannot leave earlier slots with an obsolete binding.
        if c1 {
            pipelines.workspace_group = Some(
                gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("forest curve workspace"),
                    layout: &pipelines.workspace_layout,
                    entries: &[wgpu::BindGroupEntry {
                        binding: 0,
                        resource: pipelines
                            .workspace
                            .as_ref()
                            .unwrap()
                            .buffer()
                            .as_entire_binding(),
                    }],
                }),
            );
        }
        if c2 {
            self.scan_gen = self.scan_gen.wrapping_add(1);
        }

        let groups_total = active_segments.div_ceil(256).max(1);
        let row_groups = groups_total.min(gpu.device.limits().max_compute_workgroups_per_dimension);
        let (max_vertices, max_indices) = shared.max_counts();

        cfg.segment_count = active_segments;
        cfg.block_count = block_count;
        cfg.row_groups = row_groups;
        cfg.job_count = jobs.len() as u32;
        cfg.strips[0] = shared.packed as u32;
        cfg.max_vertices = max_vertices;
        cfg.max_indices = max_indices;
        cfg.max_trees = max_trees.max(1);
        gpu.queue
            .write_buffer(&self.config, 0, bytemuck::bytes_of(&cfg));
        gpu.queue
            .write_buffer(&self.dense, 0, bytemuck::cast_slice(&DENSE_ARGS));
        self.feedback.record_limits(max_vertices, max_indices);

        let bind_key: BindKey = (
            page.points_gen,
            page.segments_gen,
            trees_gen,
            self.jobs_gen,
            self.scan_gen,
            shared.out_gen(),
        );
        if self.groups.as_ref().is_none_or(|g| g.key != bind_key) {
            self.groups = Some(build_groups(
                gpu,
                pipelines,
                bind_key,
                &self.config,
                points_buf,
                segs_buf,
                trees_buf,
                self.jobs.as_ref().unwrap().buffer(),
                &self.dense,
                self.scan_blocks.as_ref().unwrap().buffer(),
                &self.draw_args,
                shared.cursor_buffer(),
                out_vertices,
                out_indices,
            ));
        }

        self.cache_key = Some(key);
        self.active_segments = active_segments;
        self.row_groups = row_groups;
        self.groups_total = groups_total;
        self.dirty = true;
        Ok(())
    }

    pub(super) fn dispatch(&self, pipelines: &CurvePipelines, pass: &mut wgpu::ComputePass<'_>) {
        if !self.dirty || self.active_segments == 0 {
            return;
        }
        let Some(groups) = &self.groups else { return };
        let rx = self.row_groups;
        let ry = self.groups_total.div_ceil(rx.max(1)).max(1);
        for (pipeline, group, x, y) in [
            (&pipelines.count, &groups.count, rx, ry),
            (&pipelines.scan_local, &groups.scan_local, rx, ry),
            (&pipelines.scan_blocks, &groups.scan_blocks, 1, 1),
            (&pipelines.scan_add, &groups.scan_add, rx, ry),
            // Two lanes per segment, 64 lanes per workgroup.
            (&pipelines.emit, &groups.emit, rx, ry * 8),
        ] {
            pass.set_pipeline(pipeline);
            pass.set_bind_group(1, group, &[]);
            pass.dispatch_workgroups(x, y, 1);
        }
        pass.set_pipeline(&pipelines.emit_slices);
        pass.dispatch_workgroups_indirect(&self.dense, 0);
    }

    pub(super) fn finish(&mut self, encoder: &mut wgpu::CommandEncoder) {
        if self.dirty && self.active_segments > 0 {
            self.feedback.request_copy();
            self.dirty = false;
        }
        if self.active_segments > 0 {
            self.feedback.copy(encoder, &self.draw_args);
        }
    }

    pub(super) fn submitted(&mut self) {
        self.feedback.map();
    }
}

pub(super) fn check_demand_limits(
    demand_v: u64,
    demand_i: u64,
    storage_hard_limit: u64,
) -> Result<()> {
    let req_v_bytes = demand_v.saturating_mul(VERTEX_BYTES);
    if demand_v > u64::from(u32::MAX) || req_v_bytes > storage_hard_limit {
        return Err(RenderError::Oversize {
            buffer: "forest curve out_vertices",
            bytes: req_v_bytes,
            limit: storage_hard_limit,
        });
    }
    let req_i_bytes = demand_i.saturating_mul(INDEX_BYTES);
    if demand_i > u64::from(u32::MAX) || req_i_bytes > storage_hard_limit {
        return Err(RenderError::Oversize {
            buffer: "forest curve out_indices",
            bytes: req_i_bytes,
            limit: storage_hard_limit,
        });
    }
    Ok(())
}
