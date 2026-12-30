//! How much of the view a tree covers: its outline sampled on a square grid
//! from four sides, for the width the coarser steps are solved to. A sample
//! is covered or not, so a needle far thinner than a sample still counts for
//! its own area on average, as it does in a picture. Wood is drawn before
//! leaves, and a sample knows whether one hides it.
use super::{
    raster::{bits, each, fill, nearest, nearness, span, Point},
    solid::Solid,
};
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

/// How far a leaning view leans, in radians: an edge then crosses two samples
/// in each band, and a crown still stands within the view.
const LEAN: f64 = 0.1;

/// The heights at which a crown's cover is told apart.
pub(super) const BANDS: usize = 10;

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

/// One view's samples, a row of bits after another.
#[derive(Clone)]
struct View {
    /// The way its samples and its rows run.
    across: Vec3,
    up: Vec3,
    rows: Vec<[u64; WORDS]>,
    /// Those of the rows asked at which wood is seen, no leaf before it.
    bare: Vec<[u64; WORDS]>,
    /// How near the nearest and the farthest leaf at each sample is, in metres,
    /// and where one shades the other or wood is; empty unless asked for.
    ends: Vec<[f32; 2]>,
    apart: Vec<[u64; WORDS]>,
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
    /// `turn` of the way to the second. Leaves of no size at one place have no
    /// reach; their view is a micrometre wide.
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
                    ends: Vec::new(),
                    apart: Vec::new(),
                    near: vec![f32::MIN; asked.div_ceil(ASKED) * look.side],
                }
            })
            .collect();
        Self {
            views,
            centre,
            scale: look.side as f64 / (2.0 * reach.max(1e-6)),
            look,
        }
    }

    /// Each view leaning a little to one side. The edge of a slim upright crown
    /// is a line along the rows' own way: it would fall the same in every row,
    /// so that a crown two samples wide counted as two or as three.
    pub(super) fn leaning(mut self) -> Self {
        let (sin, cos) = LEAN.sin_cos_fixed();
        for v in &mut self.views {
            let (across, up) = (v.across, v.up);
            v.across = across * cos + up * sin;
            v.up = up * cos - across * sin;
        }
        self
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

    /// The same views, of wood alone so far, which from here on tell `lone` too.
    pub(super) fn deep(mut self) -> Self {
        for v in &mut self.views {
            v.apart = v.rows.clone();
            v.ends = vec![[f32::MAX, f32::MIN]; v.rows.len() * v.rows.len()];
        }
        self
    }

    /// Of the samples at which a leaf is seen, the share with nothing on their
    /// line to shade it: what a sun right across the tree reaches of what an
    /// eye sees.
    pub(super) fn lone(&self) -> f64 {
        let apart: f64 = self.views.iter().map(|v| count(&v.apart)).sum();
        let leaves = self.area() - ASKED as f64 * self.bare();
        (self.area() - apart) / leaves.max(1.0)
    }

    /// The samples covered over all the sides.
    #[cfg_attr(target_arch = "wasm32", inline(never))]
    pub(super) fn area(&self) -> f64 {
        self.views.iter().map(|v| count(&v.rows)).sum()
    }

    /// The samples covered in each of the bands across the views, the lowest
    /// first.
    pub(super) fn bands(&self) -> [f64; BANDS] {
        let rows = self.look.side.div_ceil(BANDS);
        let mut bands = [0.0; BANDS];
        for view in &self.views {
            for (band, rows) in bands.iter_mut().zip(view.rows.chunks(rows)) {
                *band += count(rows);
            }
        }
        bands
    }

    /// How high `p` stands in the views, in bands from the middle of the lowest.
    pub(super) fn band(&self, p: Vec3) -> f64 {
        let row = (p - self.centre).y * self.scale + self.look.side as f64 / 2.0;
        row / self.look.side.div_ceil(BANDS) as f64 - 0.5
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
                self.views[view].leaf(&corners, holds, self.scale);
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
    /// are given, whose line of sight meets `solid`, which lies where `point`
    /// puts a place in the view and `turn` a direction of it.
    pub(super) fn sights(
        &mut self,
        centre: Vec3,
        sides: [Vec3; 3],
        solid: &Solid,
        turn: &dyn Fn(Vec3) -> Vec3,
        point: &dyn Fn(Vec3) -> Vec3,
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
            let to = turn(eye);
            let meets = |at, ends: &mut dyn FnMut(f64) -> bool| solid.meets(point(at), to, ends);
            let v = &mut self.views[view];
            let metres = |v: usize| (v as f64 + 0.5 - half) / self.scale;
            let words = (y0..=y1).flat_map(|y| (x0 / 64..=x1 / 64).map(move |w| (y, w)));
            for (y, w) in words {
                let (seen, bare) = (v.rows[y][w], v.bare.get(y).map_or(0, |row| row[w]));
                let apart = v.apart.get(y).map_or(u64::MAX, |row| row[w]);
                // Those not covered yet, those of wood a leaf may hide, and those
                // where one leaf may shade another.
                for x in each(w, bits(w, x0, x1) & (!seen | bare | !apart)) {
                    let bit = 1 << (x % 64);
                    let at = self.centre + across * metres(x) + up * metres(y);
                    if apart & bit == 0 {
                        // A shoot is thinner than the bias, so none of its own
                        // needles shades it.
                        let mut nearest = f64::MIN;
                        meets(at, &mut |near| {
                            nearest = nearest.max(near);
                            false
                        });
                        if nearest > f64::MIN {
                            v.rows[y][w] |= bit;
                            let far = part(&mut v.ends[y * side + x], nearest as f32);
                            v.apart[y][w] |= u64::from(far) << (x % 64);
                        }
                        continue;
                    }
                    // How near the wood is, where it is seen.
                    let wood = (bare & bit != 0).then(|| f64::from(v.near[y / ASKED * side + x]));
                    let wood = wood.filter(|&wood| nearest > wood);
                    if seen & bit != 0 && wood.is_none() {
                        continue;
                    }
                    let past = wood.map_or(f64::NEG_INFINITY, |wood| wood / self.scale);
                    if meets(at, &mut |near| near > past) {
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

/// The bias taken for a game's shadow map, in metres along a leaf's normal. The
/// map cannot tell that one leaf shades another closer than that, so the tree a
/// step is held beside shows no such shade either.
const SHADOW_BIAS: f32 = 0.05;

/// Widens `ends` to a leaf this `near`, and says whether one end then shades the
/// other: leaves face every way, so of the bias half lies toward the sun.
fn part(ends: &mut [f32; 2], near: f32) -> bool {
    *ends = [ends[0].min(near), ends[1].max(near)];
    ends[1] - ends[0] > 0.5 * SHADOW_BIAS
}

impl View {
    fn wood(&mut self, corners: &[Point]) {
        let (near, side) = (nearness(corners), self.rows.len());
        fill(corners, side, |y, w, bits| {
            self.rows[y][w] |= bits;
            if let Some(row) = self.apart.get_mut(y) {
                row[w] |= bits;
            }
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
    fn leaf(
        &mut self,
        corners: &[Point],
        holds: Option<impl Fn(usize, usize) -> bool>,
        scale: f64,
    ) {
        let (near, side) = (nearness(corners), self.rows.len());
        fill(corners, side, |y, w, bits| {
            let bits = holds.as_ref().map_or(bits, |holds| {
                let held = each(w, bits).filter(|&x| holds(x, y));
                held.fold(0, |held, x| held | 1 << (x % 64))
            });
            self.rows[y][w] |= bits;
            if let Some(row) = self.apart.get_mut(y) {
                for x in each(w, bits & !row[w]) {
                    let near = near(x, y) / scale as f32;
                    row[w] |= u64::from(part(&mut self.ends[y * side + x], near)) << (x % 64);
                }
            }
            let bare = self.bare.get(y).map_or(0, |row| row[w]);
            for x in each(w, bits & bare) {
                if near(x, y) > self.near[y / ASKED * side + x] {
                    self.bare[y][w] &= !(1 << (x % 64));
                }
            }
        });
    }
}

#[cfg_attr(target_arch = "wasm32", inline(never))]
fn count(rows: &[[u64; WORDS]]) -> f64 {
    let ones = rows.iter().flatten().map(|w| u64::from(w.count_ones()));
    ones.sum::<u64>() as f64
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
        let solid = Solid::new(&points, &[0, 1, 2, 0, 2, 3], None);
        asked.sights(
            Vec3::ZERO,
            [across * 0.8, Vec3::Y * 0.8, Vec3::ZERO],
            &solid,
            &|to| to,
            &|at| at,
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
