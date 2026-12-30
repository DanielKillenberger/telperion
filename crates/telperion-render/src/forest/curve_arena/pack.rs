//! CPU-side curve run filtering, chord/radius simplification, and paged
//! GPU resident storage for `ForestCurveArena`.

use std::sync::atomic::{AtomicU64, Ordering};

use bytemuck::{Pod, Zeroable};
use telperion_core::surface::{Curve, CurvePoint, CurveRun, MAX_TRUNK_COLLARS, POINT_WORDS};

use super::twigs::TwigSpan;
use crate::{
    device::Gpu,
    forest::arena::{Slot, Stream},
};

static NEXT_CURVE_PAGE_GEN: AtomicU64 = AtomicU64::new(1);

fn next_curve_page_gen() -> u64 {
    NEXT_CURVE_PAGE_GEN.fetch_add(1, Ordering::Relaxed)
}

/// Minimum run radius (metres) included in resident forest curve wood.
/// Matches `COARSE.min_wood_radius` (`14 mm`) while allowing `Detail::FULL`
/// trees in tests/benchmarks to skip tens of thousands of fine shoot twigs.
pub(crate) const WOOD_CURVE_MIN_RADIUS: f64 = 0.014;
/// The widest end of a span that is drawn as a shoot, and closed as one.
const SHOOT_MAX_RADIUS: f64 = 0.025;
pub(super) const SIMPLIFY_ERROR_M: f64 = 0.004;
pub(super) const DETAIL_SIMPLIFY_ERROR_M: f64 = 0.002;
pub(super) const MAX_SPAN_M: f64 = 2.5;
pub(super) const MIN_FRAME_COS: f64 = 0.90;
pub(crate) const POINT_BYTES: u64 = (POINT_WORDS as u64) * 4;
pub(crate) const SEGMENT_BYTES: u64 = size_of::<CurveSegmentGpu>() as u64;
const FLAG_ROOT: u32 = 1;
const FLAG_TRUNK: u32 = 2;
const FLAG_FINE_TWIG: u32 = 4;
pub(super) const FLAG_SURFACE_ROOT: u32 = 8;
const FLAG_AERIAL: u32 = 128;
pub(in crate::forest) const FLAG_TRUNK_COLLARS: u32 = 16;
const FLAG_DEAD: u32 = 0x4000_0000;
const FLAG_RELIEF_RUN: u32 = 0x8000_0000;
pub(super) const FLAG_FIBRE: u32 = 0x2000_0000;
/// The span closes an end a blade cut: a face across the last ring, and no point.
pub(in crate::forest) const FLAG_SAWN: u32 = 0x1000_0000;
/// A span that such an end's saw comes near to.
pub(in crate::forest) const FLAG_BY_SAW: u32 = 0x0800_0000;
/// The bits between a segment's limb and its flags, which no packer sets.
pub(in crate::forest) const FLAGS_UNUSED: u32 = 0x0700_0000;
/// The largest limb below the flags; the shader reads its low 16 bits.
const MAX_LOCAL_LIMB: u32 = 0x0007_FFFF;

/// Location of one tree's curve segments inside a `ForestCurveArena` page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct CurveSpan {
    pub tree_id: u32,
    pub page: u32,
    pub first_segment: u32,
    pub segment_count: u32,
    /// Its points, trunk collars first, then runs, shoot directory and twigs. The segments
    /// count from the first of them, wherever the page has it.
    pub first_point: u32,
    pub point_count: u32,
    /// Its gathered twigs, the last of its points.
    pub twigs: TwigSpan,
}

impl CurveSpan {
    pub(crate) fn packed_bytes(self) -> u64 {
        u64::from(self.point_count) * POINT_BYTES + u64::from(self.segment_count) * SEGMENT_BYTES
    }

    /// The tessellation of it, its output from `out_offset`.
    pub(super) fn job(self, out_offset: u32) -> CurveJobGpu {
        CurveJobGpu {
            first_seg: self.first_segment,
            seg_count: self.segment_count,
            out_offset,
            tree_id: self.tree_id,
            first_point: self.first_point,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Pod, Zeroable)]
pub(crate) struct CurveSegmentGpu {
    /// Counted from its tree's first point. Both packers append contiguous
    /// runs, so the end is always p0 + 1.
    pub p0: u32,
    pub flags: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Pod, Zeroable)]
pub(crate) struct CurveJobGpu {
    pub first_seg: u32,
    pub seg_count: u32,
    pub out_offset: u32,
    pub tree_id: u32,
    pub first_point: u32,
}

/// One packed curve point as the GPU reads it.
pub(crate) type CurvePointGpu = [u32; POINT_WORDS];

/// One storage-paged slice of simplified `CurvePoint`s and `CurveSegmentGpu`s.
pub(crate) struct CurvePage {
    pub(crate) points: Stream<CurvePointGpu>,
    pub(crate) segments: Stream<CurveSegmentGpu>,
    pub(super) points_gen: u64,
    pub(super) segments_gen: u64,
}

impl CurvePage {
    pub(crate) fn new() -> Self {
        Self {
            points: Stream::new("forest curve points", wgpu::BufferUsages::STORAGE),
            segments: Stream::new("forest curve segments", wgpu::BufferUsages::STORAGE),
            points_gen: 0,
            segments_gen: 0,
        }
    }

    /// Makes room for a near tree's `points` and `segments`, whose bytes the
    /// caller writes into the buffers after.
    pub(crate) fn reserve(&mut self, gpu: &Gpu, points: u64, segments: u64, limit: u64) {
        if points == 0 || segments == 0 {
            return;
        }
        let fresh = self.points.reserve(gpu, points * POINT_BYTES, limit);
        self.renew(fresh, false);
        let fresh = self.segments.reserve(gpu, segments * SEGMENT_BYTES, limit);
        self.renew(false, fresh);
    }

    /// Names the buffers that are new, for what is bound to them.
    fn renew(&mut self, points: bool, segments: bool) {
        if points {
            self.points_gen = next_curve_page_gen();
        }
        if segments {
            self.segments_gen = next_curve_page_gen();
        }
    }

    /// Writes a tree's points and the segments over them into their slots and
    /// returns where the points and the segments start.
    pub(super) fn place(
        &mut self,
        gpu: Option<&Gpu>,
        limit: u64,
        (points, segments): (Slot, Slot),
        pts: &[CurvePointGpu],
        segs: &[CurveSegmentGpu],
    ) -> (u32, u32) {
        let (first_point, new_points) = self.points.place(gpu, limit, points, pts);
        let (first_segment, new_segments) = self.segments.place(gpu, limit, segments, segs);
        self.renew(new_points, new_segments);
        (first_point, first_segment)
    }

    /// Has the card copy a tree `from` the page `old` to where it is `now`.
    pub(super) fn copy(
        &mut self,
        gpu: &Gpu,
        encoder: &mut wgpu::CommandEncoder,
        limit: u64,
        old: &Self,
        (from, now): (&CurveSpan, &CurveSpan),
    ) {
        let run = (from.first_point, now.first_point, now.point_count);
        let points = self.points.copy((gpu, encoder), limit, &old.points, run);
        let run = (from.first_segment, now.first_segment, now.segment_count);
        let segments = self
            .segments
            .copy((gpu, encoder), limit, &old.segments, run);
        self.renew(points, segments);
    }

    pub(crate) fn points_buffer(&self) -> Option<&wgpu::Buffer> {
        self.points.buffer()
    }

    pub(crate) fn segments_buffer(&self) -> Option<&wgpu::Buffer> {
        self.segments.buffer()
    }

    pub(crate) fn resident_bytes(&self) -> u64 {
        self.points.bytes() + self.segments.bytes()
    }
}

fn pack_collars(curve: &Curve, points: &mut Vec<CurvePointGpu>, keep_first: bool) -> Option<f64> {
    if !keep_first || curve.collars.is_empty() {
        return None;
    }
    let first_run = curve.runs.first()?;
    if !first_run.trunk || first_run.count < 2 {
        return None;
    }
    let start = first_run.first as usize;
    let end = start.saturating_add(first_run.count as usize);
    curve.points.get(start..end)?;
    let n = curve.collars.len().min(MAX_TRUNK_COLLARS);
    let mut max_rise = 0.0_f32;
    let mut max_amp = 0.0_f32;
    for c in &curve.collars[..n] {
        max_rise = max_rise.max(c.rise);
        max_amp = max_amp.max(c.amplitude);
        points.push([
            c.dir_x.to_bits(),
            c.dir_z.to_bits(),
            c.sharpness.to_bits(),
            c.amplitude.to_bits(),
            c.rise.to_bits(),
            0,
            0,
            0,
        ]);
    }
    // Header slot immediately preceding the trunk's first point (`first.p0 - 1`).
    points.push([
        n as u32,
        max_rise.to_bits(),
        max_amp.to_bits(),
        0,
        0,
        0,
        0,
        0,
    ]);
    Some(f64::from(max_rise))
}

/// Refines lower-trunk spans inside `[0, max_rise]` so forest segments resolve
/// the concave buttress flare smoothly without Hermite subdivision in WGSL.
fn prepare_trunk_points(slice: &[CurvePoint], max_rise: f64) -> Vec<CurvePoint> {
    if max_rise <= 0.0 || slice.len() < 2 {
        return slice.to_vec();
    }
    let step = (0.14 * max_rise).max(1e-3);
    let mut out = Vec::with_capacity(slice.len() + 8);
    for pair in slice.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        out.push(a);
        let lo = a.centre.y.min(b.centre.y);
        let hi = a.centre.y.max(b.centre.y);
        if lo < max_rise && hi > 0.0 {
            let span_y = (b.centre.y - a.centre.y).abs();
            let sub = ((span_y / step).ceil() as usize).clamp(1, 8);
            for j in 1..sub {
                let t = j as f64 / sub as f64;
                out.push(interpolate(a, b, t, (b.centre - a.centre).normalized()));
            }
        }
    }
    out.push(*slice.last().unwrap());
    out
}

pub(super) fn interpolate(
    a: CurvePoint,
    b: CurvePoint,
    t: f64,
    tg: telperion_core::math::Vec3,
) -> CurvePoint {
    let centre = a.centre + (b.centre - a.centre) * t;
    let radius = a.radius + (b.radius - a.radius) * t;
    let along = a.along + (b.along - a.along) * t;
    let mixed = a.normal.lerp(b.normal, t);
    let proj = mixed - tg * mixed.dot(tg);
    let normal = if proj.length_squared() > 1e-12 {
        proj.normalized()
    } else {
        a.normal
    };
    let binormal = tg.cross(normal).normalized();
    let sky_visibility = a.sky_visibility + (b.sky_visibility - a.sky_visibility) * t as f32;
    CurvePoint {
        centre,
        radius,
        along,
        normal,
        binormal,
        sky_visibility,
    }
}

/// The heights a packed trunk's last span runs between, low then high.
/// A cut may not cross that span: the tessellator draws the wood between a
/// cut and the top of the span it crosses from the trunk's next span
/// (`fell_segment` in `forest_curve.wgsl`), and this one has none. The strip
/// that closes a stout end (`closed`) counts with the span it closes.
pub(crate) fn trunk_top(
    points: &[CurvePointGpu],
    segments: &[CurveSegmentGpu],
) -> Option<[f32; 2]> {
    let trunk = |s: &&CurveSegmentGpu| s.flags & (FLAG_TRUNK | FLAG_SURFACE_ROOT) == FLAG_TRUNK;
    let mut down = segments.iter().filter(trunk).rev().map(|s| s.p0 as usize);
    let last = down.next()?;
    let closes = points.get(last + 1)?[3] & 0x7fff_ffff == 0;
    let first = match down.next() {
        Some(before) if closes && before + 1 == last => before,
        _ => last,
    };
    let span = points.get(first..last + 2)?;
    let y = span.iter().map(|point| f32::from_bits(point[1]));
    Some([
        y.clone().fold(f32::MAX, f32::min),
        y.fold(f32::MIN, f32::max),
    ])
}

/// The packed trunk's axis, foot to top, as `[x, y, z]` in the tree's own
/// metres: where a trunk carving finds the bole it is cut into.
pub(crate) fn trunk_line(points: &[CurvePointGpu], segments: &[CurveSegmentGpu]) -> Vec<[f32; 3]> {
    let at = |p: usize| {
        points
            .get(p)
            .map(|point| [0, 1, 2].map(|i| f32::from_bits(point[i])))
    };
    segments
        .iter()
        .filter(|s| s.flags & (FLAG_TRUNK | FLAG_SURFACE_ROOT) == FLAG_TRUNK)
        .flat_map(|s| [at(s.p0 as usize), at(s.p0 as usize + 1)])
        .flatten()
        .collect()
}

/// The radius in metres of the thinnest runs a far tree is drawn with: zero
/// for a sapling, whose `full_wood` is kept, or a tree with none stouter.
pub(crate) fn thinnest_far(curve: &Curve, full_wood: bool) -> f64 {
    let stout = |r: &CurveRun| r.count >= 2 && r.largest_radius >= WOOD_CURVE_MIN_RADIUS;
    match !full_wood && curve.runs.iter().any(stout) {
        true => WOOD_CURVE_MIN_RADIUS,
        false => 0.0,
    }
}

pub(crate) fn pack_tree_curve(
    curve: &Curve,
    full_wood: bool,
    run_to_limb: &[u32],
) -> (Vec<CurvePointGpu>, Vec<CurveSegmentGpu>) {
    if full_wood {
        // The incoming Hero mesh supplies its private detail links.
        return pack_full_curve(curve, run_to_limb, &[]);
    }
    let thin = thinnest_far(curve, false);
    let kept = |r: &CurveRun| r.count >= 2 && r.largest_radius >= thin;
    let kept_runs = curve.runs.iter().enumerate().filter(|(_, r)| kept(r));
    let mut points = Vec::new();
    let mut segments = Vec::new();
    let mut directory = super::sites::Directory::default();
    let keep_first = curve.runs.first().is_some_and(kept);
    let collar_rise = pack_collars(curve, &mut points, keep_first);
    for (run_idx, run) in kept_runs {
        let (start, end) = drawn(run);
        let Some(slice) = curve.points.get(start..end) else {
            continue;
        };
        let refined;
        let (src, lock_y) = if run.trunk {
            if let Some(mr) = collar_rise {
                refined = prepare_trunk_points(slice, mr);
                (&refined[..], mr)
            } else {
                (slice, 0.0)
            }
        } else {
            (slice, 0.0)
        };
        let sites = telperion_core::surface::CambialSite::on(&curve.sites, run.first);
        let fillet = curve.fillet(run.first);
        let local = super::sites::refine(src, sites, fillet);
        let src = local.as_deref().unwrap_or(src);
        let cut = sawn(curve, run_idx, src);
        let sawn = cut.is_some();
        let closed = cut.or_else(|| closed(curve, run_idx, src));
        let src = closed.as_deref().unwrap_or(src);
        let kept = simplify_run(src, SIMPLIFY_ERROR_M, lock_y, sites, fillet, false);
        if kept.len() < 2 {
            continue;
        }
        let base = points.len() as u32;
        for &idx in &kept {
            points.push(src[idx].pack());
        }
        let mut flags = run_to_limb.get(run_idx).copied().unwrap_or(0) << 8;
        if run.trunk {
            flags |= FLAG_ROOT | FLAG_TRUNK;
        }
        if run.trunk && collar_rise.is_some() {
            flags |= FLAG_TRUNK_COLLARS;
        }
        if run.independent_stem() {
            flags |= FLAG_ROOT;
        }
        if run.root {
            flags |= FLAG_SURFACE_ROOT;
            if run.aerial {
                flags |= FLAG_AERIAL;
            }
        }
        flags |= tissue(run);
        if curve.carries_relief(run) {
            flags |= FLAG_RELIEF_RUN;
        }
        flags |= directory.add(segments.len(), kept.len() - 1, sites, fillet);
        let first = segments.len();
        for k in 0..(kept.len() - 1) as u32 {
            segments.push(CurveSegmentGpu {
                p0: base + k,
                flags,
            });
        }
        if sawn {
            by_the_saw(src, &kept, &mut segments[first..]);
        }
    }
    directory.append(&mut points, &mut segments);
    (points, segments)
}

/// Packs all runs of a full close-up `Curve` (including `< 14 mm` fine twigs)
/// with per-run hierarchical `local_limb_id` packed into `flags >> 8`.
pub(crate) fn pack_detail_tree_curve(
    curve: &Curve,
    run_to_limb: &[u32],
) -> (Vec<CurvePointGpu>, Vec<CurveSegmentGpu>) {
    pack_full_curve(curve, run_to_limb, &curve.shoot_links())
}

/// The flags of a run that is no living wood.
fn tissue(run: &CurveRun) -> u32 {
    let dead = if run.dead { FLAG_DEAD } else { 0 };
    dead | if run.fibre { FLAG_FIBRE } else { 0 }
}

/// The points of `run` the forest draws. A strand of fibre lies on its bark:
/// the span from its bearer's middle to there never shows.
fn drawn(run: &CurveRun) -> (usize, usize) {
    let first = run.first as usize;
    let end = first.saturating_add(run.count as usize);
    (first + usize::from(run.fibre && run.count > 2), end)
}

/// `points` with one more just past the last, where `run` ends in a face or
/// wider than a shoot does, whose own emitter closes it: a strip is drawn to it
/// from the last ring, or one would see into the wood there. A whole trunk's top
/// lies in its crown.
fn closed(curve: &Curve, k: usize, points: &[CurvePoint]) -> Option<Vec<CurvePoint>> {
    let run = &curve.runs[k];
    let end = *points.last()?;
    let faced = run.cut || run.section.is_some();
    let least = if faced {
        WOOD_CURVE_MIN_RADIUS
    } else {
        SHOOT_MAX_RADIUS
    };
    if run.root || (run.trunk && !faced) || end.radius < least {
        return None;
    }
    let mut out = points.to_vec();
    out.push(CurvePoint {
        radius: 0.0,
        ..past(&end)
    });
    Some(out)
}

/// The place just past `end` on its limb: the shader draws no span of no length.
fn past(end: &CurvePoint) -> CurvePoint {
    const PAST: f64 = 1e-3;
    CurvePoint {
        centre: end.centre + end.normal.cross(end.binormal) * PAST,
        along: end.along + PAST,
        ..*end
    }
}

/// `points` as `closed` gives them, where a blade cut run `k`: the shader draws
/// a face there (`FLAG_SAWN`) on the saw's plane, whose normal the point past
/// the end carries for its frame's.
fn sawn(curve: &Curve, k: usize, points: &[CurvePoint]) -> Option<Vec<CurvePoint>> {
    /// A thinner twig's end is not told from a cut one.
    const THINNEST: f64 = 0.005;
    let run = &curve.runs[k];
    let mut end = *points.last()?;
    if !run.cut || run.root || run.section.is_some() || end.radius < THINNEST {
        return None;
    }
    let face = curve.faces.binary_search_by_key(&(k as u32), |f| f.at);
    let face = face.ok().map(|f| &curve.faces[f]).filter(|f| f.is_flat())?;
    let (normal, way) = (face.plane.normal, end.normal.cross(end.binormal));
    let cos = Some(normal.dot(way)).filter(|cos| *cos > 0.1)?.min(1.0);
    // Where the limb's middle meets the plane: the wood has sprung a little
    // since the cut.
    let on = (face.plane.offset - normal.dot(end.centre)) / cos;
    let on = on.clamp(-end.radius, end.radius);
    end.centre = end.centre + way * on;
    end.along += on;
    // The last ring slides along the limb onto that plane, so none stands where
    // it may reach back to.
    let reach = 1.5 * end.radius * (1.0 - cos * cos).sqrt() / cos + 1e-3;
    let clear = points.partition_point(|p| p.along < end.along - reach);
    let mut out = points[..clear.clamp(1, points.len() - 1)].to_vec();
    let last = CurvePoint {
        normal,
        radius: 0.0,
        ..past(&end)
    };
    out.extend([end, last]);
    Some(out)
}

/// Marks the span that closes a sawn run's `own` and those whose bark the saw's
/// plane may cut into or lies near (`forest_curve.wgsl`).
fn by_the_saw(points: &[CurvePoint], kept: &[usize], own: &mut [CurveSegmentGpu]) {
    /// Bark nearer to the plane than this is held on the mesh.
    const NEAR: f64 = 0.1;
    let [.., end, past] = points else { return };
    // A ring twice as wide as its limb, for the ribs and forks it may carry.
    let near = |k: usize| {
        let p = &points[k];
        (p.centre - end.centre).dot(past.normal) + 2.0 * p.radius > -NEAR
    };
    for (pair, span) in kept.windows(2).zip(own.iter_mut()) {
        if near(pair[0]) || near(pair[1]) {
            span.flags |= FLAG_BY_SAW;
        }
    }
    if let Some(last) = own.last_mut() {
        last.flags |= FLAG_SAWN;
    }
}

fn pack_full_curve(
    curve: &Curve,
    run_to_limb: &[u32],
    links: &[u32],
) -> (Vec<CurvePointGpu>, Vec<CurveSegmentGpu>) {
    let mut points = Vec::new();
    let mut segments: Vec<CurveSegmentGpu> = Vec::new();
    let mut directory = super::sites::Directory::default();
    let collar_rise = pack_collars(curve, &mut points, true);
    // Preserve the real bearer station even on a dead-straight span.
    // A cap between two original points uses their interpolated wall.
    let mut pins = vec![Vec::new(); curve.runs.len()];
    for (&link, run) in links.iter().zip(&curve.runs) {
        if link & 0x3fff_ffff != 0 {
            let hi = &curve.points[(link & 0x3fff_ffff) as usize];
            if hi.along == curve.points[run.first as usize].along {
                pins[run.parent as usize].push(hi.along);
            }
        }
    }
    let mut ranges = vec![0..0; curve.runs.len()];
    let has_coarse = curve
        .runs
        .iter()
        .any(|r| r.count >= 2 && r.largest_radius >= WOOD_CURVE_MIN_RADIUS);
    for (run_idx, run) in curve.runs.iter().enumerate() {
        if run.count < 2 {
            continue;
        }
        let (start, end) = drawn(run);
        let Some(slice) = curve.points.get(start..end) else {
            continue;
        };
        let is_fine = has_coarse && run.largest_radius < WOOD_CURVE_MIN_RADIUS;
        let tol = if is_fine {
            // A shoot's axis stays inside its own wood, under the sprays
            // seated on it.
            let least = slice.iter().map(|p| p.radius).fold(f64::INFINITY, f64::min);
            DETAIL_SIMPLIFY_ERROR_M.min(0.5 * least)
        } else {
            SIMPLIFY_ERROR_M
        };
        let refined;
        let (src, lock_y) = if run.trunk {
            if let Some(mr) = collar_rise {
                refined = prepare_trunk_points(slice, mr);
                (&refined[..], mr)
            } else {
                (slice, 0.0)
            }
        } else {
            (slice, 0.0)
        };
        let sites = telperion_core::surface::CambialSite::on(&curve.sites, run.first);
        let fillet = curve.fillet(run.first);
        let local = super::sites::refine(src, sites, fillet);
        let src = local.as_deref().unwrap_or(src);
        let cut = sawn(curve, run_idx, src);
        let sawn = cut.is_some();
        let closed = cut.or_else(|| closed(curve, run_idx, src));
        let src = closed.as_deref().unwrap_or(src);
        let shoot = !links.is_empty()
            && !run.root
            && run.section.is_none()
            && !run.dead
            // A shoot's rim is not the one its face would have.
            && !sawn
            && (run.trunk || run.parent != u32::MAX || run.independent_stem());
        let mut kept = simplify_run(src, tol, lock_y, sites, fillet, shoot);
        if !pins[run_idx].is_empty() {
            for &along in &pins[run_idx] {
                if let Ok(i) = src.binary_search_by(|p| p.along.total_cmp(&along)) {
                    kept.push(i);
                }
            }
            kept.sort_unstable();
            kept.dedup();
        }
        if kept.len() < 2 {
            continue;
        }
        let base = points.len() as u32;
        for &idx in &kept {
            points.push(src[idx].pack());
        }
        ranges[run_idx] = base as usize..points.len();
        let limb = run_to_limb
            .get(run_idx)
            .copied()
            .unwrap_or(0)
            .min(MAX_LOCAL_LIMB);
        let mut flags = limb << 8;
        if run.trunk {
            flags |= FLAG_ROOT | FLAG_TRUNK;
            if collar_rise.is_some() {
                flags |= FLAG_TRUNK_COLLARS;
            }
        }
        if run.independent_stem() {
            flags |= FLAG_ROOT;
        }
        if run.root {
            flags |= FLAG_SURFACE_ROOT;
            if run.aerial {
                flags |= FLAG_AERIAL;
            }
        }

        if is_fine {
            flags |= FLAG_FINE_TWIG;
        }
        flags |= tissue(run);
        if curve.carries_relief(run) {
            flags |= FLAG_RELIEF_RUN;
        }
        flags |= directory.add(segments.len(), kept.len() - 1, sites, fillet);
        // Detail is private. A continuing axis still needs a closed
        // last ring even when it has no socket and no free bud.
        let first = segments.len();
        for (k, pair) in kept.windows(2).enumerate() {
            let mut flags = flags;
            let (a, b) = (&src[pair[0]], &src[pair[1]]);
            // The smooth shoot emitter has no buttress or structural
            // weld. Keep both ends of a profiled span on the mature path.
            // A short return can reach the last segment, which owns the cap.
            let collar = lock_y > 0. && a.centre.y.min(b.centre.y) < lock_y;
            let weld =
                pair[1] + 1 < src.len() && fillet.is_some_and(|f| f.overlaps(a.along, b.along));
            // What closes an end has the sides of the span it closes.
            let own = match segments.last() {
                Some(before) if closed.is_some() && pair[1] + 1 == src.len() => {
                    super::sites::is_shoot(before.flags)
                }
                _ => b.radius <= SHOOT_MAX_RADIUS && !collar && !weld,
            };
            if shoot && own {
                flags |= super::sites::SHOOT;
            }
            segments.push(CurveSegmentGpu {
                p0: base + k as u32,
                flags,
            });
        }
        if sawn {
            by_the_saw(src, &kept, &mut segments[first..]);
        }
    }
    let tail = points.len();
    directory.append(&mut points, &mut segments);
    if segments.iter().any(|s| super::sites::is_shoot(s.flags)) {
        super::sites::append_links(curve, &ranges, links, tail, &mut points, &mut segments);
    }
    (points, segments)
}

fn simplify_run(
    pts: &[CurvePoint],
    err_limit: f64,
    lock_y: f64,
    sites: &[telperion_core::surface::CambialSite],
    fillet: Option<&telperion_core::surface::Fillet>,
    shoot: bool,
) -> Vec<usize> {
    let mut kept = Vec::with_capacity(pts.len());
    kept.push(0);
    let max_len_sq = MAX_SPAN_M * MAX_SPAN_M;
    let mut start = 0usize;
    while start + 1 < pts.len() {
        let mut best = start + 1;
        let p0 = &pts[start];
        if lock_y > 0.0 && p0.centre.y <= lock_y {
            kept.push(best);
            start = best;
            continue;
        }
        for cand in (start + 2)..pts.len() {
            let p1 = &pts[cand];
            // The fine sweep returns to zero drift at each station.
            if shoot && pts[cand - 1].radius < 0.018 {
                break;
            }
            // Retain stations across each supported patch and its two edges.
            if (lock_y > 0.0 && p1.centre.y <= lock_y)
                || fillet.is_some_and(|f| f.overlaps(p0.along, p1.along))
                || sites.iter().any(|s| {
                    let (d, h) = (f64::from(s.along), f64::from(s.span));
                    d + h > p0.along && (s.strand() || d - h < p1.along)
                })
            {
                break;
            }
            let span = p1.centre - p0.centre;
            let len_sq = span.length_squared();
            if len_sq > max_len_sq
                || p0.normal.dot(p1.normal) < MIN_FRAME_COS
                || p0.binormal.dot(p1.binormal) < MIN_FRAME_COS
            {
                break;
            }
            // Hermite minus the chord is t(1-t) times a linear
            // interpolation of the endpoint tangent residuals. Its norm
            // is bounded on the whole span, including between leaf seats.
            let deviation = if shoot && p1.radius <= 0.025 {
                let residual =
                    |p: &CurvePoint| (p.normal.cross(p.binormal) * len_sq.sqrt() - span).length();
                0.25 * residual(p0).max(residual(p1))
            } else {
                0.
            };
            let valid = ((start + 1)..cand).all(|m| {
                let pm = &pts[m];
                let t = if len_sq > 1e-12 {
                    ((pm.centre - p0.centre).dot(span) / len_sq).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                let err_pos = (pm.centre - (p0.centre + span * t)).length();
                let err_rad = (pm.radius - (p0.radius + (p1.radius - p0.radius) * t)).abs();
                err_pos + err_rad + deviation <= err_limit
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
