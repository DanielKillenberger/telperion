//! The flowers' stalks in the organ element (fn-253): the pedicel each
//! floret stands on and the rachis its inflorescence hangs from, drawn in
//! the organ's one draw. Their shape is not the element's to scale: a
//! stalk runs between ends the floret's transforms never move (its seat on
//! the rachis or the wood, and the floret's base), at a width in metres
//! the floret's size never touches. So every stalk vertex stands within
//! ten `TINY` of the element's origin, on its own section's shape, its rings
//! one apart so that its triangles keep an area and a normal, where no bound,
//! sphere or deviation of the floret reads it; its surface coordinate names
//! it instead: `x` its kind, `y` its ring along the stalk times `SIDES` plus
//! its side. The organ's vertex stage lays it from the instance
//! (`foliage.wgsl`).
//!
//! A floret's pedicel is in each of its levels. The rachis is drawn by its
//! own instance alone, so its levels stand in front of the floret's, at
//! deviations no floret is ever drawn at (`RACHIS_LEVEL`), coarsest first:
//! a ribbon facing the eye over two of the axis's segments, over four and
//! over all eight, then the tube. Selection gives a rachis under three
//! pixels wide the coarsest ribbon whose chords stand under half a pixel
//! off the axis the pedicels are seated on, as every level is chosen by
//! its error, and the tube above. No floret runs the rachis's vertices,
//! nor a rachis the petals'.
//!
//! Every level ends the pedicel in the flower's base: the calyx's tube, `CUP`
//! stalks wide and closed under the petals. It is far darker than they are,
//! so a level without it is too bright. Its rings stand past the stalk's own
//! (`CALYX`), and the vertex stage holds how far back and how wide each is.
use super::super::{BloomParams, Element};
use crate::math::{Transcendental, Vec3};
use std::f64::consts::TAU;

/// The sides of a stalk's section seen from close by. A farther level draws
/// every other one.
pub const SIDES: u32 = 6;
/// The rachis's rings, one at each of the axis's points (`bloom.rs`'s
/// `SEGMENTS` + 1); loaded pedicels also use intermediate rings.
pub const RINGS: u32 = 9;
/// The calyx's rings, named after the stalk's own.
const CALYX: std::ops::Range<u32> = RINGS..RINGS + 6;
/// The calyx's width in stalks' (`stalk.wgsl`'s `pedicel_ring`). A cherry's
/// is 3 mm round on a stalk of 1 mm.
pub const CUP: f64 = 3.0;
/// The surface coordinate's `x` on a pedicel's vertex, a rachis tube's and
/// a rachis ribbon's (two sides, its edges).
pub const PEDICEL: f32 = -1.0;
pub const RACHIS: f32 = -2.0;
pub const RIBBON: f32 = -3.0;
/// The radius and the step between rings a stalk's vertices stand at in the
/// element, in metres.
const TINY: f64 = 1e-6;
/// The coarsest rachis level's deviation, and each finer one's a tenth of
/// the one before: past any a floret's size on screen meets, so selection
/// gives them only the rachis instances it places there.
pub const RACHIS_LEVEL: f64 = 1e30;
/// How far a stalk bent by its fruit stands off two chords, as a share of its
/// length: a quarter of the arch `fruit_stalk` (`foliage.wgsl`) gives it.
const ARCH: f64 = 0.58 / 16.;
/// The rachis's levels.
pub const RACHIS_LEVELS: usize = 4;

/// How round a level draws the pedicel: three sides through half the rings of
/// a bent one, or through all, that end in a calyx widening straight to the
/// petals; three that end in one with its waist, or all six.
#[derive(Clone, Copy)]
pub(super) enum Round {
    Far,
    Plain,
    Cup,
    Whole,
}

/// The stalks' triangles: the pedicel's by how round it is drawn, and the
/// rachis's levels, coarsest first.
pub(super) struct Stalks {
    pedicels: [Vec<u32>; 4],
    pub rachis: [Vec<u32>; RACHIS_LEVELS],
}

impl Stalks {
    /// The pedicel drawn `round`, and how far it stands off the whole one: at
    /// most the calyx's half width where that widens straight, or the flats
    /// of its three sides. A flower with no stalk has no calyx either.
    pub fn pedicel(&self, round: Round, p: &BloomParams) -> (&[u32], f64) {
        if p.pedicel <= 0. {
            return (&[], 0.);
        }
        let calyx = 0.5 * CUP * p.pedicel_width;
        let short = match round {
            // A loaded stalk's arch over a chord of half its length.
            Round::Far => calyx.max(ARCH * p.pedicel),
            Round::Plain => calyx,
            Round::Cup => 0.5 * calyx,
            Round::Whole => 0.,
        };
        (&self.pedicels[round as usize], short)
    }
}

/// The stalks appended to `e`: one pedicel's tubes and one rachis's levels,
/// at the origin.
pub(super) fn append(e: &mut Element, curved: bool) -> Stalks {
    let (far, near): (&[u32], &[u32]) = if curved {
        (&[0, 4, 8], &[0, 2, 4, 6, 8])
    } else {
        (&[0, RINGS - 1], &[0, RINGS - 1])
    };
    // The calyx's rings stand in for the stalk's last.
    let mut ending = |stem: &[u32], calyx: &[u32]| {
        let rings = [&stem[..stem.len() - 1], calyx].concat();
        tube(e, (PEDICEL, SIDES / 2), &rings)
    };
    let [foot, _, belly, brim, _, middle] = std::array::from_fn(|i| CALYX.start + i as u32);
    let whole = [&near[..near.len() - 1], &CALYX.collect::<Vec<_>>()].concat();
    let pedicels = [
        ending(far, &[foot, brim, middle]),
        ending(near, &[foot, brim, middle]),
        ending(near, &[foot, belly, brim, middle]),
        tube(e, (PEDICEL, SIDES), &whole),
    ];
    let rings: Vec<u32> = (0..RINGS).collect();
    let rachis = [
        tube(e, (RIBBON, 2), &[0, 4, 8]),
        tube(e, (RIBBON, 2), &[0, 2, 4, 6, 8]),
        tube(e, (RIBBON, 2), &rings),
        tube(e, (RACHIS, SIDES / 2), &rings),
    ];
    Stalks { pedicels, rachis }
}

/// A tube of `sides` sides through `rings`, its vertices named `kind`; a
/// ribbon is a tube of two sides, one quad a segment, named first and second.
fn tube(e: &mut Element, (kind, sides): (f32, u32), rings: &[u32]) -> Vec<u32> {
    let first = e.positions.len() as u32;
    let every = if sides == 2 { 1 } else { SIDES / sides };
    for (along, ring) in rings.iter().enumerate() {
        for side in (0..sides).map(|s| s * every) {
            let (sin, cos) = (TAU * f64::from(side) / f64::from(SIDES)).sin_cos_fixed();
            e.positions.push(Vec3::new(cos, along as f64, sin) * TINY);
            e.coords.extend([kind, (ring * SIDES + side) as f32]);
        }
    }
    let mut indices = Vec::new();
    // A ribbon's two edges make one quad a segment, not a tube's two.
    let quads = if sides == 2 { 1 } else { sides };
    for r in 0..rings.len() as u32 - 1 {
        for j in 0..quads {
            let at = |ring: u32, side: u32| first + ring * sides + side % sides;
            let (a, b) = (at(r, j), at(r, j + 1));
            let (c, d) = (at(r + 1, j), at(r + 1, j + 1));
            // Wound to face out once the vertex stage has laid it: the
            // rachis's tube stands in a mirrored frame there, and a ribbon
            // faces the eye.
            if kind == RACHIS {
                indices.extend([a, b, d, a, d, c]);
            } else {
                indices.extend([a, d, b]);
                // The calyx's last ring is a point.
                if rings[r as usize + 1] + 1 < CALYX.end {
                    indices.extend([a, c, d]);
                }
            }
        }
    }
    indices
}
