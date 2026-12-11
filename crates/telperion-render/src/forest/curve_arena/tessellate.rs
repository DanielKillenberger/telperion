//! Transient GPU tessellation buffers and dispatch helpers for `ForestCurveArena`.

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
const SEG_COUNT_BYTES: u64 = 8;
const SEG_OFFSET_BYTES: u64 = 8;
const BLOCK_BYTES: u64 = 8;
const SMALL_ACTIVE_SEGS: u64 = 25_000;

/// Uniform parameters read by `forest_curve.wgsl` (`160` bytes, 16-byte aligned).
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
    pub culling: u32,
}

#[derive(Clone, PartialEq)]
struct SlotCacheKey {
    revision: u64,
    points_gen: u64,
    segments_gen: u64,
    trees_gen: u64,
    detail_hash: u64,
    camera: Camera,
    viewport: (u32, u32),
    culling: u32,
    jobs: Vec<CurveJobGpu>,
}

/// Reusable GPU buffers and indirect draw output for one compute pass (`steady` or `fade`).
pub(crate) struct TessellateSlot {
    config: Owned,
    jobs: Option<Held>,
    seg_counts: Option<Held>,
    seg_offsets: Option<Held>,
    scan_blocks: Option<Held>,
    draw_args: Owned,
    out_vertices: Option<Held>,
    out_indices: Option<Held>,
    feedback: CurveFeedback,
    jobs_gen: u64,
    scan_gen: u64,
    out_gen: u64,
    groups: Option<PassGroups>,
    cache_key: Option<SlotCacheKey>,
    active_segments: u32,
    row_groups: u32,
    groups_total: u32,
    dirty: bool,
    #[cfg(test)]
    test_speculative_vert_cap: Option<u64>,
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
        Self {
            config,
            jobs: None,
            seg_counts: None,
            seg_offsets: None,
            scan_blocks: None,
            draw_args,
            out_vertices: None,
            out_indices: None,
            feedback: CurveFeedback::new(gpu),
            jobs_gen: 0,
            scan_gen: 0,
            out_gen: 0,
            groups: None,
            cache_key: None,
            active_segments: 0,
            row_groups: 0,
            groups_total: 0,
            dirty: false,
            #[cfg(test)]
            test_speculative_vert_cap: None,
        }
    }

    #[cfg(test)]
    pub(super) fn set_test_speculative_vert_cap(&mut self, cap: Option<u64>) {
        self.test_speculative_vert_cap = cap;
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

    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn read_drawn_triangles_blocking(
        &mut self,
        gpu: &Gpu,
        storage_hard_limit: u64,
    ) -> Result<(u32, bool)> {
        if self.active_segments == 0 {
            return Ok((0, false));
        }
        let indices = self.feedback.read_blocking(gpu, &self.draw_args);
        if let Err(err) = check_demand_limits(
            self.feedback.demand_vertices(),
            self.feedback.demand_indices(),
            storage_hard_limit,
        ) {
            self.mark_idle();
            return Err(err);
        }
        Ok((indices / 3, self.feedback.has_pending_growth()))
    }

    pub(super) fn draw_buffers(&self) -> Option<(&wgpu::Buffer, &wgpu::Buffer, &wgpu::Buffer)> {
        if self.active_segments == 0 {
            return None;
        }
        Some((
            self.out_vertices.as_ref()?.buffer(),
            self.out_indices.as_ref()?.buffer(),
            &self.draw_args,
        ))
    }

    #[cfg(test)]
    pub(super) fn caps(&self) -> (u64, u64) {
        self.feedback.caps()
    }

    pub(super) fn bytes(&self) -> u64 {
        let held = |h: &Option<Held>| h.as_ref().map_or(0, |b| b.buffer().size());
        self.config.size()
            + held(&self.jobs)
            + held(&self.seg_counts)
            + held(&self.seg_offsets)
            + held(&self.scan_blocks)
            + self.draw_args.size()
            + held(&self.out_vertices)
            + held(&self.out_indices)
            + self.feedback.bytes()
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn prepare(
        &mut self,
        gpu: &Gpu,
        pipelines: &CurvePipelines,
        page: &CurvePage,
        trees_buf: &wgpu::Buffer,
        trees_gen: u64,
        max_trees: u32,
        jobs: &[CurveJobGpu],
        active_segments: u32,
        mut cfg: CurveFrameConfig,
        revision: u64,
        detail_hash: u64,
        camera: &Camera,
        viewport: (u32, u32),
        storage_hard_limit: u64,
    ) -> Result<()> {
        let _ = self.feedback.read(gpu);
        if self.feedback.take_growth() {
            self.cache_key = None;
        }
        if jobs.is_empty() || active_segments == 0 {
            self.mark_idle();
            return Ok(());
        }
        if let Err(err) = check_demand_limits(
            self.feedback.demand_vertices(),
            self.feedback.demand_indices(),
            storage_hard_limit,
        ) {
            self.mark_idle();
            return Err(err);
        }
        let (Some(points_buf), Some(segs_buf)) = (page.points_buffer(), page.segments_buffer())
        else {
            self.mark_idle();
            return Ok(());
        };
        let key = SlotCacheKey {
            revision,
            points_gen: page.points_gen,
            segments_gen: page.segments_gen,
            trees_gen,
            detail_hash,
            camera: *camera,
            viewport,
            culling: cfg.culling,
            jobs: jobs.to_vec(),
        };
        if self.cache_key.as_ref() == Some(&key) && self.active_segments == active_segments {
            self.dirty = false;
            return Ok(());
        }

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
            &mut self.seg_counts,
            "forest curve seg_counts",
            segs_u64 * SEG_COUNT_BYTES,
            None,
        )?;
        let c2 = reserve_or_write(
            &mut self.seg_offsets,
            "forest curve seg_offsets",
            segs_u64 * SEG_OFFSET_BYTES,
            None,
        )?;
        let c3 = reserve_or_write(
            &mut self.scan_blocks,
            "forest curve scan_blocks",
            u64::from(block_count) * BLOCK_BYTES,
            None,
        )?;
        if c1 || c2 || c3 {
            self.scan_gen = self.scan_gen.wrapping_add(1);
        }

        let (est_verts, est_indices) = if segs_u64 <= SMALL_ACTIVE_SEGS {
            (segs_u64 * 24, segs_u64 * 72)
        } else {
            (
                ((segs_u64 / 2).saturating_add(500_000)).min(segs_u64 * 24),
                (segs_u64.saturating_add(900_000)).min(segs_u64 * 72),
            )
        };
        let max_v_limit = (storage_hard_limit / VERTEX_BYTES).min(u64::from(u32::MAX));
        let max_i_limit = (storage_hard_limit / INDEX_BYTES).min(u64::from(u32::MAX));
        #[cfg(test)]
        let est_verts = self.test_speculative_vert_cap.take().unwrap_or(est_verts);
        let target_verts = est_verts
            .min(max_v_limit)
            .max(self.feedback.cap_vertices().min(max_v_limit))
            .max(1);
        let target_indices = est_indices
            .min(max_i_limit)
            .max(self.feedback.cap_indices().min(max_i_limit))
            .max(6);

        let prev_v_cap = self.out_vertices.as_ref().map(|h| h.region().capacity());
        let prev_i_cap = self.out_indices.as_ref().map(|h| h.region().capacity());
        buffer::reserve_clamped(
            gpu,
            &mut self.out_vertices,
            "forest curve out_vertices",
            wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_SRC,
            target_verts * VERTEX_BYTES,
            storage_hard_limit,
        )?;
        buffer::reserve_clamped(
            gpu,
            &mut self.out_indices,
            "forest curve out_indices",
            wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_SRC,
            target_indices * INDEX_BYTES,
            storage_hard_limit,
        )?;
        if self.out_vertices.as_ref().map(|h| h.region().capacity()) != prev_v_cap
            || self.out_indices.as_ref().map(|h| h.region().capacity()) != prev_i_cap
        {
            self.out_gen = self.out_gen.wrapping_add(1);
        }

        let groups_total = active_segments.div_ceil(256).max(1);
        let row_groups = groups_total.min(gpu.device.limits().max_compute_workgroups_per_dimension);
        let max_vertices = (self.out_vertices.as_ref().unwrap().region().capacity() / VERTEX_BYTES)
            .min(u64::from(u32::MAX)) as u32;
        let max_indices = ((self.out_indices.as_ref().unwrap().region().capacity() / INDEX_BYTES)
            .min(u64::from(u32::MAX)) as u32
            / 6)
            * 6;

        cfg.segment_count = active_segments;
        cfg.block_count = block_count;
        cfg.row_groups = row_groups;
        cfg.job_count = jobs.len() as u32;
        cfg.max_vertices = max_vertices;
        cfg.max_indices = max_indices;
        cfg.max_trees = max_trees.max(1);
        gpu.queue
            .write_buffer(&self.config, 0, bytemuck::bytes_of(&cfg));
        self.feedback.record_limits(max_vertices, max_indices);

        let bind_key: BindKey = (
            page.points_gen,
            page.segments_gen,
            trees_gen,
            self.jobs_gen,
            self.scan_gen,
            self.out_gen,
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
                self.seg_counts.as_ref().unwrap().buffer(),
                self.seg_offsets.as_ref().unwrap().buffer(),
                self.scan_blocks.as_ref().unwrap().buffer(),
                &self.draw_args,
                self.out_vertices.as_ref().unwrap().buffer(),
                self.out_indices.as_ref().unwrap().buffer(),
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
            (&pipelines.emit, &groups.emit, rx, ry),
        ] {
            pass.set_pipeline(pipeline);
            pass.set_bind_group(0, group, &[]);
            pass.dispatch_workgroups(x, y, 1);
        }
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

fn check_demand_limits(demand_v: u64, demand_i: u64, storage_hard_limit: u64) -> Result<()> {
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
