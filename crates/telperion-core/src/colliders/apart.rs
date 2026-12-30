//! The capsules of the bodies a cut makes, kept clear of each other. A capsule
//! is straight and wide enough for the bend of its limb, so those of two boughs
//! that pass close by each other can meet where the wood does not. Within one
//! body that does nothing, but a solver throws two bodies apart.
use super::{covering, off_segment, Capsule, Fit};
use crate::{
    math::Vec3,
    surface::{Curve, CurvePoint},
};
use std::collections::{BTreeMap, BTreeSet};

/// How far two capsules may reach into each other, in metres.
const CLOSE: f64 = 0.005;

/// A ring no farther along from a capsule's end than this, in metres, is not
/// between its ends.
const AT_END: f64 = 1e-3;

/// How far off a place is that was kept as `f32`, in metres.
const ROUNDED: f64 = 1e-5;

/// A capsule, or a piece of one, and the rings of its run it lies between: the
/// last one before its first end and the first one after its last, or those.
#[derive(Clone, Copy)]
struct Piece {
    is: Capsule,
    from: usize,
    to: usize,
    /// Which of its ends a cut pulled in from its ring.
    cut: [bool; 2],
}

/// What stands for those of `capsules`, by their place, that reach into one of
/// another `body` and in shorter pieces do not. Both of such two are halved as
/// often as it takes. The shortest piece lies from one ring of its limb to the
/// next: the wood is straight in between, so none follows it closer. Two that
/// still meet stay as they are: their wood meets, at a fork or where one has
/// grown through the other, or one ends at a cut and is as wide as it was.
pub fn apart(curve: &Curve, capsules: &[Capsule], body: &[u32]) -> BTreeMap<usize, Vec<Capsule>> {
    let near = near(capsules, body);
    let mut parts: BTreeMap<usize, Vec<Piece>> = BTreeMap::new();
    for i in near.iter().flatten() {
        parts
            .entry(*i)
            .or_insert_with(|| vec![piece(curve, &capsules[*i])]);
    }
    // A piece can stand out on a side where the whole did not, so whatever is
    // near a new one is asked again. Each round halves one at least, or is the
    // last.
    let mut asked = near.clone();
    while !asked.is_empty() {
        let mut fresh = BTreeSet::new();
        for pair in asked {
            // Two that cannot be clear reach no deeper than they did, but for
            // what their places were rounded by.
            let [x, y] = pair.map(|i| &capsules[i]);
            let had = reach(x, y) + ROUNDED;
            let [xs, ys] = pair.map(|i| &parts[&i]);
            let mut stops = Vec::new();
            for (x, y) in xs.iter().flat_map(|x| ys.iter().map(move |y| (x, y))) {
                let before = stops.len();
                for most in [CLOSE, had] {
                    if clears(curve, [x, y], most, &mut stops) {
                        break;
                    }
                    stops.truncate(before);
                }
            }
            for (run, ring) in stops {
                let i = pair[usize::from(capsules[pair[0]].run != run)];
                let own = parts.get_mut(&i).expect("near another");
                if let Some(k) = own.iter().position(|p| p.from < ring && ring < p.to) {
                    let halves = halves(curve, &own[k], ring);
                    own.splice(k..=k, halves);
                    fresh.insert(i);
                }
            }
        }
        let again = near.iter().filter(|p| p.iter().any(|i| fresh.contains(i)));
        asked = again.copied().collect();
    }
    let halved = parts.into_iter().filter(|(_, own)| own.len() > 1);
    let each = halved.map(|(i, own)| (i, own.iter().map(|p| p.is).collect()));
    each.collect()
}

/// How far two capsules reach into each other.
fn reach(x: &Capsule, y: &Capsule) -> f64 {
    x.radius + y.radius - between([x.a, x.b], [y.a, y.b])
}

/// Whether two pieces reach no more than `most` into each other once each is
/// halved as often as that takes. Adds the run and the ring of every halving to
/// `stops`.
fn clears(curve: &Curve, two: [&Piece; 2], most: f64, stops: &mut Vec<(u32, usize)>) -> bool {
    if reach(&two[0].is, &two[1].is) <= most {
        return true;
    }
    let [xs, ys] = two.map(|p| {
        if p.to - p.from < 2 {
            return vec![*p];
        }
        let middle = (p.from + p.to) / 2;
        stops.push((p.is.run, middle));
        halves(curve, p, middle).to_vec()
    });
    let shortest = xs.len() + ys.len() == 2;
    let mut each = xs.iter().flat_map(|x| ys.iter().map(move |y| [x, y]));
    !shortest && each.all(|two| clears(curve, two, most, stops))
}

/// `c` with the rings it lies between.
fn piece(curve: &Curve, c: &Capsule) -> Piece {
    let points = curve.run_points(&curve.runs[c.run as usize]);
    let [a, b] = [c.a, c.b].map(|end| curve.seat(c.run, end));
    let from = points.partition_point(|p| p.along <= a + AT_END);
    let from = from.saturating_sub(1);
    let to = from + points[from..].partition_point(|p| p.along < b - AT_END);
    let pulled = |end: Vec3, ring: usize| points[ring].centre.distance(end) > ROUNDED;
    Piece {
        is: *c,
        from,
        to,
        cut: [pulled(c.a, from), pulled(c.b, to)],
    }
}

/// `p` in two at `ring`. One between two rings is as wide as the wood it covers
/// asks. One that ends at a cut is `p` itself, as far as its own rings go: so it
/// stands out nowhere `p` did not, over the cut or beside, and holds what `p` did.
fn halves(curve: &Curve, p: &Piece, ring: usize) -> [Piece; 2] {
    let points = curve.run_points(&curve.runs[p.is.run as usize]);
    let half = |[from, to]: [usize; 2], cut: [bool; 2]| {
        let rings = &points[from..=to];
        let (ends, radius) = match cut {
            [false, false] => ([from, to].map(|k| points[k].centre), covering(rings)),
            _ => (stretch(&p.is, rings, cut), p.is.radius),
        };
        let [a, b] = ends;
        let is = Capsule {
            a,
            b,
            radius,
            ..p.is
        };
        Piece { is, from, to, cut }
    };
    [
        half([p.from, ring], [p.cut[0], false]),
        half([ring, p.to], [false, p.cut[1]]),
    ]
}

/// The ends of the stretch of `c` that `rings` lie beside, from or to its end
/// where that is a cut's.
fn stretch(c: &Capsule, rings: &[CurvePoint], cut: [bool; 2]) -> [Vec3; 2] {
    let way = c.b - c.a;
    let beside = |p: &CurvePoint| ((p.centre - c.a).dot(way) / way.dot(way)).clamp(0.0, 1.0);
    let first = rings.iter().map(beside).fold(1.0, f64::min);
    let last = rings.iter().map(beside).fold(0.0, f64::max);
    [
        if cut[0] { c.a } else { c.a + way * first },
        if cut[1] { c.b } else { c.a + way * last },
    ]
}

/// The distance between two segments.
fn between([a, b]: [Vec3; 2], [c, d]: [Vec3; 2]) -> f64 {
    let (u, v, w) = (b - a, d - c, a - c);
    let (uu, uv, vv) = (u.dot(u), u.dot(v), v.dot(v));
    let det = uu * vv - uv * uv;
    let s = (uv * v.dot(w) - vv * u.dot(w)) / det;
    let t = (uu * v.dot(w) - uv * u.dot(w)) / det;
    if det > 0.0 && (0.0..=1.0).contains(&s) && (0.0..=1.0).contains(&t) {
        return (w + u * s - v * t).length();
    }
    let ends = [(a, c, d), (b, c, d), (c, a, b), (d, a, b)];
    let ends = ends.map(|(p, a, b)| off_segment(p, a, b));
    ends.into_iter().fold(f64::INFINITY, f64::min)
}

/// Each two capsules of two bodies that can meet, whole or in pieces, but for
/// those of one limb: they face each other at the cut.
fn near(capsules: &[Capsule], body: &[u32]) -> Vec<[usize; 2]> {
    const AXES: [usize; 3] = [0, 1, 2];
    // The rings lie within the fit's error of a capsule's middle, and so do its
    // pieces' of theirs.
    let room = 2.0 * Fit::default().segment_error;
    let about = |c: &Capsule| {
        let [a, b] = [c.a, c.b].map(|p| [p.x, p.y, p.z]);
        let low = AXES.map(|k| a[k].min(b[k]) - c.radius - room);
        [low, AXES.map(|k| a[k].max(b[k]) + c.radius + room)]
    };
    let boxes: Vec<_> = capsules.iter().map(about).collect();
    // A grid of cells twice as wide as a capsule is long, so few lie in many.
    let long = |c: &Capsule| c.a.distance(c.b) + 2.0 * (c.radius + room);
    let edge = 2.0 * capsules.iter().map(long).sum::<f64>() / capsules.len() as f64;
    let cell = |p: [f64; 3]| p.map(|v| (v / edge).floor() as i32);
    let mut within = Vec::with_capacity(4 * capsules.len());
    for (i, &[from, to]) in boxes.iter().enumerate() {
        let (from, to) = (cell(from), cell(to));
        for x in from[0]..=to[0] {
            for y in from[1]..=to[1] {
                within.extend((from[2]..=to[2]).map(|z| ([x, y, z], i)));
            }
        }
    }
    within.sort_unstable();
    let mut out = Vec::new();
    for here in within.chunk_by(|a, b| a.0 == b.0) {
        for (k, &(at, i)) in here.iter().enumerate() {
            for &(_, j) in &here[k + 1..] {
                if body[i] == body[j] || capsules[i].run == capsules[j].run {
                    continue;
                }
                let ([a, b], [c, d]) = (&boxes[i], &boxes[j]);
                let overlap = AXES.iter().all(|&k| a[k] <= d[k] && c[k] <= b[k]);
                // Of the cells they share the first tells of them.
                if overlap && cell(AXES.map(|k| a[k].max(c[k]))) == at {
                    out.push([i, j]);
                }
            }
        }
    }
    out
}

#[cfg(test)]
#[path = "apart_tests.rs"]
mod tests;
