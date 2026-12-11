//! CPU-side curve run filtering, chord/radius simplification, and paged
//! GPU resident storage for `ForestCurveArena`.

use std::sync::atomic::{AtomicU64, Ordering};

use bytemuck::{Pod, Zeroable};
use telperion_core::surface::{Curve, CurvePoint, POINT_WORDS};

use crate::{buffer::Owned, device::Gpu, forest::arena::sync_slice};

static NEXT_CURVE_PAGE_GEN: AtomicU64 = AtomicU64::new(1);

fn next_curve_page_gen() -> u64 {
    NEXT_CURVE_PAGE_GEN.fetch_add(1, Ordering::Relaxed)
}

/// Minimum run radius (metres) included in resident forest curve wood.
/// Matches `COARSE.min_wood_radius` (`14 mm`) while allowing `Detail::FULL`
/// trees in tests/benchmarks to skip tens of thousands of fine shoot twigs.
pub(crate) const WOOD_CURVE_MIN_RADIUS: f64 = 0.014;
pub(super) const SIMPLIFY_ERROR_M: f64 = 0.004;
pub(super) const DETAIL_SIMPLIFY_ERROR_M: f64 = 0.002;
pub(super) const MAX_SPAN_M: f64 = 2.5;
pub(super) const MIN_FRAME_COS: f64 = 0.90;
pub(crate) const POINT_BYTES: u64 = (POINT_WORDS as u64) * 4;
pub(crate) const SEGMENT_BYTES: u64 = size_of::<CurveSegmentGpu>() as u64;
const FLAG_ROOT: u32 = 1;
const FLAG_TRUNK: u32 = 2;
const FLAG_FINE_TWIG: u32 = 4;
const MAX_LOCAL_LIMB: u32 = 0x00FF_FFFF;

/// Location of one tree's curve segments inside a `ForestCurveArena` page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct CurveSpan {
    pub page: u32,
    pub first_segment: u32,
    pub segment_count: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Pod, Zeroable)]
pub(crate) struct CurveSegmentGpu {
    pub tree_id: u32,
    pub p0: u32,
    pub p1: u32,
    pub flags: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Pod, Zeroable)]
pub(crate) struct CurveJobGpu {
    pub first_seg: u32,
    pub seg_count: u32,
    pub out_offset: u32,
    pub _pad: u32,
}

/// One storage-paged slice of simplified `CurvePoint`s and `CurveSegmentGpu`s.
pub(crate) struct CurvePage {
    pub(super) points_cpu: Vec<[u32; POINT_WORDS]>,
    pub(super) segments_cpu: Vec<CurveSegmentGpu>,
    points: Option<Owned>,
    segments: Option<Owned>,
    uploaded_points: usize,
    uploaded_segments: usize,
    pub(super) points_gen: u64,
    pub(super) segments_gen: u64,
}

impl CurvePage {
    pub(crate) fn new() -> Self {
        Self {
            points_cpu: Vec::new(),
            segments_cpu: Vec::new(),
            points: None,
            segments: None,
            uploaded_points: 0,
            uploaded_segments: 0,
            points_gen: 0,
            segments_gen: 0,
        }
    }

    pub(crate) fn clear_cpu(&mut self) {
        self.points_cpu.clear();
        self.segments_cpu.clear();
        self.uploaded_points = 0;
        self.uploaded_segments = 0;
    }

    pub(crate) fn point_len(&self) -> usize {
        self.points_cpu.len()
    }

    pub(crate) fn segment_len(&self) -> usize {
        self.segments_cpu.len()
    }

    pub(crate) fn push_packed(
        &mut self,
        pts: &[[u32; POINT_WORDS]],
        segs: &[CurveSegmentGpu],
    ) -> (u32, u32) {
        let pt_base = self.points_cpu.len() as u32;
        let first_segment = self.segments_cpu.len() as u32;
        self.points_cpu.extend_from_slice(pts);
        self.segments_cpu.reserve(segs.len());
        for &seg in segs {
            self.segments_cpu.push(CurveSegmentGpu {
                p0: seg.p0 + pt_base,
                p1: seg.p1 + pt_base,
                ..seg
            });
        }
        (first_segment, segs.len() as u32)
    }

    pub(crate) fn upload_full(&mut self, gpu: &Gpu, limit: u64) {
        if self.points_cpu.is_empty() || self.segments_cpu.is_empty() {
            return;
        }
        let usage = wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST;
        let p_changed = sync_slice(
            gpu,
            &mut self.points,
            "forest detail curve points",
            usage,
            bytemuck::cast_slice(&self.points_cpu),
            0,
            limit,
        );
        self.uploaded_points = self.points_cpu.len();
        if p_changed {
            self.points_gen = next_curve_page_gen();
        }
        let s_changed = sync_slice(
            gpu,
            &mut self.segments,
            "forest detail curve segments",
            usage,
            bytemuck::cast_slice(&self.segments_cpu),
            0,
            limit,
        );
        self.uploaded_segments = self.segments_cpu.len();
        if s_changed {
            self.segments_gen = next_curve_page_gen();
        }
    }

    pub(super) fn points_buffer(&self) -> Option<&wgpu::Buffer> {
        self.points.as_deref()
    }

    pub(super) fn segments_buffer(&self) -> Option<&wgpu::Buffer> {
        self.segments.as_deref()
    }

    pub(crate) fn resident_bytes(&self) -> u64 {
        self.points.as_ref().map_or(0, |b| b.size())
            + self.segments.as_ref().map_or(0, |b| b.size())
    }

    pub(super) fn sync(&mut self, gpu: &Gpu, limit: u64) {
        let usage = wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST;
        if self.uploaded_points < self.points_cpu.len() {
            let changed = sync_slice(
                gpu,
                &mut self.points,
                "forest curve points",
                usage,
                bytemuck::cast_slice(&self.points_cpu),
                self.uploaded_points as u64 * POINT_BYTES,
                limit,
            );
            self.uploaded_points = self.points_cpu.len();
            if changed {
                self.points_gen = next_curve_page_gen();
            }
        }
        if self.uploaded_segments < self.segments_cpu.len() {
            let changed = sync_slice(
                gpu,
                &mut self.segments,
                "forest curve segments",
                usage,
                bytemuck::cast_slice(&self.segments_cpu),
                self.uploaded_segments as u64 * SEGMENT_BYTES,
                limit,
            );
            self.uploaded_segments = self.segments_cpu.len();
            if changed {
                self.segments_gen = next_curve_page_gen();
            }
        }
    }
}

pub(super) fn pack_tree_curve(
    tree_id: u32,
    curve: &Curve,
) -> (Vec<[u32; POINT_WORDS]>, Vec<CurveSegmentGpu>) {
    let mut kept_runs: Vec<_> = curve
        .runs
        .iter()
        .copied()
        .filter(|r| r.count >= 2 && r.largest_radius >= WOOD_CURVE_MIN_RADIUS)
        .collect();
    if kept_runs.is_empty() {
        kept_runs = curve
            .runs
            .iter()
            .copied()
            .filter(|r| r.count >= 2)
            .collect();
    }
    let mut points = Vec::new();
    let mut segments = Vec::new();
    for run in kept_runs {
        let start = run.first as usize;
        let end = start.saturating_add(run.count as usize);
        let Some(slice) = curve.points.get(start..end) else {
            continue;
        };
        let kept = simplify_run(slice, SIMPLIFY_ERROR_M);
        if kept.len() < 2 {
            continue;
        }
        let base = points.len() as u32;
        for &idx in &kept {
            points.push(slice[idx].pack());
        }
        let flags = if run.trunk { FLAG_ROOT | FLAG_TRUNK } else { 0 };
        for k in 0..(kept.len() - 1) as u32 {
            segments.push(CurveSegmentGpu {
                tree_id,
                p0: base + k,
                p1: base + k + 1,
                flags,
            });
        }
    }
    (points, segments)
}

/// Packs all runs of a full close-up `Curve` (including `< 14 mm` fine twigs)
/// with per-run hierarchical `local_limb_id` packed into `flags >> 8`.
pub(crate) fn pack_detail_tree_curve(
    tree_id: u32,
    curve: &Curve,
    run_to_limb: &[u32],
) -> (Vec<[u32; POINT_WORDS]>, Vec<CurveSegmentGpu>) {
    let mut points = Vec::new();
    let mut segments = Vec::new();
    let has_coarse = curve
        .runs
        .iter()
        .any(|r| r.count >= 2 && r.largest_radius >= WOOD_CURVE_MIN_RADIUS);
    for (run_idx, run) in curve.runs.iter().enumerate() {
        if run.count < 2 {
            continue;
        }
        let start = run.first as usize;
        let end = start.saturating_add(run.count as usize);
        let Some(slice) = curve.points.get(start..end) else {
            continue;
        };
        let is_fine = has_coarse && run.largest_radius < WOOD_CURVE_MIN_RADIUS;
        let tol = if is_fine {
            DETAIL_SIMPLIFY_ERROR_M
        } else {
            SIMPLIFY_ERROR_M
        };
        let kept = simplify_run(slice, tol);
        if kept.len() < 2 {
            continue;
        }
        let base = points.len() as u32;
        for &idx in &kept {
            points.push(slice[idx].pack());
        }
        let limb = run_to_limb
            .get(run_idx)
            .copied()
            .unwrap_or(0)
            .min(MAX_LOCAL_LIMB);
        let mut flags = limb << 8;
        if run.trunk {
            flags |= FLAG_ROOT | FLAG_TRUNK;
        }
        if is_fine {
            flags |= FLAG_FINE_TWIG;
        }
        for k in 0..(kept.len() - 1) as u32 {
            segments.push(CurveSegmentGpu {
                tree_id,
                p0: base + k,
                p1: base + k + 1,
                flags,
            });
        }
    }
    (points, segments)
}

fn simplify_run(pts: &[CurvePoint], err_limit: f64) -> Vec<usize> {
    let mut kept = Vec::with_capacity(pts.len());
    kept.push(0);
    let max_len_sq = MAX_SPAN_M * MAX_SPAN_M;
    let mut start = 0usize;
    while start + 1 < pts.len() {
        let mut best = start + 1;
        let p0 = &pts[start];
        for cand in (start + 2)..pts.len() {
            let p1 = &pts[cand];
            let span = p1.centre - p0.centre;
            let len_sq = span.length_squared();
            if len_sq > max_len_sq
                || p0.normal.dot(p1.normal) < MIN_FRAME_COS
                || p0.binormal.dot(p1.binormal) < MIN_FRAME_COS
            {
                break;
            }
            let valid = ((start + 1)..cand).all(|m| {
                let pm = &pts[m];
                let t = if len_sq > 1e-12 {
                    ((pm.centre - p0.centre).dot(span) / len_sq).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                let err_pos = (pm.centre - (p0.centre + span * t)).length();
                let err_rad = (pm.radius - (p0.radius + (p1.radius - p0.radius) * t)).abs();
                err_pos + err_rad <= err_limit
            });
            if valid {
                best = cand;
            } else {
                break;
            }
        }
        kept.push(best);
        start = best;
    }
    kept
}
