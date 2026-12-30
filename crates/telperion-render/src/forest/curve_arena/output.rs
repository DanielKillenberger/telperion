//! One output of the wood's tessellation: the slots that scan its trees' pages
//! and the vertex and index buffers they share.
use super::{
    frame_config,
    pack::{CurveJobGpu, CurvePage, CurveSpan},
    pipeline::CurvePipelines,
    tessellate::{SharedCurveOutput, SlotCacheKey, TessellateSlot},
};
use crate::{
    device::{Gpu, Result},
    forest::gpu_table::ForestGpuTable,
    select::frame::pixels_per_metre,
    Camera,
};

/// What the wood is tessellated for.
#[derive(Clone, Copy)]
pub(super) struct WoodView<'a> {
    pub camera: &'a Camera,
    pub viewport: (u32, u32),
    /// How far past the view wood is kept, a share of its distance
    /// (`standing.rs`); below zero none is left out. The detail pages' own
    /// beside it, whose wood past the view still casts in a tight map.
    pub slack: f32,
    pub detail_slack: f32,
    pub revision: u64,
    pub bands: [[f32; 4]; crate::carving::MAX_CARVINGS],
    /// Whether these are a forest's nearest trees alone, too few for their
    /// number to make room for a carved trunk.
    pub carved_near: bool,
}

pub(super) struct WoodOutput {
    pub slots: Vec<(TessellateSlot, TessellateSlot)>,
    pub detail_slots: Vec<TessellateSlot>,
    pub shared: SharedCurveOutput,
}

impl WoodOutput {
    pub(super) fn new(gpu: &Gpu) -> Self {
        Self {
            slots: Vec::new(),
            detail_slots: Vec::new(),
            shared: SharedCurveOutput::new(gpu),
        }
    }

    /// Tessellates what `visible` and `detail_visible` name as `view` sees it,
    /// unless the last output still answers for exactly that.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn prepare(
        &mut self,
        gpu: &Gpu,
        pipelines: &mut CurvePipelines,
        limit: u64,
        pages: &[CurvePage],
        gpu_table: &ForestGpuTable,
        // Each with its middle's distance from the eye in metres.
        visible: &[(CurveSpan, bool, f64)],
        detail_visible: &[(CurveSpan, f64)],
        detail_pages: &[CurvePage],
        detail_hash: u64,
        view: &WoodView<'_>,
    ) -> Result<()> {
        let Some(trees_buf) = gpu_table.trees_buffer() else {
            self.idle();
            return Ok(());
        };

        let trees_gen = gpu_table.generations().0;
        let max_trees = gpu_table.trees().len() as u32;
        let n_pages = pages.len();
        let mut steady_jobs: Vec<(Vec<CurveJobGpu>, u32)> = vec![(Vec::new(), 0); n_pages];
        let mut fade_jobs: Vec<(Vec<CurveJobGpu>, u32)> = vec![(Vec::new(), 0); n_pages];
        let scale = pixels_per_metre(f64::from(view.viewport.1.max(1)), view.camera.field_of_view);
        let add = |(jobs, off): &mut (Vec<CurveJobGpu>, u32), span: CurveSpan, distance: f64| {
            jobs.push(span.job(*off));
            *off = off.saturating_add(span.segment_count);
            for job in span.twig_jobs(distance, scale, *off) {
                *off = off.saturating_add(job.seg_count);
                jobs.push(job);
            }
        };
        for &(span, is_fading, distance) in visible {
            let target = if is_fading {
                &mut fade_jobs
            } else {
                &mut steady_jobs
            };
            if let Some(jobs) = target.get_mut(span.page as usize) {
                add(jobs, span, distance);
            }
        }
        let mut detail_jobs: Vec<(Vec<CurveJobGpu>, u32)> =
            vec![(Vec::new(), 0); detail_pages.len()];
        for &(span, distance) in detail_visible {
            if let Some(jobs) = detail_jobs.get_mut(span.page as usize) {
                add(jobs, span, distance);
            }
        }

        self.tessellate(
            gpu,
            pipelines,
            limit,
            (pages, detail_pages),
            (trees_buf, trees_gen, max_trees),
            [steady_jobs, fade_jobs, detail_jobs],
            detail_hash,
            view,
        )
    }

    /// Tessellates each page's jobs as `view` sees them, unless the last output
    /// still answers for exactly that: `[steady, fading, detail]`, each with
    /// how many pieces its jobs name.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn tessellate(
        &mut self,
        gpu: &Gpu,
        pipelines: &mut CurvePipelines,
        limit: u64,
        (pages, detail_pages): (&[CurvePage], &[CurvePage]),
        (trees_buf, trees_gen, max_trees): (&wgpu::Buffer, u64, u32),
        [steady_jobs, fade_jobs, detail_jobs]: [Vec<(Vec<CurveJobGpu>, u32)>; 3],
        detail_hash: u64,
        view: &WoodView<'_>,
    ) -> Result<()> {
        let n_pages = pages.len();
        while self.slots.len() < pages.len() {
            self.slots
                .push((TessellateSlot::new(gpu), TessellateSlot::new(gpu)));
        }
        let shared = &mut self.shared;
        let detail_count_changed = self.detail_slots.len() != detail_pages.len();
        self.detail_slots.truncate(detail_pages.len());
        while self.detail_slots.len() < detail_pages.len() {
            self.detail_slots.push(TessellateSlot::new(gpu));
        }

        // Poll async feedback across all slots and check aggregate demand against limits.
        let mut any_growth = shared.take_pending_growth();
        let mut total_demand_v = 0u64;
        let mut total_demand_i = 0u64;
        for (steady, fade) in &mut self.slots {
            let (sg, sv, si) = steady.poll_feedback(gpu);
            let (fg, fv, fi) = fade.poll_feedback(gpu);
            any_growth |= sg || fg;
            total_demand_v = total_demand_v.saturating_add(sv).saturating_add(fv);
            total_demand_i = total_demand_i.saturating_add(si).saturating_add(fi);
        }
        for slot in &mut self.detail_slots {
            let (dg, dv, di) = slot.poll_feedback(gpu);
            any_growth |= dg;
            total_demand_v = total_demand_v.saturating_add(dv);
            total_demand_i = total_demand_i.saturating_add(di);
        }
        if total_demand_v > 0 || total_demand_i > 0 {
            if let Err(err) = shared.note_demand(total_demand_v, total_demand_i, limit) {
                self.idle();
                return Err(err);
            }
            any_growth |= shared.take_pending_growth();
        }

        let total_active_segments: u64 = steady_jobs
            .iter()
            .chain(&fade_jobs)
            .chain(&detail_jobs)
            .map(|(_, segs)| u64::from(*segs))
            .sum();
        if total_active_segments == 0 {
            self.idle();
            return Ok(());
        }

        let cfg = frame_config(view, view.slack);
        let detail_cfg = frame_config(view, view.detail_slack);
        let make_key =
            |page: &CurvePage, jobs: &[CurveJobGpu], d_hash: u64, slack: f32| SlotCacheKey {
                revision: view.revision,
                points_gen: page.points_gen,
                segments_gen: page.segments_gen,
                trees_gen,
                detail_hash: d_hash,
                camera: *view.camera,
                viewport: view.viewport,
                slack,
                jobs: jobs.to_vec(),
            };

        let mut steady_keys = Vec::with_capacity(n_pages);
        let mut fade_keys = Vec::with_capacity(n_pages);
        let mut detail_keys = Vec::with_capacity(detail_pages.len());
        let mut any_changed = any_growth || detail_count_changed;

        for (p, page) in pages.iter().enumerate() {
            let (steady, fade) = &self.slots[p];
            let sk = make_key(page, &steady_jobs[p].0, 0, cfg.slack);
            let fk = make_key(page, &fade_jobs[p].0, 0, cfg.slack);
            if steady_jobs[p].1 > 0 {
                any_changed |= !steady.matches_cache(&sk, steady_jobs[p].1);
            } else {
                any_changed |= steady.is_active();
            }
            if fade_jobs[p].1 > 0 {
                any_changed |= !fade.matches_cache(&fk, fade_jobs[p].1);
            } else {
                any_changed |= fade.is_active();
            }
            steady_keys.push(sk);
            fade_keys.push(fk);
        }
        for (p, page) in detail_pages.iter().enumerate() {
            let slot = &self.detail_slots[p];
            let dk = make_key(page, &detail_jobs[p].0, detail_hash, detail_cfg.slack);
            if detail_jobs[p].1 > 0 {
                any_changed |= !slot.matches_cache(&dk, detail_jobs[p].1);
            } else {
                any_changed |= slot.is_active();
            }
            detail_keys.push(dk);
        }

        if !any_changed && shared.buffers().is_some() {
            return Ok(());
        }

        let _ = shared.reserve(gpu, total_active_segments, view.carved_near, limit)?;

        // Any dirty frame re-packs all active slots from shared cursor = [0, 0]
        // into the single shared vertex/index buffer pair.
        for ((p, page), (sk, fk)) in pages
            .iter()
            .enumerate()
            .zip(steady_keys.into_iter().zip(fade_keys))
        {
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
                sk,
                shared,
                limit,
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
                fk,
                shared,
                limit,
            )?;
        }
        for ((p, page), dk) in detail_pages.iter().enumerate().zip(detail_keys) {
            self.detail_slots[p].prepare(
                gpu,
                pipelines,
                page,
                trees_buf,
                trees_gen,
                max_trees,
                &detail_jobs[p].0,
                detail_jobs[p].1,
                detail_cfg,
                dk,
                shared,
                limit,
            )?;
        }
        Ok(())
    }

    fn each(&self) -> impl Iterator<Item = &TessellateSlot> {
        let slots = self.slots.iter().flat_map(|(steady, fade)| [steady, fade]);
        slots.chain(&self.detail_slots)
    }

    fn each_mut(&mut self) -> impl Iterator<Item = &mut TessellateSlot> {
        let slots = (self.slots.iter_mut()).flat_map(|(steady, fade)| [steady, fade]);
        slots.chain(&mut self.detail_slots)
    }

    fn idle(&mut self) {
        self.each_mut().for_each(TessellateSlot::mark_idle);
    }

    pub(super) fn dirty(&self) -> bool {
        self.each().any(TessellateSlot::dirty)
    }

    pub(super) fn clear_cursor(&self, encoder: &mut wgpu::CommandEncoder) {
        if self.dirty() {
            self.shared.clear_cursor(encoder);
        }
    }

    pub(super) fn dispatch(&self, pipelines: &CurvePipelines, pass: &mut wgpu::ComputePass<'_>) {
        self.each().for_each(|slot| slot.dispatch(pipelines, pass));
    }

    pub(super) fn finish(&mut self, encoder: &mut wgpu::CommandEncoder) {
        self.each_mut().for_each(|slot| slot.finish(encoder));
    }

    pub(super) fn submitted(&mut self) {
        self.each_mut().for_each(|slot| slot.submitted());
    }

    /// What draws the steady trees of `page`, if any are drawn.
    pub(super) fn steady_target(
        &self,
        page: usize,
    ) -> Option<(&wgpu::Buffer, &wgpu::Buffer, &wgpu::Buffer, u32)> {
        let (v, i) = self.shared.buffers()?;
        let (steady, _) = self.slots.get(page)?;
        Some((v, i, steady.draw_args()?, steady.last_triangles()))
    }

    pub(super) fn draw_targets(
        &self,
        crossfade: bool,
    ) -> impl Iterator<Item = (&wgpu::Buffer, &wgpu::Buffer, &wgpu::Buffer, u32)> {
        let shared = self.shared.buffers();
        let base = self.slots.iter().filter_map(move |(steady, fade)| {
            let (v, i) = shared?;
            let slot = if crossfade { fade } else { steady };
            slot.draw_args()
                .map(|args| (v, i, args, slot.last_triangles()))
        });
        let detail = self.detail_slots.iter().filter_map(move |slot| {
            if crossfade {
                return None;
            }
            let (v, i) = shared?;
            slot.draw_args()
                .map(|args| (v, i, args, slot.last_triangles()))
        });
        base.chain(detail)
    }

    /// Indirect draw spans for active detail curve slots in the shared transient
    /// vertex/index pair (used by tight/near shadow maps for close-up branch detail).
    pub(super) fn detail_draw_targets(
        &self,
    ) -> impl Iterator<Item = (&wgpu::Buffer, &wgpu::Buffer, &wgpu::Buffer)> {
        let shared = self.shared.buffers();
        self.detail_slots.iter().filter_map(move |slot| {
            let (v, i) = shared?;
            slot.draw_args().map(|args| (v, i, args))
        })
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn read_drawn_triangles_blocking(
        &mut self,
        gpu: &Gpu,
        limit: u64,
    ) -> Result<(u32, bool)> {
        let mut total_tris = 0u32;
        let mut needs_redraw = false;
        let mut total_demand_v = 0u64;
        let mut total_demand_i = 0u64;
        for (steady, fade) in &mut self.slots {
            let (st, s_grow, sv, si) = steady.read_drawn_triangles_blocking(gpu);
            let (ft, f_grow, fv, fi) = fade.read_drawn_triangles_blocking(gpu);
            total_tris = total_tris.saturating_add(st).saturating_add(ft);
            needs_redraw |= s_grow || f_grow;
            total_demand_v = total_demand_v.saturating_add(sv).saturating_add(fv);
            total_demand_i = total_demand_i.saturating_add(si).saturating_add(fi);
        }
        for slot in &mut self.detail_slots {
            let (dt, d_grow, dv, di) = slot.read_drawn_triangles_blocking(gpu);
            total_tris = total_tris.saturating_add(dt);
            needs_redraw |= d_grow;
            total_demand_v = total_demand_v.saturating_add(dv);
            total_demand_i = total_demand_i.saturating_add(di);
        }
        if total_demand_v > 0 || total_demand_i > 0 {
            match self
                .shared
                .note_demand(total_demand_v, total_demand_i, limit)
            {
                Ok(overflowed) => needs_redraw |= overflowed,
                Err(err) => {
                    self.idle();
                    return Err(err);
                }
            }
        }
        Ok((total_tris, needs_redraw))
    }

    pub(super) fn invalidate(&mut self) {
        self.each_mut().for_each(|slot| slot.invalidate());
    }

    pub(super) fn clear(&mut self) {
        self.slots.clear();
        self.detail_slots.clear();
        self.shared.reset_caps();
    }

    pub(super) fn bytes(&self) -> u64 {
        self.shared.bytes() + self.each().map(TessellateSlot::bytes).sum::<u64>()
    }
}
