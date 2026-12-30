//! Shorter capsules where two limbs pass close by. A capsule is straight and wide
//! enough for the bend of its limb, so those of two boughs can reach into each
//! other where the wood does not. Within one body that does nothing. Once a cut
//! makes two bodies of the boughs, a solver throws them apart.
use super::{off_segment, Cover, Limb};
use crate::math::Vec3;

/// How far two capsules may reach into each other, in metres.
const CLOSE: f64 = 0.005;

/// `covers`, which lie limb by limb, with those of two limbs parted into shorter
/// ones where they reach into each other and shorter ones do not. At a fork, and
/// where one limb has grown through another, none are short enough, and they stay
/// as they are. So do a limb's and its bearer's, whose wood is one.
pub(super) fn part(limbs: &[Limb], covers: Vec<Cover>) -> Vec<Cover> {
    let mut stops = Vec::new();
    meeting(&covers, |i, j| {
        let (x, y) = (&covers[i], &covers[j]);
        let bears = |x: &Cover, y: &Cover| limbs[y.limb].bearer == x.limb as u32;
        if x.limb != y.limb && !bears(x, y) && !bears(y, x) {
            let before = stops.len();
            if !clears(limbs, x, y, &mut stops) {
                stops.truncate(before);
            }
        }
    });
    stops.sort_unstable();
    stops.dedup();
    let mut stops = stops.into_iter().peekable();
    let mut parts = Vec::with_capacity(covers.len() + stops.len());
    for cover in covers {
        let [mut from, to] = cover.span;
        while let Some((_, at)) = stops.next_if(|&stop| stop < (cover.limb, to)) {
            parts.push(Cover::of(limbs, cover.limb, [from, at]));
            from = at;
        }
        parts.push(match from == cover.span[0] {
            true => cover,
            false => Cover::of(limbs, cover.limb, [from, to]),
        });
    }
    parts
}

/// Whether two covers keep clear of each other once each is halved as often as
/// that takes. Adds the limb and the ring of every halving to `stops`.
fn clears(limbs: &[Limb], x: &Cover, y: &Cover, stops: &mut Vec<(usize, usize)>) -> bool {
    if reach(x, y) <= CLOSE {
        return true;
    }
    let mut halves = |c: &Cover| {
        let [from, to] = c.span;
        let middle = (from + to) / 2;
        if middle == from {
            return vec![Cover::of(limbs, c.limb, c.span)];
        }
        stops.push((c.limb, middle));
        let half = |span| Cover::of(limbs, c.limb, span);
        vec![half([from, middle]), half([middle, to])]
    };
    let (xs, ys) = (halves(x), halves(y));
    let finest = xs.len() + ys.len() == 2;
    !finest
        && xs
            .iter()
            .all(|x| ys.iter().all(|y| clears(limbs, x, y, stops)))
}

/// How far two covers reach into each other, below nothing where they do not.
fn reach(x: &Cover, y: &Cover) -> f64 {
    x.radius + y.radius - between(x.ends, y.ends)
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

/// Tells of each two covers once whose boxes overlap.
fn meeting(covers: &[Cover], mut tell: impl FnMut(usize, usize)) {
    const AXES: [usize; 3] = [0, 1, 2];
    let about = |c: &Cover| {
        let [a, b] = c.ends.map(|p| [p.x, p.y, p.z]);
        let low = AXES.map(|k| a[k].min(b[k]) - c.radius);
        [low, AXES.map(|k| a[k].max(b[k]) + c.radius)]
    };
    let boxes: Vec<_> = covers.iter().map(about).collect();
    // A grid of cells twice as wide as a cover is long, so few lie in many.
    let long = |c: &Cover| c.ends[0].distance(c.ends[1]) + 2.0 * c.radius;
    let edge = 2.0 * covers.iter().map(long).sum::<f64>() / covers.len() as f64;
    let cell = |p: [f64; 3]| p.map(|v| (v / edge).floor() as i32);
    let mut within = Vec::with_capacity(4 * covers.len());
    for (i, &[from, to]) in boxes.iter().enumerate() {
        let (from, to) = (cell(from), cell(to));
        for x in from[0]..=to[0] {
            for y in from[1]..=to[1] {
                within.extend((from[2]..=to[2]).map(|z| ([x, y, z], i)));
            }
        }
    }
    within.sort_unstable();
    for here in within.chunk_by(|a, b| a.0 == b.0) {
        for (k, &(at, i)) in here.iter().enumerate() {
            for &(_, j) in &here[k + 1..] {
                let ([a, b], [c, d]) = (&boxes[i], &boxes[j]);
                let overlap = AXES.iter().all(|&k| a[k] <= d[k] && c[k] <= b[k]);
                // Of the cells they share the first tells of them.
                let first = || cell(AXES.map(|k| a[k].max(c[k]))) == at;
                if overlap && first() {
                    tell(i, j);
                }
            }
        }
    }
}

#[cfg(test)]
#[path = "near_tests.rs"]
mod tests;
