//! Shared paged GPU curve arena and view-evaluated wood tessellation for
//! all forest trees (coarse base pages and streamed close-up detail pages).
//!
//! Stores simplified `CurvePoint` runs and `CurveSegmentGpu` records once per
//! unique placed tree, then dynamically tessellates all active base and detail
//! segments on the GPU based on camera frustum and projected pixel radius into
//! transient vertex/index buffer pairs: one for the near trees, made for every
//! picture, and one for each group of standing trees (`standing.rs`).

mod feedback;
mod output;
mod pack;
mod pipeline;
pub(in crate::forest) mod sites;
mod standing;
mod tessellate;
#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests;

pub(in crate::forest) use pack::FLAG_TRUNK_COLLARS;
pub(crate) use pack::{
    pack_detail_tree_curve, pack_tree_curve, thinnest_far, trunk_line, trunk_top, CurvePage,
    CurvePointGpu, CurveSegmentGpu, CurveSpan, POINT_BYTES, SEGMENT_BYTES,
};

#[cfg(test)]
use telperion_core::surface::Curve;
use telperion_core::surface::{Bounds, MAX_TRUNK_COLLARS};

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
use output::{WoodOutput, WoodView};
use pipeline::CurvePipelines;
use standing::Standing;
use tessellate::CurveFrameConfig;

pub(crate) const CURVE_PAGE_BYTES: u64 = 128 * 1024 * 1024 - 4096;
/// Page sizing for unrefined 24-sided tubes. Adaptive detail counts
/// use a saturating two-level scan in forest_curve.wgsl.
const BASE_INDICES_PER_SEGMENT: u64 = 144;
pub(crate) const PAGE_SEGMENT_CEILING: u64 = (u32::MAX as u64) / BASE_INDICES_PER_SEGMENT;

/// Shared paged GPU curve arena and view-evaluated compute tessellator.
pub(crate) struct ForestCurveArena {
    pub(super) bands: [[f32; 4]; crate::carving::MAX_CARVINGS],
    pages: Vec<CurvePage>,
    /// The trees within reach, those carved or fading in and every tree of a
    /// small forest, tessellated for every picture.
    near: Option<WoodOutput>,
    standing: Standing,
    pipelines: Option<CurvePipelines>,
    page_cap: u64,
    storage_hard_limit: u64,
}

impl ForestCurveArena {
    pub(crate) fn new(gpu: &Gpu) -> Self {
        let mut arena = Self::with_limits(&gpu.device.limits());
        arena.pipelines = Some(CurvePipelines::new(gpu));
        arena.near = Some(WoodOutput::new(gpu));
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
            near: None,
            standing: Standing::default(),
            pipelines: None,
            page_cap: CURVE_PAGE_BYTES.min(storage_hard_limit),
            storage_hard_limit,
        }
    }

    #[cfg(test)]
    pub(crate) fn new_with_limits(gpu: &Gpu, limits: &wgpu::Limits) -> Self {
        let mut arena = Self::with_limits(limits);
        arena.pipelines = Some(CurvePipelines::new(gpu));
        arena.near = Some(WoodOutput::new(gpu));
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
        self.outputs_mut().for_each(|out| out.slots.clear());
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
    }

    /// The frame's wood: near trees and those fading in as the eye sees them
    /// now, the others as their group last saw them where they `may_stand`.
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
        may_stand: bool,
        detail_culling: bool,
    ) -> Result<()> {
        let may_stand = may_stand && trees.len() >= standing::LEAST_TREES;
        let mut every_picture: Vec<(CurveSpan, bool, f64)> = Vec::new();
        let mut detail_visible: Vec<(CurveSpan, f64)> = Vec::new();
        let mut standing: Vec<(CurveSpan, Bounds)> = Vec::new();
        let mut detail_hash: u64 = hero_pool.detail_revision();
        for (i, (tree, &tier)) in trees.iter().zip(tiers).enumerate() {
            let seen = tier != ForestTier::Culled;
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
                    if seen {
                        detail_visible.push((span, dist_sq));
                        let bits = tree.detail_blend.to_bits() as u64;
                        detail_hash = detail_hash
                            .wrapping_mul(0x9e37_79b9_7f4a_7c15)
                            .wrapping_add((i as u64) ^ (bits << 17));
                    }
                    continue;
                }
            }
            match tree.curve_span {
                Some(span)
                    if !is_fading
                        && may_stand
                        && !self.carved(span)
                        && standing::apart(tree.world_bounds, camera) >= standing::NEAR_M =>
                {
                    standing.push((span, tree.world_bounds));
                }
                Some(span) if seen => every_picture.push((span, is_fading, dist_sq)),
                _ => {}
            }
        }
        every_picture.sort_by(|a, b| a.2.total_cmp(&b.2));
        detail_visible.sort_by(|a, b| a.1.total_cmp(&b.1));
        self.prepare_selected_with_detail(
            gpu,
            gpu_table,
            &every_picture,
            &detail_visible,
            hero_pool.detail_curve_pages(),
            detail_hash,
            revision,
            camera,
            viewport,
            true,
            detail_culling,
            may_stand,
        )?;
        let Some(pipelines) = self.pipelines.as_ref() else {
            return Ok(());
        };
        self.standing.prepare(
            gpu,
            pipelines,
            self.storage_hard_limit,
            &self.pages,
            gpu_table,
            &standing,
            &WoodView {
                camera,
                viewport,
                slack: 0.0,
                detail_slack: 0.0,
                revision,
                bands: self.bands,
                carved_near: false,
            },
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
            false,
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
        carved_near: bool,
    ) -> Result<()> {
        self.sync(gpu);
        let (Some(pipelines), Some(near)) = (self.pipelines.as_ref(), self.near.as_mut()) else {
            return Ok(());
        };
        let slack = |culling| if culling { 0.0 } else { -1.0 };
        near.prepare(
            gpu,
            pipelines,
            self.storage_hard_limit,
            &self.pages,
            gpu_table,
            visible,
            detail_visible,
            detail_pages,
            detail_hash,
            &WoodView {
                camera,
                viewport,
                slack: slack(culling),
                detail_slack: slack(detail_culling),
                revision,
                bands: self.bands,
                carved_near,
            },
        )
    }

    /// Whether the span's tree carries a carving, whose trunk takes the room
    /// only the near output has (`CARVED_ROOM`).
    fn carved(&self, span: CurveSpan) -> bool {
        let mut bands = self.bands.iter().filter(|band| band[3] > 0.0);
        bands.any(|band| band[0] as u32 == span.tree_id)
    }

    fn outputs(&self) -> impl Iterator<Item = &WoodOutput> {
        self.near.iter().chain(self.standing.outputs())
    }

    fn outputs_mut(&mut self) -> impl Iterator<Item = &mut WoodOutput> {
        self.near.iter_mut().chain(self.standing.outputs_mut())
    }

    pub(crate) fn dirty(&self) -> bool {
        self.outputs().any(WoodOutput::dirty)
    }

    pub(crate) fn clear_cursor(&self, encoder: &mut wgpu::CommandEncoder) {
        self.outputs().for_each(|out| out.clear_cursor(encoder));
    }

    pub(crate) fn dispatch(&self, pass: &mut wgpu::ComputePass<'_>) {
        if let Some(pipelines) = self.pipelines.as_ref() {
            self.outputs().for_each(|out| out.dispatch(pipelines, pass));
        }
    }

    pub(crate) fn finish(&mut self, encoder: &mut wgpu::CommandEncoder) {
        self.outputs_mut().for_each(|out| out.finish(encoder));
    }

    pub(crate) fn submitted(&mut self) {
        self.outputs_mut().for_each(WoodOutput::submitted);
    }

    pub(crate) fn draw_targets(
        &self,
        crossfade: bool,
    ) -> impl Iterator<Item = (&wgpu::Buffer, &wgpu::Buffer, &wgpu::Buffer, u32)> {
        self.outputs()
            .flat_map(move |out| out.draw_targets(crossfade))
    }

    /// Indirect draw spans for active detail curve slots in the near trees'
    /// vertex/index pair (used by tight/near shadow maps for close-up branch detail).
    pub(crate) fn detail_draw_targets(
        &self,
    ) -> impl Iterator<Item = (&wgpu::Buffer, &wgpu::Buffer, &wgpu::Buffer)> {
        self.near.iter().flat_map(WoodOutput::detail_draw_targets)
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn read_drawn_triangles_blocking(&mut self, gpu: &Gpu) -> Result<(u32, bool)> {
        let limit = self.storage_hard_limit;
        let mut drawn = (0u32, false);
        for out in self.outputs_mut() {
            let (triangles, redraw) = out.read_drawn_triangles_blocking(gpu, limit)?;
            drawn = (drawn.0.saturating_add(triangles), drawn.1 | redraw);
        }
        Ok(drawn)
    }

    pub(crate) fn invalidate(&mut self) {
        self.outputs_mut().for_each(WoodOutput::invalidate);
    }

    pub(crate) fn clear(&mut self) {
        self.bands = Default::default();
        self.pages.clear();
        self.outputs_mut().for_each(WoodOutput::clear);
    }

    pub(crate) fn resident_bytes(&self) -> u64 {
        self.pages.iter().map(CurvePage::resident_bytes).sum()
    }

    pub(crate) fn transient_bytes(&self) -> u64 {
        self.outputs().map(WoodOutput::bytes).sum()
    }

    pub(crate) fn bytes(&self) -> u64 {
        self.resident_bytes() + self.transient_bytes()
    }

    #[cfg(test)]
    pub(crate) fn pages(&self) -> &[CurvePage] {
        &self.pages
    }

    #[cfg(test)]
    pub(crate) fn active_segments(&self) -> (u32, u32) {
        let slots = self.outputs().flat_map(|out| &out.slots);
        slots.fold((0, 0), |sum, (steady, fade)| {
            (
                sum.0 + steady.active_segments(),
                sum.1 + fade.active_segments(),
            )
        })
    }

    #[cfg(test)]
    pub(crate) fn shared_caps(&self) -> (u64, u64) {
        self.outputs().fold((0, 0), |sum, out| {
            let (vertices, indices) = out.shared.caps();
            (sum.0 + vertices, sum.1 + indices)
        })
    }

    #[cfg(test)]
    pub(crate) fn set_storage_limit_for_test(&mut self, limit: u64) {
        self.storage_hard_limit = limit & !3;
    }

    #[cfg(test)]
    pub(crate) fn set_speculative_vert_cap_for_test(&mut self, cap: Option<u64>) {
        self.outputs_mut()
            .for_each(|out| out.shared.set_test_speculative_vert_cap(cap));
    }
}

fn frame_config(view: &WoodView<'_>, slack: f32) -> CurveFrameConfig {
    let WoodView {
        camera, viewport, ..
    } = *view;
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
        slack,
        bands: view.bands,
    }
}
