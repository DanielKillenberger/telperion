//! A petal: the leaf blade its rows describe, laid as one curved sheet. The
//! cup is a smooth section, the margin turns in short chords and the notch is
//! cut into the middle of a rounded end. Every level is the same sheet with columns and rows
//! left out, so they share its corners, and a level's deviation is the
//! farthest a corner it leaves out stands off its triangles.
use super::super::{
    element::ElementParams,
    levels::distance_to_triangle,
    outline::{carrier, half_width},
};
use super::{stalk::Round, Cut};
use crate::math::Vec3;

/// The steps from a petal's base to its end, and across it.
const ALONG: usize = 8;
const ACROSS: usize = 8;
/// How far along the petal its sides reach before its end begins.
const SIDE: f64 = 5. / 6.;
/// The half width of the notch, as a share of the petal's own at the end of
/// its sides: a column of the sheet, so its corner is kept.
const CLEFT: f64 = 2. / ACROSS as f64;
/// What each level keeps of the sheet, coarsest first: one column in how
/// many, one row in how many, how round its stalk is and how many times the
/// fruit's skin is halved.
const LEVELS: [(usize, usize, Round, usize); 4] = [
    (2, 8, Round::Bare, 2),
    (2, 4, Round::Cup, 1),
    (1, 2, Round::Whole, 0),
    (1, 1, Round::Whole, 0),
];

pub(super) struct Petal {
    pub positions: Vec<Vec3>,
    pub coords: Vec<f32>,
    /// Coarsest first, the last the whole sheet at deviation zero.
    pub levels: Vec<Cut>,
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
    let levels = LEVELS.map(|(columns, rows, stalk, halved)| {
        let petals = triangles(columns, rows);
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

/// The triangles of the sheet that keeps one column in `columns` and one row
/// in `rows`, fanned from its base to the first row.
fn triangles(columns: usize, rows: usize) -> Vec<u32> {
    let at = |row: usize, column: usize| (1 + (row - 1) * (ACROSS + 1) + column) as u32;
    let mut out = Vec::new();
    for left in (0..ACROSS).step_by(columns) {
        let right = left + columns;
        out.extend([0, at(rows, right), at(rows, left)]);
        for row in (rows..ALONG).step_by(rows) {
            let (a, b) = (at(row, left), at(row, right));
            let (d, e) = (at(row + rows, left), at(row + rows, right));
            out.extend([a, b, e, a, e, d]);
        }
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
