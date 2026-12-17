//! Exact nearest chord on the bearer. A socket locates a good first chord,
//! but a distant piece of the same run can double back into the junction.
use super::{CurvePoint, Vec3};

const SPANS: usize = 8;

struct Block {
    lo: Vec3,
    hi: Vec3,
}

#[derive(Default)]
pub(super) struct Index {
    blocks: Vec<Block>,
    scale: f64,
}

fn scale(p: Vec3) -> f64 {
    p.x.abs().max(p.y.abs()).max(p.z.abs())
}

impl Index {
    pub(super) fn new(points: &[CurvePoint]) -> Self {
        let n = points.len() - 1;
        let mut index = Self::default();
        if n > SPANS {
            for start in (0..n).step_by(SPANS) {
                let mut lo = points[start].centre;
                let mut hi = lo;
                for p in &points[start + 1..=(start + SPANS).min(n)] {
                    let c = p.centre;
                    lo = Vec3::new(lo.x.min(c.x), lo.y.min(c.y), lo.z.min(c.z));
                    hi = Vec3::new(hi.x.max(c.x), hi.y.max(c.y), hi.z.max(c.z));
                }
                index.scale = index.scale.max(scale(lo)).max(scale(hi));
                index.blocks.push(Block { lo, hi });
            }
        }
        index
    }
}

#[derive(Default)]
pub(super) struct Search<'a> {
    pub index: Option<&'a Index>,
    pub socket: usize,
}

impl Search<'_> {
    pub fn nearest(&self, points: &[CurvePoint], x: Vec3) -> (usize, f64) {
        let n = points.len() - 1;
        let mut best = (f64::INFINITY, 0, 0.);
        let project = |j: usize, best: &mut (f64, usize, f64)| {
            #[cfg(test)]
            VISITS.set(VISITS.get() + 1);
            let (a, b) = (&points[j], &points[j + 1]);
            let d = b.centre - a.centre;
            let v = x - a.centre;
            let t = (v.dot(d) / d.length_squared().max(1e-18)).clamp(0., 1.);
            let dist = (v - d * t).length_squared();
            if dist < best.0 || (dist == best.0 && j < best.1) {
                *best = (dist, j, a.along + t * (b.along - a.along));
            }
        };
        if let Some(index) = self.index {
            project(self.socket, &mut best);
            let start = self.socket / SPANS * SPANS;
            for j in start..(start + SPANS).min(n) {
                if j != self.socket {
                    project(j, &mut best);
                }
            }
            // Allow roundoff in both squared distances, including subtraction
            // of large nearby coordinates. Equality must keep the earlier span.
            let size = scale(x).max(index.scale).max(1.);
            let slack = 64. * f64::EPSILON * size * size;
            for (i, b) in index.blocks.iter().enumerate() {
                let first = i * SPANS;
                if first == start {
                    continue;
                }
                let delta = (b.lo - x, x - b.hi);
                let gap = Vec3::new(
                    delta.0.x.max(delta.1.x).max(0.),
                    delta.0.y.max(delta.1.y).max(0.),
                    delta.0.z.max(delta.1.z).max(0.),
                );
                if gap.length_squared() <= best.0 + slack {
                    for j in first..(first + SPANS).min(n) {
                        project(j, &mut best);
                    }
                }
            }
        } else {
            for j in 0..n {
                project(j, &mut best);
            }
        }
        (best.1 + 1, best.2)
    }
}

#[cfg(test)]
thread_local! {
    static VISITS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[test]
fn matches_exhaustive_including_remote_returns_and_tied_endpoints() {
    let mut points = super::tests::fork(0.12, 45.).points;
    for (i, p) in points.iter_mut().enumerate() {
        let t = i as f64;
        p.along = t;
        p.centre = Vec3::new(t, t.sin(), t.cos());
    }
    let index = Index::new(&points);
    let local = Search {
        index: Some(&index),
        socket: 19,
    };
    VISITS.set(0);
    assert_eq!(local.nearest(&points, points[19].centre), (19, 19.));
    assert_eq!(VISITS.get(), SPANS);

    // The last block folds back over the first, including a zero-length chord.
    points[38].centre = points[1].centre;
    points[39].centre = points[1].centre;
    points[40].centre = points[2].centre;
    for shift in [0., 1e8] {
        for p in &mut points {
            p.centre.x += shift;
        }
        let index = Index::new(&points);
        for socket in [0, 19, 38, 40] {
            let local = Search {
                index: Some(&index),
                socket,
            };
            for pair in points.windows(2) {
                for t in [0., 0.25, 0.5, 1.] {
                    let x = pair[0].centre.lerp(pair[1].centre, t);
                    let expected = Search::default().nearest(&points, x);
                    assert_eq!(local.nearest(&points, x), expected);
                }
            }
        }
    }
}
