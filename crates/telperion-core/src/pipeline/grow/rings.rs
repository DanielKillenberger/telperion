//! The wood each limb gained in each year, which a cut face shows as rings.
//! The arena keeps only the thickness a limb has now, so the yearly gains are
//! written down as they happen: one byte a limb a year, a column for each
//! year. New wood joins the arena at its end, so a year's column is a prefix
//! of the segments and needs no index.
use super::arena::{Arena, Segment};
use super::rng::V3;
use crate::math::{sort_by, Vec3};
use crate::memory::reserve;
use crate::tree::{node_key, CutFace, CutTool, Drawn, Grain, SawPlane};

/// A gain is kept to a sixteenth of an octave, which is 3 % of the ring at
/// most, from 15 um to 0.9 m.
const STEPS: u32 = 19;
/// The code of 2^-16 m, less one: a ring narrower than that is kept as it.
const LEAST: u32 = ((127 - 16) << 4) - 1;

fn encode(width: f64) -> u8 {
    if width > 0.0 {
        ((width as f32).to_bits() >> STEPS)
            .saturating_sub(LEAST)
            .clamp(1, 255) as u8
    } else {
        0
    }
}

/// The middle of the step a code stands for, in metres.
fn decode(code: u8) -> f64 {
    match code {
        0 => 0.0,
        c => f64::from(f32::from_bits(
            ((u32::from(c) + LEAST) << STEPS) | (1 << (STEPS - 1)),
        )),
    }
}

/// The radius of a round section, in metres.
pub(super) fn radius(section: f64) -> f64 {
    (section / std::f64::consts::PI).sqrt()
}

/// Every segment's yearly gains in radius, a column for each year from the
/// first.
#[derive(Debug, Clone, Default)]
pub struct Rings {
    years: Vec<Vec<u8>>,
}

impl Rings {
    /// Room for one more year of `standing` segments. It is asked for before
    /// the year changes anything, so that a refused one can be tried again.
    pub(super) fn column(&mut self, standing: usize) -> crate::Result<Vec<u8>> {
        let years = self.years.len() + 1;
        reserve(&mut self.years, years, "yearly rings")?;
        let mut year = Vec::new();
        reserve(&mut year, standing, "yearly rings")?;
        Ok(year)
    }

    /// Writes down the year just grown in its `column`. `before` holds the
    /// sections the segments that lived through it had at its start; the
    /// others are new, and take their byte as they took their own place.
    pub(super) fn record(&mut self, mut year: Vec<u8>, segs: &[Segment], before: &[f64]) {
        let first = self.years.is_empty();
        year.reserve_exact(segs.len());
        year.extend(segs.iter().enumerate().map(|(i, s)| {
            // The seedling's own thickness is part of its first year.
            let had = if first {
                0.0
            } else {
                before.get(i).map_or(0.0, |&b| radius(b))
            };
            encode(radius(s.section) - had)
        }));
        self.years.push(year);
    }

    /// Drops the gains of segments `live` does not keep, where they lie.
    pub(super) fn retain(&mut self, live: impl Fn(usize) -> bool) {
        for year in &mut self.years {
            let mut i = 0..;
            year.retain(|_| live(i.next().unwrap_or(0)));
        }
    }

    /// The width of each ring of segment `i`, pith to bark, in metres: one
    /// for each year it has lived, zero where it gained nothing.
    pub fn of(&self, i: usize) -> impl Iterator<Item = f64> + '_ {
        self.kept(i).map(decode)
    }

    /// The same as it is kept, a byte a ring.
    pub(super) fn kept(&self, i: usize) -> impl Iterator<Item = u8> + '_ {
        self.years
            .iter()
            .filter_map(move |year| year.get(i).copied())
    }

    /// The columns, oldest first, to be written as they are.
    pub(super) fn years(&self) -> &[Vec<u8>] {
        &self.years
    }
    pub(super) fn from_years(years: Vec<Vec<u8>>) -> Self {
        Self { years }
    }

    /// The bytes held.
    pub(super) fn bytes(&self) -> usize {
        self.years.iter().map(|y| y.len()).sum::<usize>()
            + self.years.len() * std::mem::size_of::<Vec<u8>>()
    }
}

/// How thick a shoot ends that is `own` thick: a millimetre at least.
pub(super) fn tip_radius(own: f64) -> f64 {
    (own * 0.72).max(0.001).min(own)
}

/// How the wood of a cut segment narrows: as it did before the cut.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Taper {
    /// Metres from the segment's foot to where it has come down from the
    /// radius of the wood below to its own.
    pub reach: f64,
    /// The share of its own radius it has lost at the cut.
    pub lost: f64,
}

impl Taper {
    /// The same wood, cut to the share `t` of its length.
    pub fn cut(self, t: f64) -> Self {
        let lost = self.lost * t;
        Self { lost, ..self }
    }

    /// The same wood while the season has drawn the whole shoot out to the share
    /// `open` of its length and made it `own` thick, where a cut leaves the share
    /// `left` of it. With how much of that is out, and what the whole shoot has
    /// lost at its tip: nothing, where another went on from there.
    pub fn opening(self, own: f64, open: f64, left: f64) -> (Self, f64, f64) {
        let tip = if self.lost > 0.0 {
            tip_radius(own)
        } else {
            own
        };
        let (whole, out) = (1.0 - tip / own, (open / left).min(1.0));
        let (reach, lost) = (self.reach * open, whole * out * left / open);
        (Self { reach, lost }, out, whole)
    }

    /// The radius the share `f` along a segment `length` long, whose own
    /// radius is `own` and that of the wood below it `foot`.
    pub fn radius(self, own: f64, foot: f64, length: f64, f: f64) -> f64 {
        let own = |f: f64| own * (1.0 - self.lost * f);
        let reach = self.reach / length;
        if f < reach {
            foot + (own(reach) - foot) * f / reach
        } else {
            own(f)
        }
    }
}

/// Tells how a tree is drawn where its limbs are cut.
pub(crate) trait Outline {
    /// How it is drawn at each of `places`.
    fn seen(
        &self,
        tree: &crate::tree::Tree,
        places: &[crate::tree::CutPlace],
    ) -> crate::Result<Vec<crate::tree::Seen>>;

    /// Where each limb through one of the nodes `near` first goes into the cut:
    /// the node it is on the way to, and the share of the way from the one
    /// before. None of a tree that is not drawn, whose wood is as straight as it
    /// grew.
    fn entered(
        &self,
        tree: &crate::tree::Tree,
        near: &[u32],
    ) -> crate::Result<Option<Vec<(u32, f64)>>>;
}

/// A tree that is not drawn: its limbs end where their nodes are.
#[cfg(test)]
pub(super) struct Undrawn;

#[cfg(test)]
impl Outline for Undrawn {
    fn seen(
        &self,
        tree: &crate::tree::Tree,
        places: &[crate::tree::CutPlace],
    ) -> crate::Result<Vec<crate::tree::Seen>> {
        let nodes = places.iter().map(|p| &tree.nodes[p.node as usize]);
        let seen = nodes.map(|n| crate::tree::Seen {
            middle: n.position,
            radius: n.radius,
            plane: None,
        });
        Ok(seen.collect())
    }

    fn entered(&self, _: &crate::tree::Tree, _: &[u32]) -> crate::Result<Option<Vec<(u32, f64)>>> {
        Ok(None)
    }
}

/// A face a cut left at the end of a segment.
#[derive(Debug, Clone, Copy)]
pub struct Sawn {
    pub seg: u32,
    /// The year of the cut: later rings are not on the face.
    pub year: u32,
    /// The heartwood's radius when it was cut, in metres.
    pub heartwood: f64,
    pub taper: Taper,
    pub drawn: Drawn,
    /// The unit normal of the saw's plane, into the wood it took, and the
    /// plane's distance along it, where the tree is drawn.
    pub plane: (V3, f64),
    pub tool: CutTool,
    pub seed: u32,
    pub grain: Grain,
}

/// The faces of `arena` as the tree's nodes show them: `tip` is each
/// segment's last node.
pub(super) fn faces(arena: &Arena, tip: &[u32]) -> Vec<CutFace> {
    let mut faces: Vec<CutFace> = arena
        .sawn
        .iter()
        .filter(|face| tip[face.seg as usize] != u32::MAX)
        .map(|face| face_of(arena, face, tip[face.seg as usize]))
        .collect();
    sort_by(&mut faces, |a, b| a.at.cmp(&b.at));
    faces
}

pub(super) fn face_of(arena: &Arena, face: &Sawn, at: u32) -> CutFace {
    let i = face.seg as usize;
    let s = &arena.segs[i];
    let wood = (radius(s.section), u32::from(s.birth_year), s.key);
    face_on(arena.rings.of(i), wood, face, at)
}

/// The same of a dead limb, whose rings are `kept`.
pub(super) fn dead_face_of(kept: &[u8], wood: (f64, u32, u64), face: &Sawn, at: u32) -> CutFace {
    face_on(kept.iter().copied().map(decode), wood, face, at)
}

/// `face` on wood of the ring `widths` and of a radius, a year of birth and a
/// key.
fn face_on(
    widths: impl Iterator<Item = f64>,
    (thick, born, key): (f64, u32, u64),
    face: &Sawn,
    at: u32,
) -> CutFace {
    let mut edge = 0.0;
    let mut rings: Vec<f64> = widths
        .map(|width| {
            edge += width;
            edge
        })
        .collect();
    // The kept widths add up to the limb's radius but for their rounding.
    let scale = thick / edge.max(f64::MIN_POSITIVE);
    rings.iter_mut().for_each(|edge| *edge *= scale);
    let sawn = (face.year + 1).saturating_sub(born.max(1)) as usize;
    let ([x, y, z], offset) = face.plane;
    CutFace {
        at,
        sawn: sawn.min(rings.len()),
        rings: rings.into_iter().map(|edge| edge as f32).collect(),
        heartwood: face.heartwood as f32,
        plane: SawPlane {
            // Growth stands Z up, the tree Y up.
            normal: Vec3::new(x, z, -y),
            offset,
        },
        tool: face.tool,
        seed: face.seed,
        wood: node_key(key, 0),
        grain: face.grain,
        drawn: face.drawn,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_year_without_room_is_refused_by_name() {
        let mut rings = Rings::default();
        let refused = crate::Error::Memory {
            store: "yearly rings",
            needed: usize::MAX as u64,
        };
        assert_eq!(rings.column(usize::MAX), Err(refused));
        assert_eq!(rings.bytes(), 0);
    }

    #[test]
    fn a_width_is_kept_to_three_percent_and_none_as_none() {
        assert_eq!(decode(encode(0.0)), 0.0);
        let mut width = 2e-5;
        while width < 0.9 {
            let kept = decode(encode(width));
            assert!((kept / width - 1.0).abs() < 0.032, "{width} kept as {kept}");
            width *= 1.007;
        }
        assert!(decode(encode(1e-9)) > 0.0, "a thin ring is still a ring");
    }
}
