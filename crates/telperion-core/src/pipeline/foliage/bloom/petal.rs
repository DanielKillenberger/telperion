//! A petal: the leaf blade its rows describe, laid as one curved sheet. The
//! cup is a smooth section, the margin turns in short chords and the notch is
//! cut into the middle of a rounded end. Every level is the same sheet with
//! columns and rows left out, so they share its corners, and a level's
//! deviation is the farthest a corner it leaves out stands off its triangles.
use super::super::{
    element::ElementParams,
    levels::distance_to_triangle,
    outline::{carrier, half_width},
};
use super::{stalk::Round, Cut, Element};
use crate::math::{Transcendental, Vec3};

/// The steps from a petal's base to its end, and across it.
const ALONG: usize = 8;
const ACROSS: usize = 8;
/// How far along the petal its sides reach before its end begins.
const SIDE: f64 = 5. / 6.;
/// The half width of the notch, as a share of the petal's own at the end of
/// its sides: a column of the sheet, so its corner is kept.
const CLEFT: f64 = 2. / ACROSS as f64;
/// The rows a level keeps, from the base to the end, and each one's columns.
pub(super) type Rows = &'static [(usize, &'static [usize])];

const EVERY: &[usize] = &[0, 1, 2, 3, 4, 5, 6, 7, ACROSS];
/// Each level, coarsest first: the corners it keeps, how round its stalk is
/// and how many times the fruit's skin is halved. A row near the base bends
/// least and keeps the fewest columns. The end keeps the notch's floor.
const LEVELS: [(Rows, Round, usize); 6] = [
    (&[(ALONG, &[0, 4, 8])], Round::Far, 3),
    (&[(ALONG, &[0, 3, 4, 5, 8])], Round::Plain, 2),
    (&[(3, &[0, 8]), (ALONG, &[0, 2, 4, 6, 8])], Round::Plain, 2),
    (&[(5, &[0, 4, 8]), (ALONG, &[0, 3, 4, 5, 8])], Round::Cup, 1),
    (
        &[
            (4, &[0, 4, 8]),
            (6, &[0, 3, 4, 5, 8]),
            (ALONG, &[0, 1, 3, 4, 5, 7, 8]),
        ],
        Round::Whole,
        0,
    ),
    (
        &[
            (1, EVERY),
            (2, EVERY),
            (3, EVERY),
            (4, EVERY),
            (5, EVERY),
            (6, EVERY),
            (7, EVERY),
            (ALONG, EVERY),
        ],
        Round::Whole,
        0,
    ),
];

/// What a cone's scale keeps near by: it bends across its middle and lies
/// round the cone from there on, and its end is round.
pub(super) const SCALE: Rows = &[(4, &[0, 2, 6, 8]), (7, HALF), (ALONG, EVERY)];
const HALF: &[usize] = &[0, 2, 4, 6, 8];

pub(super) struct Petal {
    pub positions: Vec<Vec3>,
    pub coords: Vec<f32>,
    /// Coarsest first, the last the whole sheet at deviation zero.
    pub levels: Vec<Cut>,
}

impl Petal {
    /// Stands the petal in a flower: `turn` about its axis, `open` degrees off
    /// it, `size` times as large and `wide` times as wide for that. Returns
    /// its first corner. One copy on wasm, for the package's size.
    #[cfg_attr(target_arch = "wasm32", inline(never))]
    pub fn lay(&self, e: &mut Element, turn: f64, open: f64, (wide, size): (f64, f64)) -> u32 {
        let (s, c) = open.to_radians().sin_cos_fixed();
        let (sin, cos) = turn.sin_cos_fixed();
        let radial = Vec3::new(cos, 0.0, sin);
        let along = Vec3::Y * c + radial * s;
        let face = Vec3::Y * s - radial * c;
        let side = along.cross(face);
        let first = e.positions.len() as u32;
        e.positions.extend(self.positions.iter().map(|v| {
            let at = (side * (v.x * wide) + along * v.y + face * v.z) * size;
            Vec3::new(at.x as f32 as f64, at.y as f32 as f64, at.z as f32 as f64)
        }));
        // Petals use radial distance on both sides of their axis.
        e.coords.extend(self.coords.iter().map(|x| x.abs()));
        first
    }
}

/// The end of the petal at `u` of its half width, as a share of its length:
/// the blade's own outline, with the notch cut into its middle.
fn end(p: &ElementParams, notch: f64, u: f64) -> f64 {
    let from = SIDE * (1. - notch);
    let half = |t: f64| half_width(p, t, carrier(p));
    let wanted = u * half(from);
    let (mut lo, mut hi) = (from, 1.);
    for _ in 0..30 {
        let mid = 0.5 * (lo + hi);
        if half(mid) > wanted {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    lo - notch * (1. - u / CLEFT).max(0.)
}

/// The point of the petal of `p` that stands `v` of the way from its base to
/// its end and `u` of its half width off its axis, the base at the origin,
/// and the share of the petal's length it stands at.
pub(super) fn point(p: &ElementParams, notch: f64, v: f64, u: f64) -> (Vec3, f64) {
    let half = half_width(p, v * SIDE * (1. - notch), carrier(p));
    let t = v * end(p, notch, u.abs());
    let at = Vec3::new(
        u * half,
        p.connector_length + t * p.length,
        p.cup * half * u * u + p.curl * p.length * t * t,
    );
    (at, t)
}

/// The petal of `p`.
pub(super) fn sheet(p: &ElementParams, notch: f64) -> Petal {
    let (mut positions, mut coords) = (vec![Vec3::ZERO], vec![0., 0.]);
    for row in 1..=ALONG {
        for column in 0..=ACROSS {
            let u = 2. * column as f64 / ACROSS as f64 - 1.;
            let (at, t) = point(p, notch, row as f64 / ALONG as f64, u);
            positions.push(at);
            coords.extend([t as f32, u as f32]);
        }
    }
    let levels = LEVELS.map(|(rows, stalk, halved)| {
        let petals = triangles(rows);
        Cut {
            deviation: off(&positions, &petals),
            petals,
            stalk,
            halved,
        }
    });
    Petal {
        positions,
        coords,
        levels: levels.into(),
    }
}

/// The triangles between the base and each of `rows` in turn. Two rows are
/// stitched from one side to the other, always across the edge whose middle
/// comes first, so they need not keep the same columns.
pub(super) fn triangles(rows: Rows) -> Vec<u32> {
    let mut out = Vec::new();
    let mut below = vec![(0, 0)];
    for (row, columns) in rows {
        let first = 1 + (row - 1) * (ACROSS + 1);
        let corner = |c: &usize| (*c, (first + c) as u32);
        let above: Vec<_> = columns.iter().map(corner).collect();
        let middle = |row: &[(usize, u32)]| match row {
            [a, b, ..] => a.0 + b.0,
            _ => usize::MAX,
        };
        let (mut low, mut high) = (&below[..], &above[..]);
        while low.len() + high.len() > 2 {
            if middle(high) <= middle(low) {
                out.extend([low[0].1, high[1].1, high[0].1]);
                high = &high[1..];
            } else {
                out.extend([low[0].1, low[1].1, high[0].1]);
                low = &low[1..];
            }
        }
        below = above;
    }
    out
}

/// The farthest one of `positions` stands off `triangles`.
fn off(positions: &[Vec3], triangles: &[u32]) -> f64 {
    let least = |v: &Vec3| {
        let each = triangles.as_chunks::<3>().0.iter();
        each.fold(f64::INFINITY, |least, t| {
            let [a, b, c] = t.map(|i| positions[i as usize]);
            least.min(distance_to_triangle(*v, a, b, c))
        })
    };
    positions.iter().map(least).fold(0., f64::max)
}
