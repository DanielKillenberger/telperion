//! Shared paged GPU curve arena and view-evaluated wood tessellation for
//! non-Hero forest trees.
//!
//! Stores filtered, chord-simplified `CurvePoint` runs and `CurveSegmentGpu`
//! records once per unique placed tree, then dynamically tessellates all
//! active `Mid`/`Far` segments on the GPU based on camera frustum and
//! projected pixel radius into a shared indirect vertex/index buffer pair.

mod feedback;
mod pack;
mod pipeline;
mod tessellate;
#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests;

pub(crate) use pack::CurveSpan;
use pack::{pack_tree_curve, CurveJobGpu, CurvePage, POINT_BYTES, SEGMENT_BYTES};

use telperion_core::surface::Curve;

use crate::{
    device::{Gpu, RenderError, Result},
    forest::{gpu_table::ForestGpuTable, tree::ForestTree, ForestTier},
    pass::aspect_of,
    select::frame::{pixels_per_metre, planes},
    Camera,
};
use pipeline::CurvePipelines;
use tessellate::{CurveFrameConfig, TessellateSlot};

const CURVE_PAGE_BYTES: u64 = 128 * 1024 * 1024 - 4096;
/// Worst-case indices per segment (`sides = 12` -> `6 * 12 = 72` indices),
/// capping single-page segment counts so prefix-sum `u32` totals cannot wrap.
const WORST_INDICES_PER_SEGMENT: u64 = 72;
pub(super) const PAGE_SEGMENT_CEILING: u64 = (u32::MAX as u64) / WORST_INDICES_PER_SEGMENT;

/// Shared paged GPU curve arena and view-evaluated compute tessellator.
pub(crate) struct ForestCurveArena {
    pages: Vec<CurvePage>,
    slots: Vec<(TessellateSlot, TessellateSlot)>,
    pipelines: Option<CurvePipelines>,
    page_cap: u64,
    storage_hard_limit: u64,
}

impl ForestCurveArena {
    pub(crate) fn new(gpu: &Gpu) -> Self {
        let mut arena = Self::with_limits(&gpu.device.limits());
        arena.pipelines = Some(CurvePipelines::new(gpu));
        arena
    }

    pub(crate) fn with_limits(limits: &wgpu::Limits) -> Self {
        let storage_hard_limit = limits
            .max_buffer_size
            .min(limits.max_storage_buffer_binding_size)
            & !3;
        Self {
            pages: Vec::new(),
            slots: Vec::new(),
            pipelines: None,
            page_cap: CURVE_PAGE_BYTES.min(storage_hard_limit),
            storage_hard_limit,
        }
    }

    #[cfg(test)]
    pub(crate) fn new_with_limits(gpu: &Gpu, limits: &wgpu::Limits) -> Self {
        let mut arena = Self::with_limits(limits);
        arena.pipelines = Some(CurvePipelines::new(gpu));
        arena
    }

    /// Simplifies and packs `curve` for `tree_id` into the arena, creating a
    /// new storage page when the current page would exceed `page_cap` or the
    /// `u32` output prefix-sum segment bound.
    pub(crate) fn push_curve(&mut self, tree_id: u32, curve: &Curve) -> Result<Option<CurveSpan>> {
        let (points, segments) = pack_tree_curve(tree_id, curve);
        if points.is_empty() || segments.is_empty() {
            return Ok(None);
        }
        let p_bytes = (points.len() as u64)
            .checked_mul(POINT_BYTES)
            .unwrap_or(u64::MAX);
        if points.len() > u32::MAX as usize || p_bytes > self.storage_hard_limit {
            return Err(RenderError::Oversize {
                buffer: "forest curve arena points",
                bytes: p_bytes,
                limit: self.storage_hard_limit,
            });
        }
        let s_bytes = (segments.len() as u64)
            .checked_mul(SEGMENT_BYTES)
            .unwrap_or(u64::MAX);
        let seg_limit = self
            .storage_hard_limit
            .min(PAGE_SEGMENT_CEILING * SEGMENT_BYTES);
        if segments.len() as u64 > PAGE_SEGMENT_CEILING || s_bytes > self.storage_hard_limit {
            return Err(RenderError::Oversize {
                buffer: "forest curve arena segments",
                bytes: s_bytes,
                limit: seg_limit,
            });
        }

        let needs_new_page = self.pages.last().is_none_or(|p| {
            let next_p = p.points_cpu.len() as u64 + points.len() as u64;
            let next_s = p.segments_cpu.len() as u64 + segments.len() as u64;
            !p.points_cpu.is_empty()
                && (next_p > u64::from(u32::MAX)
                    || next_s > PAGE_SEGMENT_CEILING
                    || next_p.saturating_mul(POINT_BYTES) > self.page_cap
                    || next_s.saturating_mul(SEGMENT_BYTES) > self.page_cap)
        });
        if needs_new_page {
            self.pages.push(CurvePage::new());
        }
        let page_idx = (self.pages.len() - 1) as u32;
        let page = self.pages.last_mut().unwrap();
        let pt_base = page.points_cpu.len() as u32;
        let first_segment = page.segments_cpu.len() as u32;
        let segment_count = segments.len() as u32;

        page.points_cpu.extend_from_slice(&points);
        page.segments_cpu.reserve(segments.len());
        for mut seg in segments {
            seg.p0 += pt_base;
            seg.p1 += pt_base;
            page.segments_cpu.push(seg);
        }

        Ok(Some(CurveSpan {
            page: page_idx,
            first_segment,
            segment_count,
        }))
    }

    pub(crate) fn sync(&mut self, gpu: &Gpu) {
        let limit = self.storage_hard_limit;
        for page in &mut self.pages {
            page.sync(gpu, limit);
        }
        if self.pipelines.is_some() {
            while self.slots.len() < self.pages.len() {
                self.slots
                    .push((TessellateSlot::new(gpu), TessellateSlot::new(gpu)));
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn prepare(
        &mut self,
        gpu: &Gpu,
        gpu_table: &ForestGpuTable,
        trees: &[ForestTree],
        tiers: &[ForestTier],
        fading: &[usize],
        revision: u64,
        camera: &Camera,
        viewport: (u32, u32),
        culling: bool,
    ) -> Result<()> {
        let mut visible: Vec<(CurveSpan, bool, f64)> = Vec::new();
        for (i, (tree, &tier)) in trees.iter().zip(tiers).enumerate() {
            let is_fading = fading.contains(&i);
            let include = matches!(tier, ForestTier::Mid | ForestTier::Far)
                || (tier == ForestTier::Hero && is_fading);
            if !include {
                continue;
            }
            if let Some(span) = tree.curve_span {
                let centre = (tree.world_bounds.min + tree.world_bounds.max) * 0.5;
                visible.push((span, is_fading, (centre - camera.position).length_squared()));
            }
        }
        visible.sort_by(|a, b| a.2.total_cmp(&b.2));
        self.prepare_selected(
            gpu, gpu_table, &visible, revision, camera, viewport, culling,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn prepare_selected(
        &mut self,
        gpu: &Gpu,
        gpu_table: &ForestGpuTable,
        visible: &[(CurveSpan, bool, f64)],
        revision: u64,
        camera: &Camera,
        viewport: (u32, u32),
        culling: bool,
    ) -> Result<()> {
        self.sync(gpu);
        let Some(pipelines) = self.pipelines.as_ref() else {
            return Ok(());
        };
        let Some(trees_buf) = gpu_table.trees_buffer() else {
            for (steady, fade) in &mut self.slots {
                steady.mark_idle();
                fade.mark_idle();
            }
            return Ok(());
        };
        let trees_gen = gpu_table.generations().0;
        let max_trees = gpu_table.trees().len() as u32;
        let n_pages = self.pages.len();
        let mut steady_jobs: Vec<(Vec<CurveJobGpu>, u32)> = vec![(Vec::new(), 0); n_pages];
        let mut fade_jobs: Vec<(Vec<CurveJobGpu>, u32)> = vec![(Vec::new(), 0); n_pages];
        for &(span, is_fading, _) in visible {
            let target = if is_fading {
                &mut fade_jobs
            } else {
                &mut steady_jobs
            };
            if let Some((jobs, off)) = target.get_mut(span.page as usize) {
                jobs.push(CurveJobGpu {
                    first_seg: span.first_segment,
                    seg_count: span.segment_count,
                    out_offset: *off,
                    _pad: 0,
                });
                *off = off.saturating_add(span.segment_count);
            }
        }

        let cfg = frame_config(camera, viewport, culling);
        for (p, page) in self.pages.iter().enumerate() {
            let (steady, fade) = &mut self.slots[p];
            steady.prepare(
                gpu,
                pipelines,
                page,
                trees_buf,
                trees_gen,
                max_trees,
                &steady_jobs[p].0,
                steady_jobs[p].1,
                cfg,
                revision,
                camera,
                viewport,
                self.storage_hard_limit,
            )?;
            fade.prepare(
                gpu,
                pipelines,
                page,
                trees_buf,
                trees_gen,
                max_trees,
                &fade_jobs[p].0,
                fade_jobs[p].1,
                cfg,
                revision,
                camera,
                viewport,
                self.storage_hard_limit,
            )?;
        }
        Ok(())
    }

    pub(crate) fn dirty(&self) -> bool {
        self.slots
            .iter()
            .any(|(steady, fade)| steady.dirty() || fade.dirty())
    }

    pub(crate) fn dispatch(&self, pass: &mut wgpu::ComputePass<'_>) {
        let Some(pipelines) = self.pipelines.as_ref() else {
            return;
        };
        for (steady, fade) in &self.slots {
            steady.dispatch(pipelines, pass);
            fade.dispatch(pipelines, pass);
        }
    }

    pub(crate) fn finish(&mut self, encoder: &mut wgpu::CommandEncoder) {
        for (steady, fade) in &mut self.slots {
            steady.finish(encoder);
            fade.finish(encoder);
        }
    }

    pub(crate) fn submitted(&mut self) {
        for (steady, fade) in &mut self.slots {
            steady.submitted();
            fade.submitted();
        }
    }

    pub(crate) fn draw_targets(
        &self,
        crossfade: bool,
    ) -> impl Iterator<Item = (&wgpu::Buffer, &wgpu::Buffer, &wgpu::Buffer, u32)> {
        self.slots.iter().filter_map(move |(steady, fade)| {
            let slot = if crossfade { fade } else { steady };
            slot.draw_buffers()
                .map(|(v, i, args)| (v, i, args, slot.last_triangles()))
        })
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn read_drawn_triangles_blocking(&mut self, gpu: &Gpu) -> Result<(u32, bool)> {
        let mut total_tris = 0u32;
        let mut needs_redraw = false;
        let limit = self.storage_hard_limit;
        for (steady, fade) in &mut self.slots {
            let (st, s_grow) = steady.read_drawn_triangles_blocking(gpu, limit)?;
            let (ft, f_grow) = fade.read_drawn_triangles_blocking(gpu, limit)?;
            total_tris = total_tris.saturating_add(st).saturating_add(ft);
            needs_redraw |= s_grow || f_grow;
        }
        Ok((total_tris, needs_redraw))
    }

    pub(crate) fn invalidate(&mut self) {
        for (steady, fade) in &mut self.slots {
            steady.invalidate();
            fade.invalidate();
        }
    }

    pub(crate) fn clear(&mut self) {
        self.pages.clear();
        self.slots.clear();
    }

    pub(crate) fn resident_bytes(&self) -> u64 {
        self.pages.iter().map(CurvePage::resident_bytes).sum()
    }

    pub(crate) fn transient_bytes(&self) -> u64 {
        self.slots
            .iter()
            .map(|(steady, fade)| steady.bytes() + fade.bytes())
            .sum()
    }

    pub(crate) fn bytes(&self) -> u64 {
        self.resident_bytes() + self.transient_bytes()
    }

    #[cfg(test)]
    pub(crate) fn pages(&self) -> &[CurvePage] {
        &self.pages
    }

    #[cfg(test)]
    pub(crate) fn slots(&self) -> &[(TessellateSlot, TessellateSlot)] {
        &self.slots
    }

    #[cfg(test)]
    pub(crate) fn set_storage_limit_for_test(&mut self, limit: u64) {
        self.storage_hard_limit = limit & !3;
    }

    #[cfg(test)]
    pub(crate) fn set_speculative_vert_cap_for_test(&mut self, cap: Option<u64>) {
        for (steady, fade) in &mut self.slots {
            steady.set_test_speculative_vert_cap(cap);
            fade.set_test_speculative_vert_cap(cap);
        }
    }
}

fn frame_config(camera: &Camera, viewport: (u32, u32), culling: bool) -> CurveFrameConfig {
    let aspect = aspect_of(viewport);
    let view_proj = camera.view_projection(aspect);
    let raw_fwd = camera.target - camera.position;
    let fwd = if raw_fwd.length_squared() > 1e-12 {
        raw_fwd.normalized()
    } else {
        telperion_core::math::Vec3::new(0.0, 0.0, -1.0)
    };
    let ppm = pixels_per_metre(f64::from(viewport.1.max(1)), camera.field_of_view) as f32;
    CurveFrameConfig {
        eye: [
            camera.position.x as f32,
            camera.position.y as f32,
            camera.position.z as f32,
            (camera.near as f32).max(1e-4),
        ],
        forward: [fwd.x as f32, fwd.y as f32, fwd.z as f32, ppm],
        planes: planes(&view_proj),
        segment_count: 0,
        block_count: 0,
        row_groups: 0,
        job_count: 0,
        max_vertices: 0,
        max_indices: 0,
        max_trees: 0,
        culling: u32::from(culling),
    }
}
