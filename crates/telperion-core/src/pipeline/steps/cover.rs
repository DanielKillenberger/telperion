//! How much of the view a tree covers: its outline sampled on a square grid
//! from four sides, for the width the coarser steps are solved to. A sample
//! is covered or not, so a needle far thinner than a sample still counts for
//! its own area on average, as it does in a picture. Wood is drawn before
//! leaves, and a sample knows whether one hides it.
use crate::math::{Transcendental, Vec3};

/// Samples a side of each view. A crown covers tens of thousands of them, so
/// its area is known to well under a percent.
const SIDE: usize = 384;
const WORDS: usize = SIDE / 64;
/// Every so many rows ask whether a leaf hides the wood: a share needs fewer
/// samples than an area, and each has every leaf before it to ask.
const ASKED: usize = 4;
/// Sides the tree is seen from. The opposite four have the same outline.
const VIEWS: usize = 4;

/// A place in a view, and how near to the eye it is, all in samples.
type Point = [f64; 3];

/// One view's samples, a row of bits after another.
#[derive(Clone)]
struct View {
    across: Vec3,
    rows: Vec<[u64; WORDS]>,
    /// Those of the rows asked at which wood is seen, no leaf before it.
    bare: Vec<[u64; WORDS]>,
    /// How near the wood of each sample is.
    near: Vec<f32>,
}

/// The samples a tree covers from each side.
#[derive(Clone)]
pub(super) struct Cover {
    views: Vec<View>,
    centre: Vec3,
    /// Samples a metre.
    scale: f64,
}

impl Cover {
    /// Empty views that hold every point within `reach` of the vertical axis
    /// through `centre` and as far above and below it, the first of them
    /// `turn` of the way to the second.
    pub(super) fn new(centre: Vec3, reach: f64, turn: f64) -> Self {
        let views = (0..VIEWS)
            .map(|k| {
                let turn = std::f64::consts::PI * (k as f64 + turn) / VIEWS as f64;
                View {
                    across: Vec3::new(turn.cos_fixed(), 0.0, turn.sin_fixed()),
                    rows: vec![[0; WORDS]; SIDE],
                    bare: vec![[0; WORDS]; SIDE],
                    near: vec![f32::MIN; SIDE * SIDE],
                }
            })
            .collect();
        Self {
            views,
            centre,
            scale: SIDE as f64 / (2.0 * reach),
        }
    }

    /// The same views, empty, from other sides.
    #[cfg(test)]
    pub(super) fn turned(&self, turn: f64) -> Self {
        Self::new(self.centre, SIDE as f64 / (2.0 * self.scale), turn)
    }

    /// Metres between two samples.
    #[cfg(test)]
    pub(super) fn spacing(&self) -> f64 {
        self.scale.recip()
    }

    /// The samples covered over all the sides.
    pub(super) fn area(&self) -> f64 {
        self.views.iter().map(|v| count(&v.rows)).sum()
    }

    /// The samples of the rows asked at which wood is seen.
    pub(super) fn bare(&self) -> f64 {
        self.views.iter().map(|v| count(&v.bare)).sum()
    }

    /// For each side, the samples covered and each row's first and last.
    #[cfg(test)]
    pub(super) fn outlines(&self) -> Vec<(f64, Vec<Option<(usize, usize)>>)> {
        let edges = |row: &[u64; WORDS]| {
            let on = |x: &usize| row[x / 64] >> (x % 64) & 1 == 1;
            Some(((0..SIDE).find(on)?, (0..SIDE).rfind(on)?))
        };
        let side = |v: &View| (count(&v.rows), v.rows.iter().map(edges).collect());
        self.views.iter().map(side).collect()
    }

    fn seen(&self, view: usize, p: Vec3) -> Point {
        let (p, half) = ((p - self.centre) * self.scale, SIDE as f64 / 2.0);
        let across = self.views[view].across;
        [
            p.dot(across) + half,
            p.y + half,
            p.dot(across.cross(Vec3::Y)),
        ]
    }

    /// Covers the leaves whose triangles are `indices` over `points`.
    pub(super) fn triangles(&mut self, points: &[Vec3], indices: &[u32]) {
        for view in 0..VIEWS {
            for t in indices.as_chunks::<3>().0 {
                let corners = t.map(|i| self.seen(view, points[i as usize]));
                self.views[view].leaf(&corners);
            }
        }
    }

    /// Covers the wood whose triangles are `indices` over `points`.
    #[cfg(test)]
    pub(super) fn wood(&mut self, points: &[Vec3], indices: &[u32]) {
        for view in 0..VIEWS {
            for t in indices.as_chunks::<3>().0 {
                let corners = t.map(|i| self.seen(view, points[i as usize]));
                self.views[view].wood(&corners);
            }
        }
    }

    /// Covers round wood from `a` to `b`, as wide as it is from every side.
    pub(super) fn stroke(&mut self, a: Vec3, b: Vec3, radii: [f64; 2]) {
        for view in 0..VIEWS {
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
                [p[0] - y * r, p[1] + x * r, p[2] + r],
                [p[0] + y * r, p[1] - x * r, p[2] + r],
                [q[0] + y * s, q[1] - x * s, q[2] + s],
                [q[0] - y * s, q[1] + x * s, q[2] + s],
            ];
            self.views[view].wood(&corners);
        }
    }

    /// Covers every sample within `reach` of `centre` whose line of sight
    /// `meets` a leaf: it is asked with a point on the line, the direction to
    /// the eye and how far along that the leaf must lie to be seen.
    pub(super) fn sights(
        &mut self,
        centre: Vec3,
        reach: f64,
        meets: impl Fn(Vec3, Vec3, f64) -> bool,
    ) {
        let (r, half) = (reach * self.scale, SIDE as f64 / 2.0);
        for view in 0..VIEWS {
            let [x, y, near] = self.seen(view, centre);
            let (Some((x0, x1)), Some((y0, y1))) = (span(x - r, x + r), span(y - r, y + r)) else {
                continue;
            };
            let across = self.views[view].across;
            let eye = across.cross(Vec3::Y);
            for y in y0..=y1 {
                for x in x0..=x1 {
                    let (v, bit) = (&mut self.views[view], 1 << (x % 64));
                    let wood = f64::from(v.near[y * SIDE + x]);
                    let bare = v.bare[y][x / 64] & bit != 0 && near + r > wood;
                    if v.rows[y][x / 64] & bit != 0 && !bare {
                        continue;
                    }
                    let metres = |v: usize| (v as f64 + 0.5 - half) / self.scale;
                    let at = self.centre + across * metres(x) + Vec3::Y * metres(y);
                    let past = if bare {
                        wood / self.scale
                    } else {
                        f64::NEG_INFINITY
                    };
                    if meets(at, eye, past) {
                        v.rows[y][x / 64] |= bit;
                        v.bare[y][x / 64] &= !bit;
                    }
                }
            }
        }
    }
}

impl View {
    fn wood(&mut self, corners: &[Point]) {
        let near = nearness(corners);
        fill(corners, |y, w, bits| {
            self.rows[y][w] |= bits;
            if y % ASKED != 0 {
                return;
            }
            self.bare[y][w] |= bits;
            for x in each(w, bits) {
                let held = &mut self.near[y * SIDE + x];
                *held = held.max(near(x, y));
            }
        });
    }

    fn leaf(&mut self, corners: &[Point]) {
        let near = nearness(corners);
        fill(corners, |y, w, bits| {
            self.rows[y][w] |= bits;
            for x in each(w, bits & self.bare[y][w]) {
                if near(x, y) > self.near[y * SIDE + x] {
                    self.bare[y][w] &= !(1 << (x % 64));
                }
            }
        });
    }
}

fn count(rows: &[[u64; WORDS]]) -> f64 {
    let ones = rows.iter().flatten().map(|w| u64::from(w.count_ones()));
    ones.sum::<u64>() as f64
}

/// The samples of word `w` whose bits are set.
fn each(w: usize, mut bits: u64) -> impl Iterator<Item = usize> {
    std::iter::from_fn(move || {
        let x = (bits != 0).then(|| w * 64 + bits.trailing_zeros() as usize);
        bits &= bits.wrapping_sub(1);
        x
    })
}

/// How near the plane through the first three `corners` is at a sample, and
/// at most as near as the nearest of them.
fn nearness(corners: &[Point]) -> impl Fn(usize, usize) -> f32 {
    let [a, b, c] = [corners[0], corners[1], corners[2]];
    let [p, q] = [b, c].map(|b| [b[0] - a[0], b[1] - a[1], b[2] - a[2]]);
    let area = p[0] * q[1] - p[1] * q[0];
    let slope = match area.abs() > 1e-12 {
        true => [p[2] * q[1] - p[1] * q[2], p[0] * q[2] - p[2] * q[0]].map(|s| s / area),
        false => [0.0; 2],
    };
    let most = a[2].max(b[2]).max(c[2]);
    move |x, y| {
        let off = [x as f64 + 0.5 - a[0], y as f64 + 0.5 - a[1]];
        (a[2] + slope[0] * off[0] + slope[1] * off[1]).min(most) as f32
    }
}

/// The samples whose centres lie from `a` to `b`, on the grid; none where no
/// centre does.
fn span(a: f64, b: f64) -> Option<(usize, usize)> {
    let first = (a - 0.5).ceil().max(0.0);
    let last = (b - 0.5).floor().min(SIDE as f64 - 1.0);
    (first <= last).then_some((first as usize, last as usize))
}

/// The bits of word `w` from sample `x0` to `x1`.
fn bits(w: usize, x0: usize, x1: usize) -> u64 {
    let from = u64::MAX << (x0.max(w * 64) - w * 64);
    from & (u64::MAX >> (63 - (x1.min(w * 64 + 63) - w * 64)))
}

/// Calls `cover` with each row, word and bits of it whose samples' centres lie
/// in the convex polygon `corners`.
fn fill(corners: &[Point], mut cover: impl FnMut(usize, usize, u64)) {
    let edge = |f: fn(f64, f64) -> f64, from| corners.iter().map(|c| c[1]).fold(from, f);
    let Some((y0, y1)) = span(edge(f64::min, f64::MAX), edge(f64::max, f64::MIN)) else {
        return;
    };
    for y in y0..=y1 {
        let at = y as f64 + 0.5;
        let (mut left, mut right) = (f64::MAX, f64::MIN);
        for (i, a) in corners.iter().enumerate() {
            let b = &corners[(i + 1) % corners.len()];
            if (a[1] - at) * (b[1] - at) <= 0.0 && a[1] != b[1] {
                let x = a[0] + (b[0] - a[0]) * (at - a[1]) / (b[1] - a[1]);
                (left, right) = (left.min(x), right.max(x));
            }
        }
        if let Some((x0, x1)) = span(left, right) {
            for w in x0 / 64..=x1 / 64 {
                cover(y, w, bits(w, x0, x1));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_square_covers_its_own_area() {
        let mut cover = Cover::new(Vec3::ZERO, 1.0, 0.25);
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
        let mut asked = Cover::new(Vec3::ZERO, 1.0, 0.25);
        let solid = super::super::solid::Solid::new(&points, &[0, 1, 2, 0, 2, 3]);
        asked.sights(Vec3::ZERO, 0.8, |from, to, past| {
            solid.meets(from, to, past)
        });
        assert!((asked.area() / cover.area() - 1.0).abs() < 0.01);
    }

    #[test]
    fn thin_wood_counts_for_its_width_on_average() {
        let mut cover = Cover::new(Vec3::ZERO, 1.0, 0.25);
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
