//! What an element hides of the sky behind it, seen from all around.
use super::{part::Part, Element, Vec3};
use crate::{
    math::Transcendental,
    pipeline::foliage::{
        canopy::GOLDEN_TURN,
        margin::{between, Cut},
    },
};

/// The sky an element hides, seen from the six axes of an icosahedron.
pub(in super::super) struct Sky {
    low: Vec3,
    high: Vec3,
}

/// How much of the sky an element hides, against what its leaves would hide
/// lying apart: 1 for a flat leaf, and less the more of it lies behind itself.
/// Leaves on needles thick enough to stand out all round reach 1 as well. The
/// coarser levels hide another share, so the finest is looked at, from the
/// fewer sides the more triangles it has.
pub(in crate::pipeline) fn cover(e: &Element) -> f64 {
    let triangles = (e.indices.len() / 3).max(1);
    seen_from(e, (LOOKS / triangles).clamp(3, 24))
}

/// The leaf an element is, one side of it, over the surface that draws it.
fn share(e: &Element) -> f64 {
    let share = e.anatomy.as_ref().map(|a| a.share);
    share.map_or(1., |s| s.side * s.within)
}

/// The triangles `cover` looks at, all sides together. A shoot of so many that
/// only three sides are left is bushy, and hides nearly the same from each.
const LOOKS: usize = 300_000;

/// `cover` from so `many` directions.
fn seen_from(e: &Element, many: usize) -> f64 {
    let (points, triangles) = (e.finest(), e.indices.as_chunks::<3>().0);
    let sky = Sky::about(points.iter().copied());
    let cut = Cut::of(e);
    let on = e.coords.as_chunks::<2>().0;
    let mut placed = Vec::with_capacity(points.len());
    let (mut hidden, mut apart) = (0., 0.);
    for (k, view) in around(many).enumerate() {
        let screen = sky.screen(view).turned(k as f64);
        placed.clear();
        placed.extend(points.iter().map(|&p| screen.place(p)));
        let mut hit = [0_u128; GRID];
        for t in triangles {
            let [a, b, c] = t.map(|i| placed[i as usize]);
            apart += 0.5 * ((b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0)).abs();
            let on = cut.as_ref().map(|cut| (cut, t.map(|i| on[i as usize])));
            let holds = on.map(|(cut, on)| {
                move |row, column| cut.holds(between(&on, nearest(&[a, b, c], row, column)))
            });
            scan([a, b, c], |row, from, to| {
                hit[row] |= held(&holds, row, from, to)
            });
        }
        hidden += f64::from(cells(&hit));
    }
    apart *= share(e);
    match apart > 0. {
        true => hidden / apart,
        false => 1.,
    }
}

/// The cells hit.
fn cells(hit: &[u128; GRID]) -> u32 {
    hit.iter().map(|row| row.count_ones()).sum()
}

/// Directions spread evenly over the sphere. A flat shoot hides very little
/// seen from its edge, and six views miss that.
fn around(many: usize) -> impl Iterator<Item = [f64; 3]> {
    (0..many).map(move |k| {
        let y = 1. - (2 * k + 1) as f64 / many as f64;
        let level = (1. - y * y).sqrt();
        let (sin, cos) = (k as f64 * GOLDEN_TURN).sin_cos_fixed();
        [level * cos, y, level * sin]
    })
}

/// A row's cells from one column up to another.
fn run(from: usize, to: usize) -> u128 {
    (u128::MAX >> (GRID - (to - from))) << from
}

/// The cells of that run which `holds` keeps; all of it where nothing is cut.
fn held(holds: &Option<impl Fn(usize, usize) -> bool>, row: usize, from: usize, to: usize) -> u128 {
    match holds {
        None => run(from, to),
        Some(holds) => (from..to)
            .filter(|&column| holds(row, column))
            .fold(0, |hit, column| hit | 1 << column),
    }
}

/// Samples across the box, a side.
const GRID: usize = 128;

impl Sky {
    pub(in super::super) fn over(positions: &[Vec3], indices: &[u32]) -> Self {
        Self::about(indices.iter().map(|&i| positions[i as usize]))
    }

    /// The box about the places given.
    fn about(mut own: impl Iterator<Item = Vec3>) -> Self {
        let first = own.next().unwrap_or(Vec3::ZERO);
        let (low, high) = own.fold((first, first), |(l, h), p| {
            (
                Vec3::new(l.x.min(p.x), l.y.min(p.y), l.z.min(p.z)),
                Vec3::new(h.x.max(p.x), h.y.max(p.y), h.z.max(p.z)),
            )
        });
        Self { low, high }
    }

    /// No step leaves the box the element is placed and culled by.
    pub(super) fn within(&self, p: Vec3) -> Vec3 {
        Vec3::new(
            p.x.clamp(self.low.x, self.high.x),
            p.y.clamp(self.low.y, self.high.y),
            p.z.clamp(self.low.z, self.high.z),
        )
    }

    /// Square metres hidden, the mean of the six views.
    pub(in super::super) fn hidden(&self, positions: &[Vec3], indices: &[u32]) -> f64 {
        let each = self.hidden_from_each(positions, indices);
        each.iter().sum::<f64>() / each.len() as f64
    }

    /// The same of the four views nearest to level: a cone hangs or stands, and
    /// is seen from the side.
    pub(in super::super) fn hidden_aside(&self, positions: &[Vec3], indices: &[u32]) -> f64 {
        let each = self.hidden_from_each(positions, indices);
        [0, 1, 4, 5].iter().map(|&view| each[view]).sum::<f64>() / 4.
    }

    /// Square metres hidden from each of the six views.
    pub(super) fn hidden_from_each(&self, positions: &[Vec3], indices: &[u32]) -> [f64; 6] {
        self.hidden_inside(positions, indices, |_, _| None::<fn(_, _) -> _>)
    }

    /// Square metres hidden by what lies inside the leaf's outline, the mean of
    /// the six views; all of the mesh where none cuts it.
    pub(in super::super) fn hidden_by(
        &self,
        positions: &[Vec3],
        indices: &[u32],
        (cut, coords): (Option<&Cut>, &[f32]),
    ) -> f64 {
        let on = coords.as_chunks::<2>().0;
        let each = self.hidden_inside(positions, indices, |t, corners| {
            let on = cut.map(|cut| (cut, t.map(|i| on[i as usize])));
            on.map(|(cut, on)| {
                move |row, column| cut.holds(between(&on, nearest(&corners, row, column)))
            })
        });
        each.iter().sum::<f64>() / each.len() as f64
    }

    /// Of each triangle, which stands at three places in the view, only the
    /// cells that what `inside` gives for it holds, by row and column.
    fn hidden_inside<H: Fn(usize, usize) -> bool>(
        &self,
        positions: &[Vec3],
        indices: &[u32],
        inside: impl Fn(&[u32; 3], [(f64, f64); 3]) -> Option<H>,
    ) -> [f64; 6] {
        let mut placed = Vec::with_capacity(positions.len());
        VIEWS.map(|view| {
            let mut hit = [0_u128; GRID];
            let screen = self.screen(view);
            placed.clear();
            placed.extend(positions.iter().map(|&p| screen.place(p)));
            for t in indices.as_chunks::<3>().0 {
                let corners = t.map(|i| placed[i as usize]);
                let holds = inside(t, corners);
                scan(corners, |row, from, to| {
                    hit[row] |= held(&holds, row, from, to)
                });
            }
            f64::from(cells(&hit)) * self.cell().powi(2)
        })
    }

    /// Sets how much of each part stands in front, from both ends of every
    /// view. A sheet shows half its surface on average, so a part's share is
    /// twice what is seen of it.
    pub(super) fn expose(&self, e: &Element, parts: &mut [Part], owner: &[usize]) {
        let worth = 2. * self.cell().powi(2) / (2 * VIEWS.len()) as f64;
        for view in VIEWS {
            let mut front = vec![[(f64::NEG_INFINITY, usize::MAX); 2]; GRID * GRID];
            let screen = self.screen(view);
            for (t, &part) in e.indices.as_chunks::<3>().0.iter().zip(owner) {
                let corners = t.map(|i| e.positions[i as usize]);
                let depth = (corners[0] + corners[1] + corners[2]).dot(screen.toward) / 3.;
                scan(corners.map(|p| screen.place(p)), |row, from, to| {
                    for cell in &mut front[row * GRID + from..row * GRID + to] {
                        for (side, depth) in cell.iter_mut().zip([depth, -depth]) {
                            if depth > side.0 {
                                *side = (depth, part);
                            }
                        }
                    }
                });
            }
            for (_, part) in front.into_iter().flatten() {
                if let Some(part) = parts.get_mut(part) {
                    part.seen += worth;
                }
            }
        }
    }

    fn cell(&self) -> f64 {
        (self.high - self.low).length() / GRID as f64
    }

    fn screen(&self, view: [f64; 3]) -> Screen {
        let toward = Vec3::new(view[0], view[1], view[2]).normalized();
        let right = toward.perpendicular();
        Screen {
            toward,
            right,
            up: toward.cross(right),
            centre: (self.low + self.high) * 0.5,
            cell: self.cell(),
        }
    }
}

/// One view of the box: which way it is seen from, and its grid.
struct Screen {
    toward: Vec3,
    right: Vec3,
    up: Vec3,
    centre: Vec3,
    cell: f64,
}

impl Screen {
    /// The grid turned about the line of sight and shifted by part of a cell,
    /// another way for each view `k`. A leaf narrower than a cell can lie
    /// between two columns of one grid, and does not in the next.
    fn turned(self, k: f64) -> Self {
        let (sin, cos) = (k + 0.5).sin_cos_fixed();
        let (right, up) = (self.right, self.up);
        let (right, up) = (right * cos + up * sin, up * cos - right * sin);
        let part = |by: f64| ((k + 0.5) * by).fract() * self.cell;
        Self {
            right,
            up,
            centre: self.centre + right * part(0.754_877_666) + up * part(0.569_840_291),
            ..self
        }
    }

    /// Where a point falls, in cells.
    fn place(&self, p: Vec3) -> (f64, f64) {
        let p = (p - self.centre) / self.cell;
        let middle = 0.5 * GRID as f64;
        (p.dot(self.right) + middle, p.dot(self.up) + middle)
    }
}

const PHI: f64 = 1.618033988749895;
const VIEWS: [[f64; 3]; 6] = [
    [0., 1., PHI],
    [0., -1., PHI],
    [1., PHI, 0.],
    [-1., PHI, 0.],
    [PHI, 0., 1.],
    [-PHI, 0., 1.],
];

/// How near a cell's centre is to each corner of the triangle, one in all.
fn nearest(corners: &[(f64, f64); 3], row: usize, column: usize) -> [f64; 3] {
    let (x, y) = (column as f64 + 0.5, row as f64 + 0.5);
    let [a, b, c] = corners.map(|p| (p.0 - x, p.1 - y));
    let across = |a: (f64, f64), b: (f64, f64)| a.0 * b.1 - a.1 * b.0;
    let near = [across(b, c), across(c, a), across(a, b)];
    near.map(|n| n / near.iter().sum::<f64>())
}

/// The cells whose centres a triangle covers, a row and its span at a time.
fn scan(p: [(f64, f64); 3], mut row_of: impl FnMut(usize, usize, usize)) {
    let first = |x: f64| (x - 0.5).ceil().clamp(0., GRID as f64) as usize;
    let low = p.iter().fold(f64::INFINITY, |m, q| m.min(q.1));
    let high = p.iter().fold(f64::NEG_INFINITY, |m, q| m.max(q.1));
    for row in first(low)..first(high) {
        let y = row as f64 + 0.5;
        let (mut from, mut to) = (f64::INFINITY, f64::NEG_INFINITY);
        for k in 0..3 {
            let (a, b) = (p[k], p[(k + 1) % 3]);
            if (a.1 <= y) != (b.1 <= y) {
                let x = a.0 + (b.0 - a.0) * (y - a.1) / (b.1 - a.1);
                (from, to) = (from.min(x), to.max(x));
            }
        }
        let (from, to) = (first(from), first(to));
        if from < to {
            row_of(row, from, to);
        }
    }
}

#[cfg(all(test, feature = "geometry"))]
#[path = "sky_tests.rs"]
mod tests;
