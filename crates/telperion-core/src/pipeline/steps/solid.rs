//! A mesh asked whether a line of sight meets it. A crown holds one leaf at
//! many places and far more needles than a view has samples, so each sample
//! asks the few leaves in its way instead of every needle being drawn.
use super::boxes::{extent, halved};
use crate::{
    math::Vec3,
    pipeline::foliage::margin::{between, Cut, Cutout},
};

/// The most triangles a branch holds without parting them.
const FEW: usize = 4;

/// A box, and what it holds: a run of triangles, or the branches next to it, up
/// to `past`.
struct Branch {
    middle: Vec3,
    half: Vec3,
    first: u32,
    /// The triangles from `first`; none where it holds branches.
    count: u32,
    past: u32,
}

/// A triangle: where its corners stand, and where they lie on the leaf.
#[derive(Clone, Copy)]
struct Face {
    at: [Vec3; 3],
    on: [[f32; 2]; 3],
}

/// Triangles in boxes within boxes.
pub(super) struct Solid<'a> {
    branches: Vec<Branch>,
    triangles: Vec<Face>,
    cut: Option<&'a Cut>,
}

impl<'a> Solid<'a> {
    pub(super) fn new(points: &[Vec3], indices: &[u32], cut: Option<Cutout<'a>>) -> Self {
        let corners = |t: &[u32; 3]| Face {
            at: t.map(|i| points[i as usize]),
            on: cut.map_or([[0.0; 2]; 3], |(_, on)| t.map(|i| on[i as usize])),
        };
        let mut solid = Self {
            branches: Vec::new(),
            triangles: indices.as_chunks::<3>().0.iter().map(corners).collect(),
            cut: cut.map(|c| c.0),
        };
        solid.part(0, solid.triangles.len());
        solid
    }

    fn part(&mut self, first: usize, count: usize) {
        let held = &mut self.triangles[first..first + count];
        let (low, high) = extent(held.iter().flat_map(|t| t.at));
        let at = self.branches.len();
        self.branches.push(Branch {
            middle: low.lerp(high, 0.5),
            half: (high - low) * 0.5,
            first: first as u32,
            count: count as u32,
            past: at as u32 + 1,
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
        self.part(first + half, count - half);
        self.branches[at].count = 0;
        self.branches[at].past = self.branches.len() as u32;
    }

    /// Tells `ends` how many times `to` along the line through `from` each
    /// triangle it meets lies, until it has heard enough, and whether it had.
    pub(super) fn meets(&self, from: Vec3, to: Vec3, ends: &mut dyn FnMut(f64) -> bool) -> bool {
        let across = Vec3::new(to.x.abs(), to.y.abs(), to.z.abs());
        let mut at = 0;
        while let Some(b) = self.branches.get(at) {
            if !crosses(b, from, [to, across]) {
                at = b.past as usize;
                continue;
            }
            for t in &self.triangles[b.first as usize..(b.first + b.count) as usize] {
                let held = |near| self.cut.is_none_or(|cut| cut.holds(between(&t.on, near)));
                let met = pierces(&t.at, from, to).filter(|(_, near)| held(*near));
                if met.is_some_and(|(at, _)| ends(at)) {
                    return true;
                }
            }
            at += 1;
        }
        false
    }
}

fn middle(t: &Face) -> Vec3 {
    (t.at[0] + t.at[1] + t.at[2]) / 3.0
}

/// Whether the line passes through the branch's box: no direction square to
/// it and to a side of the box parts the two. `a` is how far it runs along each
/// side.
fn crosses(b: &Branch, from: Vec3, [to, a]: [Vec3; 2]) -> bool {
    let (d, h) = (from - b.middle, b.half);
    (d.y * to.z - d.z * to.y).abs() <= h.y * a.z + h.z * a.y
        && (d.z * to.x - d.x * to.z).abs() <= h.z * a.x + h.x * a.z
        && (d.x * to.y - d.y * to.x).abs() <= h.x * a.y + h.y * a.x
}

/// How many times `to` along the line passes through the triangle, on either
/// face: it runs on the same side of all three edges. One shrunk to a point or
/// a line, or seen edge on, shows nothing. And how near it passes to each
/// corner, one in all.
fn pierces(t: &[Vec3; 3], from: Vec3, to: Vec3) -> Option<(f64, [f64; 3])> {
    let [a, b, c] = t.map(|p| p - from);
    let (u, v, w) = (c.cross(b).dot(to), a.cross(c).dot(to), b.cross(a).dot(to));
    let all = u + v + w;
    let within = all != 0.0 && (u.min(v).min(w) >= 0.0 || u.max(v).max(w) <= 0.0);
    within.then(|| {
        let at = (a * u + b * v + c * w).dot(to) / (all * to.length_squared());
        (at, [u, v, w].map(|n| n / all))
    })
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
        let solid = Solid::new(&points, &indices, None);
        let mut met = 0;
        for i in 0..400 {
            let from = Vec3::new(at(i, 0.271), at(i, 0.577), 0.0);
            let to = Vec3::new(at(i, 0.319), 0.2, 1.0);
            let met_at = |t: &Face| pierces(&t.at, from, to).map(|m| m.0);
            let last = solid.triangles.iter().filter_map(met_at).reduce(f64::max);
            assert_eq!(solid.meets(from, to, &mut |_| true), last.is_some());
            if let Some(last) = last {
                assert!(solid.meets(from, to, &mut |at| at > last - 1e-9));
                assert!(!solid.meets(from, to, &mut |at| at > last + 1e-9));
                met += 1;
            }
        }
        assert!(met > 40 && met < 360, "{met}");
    }
}
