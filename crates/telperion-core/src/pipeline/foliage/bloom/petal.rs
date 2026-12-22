//! The petal seen from close by: the blade every farther level is cut from,
//! resampled on its own curves. The cup is a smooth section instead of two
//! flat halves with a fold between them, the margin turns in short chords
//! and the end is the notch's own curve. It stands in the flower's finest
//! level alone; the coarser ones keep the blade's triangles.
use super::super::{
    element::ElementParams,
    levels::distance_to_triangle,
    outline::{carrier, half_width},
    Element,
};
use crate::math::Vec3;

/// The steps from a petal's base to its end, and across it.
const ALONG: usize = 8;
const ACROSS: usize = 10;
/// Where a notched petal's shoulders stand, as a share of its half width.
const CREST: f64 = 0.48;

pub(super) struct Petal {
    pub positions: Vec<Vec3>,
    pub coords: Vec<f32>,
    pub indices: Vec<u32>,
}

fn across(c: usize) -> f64 {
    2. * c as f64 / ACROSS as f64 - 1.
}

/// The end of the petal at `u` of its half width, as a share of its length:
/// the blade's own outline where it has no notch, two rounded shoulders
/// about the cleft where it has. The last full row stands at `from`.
fn end(p: &ElementParams, notch: f64, from: f64, u: f64) -> f64 {
    let round = (notch * 20.).min(1.);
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
    let shoulders = if u < CREST {
        1. - notch * (1. - u / CREST).powi(2)
    } else {
        1. - (1. - from) * ((u - CREST) / (1. - CREST)).powi(2)
    };
    lo + round * (shoulders - lo)
}

/// The petal of `p` with its base at the origin.
pub(super) fn close(p: &ElementParams, notch: f64) -> Petal {
    let from = (1. - 1. / f64::from(p.axial_segments)) * (1. - notch);
    let mut out = Petal {
        positions: vec![Vec3::ZERO],
        coords: vec![0., 0.],
        indices: Vec::with_capacity(6 * ACROSS * ALONG),
    };
    let ends: Vec<f64> = (0..=ACROSS)
        .map(|c| end(p, notch, from, across(c).abs()))
        .collect();
    for row in 1..=ALONG {
        let v = row as f64 / ALONG as f64;
        let half = half_width(p, v * from, carrier(p));
        for (c, end) in ends.iter().enumerate() {
            let (u, t) = (across(c), v * end);
            out.positions.push(Vec3::new(
                u * half,
                p.connector_length + t * p.length,
                p.cup * half * u * u + p.curl * p.length * t * t,
            ));
            out.coords.extend([t as f32, u as f32]);
        }
    }
    let at = |row: usize, c: usize| (1 + (row - 1) * (ACROSS + 1) + c) as u32;
    for c in 0..ACROSS {
        out.indices.extend([0, at(1, c + 1), at(1, c)]);
        for row in 1..ALONG {
            let (a, b) = (at(row, c), at(row, c + 1));
            let (d, e) = (at(row + 1, c), at(row + 1, c + 1));
            out.indices.extend([a, b, e, a, e, d]);
        }
    }
    out
}

impl Petal {
    /// The farthest one of its points stands off the blade's own triangles.
    pub fn off(&self, blade: &Element) -> f64 {
        let near = |v: &Vec3| {
            let triangles = blade.indices.as_chunks::<3>().0;
            triangles.iter().fold(f64::INFINITY, |least, t| {
                let [a, b, c] = t.map(|i| blade.positions[i as usize]);
                least.min(distance_to_triangle(*v, a, b, c))
            })
        };
        self.positions.iter().map(near).fold(0., f64::max)
    }
}
