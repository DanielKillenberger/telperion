//! Shared paged GPU curve arena and view-evaluated wood tessellation for
//! all forest trees (coarse base pages and streamed close-up detail pages).
//!
//! Stores simplified `CurvePoint` runs and `CurveSegmentGpu` records once per
//! unique placed tree, then dynamically tessellates all active base and detail
//! segments on the GPU based on camera frustum and projected pixel radius into
//! ONE shared transient vertex/index buffer pair.

mod feedback;
mod pack;
mod pipeline;
pub(in crate::forest) mod sites;
mod tessellate;
#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests;

use pack::CurveJobGpu;
pub(in crate::forest) use pack::FLAG_TRUNK_COLLARS;
pub(crate) use pack::{
    pack_detail_tree_curve, pack_tree_curve, thinnest_far, trunk_line, trunk_top, CurvePage,
    CurvePointGpu, CurveSegmentGpu, CurveSpan, POINT_BYTES, SEGMENT_BYTES,
};

#[cfg(test)]
use telperion_core::surface::Curve;
use telperion_core::surface::MAX_TRUNK_COLLARS;

use crate::{
    device::{Gpu, RenderError, Result},
    forest::{
        arena::{fit, Slot},
        gpu_table::ForestGpuTable,
        hero_pool::HeroPool,
        tree::ForestTree,
        ForestTier,
    },
    pass::aspect_of,
    select::frame::{pixels_per_metre, planes},
    Camera,
};
use pipeline::CurvePipelines;
use tessellate::{CurveFrameConfig, SharedCurveOutput, SlotCacheKey, TessellateSlot};

pub(crate) const CURVE_PAGE_BYTES: u64 = 128 * 1024 * 1024 - 4096;
/// Page sizing for unrefined 24-sided tubes. Adaptive detail counts
/// use a saturating two-level scan in forest_curve.wgsl.
const BASE_INDICES_PER_SEGMENT: u64 = 144;
pub(crate) const PAGE_SEGMENT_CEILING: u64 = (u32::MAX as u64) / BASE_INDICES_PER_SEGMENT;

/// Shared paged GPU curve arena and view-evaluated compute tessellator.
pub(crate) struct ForestCurveArena {
    pub(super) bands: [[f32; 4]; crate::carving::MAX_CARVINGS],
    pages: Vec<CurvePage>,
    slots: Vec<(TessellateSlot, TessellateSlot)>,
    detail_slots: Vec<TessellateSlot>,
    shared: Option<SharedCurveOutput>,
    pipelines: Option<CurvePipelines>,
    page_cap: u64,
    storage_hard_limit: u64,
}

impl ForestCurveArena {
    pub(crate) fn new(gpu: &Gpu) -> Self {
        let mut arena = Self::with_limits(&gpu.device.limits());
        arena.pipelines = Some(CurvePipelines::new(gpu));
        arena.shared = Some(SharedCurveOutput::new(gpu));
        arena
    }

    pub(crate) fn with_limits(limits: &wgpu::Limits) -> Self {
        let storage_hard_limit = limits
            .max_buffer_size
            .min(limits.max_storage_buffer_binding_size)
            & !3;
        Self {
            bands: Default::default(),
            pages: Vec::new(),
            slots: Vec::new(),
            detail_slots: Vec::new(),
            shared: None,
            pipelines: None,
            page_cap: CURVE_PAGE_BYTES.min(storage_hard_limit),
            storage_hard_limit,
        }
    }

    #[cfg(test)]
    pub(crate) fn new_with_limits(gpu: &Gpu, limits: &wgpu::Limits) -> Self {
        let mut arena = Self::with_limits(limits);
        arena.pipelines = Some(CurvePipelines::new(gpu));
        arena.shared = Some(SharedCurveOutput::new(gpu));
        arena
    }

    /// Simplifies and packs `curve` for `tree_id` into the arena.
    #[cfg(test)]
    pub(crate) fn push_curve(
        &mut self,
        tree_id: u32,
        curve: &Curve,
        full_wood: bool,
    ) -> Result<Option<CurveSpan>> {
        let (points, segments) = pack_tree_curve(curve, full_wood, &[]);
        self.push_packed(tree_id, &points, &segments)
    }

    /// Places a packed curve for `tree_id` in the tightest hole a replaced
    /// tree left, else at the end of a page under `page_cap` and the `u32`
    /// output prefix-sum segment bound, else on a new page. The segments
    /// index their own points from zero.
    pub(crate) fn push_packed(
        &mut self,
        tree_id: u32,
        points: &[CurvePointGpu],
        segments: &[CurveSegmentGpu],
    ) -> Result<Option<CurveSpan>> {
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
        Ok(Some(self.place(tree_id, points, segments, 0)))
    }

    fn place(
        &mut self,
        tree_id: u32,
        points: &[CurvePointGpu],
        segments: &[CurveSegmentGpu],
        from: u32,
    ) -> CurveSpan {
        let cap = (
            (self.page_cap / POINT_BYTES).min(u64::from(u32::MAX)),
            (self.page_cap / SEGMENT_BYTES).min(PAGE_SEGMENT_CEILING),
        );
        let pages = self.pages.iter().map(|p| (&p.points, &p.segments));
        let (page, p, s) = fit(pages, (points.len(), segments.len()), cap).unwrap_or_else(|| {
            self.pages.push(CurvePage::new());
            (self.pages.len() - 1, Slot::End, Slot::End)
        });
        let (first_segment, segment_count) = self.pages[page].place(p, s, points, segments, from);
        CurveSpan {
            tree_id,
            page: page as u32,
            first_segment,
            segment_count,
        }
    }

    fn span_segments(&self, span: CurveSpan) -> &[CurveSegmentGpu] {
        let start = span.first_segment as usize;
        &self.pages[span.page as usize].segments.cpu[start..start + span.segment_count as usize]
    }

    /// The points a span's segments run over. `pack_tree_curve` emits any
    /// trunk collar prefix slots immediately before `segs[0].p0`, followed
    /// by runs in point order without gaps.
    fn span_points(page: &CurvePage, segs: &[CurveSegmentGpu]) -> std::ops::Range<u32> {
        let first_p0 = segs[0].p0;
        let base = if (segs[0].flags & FLAG_TRUNK_COLLARS) != 0 && first_p0 > 0 {
            let count = page.points.cpu[(first_p0 - 1) as usize][0].min(MAX_TRUNK_COLLARS as u32);
            let prefix = count + 1;
            debug_assert!(first_p0 >= prefix);
            first_p0.saturating_sub(prefix)
        } else {
            first_p0
        };
        let mut end = segs.last().unwrap().p0 + 2;
        if segs[0].flags & sites::FLAG_DIRECTORY != 0 {
            end += page.points.cpu[end as usize][0];
        }
        base..end
    }

    pub(crate) fn packed_bytes(&self, span: CurveSpan) -> u64 {
        let page = &self.pages[span.page as usize];
        let points = Self::span_points(page, self.span_segments(span));
        u64::from(points.end - points.start) * POINT_BYTES
            + u64::from(span.segment_count) * SEGMENT_BYTES
    }

    /// Returns a replaced tree's curve to its page for the next tree to reuse.
    pub(crate) fn release(&mut self, span: CurveSpan) {
        let page = &self.pages[span.page as usize];
        let points = Self::span_points(page, self.span_segments(span));
        let page = &mut self.pages[span.page as usize];
        page.points.release(points);
        page.segments
            .release(span.first_segment..span.first_segment + span.segment_count);
    }

    /// Bytes held by holes: packed once, no longer referenced by a tree.
    pub(crate) fn spare_bytes(&self) -> u64 {
        self.pages
            .iter()
            .map(|p| p.points.spare() * POINT_BYTES + p.segments.spare() * SEGMENT_BYTES)
            .sum()
    }

    pub(crate) fn compact<'a>(&mut self, spans: impl Iterator<Item = &'a mut CurveSpan>) {
        let old = std::mem::take(&mut self.pages);
        self.slots.clear();
        for span in spans {
            let src = &old[span.page as usize];
            let start = span.first_segment as usize;
            let segs = &src.segments.cpu[start..start + span.segment_count as usize];
            let points = Self::span_points(src, segs);
            let moved = &src.points.cpu[points.start as usize..points.end as usize];
            *span = self.place(span.tree_id, moved, segs, points.start);
        }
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
        hero_pool: &HeroPool,
        revision: u64,
        camera: &Camera,
        viewport: (u32, u32),
        culling: bool,
        detail_culling: bool,
    ) -> Result<()> {
        let mut visible: Vec<(CurveSpan, bool, f64)> = Vec::new();
        let mut detail_visible: Vec<(CurveSpan, f64)> = Vec::new();
        let mut detail_hash: u64 = hero_pool.detail_revision();
        for (i, (tree, &tier)) in trees.iter().zip(tiers).enumerate() {
            if tier == ForestTier::Culled {
                continue;
            }
            let is_fading = fading.contains(&i);
            let centre = (tree.world_bounds.min + tree.world_bounds.max) * 0.5;
            let dist_sq = (centre - camera.position).length_squared();
            // Staging a streamed page must not replace the visible base
            // scaffold before promotion. A retiring tree still owns its
            // detail geometry until the glide reaches zero.
            let prewarmed = tree.hero_source.is_streaming()
                && tier != ForestTier::Hero
                && tree.detail_blend == 0.;
            if !is_fading && !prewarmed {
                if let Some(span) = hero_pool.detail_curve_span(i) {
                    detail_visible.push((span, dist_sq));
                    let bits = tree.detail_blend.to_bits() as u64;
                    detail_hash = detail_hash
                        .wrapping_mul(0x9e37_79b9_7f4a_7c15)
                        .wrapping_add((i as u64) ^ (bits << 17));
                    continue;
                }
            }
            if let Some(span) = tree.curve_span {
                visible.push((span, is_fading, dist_sq));
            }
        }
        visible.sort_by(|a, b| a.2.total_cmp(&b.2));
        detail_visible.sort_by(|a, b| a.1.total_cmp(&b.1));
        self.prepare_selected_with_detail(
            gpu,
            gpu_table,
            &visible,
            &detail_visible,
            hero_pool.detail_curve_pages(),
            detail_hash,
            revision,
            camera,
            viewport,
            culling,
            detail_culling,
        )
    }

    #[cfg(test)]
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
        self.prepare_selected_with_detail(
            gpu,
            gpu_table,
            visible,
            &[],
            &[],
            0,
            revision,
            camera,
            viewport,
            culling,
            culling,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn prepare_selected_with_detail(
        &mut self,
        gpu: &Gpu,
        gpu_table: &ForestGpuTable,
        visible: &[(CurveSpan, bool, f64)],
        detail_visible: &[(CurveSpan, f64)],
        detail_pages: &[CurvePage],
        detail_hash: u64,
        revision: u64,
        camera: &Camera,
        viewport: (u32, u32),
        culling: bool,
        detail_culling: bool,
    ) -> Result<()> {
        self.sync(gpu);
        let (Some(pipelines), Some(shared)) = (self.pipelines.as_ref(), self.shared.as_mut())
        else {
            return Ok(());
        };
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
            if let Err(err) =
                shared.note_demand(total_demand_v, total_demand_i, self.storage_hard_limit)
            {
                for (steady, fade) in &mut self.slots {
                    steady.mark_idle();
                    fade.mark_idle();
                }
                for slot in &mut self.detail_slots {
                    slot.mark_idle();
                }
                return Err(err);
            }
            any_growth |= shared.take_pending_growth();
        }

        let Some(trees_buf) = gpu_table.trees_buffer() else {
            for (steady, fade) in &mut self.slots {
                steady.mark_idle();
                fade.mark_idle();
            }
            for slot in &mut self.detail_slots {
                slot.mark_idle();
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
                    tree_id: span.tree_id,
                });
                *off = off.saturating_add(span.segment_count);
            }
        }
        let mut detail_jobs: Vec<(Vec<CurveJobGpu>, u32)> =
            vec![(Vec::new(), 0); detail_pages.len()];
        for &(span, _) in detail_visible {
            if let Some((jobs, off)) = detail_jobs.get_mut(span.page as usize) {
                jobs.push(CurveJobGpu {
                    first_seg: span.first_segment,
                    seg_count: span.segment_count,
                    out_offset: *off,
                    tree_id: span.tree_id,
                });
                *off = off.saturating_add(span.segment_count);
            }
        }

        let total_active_segments: u64 = steady_jobs
            .iter()
            .chain(&fade_jobs)
            .chain(&detail_jobs)
            .map(|(_, segs)| u64::from(*segs))
            .sum();
        if total_active_segments == 0 {
            for (steady, fade) in &mut self.slots {
                steady.mark_idle();
                fade.mark_idle();
            }
            for slot in &mut self.detail_slots {
                slot.mark_idle();
            }
            return Ok(());
        }

        let mut cfg = frame_config(camera, viewport, culling);
        let mut detail_cfg = frame_config(camera, viewport, detail_culling);
        cfg.bands = self.bands;
        detail_cfg.bands = self.bands;
        let make_key =
            |page: &CurvePage, jobs: &[CurveJobGpu], d_hash: u64, cull_flag: u32| SlotCacheKey {
                revision,
                points_gen: page.points_gen,
                segments_gen: page.segments_gen,
                trees_gen,
                detail_hash: d_hash,
                camera: *camera,
                viewport,
                culling: cull_flag,
                jobs: jobs.to_vec(),
            };

        let mut steady_keys = Vec::with_capacity(n_pages);
        let mut fade_keys = Vec::with_capacity(n_pages);
        let mut detail_keys = Vec::with_capacity(detail_pages.len());
        let mut any_changed = any_growth || detail_count_changed;

        for (p, page) in self.pages.iter().enumerate() {
            let (steady, fade) = &self.slots[p];
            let sk = make_key(page, &steady_jobs[p].0, 0, cfg.culling);
            let fk = make_key(page, &fade_jobs[p].0, 0, cfg.culling);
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
            let dk = make_key(page, &detail_jobs[p].0, detail_hash, detail_cfg.culling);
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

        let _ = shared.reserve(gpu, total_active_segments, self.storage_hard_limit)?;

        // Any dirty frame re-packs all active slots from shared cursor = [0, 0]
        // into the single shared vertex/index buffer pair.
        for ((p, page), (sk, fk)) in self
            .pages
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
                fk,
                shared,
                self.storage_hard_limit,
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
                self.storage_hard_limit,
            )?;
        }
        Ok(())
    }

    pub(crate) fn dirty(&self) -> bool {
        self.slots
            .iter()
            .any(|(steady, fade)| steady.dirty() || fade.dirty())
            || self.detail_slots.iter().any(TessellateSlot::dirty)
    }

    pub(crate) fn clear_cursor(&self, encoder: &mut wgpu::CommandEncoder) {
        if self.dirty() {
            if let Some(shared) = self.shared.as_ref() {
                shared.clear_cursor(encoder);
            }
        }
    }

    pub(crate) fn dispatch(&self, pass: &mut wgpu::ComputePass<'_>) {
        let Some(pipelines) = self.pipelines.as_ref() else {
            return;
        };
        for (steady, fade) in &self.slots {
            steady.dispatch(pipelines, pass);
            fade.dispatch(pipelines, pass);
        }
        for slot in &self.detail_slots {
            slot.dispatch(pipelines, pass);
        }
    }

    pub(crate) fn finish(&mut self, encoder: &mut wgpu::CommandEncoder) {
        for (steady, fade) in &mut self.slots {
            steady.finish(encoder);
            fade.finish(encoder);
        }
        for slot in &mut self.detail_slots {
            slot.finish(encoder);
        }
    }

    pub(crate) fn submitted(&mut self) {
        for (steady, fade) in &mut self.slots {
            steady.submitted();
            fade.submitted();
        }
        for slot in &mut self.detail_slots {
            slot.submitted();
        }
    }

    pub(crate) fn draw_targets(
        &self,
        crossfade: bool,
    ) -> impl Iterator<Item = (&wgpu::Buffer, &wgpu::Buffer, &wgpu::Buffer, u32)> {
        let shared = self.shared.as_ref().and_then(SharedCurveOutput::buffers);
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
    pub(crate) fn detail_draw_targets(
        &self,
    ) -> impl Iterator<Item = (&wgpu::Buffer, &wgpu::Buffer, &wgpu::Buffer)> {
        let shared = self.shared.as_ref().and_then(SharedCurveOutput::buffers);
        self.detail_slots.iter().filter_map(move |slot| {
            let (v, i) = shared?;
            slot.draw_args().map(|args| (v, i, args))
        })
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn read_drawn_triangles_blocking(&mut self, gpu: &Gpu) -> Result<(u32, bool)> {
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
        if (total_demand_v > 0 || total_demand_i > 0) && self.shared.is_some() {
            let shared = self.shared.as_mut().unwrap();
            match shared.note_demand(total_demand_v, total_demand_i, self.storage_hard_limit) {
                Ok(overflowed) => needs_redraw |= overflowed,
                Err(err) => {
                    for (steady, fade) in &mut self.slots {
                        steady.mark_idle();
                        fade.mark_idle();
                    }
                    for slot in &mut self.detail_slots {
                        slot.mark_idle();
                    }
                    return Err(err);
                }
            }
        }
        Ok((total_tris, needs_redraw))
    }

    pub(crate) fn invalidate(&mut self) {
        for (steady, fade) in &mut self.slots {
            steady.invalidate();
            fade.invalidate();
        }
        for slot in &mut self.detail_slots {
            slot.invalidate();
        }
    }

    pub(crate) fn clear(&mut self) {
        self.bands = Default::default();
        self.pages.clear();
        self.slots.clear();
        self.detail_slots.clear();
        if let Some(shared) = self.shared.as_mut() {
            shared.reset_caps();
        }
    }

    pub(crate) fn resident_bytes(&self) -> u64 {
        self.pages.iter().map(CurvePage::resident_bytes).sum()
    }

    pub(crate) fn transient_bytes(&self) -> u64 {
        self.shared.as_ref().map_or(0, SharedCurveOutput::bytes)
            + self
                .slots
                .iter()
                .map(|(steady, fade)| steady.bytes() + fade.bytes())
                .sum::<u64>()
            + self
                .detail_slots
                .iter()
                .map(TessellateSlot::bytes)
                .sum::<u64>()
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
    pub(crate) fn shared_caps(&self) -> (u64, u64) {
        self.shared.as_ref().map_or((0, 0), SharedCurveOutput::caps)
    }

    #[cfg(test)]
    pub(crate) fn set_storage_limit_for_test(&mut self, limit: u64) {
        self.storage_hard_limit = limit & !3;
    }

    #[cfg(test)]
    pub(crate) fn set_speculative_vert_cap_for_test(&mut self, cap: Option<u64>) {
        if let Some(shared) = self.shared.as_mut() {
            shared.set_test_speculative_vert_cap(cap);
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
        bands: Default::default(),
    }
}
