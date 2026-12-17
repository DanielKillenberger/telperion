//! Sparse directory appended to a tree's packed points. Offsets are local
//! to the tail so an arena page move leaves the directory intact.
use super::{CurvePointGpu, CurveSegmentGpu};
use telperion_core::surface::{CambialSite, Fillet};
pub(in crate::forest) const FLAG_DIRECTORY: u32 = 64;
pub(in crate::forest) const FLAG_SITES: u32 = 32;

pub(super) const SHOOT: u32 = 128;

// A run adds exactly one more point than it adds segments. Thus
// p0-first_p0-local_segment indexes a dense table even after relocation.
// Re-locate each original bearer span on the simplified point sequence.
pub(super) fn append_links(
    curve: &telperion_core::surface::Curve,
    ranges: &[std::ops::Range<usize>],
    links: &[u32],
    tail: usize,
    points: &mut Vec<CurvePointGpu>,
    segments: &mut [CurveSegmentGpu],
) {
    if points.len() == tail {
        segments[0].flags |= FLAG_DIRECTORY;
        points.push([0; 8]);
    }
    let base = points.len();
    points[tail][2] = (base - tail) as u32;
    let first = segments[0].p0;
    for (k, (i, range)) in ranges
        .iter()
        .enumerate()
        .filter(|(_, r)| !r.is_empty())
        .enumerate()
    {
        if k % 8 == 0 {
            points.push([0; 8]);
        }
        if links[i] == 0 {
            continue;
        }
        let parent = &ranges[curve.runs[i].parent as usize];
        if parent.len() < 2 {
            continue;
        }
        let cap = f32::from_bits(points[range.start][4]);
        let hi = points[parent.clone()]
            .partition_point(|p| f32::from_bits(p[4]) < cap)
            .clamp(1, parent.len() - 1);
        points[base + k / 8][k % 8] =
            ((parent.start + hi) as u32 - first) | (links[i] & 0x80000000);
    }
    points[tail][0] = (points.len() - tail) as u32;
}

const FILLET_ROWS: usize = Fillet::WORDS / 8;

#[derive(Default)]
pub(super) struct Directory<'a>(Vec<(u32, u32, &'a [CambialSite], Option<&'a Fillet>)>);
impl<'a> Directory<'a> {
    pub(super) fn add(
        &mut self,
        start: usize,
        len: usize,
        sites: &'a [CambialSite],
        fillet: Option<&'a Fillet>,
    ) -> u32 {
        if sites.is_empty() && fillet.is_none() {
            return 0;
        }
        self.0
            .push((start as u32, (start + len) as u32, sites, fillet));
        FLAG_SITES
    }
    pub(super) fn append(self, points: &mut Vec<CurvePointGpu>, segments: &mut [CurveSegmentGpu]) {
        if self.0.is_empty() {
            return;
        }
        segments[0].flags |= FLAG_DIRECTORY;
        let base = points.len();
        points.resize(base + 1 + self.0.len(), [0; 8]);
        points[base][1] = self.0.len() as u32;
        for (i, (start, end, sites, fillet)) in self.0.into_iter().enumerate() {
            points[base + 1 + i] = [
                start,
                end,
                (points.len() - base) as u32,
                sites.len() as u32,
                0,
                0,
                0,
                0,
            ];
            points.extend(sites.iter().map(|s| s.packed().map(f32::to_bits)));
            if let Some(f) = fillet {
                points[base + 1 + i][4] = (points.len() - base) as u32;
                points[base + 1 + i][5] = FILLET_ROWS as u32;
                let mut words = f.words();
                for _ in 0..FILLET_ROWS {
                    points.push(std::array::from_fn(|_| words.next().unwrap()));
                }
            }
        }
        points[base][0] = (points.len() - base) as u32;
    }
}

pub(in crate::forest) fn valid_tail(tail: &[CurvePointGpu], segments: &[CurveSegmentGpu]) -> bool {
    if tail.is_empty() != (segments[0].flags & FLAG_DIRECTORY == 0) {
        return false;
    }
    let has = |s: &CurveSegmentGpu| s.flags & FLAG_SITES != 0;
    let Some(header) = tail.first() else {
        return !segments.iter().any(|s| s.flags & (FLAG_SITES | SHOOT) != 0);
    };
    let count = header[1] as usize;
    if header[0] as usize != tail.len() || (count == 0 && header[2] == 0) || count >= tail.len() {
        return false;
    }
    let mut next = count + 1;
    let mut last = 0;
    for entry in &tail[1..=count] {
        let (start, end) = (entry[0] as usize, entry[1] as usize);
        if start < last
            || start >= end
            || end > segments.len()
            || entry[2] as usize != next
            || (entry[3] == 0 && entry[5] == 0)
            || entry[3] as usize > tail.len() - next
            || segments[last..start].iter().any(has)
            || !segments[start..end].iter().all(has)
        {
            return false;
        }
        let end_sites = next + entry[3] as usize;
        if !tail[next..end_sites]
            .iter()
            .all(|row| CambialSite::valid_record(row.map(f32::from_bits)))
        {
            return false;
        }
        next = end_sites;
        if entry[4] != 0 || entry[5] != 0 {
            if entry[4] as usize != next
                || entry[5] as usize != FILLET_ROWS
                || tail.len() - next < FILLET_ROWS
            {
                return false;
            }
            let words = std::array::from_fn(|i| tail[next + i / 8][i % 8]);
            if Fillet::decode(&words).is_none() {
                return false;
            }
            next += FILLET_ROWS;
        }
        last = end;
    }
    if segments[last..].iter().any(has) {
        return false;
    }
    if header[2] == 0 {
        return next == tail.len() && !segments.iter().any(|s| s.flags & SHOOT != 0);
    }
    if header[2] as usize != next {
        return false;
    }
    let first = segments[0].p0;
    let mut run = 0;
    let mut start = first;
    for (i, s) in segments.iter().enumerate() {
        if i > 0 {
            match s.p0.checked_sub(segments[i - 1].p0) {
                Some(1) => {}
                Some(2) => {
                    run += 1;
                    start = s.p0;
                }
                _ => return false,
            }
        }
        let Some(row) = tail.get(next + run / 8) else {
            return false;
        };
        let hi = row[run % 8] & 0x7fffffff;
        if (hi != 0) != (s.flags & SHOOT != 0) || (hi == 0 && row[run % 8] != 0) {
            return false;
        }
        if hi != 0 && s.p0 == start {
            // Both endpoints must belong to one distinct bearer run.
            let Some(lo) = first.checked_add(hi - 1) else {
                return false;
            };
            if segments.binary_search_by_key(&lo, |s| s.p0).is_err() {
                return false;
            }
        }
        if hi != 0 && first.checked_add(hi - 1) == Some(s.p0) {
            return false;
        }
    }
    next + run / 8 + 1 == tail.len()
}

// Forest emits endpoint rings. Merge the smooth profile's landmarks
// into sparse source spans before the chord simplifier runs. Include
// the lower crease even when no original station falls inside it.
pub(super) fn refine(
    points: &[telperion_core::surface::CurvePoint],
    sites: &[CambialSite],
    fillet: Option<&Fillet>,
) -> Option<Vec<telperion_core::surface::CurvePoint>> {
    if (sites.is_empty() && fillet.is_none()) || points.len() < 2 {
        return None;
    }
    let mut marks = Vec::new();
    if let Some(f) = fillet {
        let [r, start, end, ..] = f.header.map(f64::from);
        let n = ((end - start) / (0.15 * r)).ceil();
        marks.extend((0..=n as usize).map(|i| start + (end - start) * i as f64 / n));
    }
    for site in sites {
        let at = |t: f64| f64::from(site.along) + t * f64::from(site.span);
        if site.strand() {
            marks.extend((0..=6).map(|i| at(f64::from(i) / 6.)));
            continue;
        }
        // Chord error <= max |profile second derivative| * step² / 8.
        // In normalized coordinates q³ bounds it by 6, q⁵ by 10, and
        // the crease adds 6 * fold / 0.32². Target 1 mm or 0.5% of relief.
        let curvature = if site.fold > 0. {
            10. + 6. * f64::from(site.fold) / 0.32_f64.powi(2)
        } else {
            6.
        };
        let height = f64::from(site.amplitude);
        let tolerance = (0.005 * height * (1. + f64::from(site.fold).abs())).max(0.001);
        let n = ((curvature * height / (8. * tolerance)).sqrt().ceil() as i32).max(4);
        marks.extend((-n..=n).map(|i| at(f64::from(i) / f64::from(n))));
    }
    marks.sort_unstable_by(f64::total_cmp);
    let mut next = marks.into_iter().peekable();
    let mut out = Vec::with_capacity(points.len());
    for pair in points.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        out.push(a);
        while let Some(x) = next.next_if(|x| *x < b.along) {
            // Avoid coincident rings after the point encoding rounds to f32.
            if (x as f32) > out.last().unwrap().along as f32 && (x as f32) < (b.along as f32) {
                // A knot can sit arbitrarily near a source ring. Approach
                // its transported frame continuously as well as its centre.
                let t = (x - a.along) / (b.along - a.along);
                let tg = a
                    .normal
                    .cross(a.binormal)
                    .lerp(b.normal.cross(b.binormal), t)
                    .normalized();
                out.push(super::pack::interpolate(a, b, t, tg));
            }
        }
    }
    out.push(*points.last().unwrap());
    Some(out)
}
