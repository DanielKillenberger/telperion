//! How much of the view a tree covers: its outline sampled on a square grid
//! from four sides, for the width the coarser steps are solved to. A sample
//! is covered or not, so a needle far thinner than a sample still counts for
//! its own area on average, as it does in a picture.
use crate::math::{Transcendental, Vec3};

/// Samples a side of each view. A crown covers tens of thousands of them, so
/// its area is known to well under a percent.
const SIDE: usize = 384;
const WORDS: usize = SIDE / 64;
/// Sides the tree is seen from. The opposite four have the same outline.
const VIEWS: usize = 4;

/// How finely a tree is looked at: samples a side, `SIDE` at most, and views.
pub(super) type Look = [usize; 2];
pub(super) const CLOSE: Look = [SIDE, VIEWS];
/// An eighth of the samples, whose area strays from the close look's by about
/// a percent.
pub(super) const QUICK: Look = [SIDE / 2, VIEWS / 2];
/// A quarter of those, for a crown whose next year soon takes its place.
pub(super) const PASSING: Look = [SIDE / 4, VIEWS / 2];

type Point = [f64; 2];

/// One view's samples, a row of bits after another.
#[derive(Clone)]
struct View {
    across: Vec3,
    rows: Vec<[u64; WORDS]>,
}

/// The samples a tree covers from each side.
#[derive(Clone)]
pub(super) struct Cover {
    views: Vec<View>,
    centre: Vec3,
    /// Samples a metre.
    scale: f64,
    /// Samples a side.
    side: usize,
}

impl Cover {
    /// Empty views that hold every point within `reach` of the vertical axis
    /// through `centre` and as far above and below it, the first of them
    /// `turn` of the way to the second.
    pub(super) fn new(centre: Vec3, reach: f64, turn: f64, [side, views]: Look) -> Self {
        let views = (0..views)
            .map(|k| {
                let turn = std::f64::consts::PI * (k as f64 + turn) / views as f64;
                View {
                    across: Vec3::new(turn.cos_fixed(), 0.0, turn.sin_fixed()),
                    rows: vec![[0; WORDS]; side],
                }
            })
            .collect();
        Self {
            views,
            centre,
            scale: side as f64 / (2.0 * reach),
            side,
        }
    }

    /// The same views, empty, from other sides.
    #[cfg(test)]
    pub(super) fn turned(&self, turn: f64) -> Self {
        let look = [self.side, self.views.len()];
        Self::new(
            self.centre,
            self.side as f64 / (2.0 * self.scale),
            turn,
            look,
        )
    }

    /// Metres between two samples.
    #[cfg(test)]
    pub(super) fn spacing(&self) -> f64 {
        self.scale.recip()
    }

    /// The samples covered over all the sides.
    pub(super) fn area(&self) -> f64 {
        let rows = self.views.iter().flat_map(|v| &v.rows).flatten();
        rows.map(|w| u64::from(w.count_ones())).sum::<u64>() as f64
    }

    /// For each side, the samples covered and each row's first and last.
    #[cfg(test)]
    pub(super) fn outlines(&self) -> Vec<(f64, Vec<Option<(usize, usize)>>)> {
        let edges = |row: &[u64; WORDS]| {
            let on = |x: &usize| row[x / 64] >> (x % 64) & 1 == 1;
            Some(((0..SIDE).find(on)?, (0..SIDE).rfind(on)?))
        };
        let area = |v: &View| v.rows.iter().flatten().map(|w| w.count_ones()).sum::<u32>();
        let side = |v: &View| (f64::from(area(v)), v.rows.iter().map(edges).collect());
        self.views.iter().map(side).collect()
    }

    fn seen(&self, view: usize, p: Vec3) -> Point {
        let (p, half) = (p - self.centre, self.side as f64 / 2.0);
        [
            p.dot(self.views[view].across) * self.scale + half,
            p.y * self.scale + half,
        ]
    }

    /// Covers the triangles of `indices` over `points`.
    pub(super) fn triangles(&mut self, points: &[Vec3], indices: &[u32]) {
        let mut seen = Vec::with_capacity(points.len());
        for view in 0..self.views.len() {
            seen.clear();
            seen.extend(points.iter().map(|&p| self.seen(view, p)));
            for t in indices.as_chunks::<3>().0 {
                fill(&mut self.views[view].rows, &t.map(|i| seen[i as usize]));
            }
        }
    }

    /// Covers round wood from `a` to `b`, as wide as it is from every side.
    pub(super) fn stroke(&mut self, a: Vec3, b: Vec3, radii: [f64; 2]) {
        for view in 0..self.views.len() {
            let (p, q) = (self.seen(view, a), self.seen(view, b));
            let (x, y) = (q[0] - p[0], q[1] - p[1]);
            let length = (x * x + y * y).sqrt();
            // Wood seen end on shows its face, no wider than its own ring.
            let (x, y) = match length > 1e-9 {
                true => (x / length, y / length),
                false => (1.0, 0.0),
            };
            let [r, s] = radii.map(|r| r * self.scale);
            let corners = [
                [p[0] - y * r, p[1] + x * r],
                [p[0] + y * r, p[1] - x * r],
                [q[0] + y * s, q[1] - x * s],
                [q[0] - y * s, q[1] + x * s],
            ];
            fill(&mut self.views[view].rows, &corners);
        }
    }

    /// Covers every sample before the box round `centre`, whose half `sides`
    /// are given, whose line of sight, a point on it and its direction,
    /// `meets` something.
    pub(super) fn sights(
        &mut self,
        centre: Vec3,
        sides: [Vec3; 3],
        meets: impl Fn(Vec3, Vec3) -> bool,
    ) {
        let half = self.side as f64 / 2.0;
        for view in 0..self.views.len() {
            let across = self.views[view].across;
            let ends = |at: f64, along: Vec3| {
                let r = sides.map(|s| s.dot(along).abs()).iter().sum::<f64>() * self.scale;
                span(at - r, at + r, self.side)
            };
            let [x, y] = self.seen(view, centre);
            let (Some((x0, x1)), Some((y0, y1))) = (ends(x, across), ends(y, Vec3::Y)) else {
                continue;
            };
            let away = across.cross(Vec3::Y);
            for y in y0..=y1 {
                for x in x0..=x1 {
                    let word = &mut self.views[view].rows[y][x / 64];
                    if *word >> (x % 64) & 1 == 1 {
                        continue;
                    }
                    let metres = |v: usize| (v as f64 + 0.5 - half) / self.scale;
                    let at = self.centre + across * metres(x) + Vec3::Y * metres(y);
                    *word |= u64::from(meets(at, away)) << (x % 64);
                }
            }
        }
    }
}

/// The samples whose centres lie from `a` to `b`, on the grid; none where no
/// centre does.
fn span(a: f64, b: f64, side: usize) -> Option<(usize, usize)> {
    let first = (a - 0.5).ceil().max(0.0);
    let last = (b - 0.5).floor().min(side as f64 - 1.0);
    (first <= last).then_some((first as usize, last as usize))
}

/// The bits of word `w` from sample `x0` to `x1`.
fn bits(w: usize, x0: usize, x1: usize) -> u64 {
    let from = u64::MAX << (x0.max(w * 64) - w * 64);
    from & (u64::MAX >> (63 - (x1.min(w * 64 + 63) - w * 64)))
}

/// Covers the samples whose centres lie in the convex polygon `corners`.
fn fill(rows: &mut [[u64; WORDS]], corners: &[Point]) {
    let side = rows.len();
    let ends = |k: usize| {
        let along = corners.iter().map(|c| c[k]);
        along.fold((f64::MAX, f64::MIN), |(a, b), v| (a.min(v), b.max(v)))
    };
    // Most of a far crown's triangles lie between two samples.
    let (left, right) = ends(0);
    let (low, high) = ends(1);
    let (Some(_), Some((y0, y1))) = (span(left, right, side), span(low, high, side)) else {
        return;
    };
    for (y, row) in rows.iter_mut().enumerate().take(y1 + 1).skip(y0) {
        let at = y as f64 + 0.5;
        let (mut left, mut right) = (f64::MAX, f64::MIN);
        for (i, a) in corners.iter().enumerate() {
            let b = &corners[(i + 1) % corners.len()];
            if (a[1] - at) * (b[1] - at) <= 0.0 && a[1] != b[1] {
                let x = a[0] + (b[0] - a[0]) * (at - a[1]) / (b[1] - a[1]);
                (left, right) = (left.min(x), right.max(x));
            }
        }
        if let Some((x0, x1)) = span(left, right, side) {
            for (w, word) in row.iter_mut().enumerate().take(x1 / 64 + 1).skip(x0 / 64) {
                *word |= bits(w, x0, x1);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_square_covers_its_own_area() {
        let mut cover = Cover::new(Vec3::ZERO, 1.0, 0.25, CLOSE);
        let across = cover.views[0].across;
        let at = |x: f64, y: f64| across * x + Vec3::Y * y;
        let points = [at(-0.5, -0.5), at(0.5, -0.5), at(0.5, 0.5), at(-0.5, 0.5)];
        cover.triangles(&points, &[0, 1, 2, 0, 2, 3]);
        let seen: u32 = cover.views[0]
            .rows
            .iter()
            .flatten()
            .map(|w| w.count_ones())
            .sum();
        let square = (0.5 * SIDE as f64).powi(2);
        assert!((f64::from(seen) / square - 1.0).abs() < 0.02, "{seen}");
        // Asked line by line, the same square covers the same samples.
        let mut asked = Cover::new(Vec3::ZERO, 1.0, 0.25, CLOSE);
        let solid = super::super::solid::Solid::new(&points, &[0, 1, 2, 0, 2, 3]);
        asked.sights(
            Vec3::ZERO,
            [across * 0.8, Vec3::Y * 0.8, Vec3::ZERO],
            |from, to| solid.meets(from, to),
        );
        assert!((asked.area() / cover.area() - 1.0).abs() < 0.01);
    }

    #[test]
    fn thin_wood_counts_for_its_width_on_average() {
        let mut cover = Cover::new(Vec3::ZERO, 1.0, 0.25, CLOSE);
        // 200 strokes a tenth of a sample wide, none crossing another.
        let r = 0.05 * cover.spacing();
        for k in 0..200 {
            let y = -0.9 + 1.8 * (f64::from(k) + 0.37) / 200.0;
            cover.stroke(
                Vec3::new(0.0, y, 0.0),
                Vec3::new(0.0, y + 0.004, 0.0),
                [r, r],
            );
        }
        let expected = 200.0 * 0.004 * 0.1 * SIDE as f64 / 2.0 * 4.0;
        assert!(cover.area() < 8.0 * expected.max(1.0), "{}", cover.area());
    }
}
