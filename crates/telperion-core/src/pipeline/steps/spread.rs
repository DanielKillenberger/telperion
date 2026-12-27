//! Where matter lies: its middle and how far it spreads in each direction.
//! One coarse piece takes the place of a group by taking both.
use crate::math::Vec3;

type Square = [[f64; 3]; 3];

/// Matter by its amount, its middle and its spread about it (a covariance).
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Spread {
    pub(super) amount: f64,
    pub(super) middle: Vec3,
    about: Square,
}

fn parts(v: Vec3) -> [f64; 3] {
    [v.x, v.y, v.z]
}

impl Spread {
    /// Points of equal weight, one part of matter together.
    pub(super) fn of(points: &[Vec3]) -> Self {
        points.iter().fold(Self::default(), |s, &p| {
            s.with(&Self {
                amount: 1.0 / points.len() as f64,
                middle: p,
                about: Square::default(),
            })
        })
    }

    /// This matter and `other` together.
    pub(super) fn with(&self, other: &Self) -> Self {
        let amount = self.amount + other.amount;
        if amount <= 0.0 {
            return *self;
        }
        let share = other.amount / amount;
        let apart = parts(other.middle - self.middle);
        let mut about = Square::default();
        for (r, row) in about.iter_mut().enumerate() {
            for (c, cell) in row.iter_mut().enumerate() {
                *cell = self.about[r][c] * (1.0 - share)
                    + other.about[r][c] * share
                    + apart[r] * apart[c] * share * (1.0 - share);
            }
        }
        Self {
            amount,
            middle: self.middle.lerp(other.middle, share),
            about,
        }
    }

    /// This matter carried by a column-major affine transform.
    pub(super) fn carried(&self, m: &[f32; 16]) -> Self {
        let at = |r: usize, c: usize| f64::from(m[4 * c + r]);
        let mut half = Square::default();
        let mut about = Square::default();
        for r in 0..3 {
            for c in 0..3 {
                half[r][c] = (0..3).map(|k| at(r, k) * self.about[k][c]).sum();
            }
        }
        for r in 0..3 {
            for c in 0..3 {
                about[r][c] = (0..3).map(|k| half[r][k] * at(c, k)).sum();
            }
        }
        Self {
            amount: self.amount,
            middle: crate::foliage::transform_point(m, self.middle),
            about,
        }
    }

    /// How far it spreads along the unit direction `d`, as a standard
    /// deviation.
    pub(super) fn along(&self, d: Vec3) -> f64 {
        let d = parts(d);
        let row = |r: usize| (0..3).map(|c| self.about[r][c] * d[c]).sum::<f64>();
        (0..3).map(|r| d[r] * row(r)).sum::<f64>().max(0.0).sqrt()
    }

    /// The three directions it spreads in, widest first and right-handed, and
    /// how far along each, as a standard deviation. The first two are turned
    /// to lie with `along` and `facing`.
    pub(super) fn axes(&self, along: Vec3, facing: Vec3) -> ([Vec3; 3], [f64; 3]) {
        let (values, vectors) = principal(self.about);
        let mut order = [0, 1, 2];
        // Once for each piece of a crown: three places need no list of their own.
        for (a, b) in [(0, 1), (1, 2), (0, 1)] {
            if values[order[a]].total_cmp(&values[order[b]]).is_lt() {
                order.swap(a, b);
            }
        }
        let turned = |v: Vec3, to: Vec3| if v.dot(to) < 0.0 { -v } else { v };
        let first = turned(vectors[order[0]], along);
        let third = turned(vectors[order[2]], facing);
        let axes = [first, third.cross(first), third];
        (axes, order.map(|k| values[k].max(0.0).sqrt()))
    }
}

/// A symmetric matrix's own directions and the value along each, by turning
/// out one off-diagonal cell after another.
fn principal(mut a: Square) -> ([f64; 3], [Vec3; 3]) {
    let mut v = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    // Each round leaves far less off the diagonal than the last; eight reach
    // the end of f64 from any start.
    for (p, q) in [(0, 1), (0, 2), (1, 2)].into_iter().cycle().take(24) {
        if a[p][q].abs() <= f64::EPSILON * (a[p][p].abs() + a[q][q].abs()) {
            continue;
        }
        let lean = (a[q][q] - a[p][p]) / (2.0 * a[p][q]);
        let t = lean.signum() / (lean.abs() + (lean * lean + 1.0).sqrt());
        let c = (t * t + 1.0).sqrt().recip();
        let s = t * c;
        for row in &mut a {
            (row[p], row[q]) = (c * row[p] - s * row[q], s * row[p] + c * row[q]);
        }
        for k in 0..3 {
            (a[p][k], a[q][k]) = (c * a[p][k] - s * a[q][k], s * a[p][k] + c * a[q][k]);
        }
        for row in &mut v {
            (row[p], row[q]) = (c * row[p] - s * row[q], s * row[p] + c * row[q]);
        }
    }
    let axis = |k: usize| Vec3::new(v[0][k], v[1][k], v[2][k]);
    ([a[0][0], a[1][1], a[2][2]], [axis(0), axis(1), axis(2)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_flat_cloud_gives_back_its_directions() {
        let (x, z) = (Vec3::new(0.6, 0.8, 0.0), Vec3::Z);
        let y = z.cross(x);
        let points: Vec<Vec3> = [(-3.0, -1.0), (-3.0, 1.0), (3.0, -1.0), (3.0, 1.0)]
            .map(|(a, b)| x * a + y * b + Vec3::new(5.0, 6.0, 7.0))
            .to_vec();
        let s = Spread::of(&points);
        assert!((s.middle - Vec3::new(5.0, 6.0, 7.0)).length() < 1e-12);
        let (axes, reach) = s.axes(x, z);
        assert!((axes[0] - x).length() < 1e-9 && (axes[2] - z).length() < 1e-9);
        assert!((reach[0] - 3.0).abs() < 1e-9 && (reach[1] - 1.0).abs() < 1e-9);
        assert!(reach[2] < 1e-6);
    }

    #[test]
    fn matter_joins_the_same_in_any_order() {
        let points: Vec<Vec3> = (0..9)
            .map(|i| Vec3::new(f64::from(i % 3), f64::from(i / 3) * 2.0, f64::from(i * i)))
            .collect();
        let whole = Spread::of(&points);
        let part = |r: std::ops::Range<usize>| {
            let mut s = Spread::of(&points[r.clone()]);
            s.amount = r.len() as f64 / 9.0;
            s
        };
        let joined = part(6..9).with(&part(0..6));
        assert!((joined.middle - whole.middle).length() < 1e-9);
        for r in 0..3 {
            for c in 0..3 {
                assert!((joined.about[r][c] - whole.about[r][c]).abs() < 1e-9);
            }
        }
    }
}
