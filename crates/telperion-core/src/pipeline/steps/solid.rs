//! A mesh asked whether a line of sight meets it. A crown holds one leaf at
//! many places and far more needles than a view has samples, so each sample
//! asks the few leaves in its way instead of every needle being drawn.
use super::boxes::{extent, halved};
use crate::math::Vec3;

/// The most triangles a branch holds without parting them.
const FEW: usize = 4;

/// A box, and what it holds: a run of triangles, or two branches, the first
/// next to it.
struct Branch {
    middle: Vec3,
    half: Vec3,
    first: u32,
    /// The triangles from `first`; none where `first` is the second branch.
    count: u32,
}

/// Triangles in boxes within boxes.
pub(super) struct Solid {
    branches: Vec<Branch>,
    triangles: Vec<[Vec3; 3]>,
}

impl Solid {
    pub(super) fn new(points: &[Vec3], indices: &[u32]) -> Self {
        let corners = |t: &[u32; 3]| t.map(|i| points[i as usize]);
        let mut solid = Self {
            branches: Vec::new(),
            triangles: indices.as_chunks::<3>().0.iter().map(corners).collect(),
        };
        solid.part(0, solid.triangles.len());
        solid
    }

    fn part(&mut self, first: usize, count: usize) {
        let held = &mut self.triangles[first..first + count];
        let (low, high) = extent(held.iter().flatten().copied());
        let at = self.branches.len();
        self.branches.push(Branch {
            middle: low.lerp(high, 0.5),
            half: (high - low) * 0.5,
            first: first as u32,
            count: count as u32,
        });
        if count <= FEW {
            return;
        }
        let (low, high) = extent(held.iter().map(middle));
        let half = halved(held, (low, high - low), middle);
        if half == 0 || half == count {
            return;
        }
        self.part(first, half);
        self.branches[at].count = 0;
        self.branches[at].first = self.branches.len() as u32;
        self.part(first + half, count - half);
    }

    /// Whether the line through `from` along `to` meets a triangle more than
    /// `past` times `to` along it.
    pub(super) fn meets(&self, from: Vec3, to: Vec3, past: f64) -> bool {
        self.within(0, from, to, past)
    }

    fn within(&self, at: usize, from: Vec3, to: Vec3, past: f64) -> bool {
        let b = &self.branches[at];
        if !crosses(b, from, to) {
            return false;
        }
        if b.count == 0 && !self.triangles.is_empty() {
            return self.within(at + 1, from, to, past)
                || self.within(b.first as usize, from, to, past);
        }
        let held = b.first as usize..(b.first + b.count) as usize;
        self.triangles[held].iter().any(|t| {
            let met = pierces(t, from, to);
            met.is_some_and(|at| at > past)
        })
    }
}

fn middle(t: &[Vec3; 3]) -> Vec3 {
    (t[0] + t[1] + t[2]) / 3.0
}

/// Whether the line passes through the branch's box: no direction square to
/// it and to a side of the box parts the two.
fn crosses(b: &Branch, from: Vec3, to: Vec3) -> bool {
    let (d, h) = (from - b.middle, b.half);
    let a = Vec3::new(to.x.abs(), to.y.abs(), to.z.abs());
    (d.y * to.z - d.z * to.y).abs() <= h.y * a.z + h.z * a.y
        && (d.z * to.x - d.x * to.z).abs() <= h.z * a.x + h.x * a.z
        && (d.x * to.y - d.y * to.x).abs() <= h.x * a.y + h.y * a.x
}

/// How many times `to` along the line passes through the triangle, on either
/// face: it runs on the same side of all three edges. One shrunk to a point or
/// a line, or seen edge on, shows nothing.
fn pierces(t: &[Vec3; 3], from: Vec3, to: Vec3) -> Option<f64> {
    let [a, b, c] = t.map(|p| p - from);
    let (u, v, w) = (c.cross(b).dot(to), a.cross(c).dot(to), b.cross(a).dot(to));
    let all = u + v + w;
    let within = all != 0.0 && (u.min(v).min(w) >= 0.0 || u.max(v).max(w) <= 0.0);
    within.then(|| (a * u + b * v + c * w).dot(to) / (all * to.length_squared()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_meets_what_every_triangle_says_it_meets() {
        let at = |i: u32, k: f64| (f64::from(i) * k).fract() * 2.0 - 1.0;
        let points: Vec<Vec3> = (0..300)
            .flat_map(|i| {
                let p = Vec3::new(at(i, 0.618), at(i, 0.414), at(i, 0.732));
                [p, p + Vec3::X * 0.1, p + Vec3::new(0.02, 0.1, 0.05)]
            })
            .collect();
        let indices: Vec<u32> = (0..900).collect();
        let solid = Solid::new(&points, &indices);
        let mut met = 0;
        for i in 0..400 {
            let from = Vec3::new(at(i, 0.271), at(i, 0.577), 0.0);
            let to = Vec3::new(at(i, 0.319), 0.2, 1.0);
            let met_at = |t| pierces(t, from, to);
            let last = solid.triangles.iter().filter_map(met_at).reduce(f64::max);
            assert_eq!(solid.meets(from, to, f64::NEG_INFINITY), last.is_some());
            if let Some(last) = last {
                assert!(solid.meets(from, to, last - 1e-9));
                assert!(!solid.meets(from, to, last + 1e-9));
                met += 1;
            }
        }
        assert!(met > 40 && met < 360, "{met}");
    }
}
