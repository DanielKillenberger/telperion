//! How much of the view a tree covers: its outline sampled on a square grid
//! from four sides, for the width the coarser steps are solved to. A sample
//! is covered or not, so a needle far thinner than a sample still counts for
//! its own area on average, as it does in a picture. Wood is drawn before
//! leaves, and a sample knows whether one hides it.
use crate::{
    math::{Transcendental, Vec3},
    pipeline::foliage::margin::{between, Cutout},
};

/// Samples a side of each view. A crown covers tens of thousands of them, so
/// its area is known to well under a percent.
const SIDE: usize = 384;
const WORDS: usize = SIDE / 64;
/// Every so many rows ask whether a leaf hides the wood: a share needs fewer
/// samples than an area, and each has every leaf before it to ask.
const ASKED: usize = 4;
/// Sides the tree is seen from. The opposite four have the same outline.
const VIEWS: usize = 4;

/// How finely a tree is looked at.
#[derive(Clone, Copy)]
pub(super) struct Look {
    /// Samples a side, `SIDE` at most.
    side: usize,
    views: usize,
    /// Whether it tells the wood that no leaf hides.
    bare: bool,
}

pub(super) const CLOSE: Look = Look {
    side: SIDE,
    views: VIEWS,
    bare: true,
};
/// As finely, for wood that no leaf stands before.
pub(super) const OPEN: Look = Look {
    bare: false,
    ..CLOSE
};
/// An eighth of the samples, whose area strays from the close look's by about
/// a percent.
pub(super) const QUICK: Look = Look {
    side: SIDE / 2,
    views: VIEWS / 2,
    bare: false,
};
/// A quarter of those, for a crown whose next year soon takes its place.
pub(super) const PASSING: Look = Look {
    side: SIDE / 4,
    ..QUICK
};

/// A place in a view, and how near to the eye it is, all in samples.
type Point = [f64; 3];

/// One view's samples, a row of bits after another.
#[derive(Clone)]
struct View {
    /// The way its samples and its rows run.
    across: Vec3,
    up: Vec3,
    rows: Vec<[u64; WORDS]>,
    /// Those of the rows asked at which wood is seen, no leaf before it.
    bare: Vec<[u64; WORDS]>,
    /// How near the wood of each sample of those rows is.
    near: Vec<f32>,
}

/// The samples a tree covers from each side.
#[derive(Clone)]
pub(super) struct Cover {
    views: Vec<View>,
    centre: Vec3,
    /// Samples a metre.
    scale: f64,
    look: Look,
}

impl Cover {
    /// Empty views that hold every point within `reach` of the vertical axis
    /// through `centre` and as far above and below it, the first of them
    /// `turn` of the way to the second.
    pub(super) fn new(centre: Vec3, reach: f64, turn: f64, look: Look) -> Self {
        let asked = if look.bare { look.side } else { 0 };
        let views = (0..look.views)
            .map(|k| {
                let turn = std::f64::consts::PI * (k as f64 + turn) / look.views as f64;
                View {
                    across: Vec3::new(turn.cos_fixed(), 0.0, turn.sin_fixed()),
                    up: Vec3::Y,
                    rows: vec![[0; WORDS]; look.side],
                    bare: vec![[0; WORDS]; asked],
                    near: vec![f32::MIN; asked.div_ceil(ASKED) * look.side],
                }
            })
            .collect();
        Self {
            views,
            centre,
            scale: look.side as f64 / (2.0 * reach),
            look,
        }
    }

    /// The same views, empty, from other sides.
    #[cfg(test)]
    pub(super) fn turned(&self, turn: f64) -> Self {
        let reach = self.look.side as f64 / (2.0 * self.scale);
        Self::new(self.centre, reach, turn, self.look)
    }

    /// The same views, empty, with half as many samples a side.
    pub(super) fn halved(&self) -> Self {
        let reach = self.look.side as f64 / (2.0 * self.scale);
        let look = Look {
            side: self.look.side / 2,
            ..self.look
        };
        Self::new(self.centre, reach, 0.25, look)
    }

    /// The same views, empty, as they are for a quick look.
    pub(super) fn quick(&self) -> Self {
        let reach = self.look.side as f64 / (2.0 * self.scale);
        Self::new(self.centre, reach, 0.25, QUICK)
    }

    /// One empty view that holds as much from straight above.
    pub(super) fn above(&self, look: Look) -> Self {
        let reach = self.look.side as f64 / (2.0 * self.scale);
        let look = Look {
            views: 1,
            bare: false,
            ..look
        };
        let mut out = Self::new(self.centre, reach, 0.25, look);
        for v in &mut out.views {
            v.up = v.across.cross(Vec3::Y);
        }
        out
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
        let (p, half) = ((p - self.centre) * self.scale, self.look.side as f64 / 2.0);
        let View { across, up, .. } = self.views[view];
        [
            p.dot(across) + half,
            p.dot(up) + half,
            p.dot(across.cross(up)),
        ]
    }

    /// Covers the leaves whose triangles are `indices` over `points`, each
    /// inside its outline alone.
    pub(super) fn triangles(&mut self, points: &[Vec3], indices: &[u32], cut: Option<Cutout>) {
        let mut seen = Vec::with_capacity(points.len());
        for view in 0..self.views.len() {
            seen.clear();
            seen.extend(points.iter().map(|&p| self.seen(view, p)));
            for t in indices.as_chunks::<3>().0 {
                let corners = t.map(|i| seen[i as usize]);
                let holds = cut.map(|(cut, on)| {
                    let on = t.map(|i| on[i as usize]);
                    move |x, y| cut.holds(between(&on, nearest(&corners, x, y)))
                });
                self.views[view].leaf(&corners, holds);
            }
        }
    }

    /// Covers the wood whose triangles are `indices` over `points`.
    #[cfg(test)]
    pub(super) fn wood(&mut self, points: &[Vec3], indices: &[u32]) {
        for view in 0..self.views.len() {
            for t in indices.as_chunks::<3>().0 {
                let corners = t.map(|i| self.seen(view, points[i as usize]));
                self.views[view].wood(&corners);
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
                [p[0] - y * r, p[1] + x * r, p[2] + r],
                [p[0] + y * r, p[1] - x * r, p[2] + r],
                [q[0] + y * s, q[1] - x * s, q[2] + s],
                [q[0] - y * s, q[1] + x * s, q[2] + s],
            ];
            self.views[view].wood(&corners);
        }
    }

    /// Covers every sample before the box round `centre`, whose half `sides`
    /// are given, whose line of sight meets a leaf: what `toward` gives for the
    /// direction to the eye is asked with a point on the line and how far along
    /// it the leaf must lie to be seen.
    pub(super) fn sights<M: Fn(Vec3, f64) -> bool>(
        &mut self,
        centre: Vec3,
        sides: [Vec3; 3],
        toward: impl Fn(Vec3) -> M,
    ) {
        let side = self.look.side;
        let half = side as f64 / 2.0;
        for view in 0..self.views.len() {
            let View { across, up, .. } = self.views[view];
            let eye = across.cross(up);
            let reach =
                |along: Vec3| sides.map(|s| s.dot(along).abs()).iter().sum::<f64>() * self.scale;
            let ends = |at: f64, r: f64| span(at - r, at + r, side);
            let [x, y, near] = self.seen(view, centre);
            let (Some((x0, x1)), Some((y0, y1))) = (ends(x, reach(across)), ends(y, reach(up)))
            else {
                continue;
            };
            let nearest = near + reach(eye);
            let meets = toward(eye);
            let v = &mut self.views[view];
            let metres = |v: usize| (v as f64 + 0.5 - half) / self.scale;
            let words = (y0..=y1).flat_map(|y| (x0 / 64..=x1 / 64).map(move |w| (y, w)));
            for (y, w) in words {
                let (seen, bare) = (v.rows[y][w], v.bare.get(y).map_or(0, |row| row[w]));
                // Those not covered yet, and those of wood a leaf may hide.
                for x in each(w, bits(w, x0, x1) & (!seen | bare)) {
                    let bit = 1 << (x % 64);
                    // How near the wood is, where it is seen.
                    let wood = (bare & bit != 0).then(|| f64::from(v.near[y / ASKED * side + x]));
                    let wood = wood.filter(|&wood| nearest > wood);
                    if seen & bit != 0 && wood.is_none() {
                        continue;
                    }
                    let at = self.centre + across * metres(x) + up * metres(y);
                    let past = wood.map_or(f64::NEG_INFINITY, |wood| wood / self.scale);
                    if meets(at, past) {
                        v.rows[y][w] |= bit;
                        if wood.is_some() {
                            v.bare[y][w] &= !bit;
                        }
                    }
                }
            }
        }
    }
}

impl View {
    fn wood(&mut self, corners: &[Point]) {
        let (near, side) = (nearness(corners), self.rows.len());
        fill(corners, side, |y, w, bits| {
            self.rows[y][w] |= bits;
            if self.bare.is_empty() || y % ASKED != 0 {
                return;
            }
            self.bare[y][w] |= bits;
            for x in each(w, bits) {
                let held = &mut self.near[y / ASKED * side + x];
                *held = held.max(near(x, y));
            }
        });
    }

    /// Covers a leaf's samples, or those of them it `holds`.
    fn leaf(&mut self, corners: &[Point], holds: Option<impl Fn(usize, usize) -> bool>) {
        let (near, side) = (nearness(corners), self.rows.len());
        fill(corners, side, |y, w, bits| {
            let bits = holds.as_ref().map_or(bits, |holds| {
                let held = each(w, bits).filter(|&x| holds(x, y));
                held.fold(0, |held, x| held | 1 << (x % 64))
            });
            self.rows[y][w] |= bits;
            let bare = self.bare.get(y).map_or(0, |row| row[w]);
            for x in each(w, bits & bare) {
                if near(x, y) > self.near[y / ASKED * side + x] {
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

/// How near a sample is to each corner of the triangle it lies in, one in all.
fn nearest([a, b, c]: &[Point; 3], x: usize, y: usize) -> [f64; 3] {
    let to = |p: &Point| [p[0] - (x as f64 + 0.5), p[1] - (y as f64 + 0.5)];
    let [a, b, c] = [a, b, c].map(to);
    let across = |a: [f64; 2], b: [f64; 2]| a[0] * b[1] - a[1] * b[0];
    let near = [across(b, c), across(c, a), across(a, b)];
    near.map(|n| n / near.iter().sum::<f64>())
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

/// Calls `cover` with each row, word and bits of it whose samples' centres, of
/// `side` a side, lie in the convex polygon `corners`.
fn fill(corners: &[Point], side: usize, mut cover: impl FnMut(usize, usize, u64)) {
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
        if let Some((x0, x1)) = span(left, right, side) {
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
        let mut cover = Cover::new(Vec3::ZERO, 1.0, 0.25, CLOSE);
        let across = cover.views[0].across;
        let at = |x: f64, y: f64| across * x + Vec3::Y * y;
        let points = [at(-0.5, -0.5), at(0.5, -0.5), at(0.5, 0.5), at(-0.5, 0.5)];
        cover.triangles(&points, &[0, 1, 2, 0, 2, 3], None);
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
        let solid = super::super::solid::Solid::new(&points, &[0, 1, 2, 0, 2, 3], None);
        asked.sights(
            Vec3::ZERO,
            [across * 0.8, Vec3::Y * 0.8, Vec3::ZERO],
            |to| {
                let solid = &solid;
                move |from, past| solid.meets(from, to, past)
            },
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
