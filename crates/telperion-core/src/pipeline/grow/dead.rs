//! Dead limbs that still stand. The grower gives a limb up whole; what it was
//! made of is kept here beside the living wood, on the limb that bore it, until
//! it has worn away. Nothing of the living tree reads it: no light, no sap, no
//! load and no draw.
//!
//! **The law.** Wood `d` centimetres thick stands for `deadWoodYearsPerCm * d`
//! years after it died, and falls with whatever bore it. That the time goes with
//! the thickness is our reasoning and no source's: decay works its way in from
//! the bark by so much a year, and a limb is as thick as its load asks, so it
//! breaks once about the same share of it is gone. What is known is only that
//! thin dead wood goes before thick.
//!
//! A limb thins along its length, so it wears back from its tips towards its
//! foot, and a stub is the last to go.
mod bury;
mod lay;

use super::arena::{Arena, Segment};
use super::convert::JOINT_M;
use super::damage::cut_seed;
use super::rings::{dead_face_of, Sawn, Taper};
use super::rng::{add, any_perp, cross, dot, from_f32, norm, scale, sub, to_f32, unit_or, V3};
use super::trim::Stroke;
use crate::math::mapped;
use crate::tree::{CutFace, CutTool, Grain};
use lay::goes_on;
pub(super) use lay::{lay, meets, Living};
use std::collections::BTreeMap;

/// Of `DeadPiece::saw`: no cut ended it.
const UNCUT: u32 = u32::MAX;

/// One straight piece of a dead limb, as long as a segment.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DeadPiece {
    /// What it stands on: an earlier piece of the list where `on_dead`, else a
    /// segment of the living tree.
    pub on: u32,
    pub on_dead: bool,
    /// The end of a living limb past its last living bud, which bears a dead
    /// limb. The living limb is drawn over it if it grows out there again.
    pub onward: bool,
    pub key: u64,
    /// The year it died in.
    pub year: u32,
    /// How far along its bearer it stands, as a share of the bearer's length.
    pub at: f32,
    /// How far its foot is from there: nothing but for a cane.
    pub off: [f32; 3],
    /// Its way from foot to end and the side its first bud faced. These and
    /// `off` turn with the living segment the limb hangs on: along its heading,
    /// along its side, and across both.
    pub way: [f32; 3],
    pub side: [f32; 3],
    /// Its radius as it was drawn, and that at its end.
    pub radius: f32,
    pub tip: f32,
    /// The radius that is weighed against the years, at its foot and its end:
    /// its own, or that of the thickest it bears.
    pub wide: [f32; 2],
    /// The year its wood was born in, its yearly rings as the range of
    /// `Arena::dead_rings` they are, and its heartwood's radius: what a cut
    /// through it shows.
    pub born: u32,
    pub rings: [u32; 2],
    pub heartwood: f32,
    /// What cut ended it, of `Arena::saws`. Its face stands as long as its end.
    pub saw: u32,
}

/// The radius that has worn through `years` after a death, in metres.
pub(super) fn worn(years: f64, years_per_cm: f64) -> f64 {
    if years_per_cm > 0.0 {
        years / (200.0 * years_per_cm)
    } else {
        f64::INFINITY
    }
}

impl DeadPiece {
    /// The share of it that stands where wood of the radius `gone` has worn.
    pub fn standing(&self, gone: f64) -> f64 {
        let [foot, end] = self.wide.map(f64::from);
        if gone <= end {
            1.0
        } else if gone >= foot {
            0.0
        } else {
            (foot - gone) / (foot - end)
        }
    }

    fn length(&self) -> f64 {
        norm(from_f32(self.way))
    }
}

/// The axes a limb's dead wood turns with.
#[derive(Clone, Copy)]
pub(super) struct Turned([V3; 3]);

impl Turned {
    pub fn of(heading: V3, side: V3) -> Self {
        let h = unit_or(heading, [0.0, 0.0, 1.0]);
        let level = sub(side, scale(h, dot(side, h)));
        let s = unit_or(level, any_perp(h));
        Self([h, s, cross(h, s)])
    }

    fn segment(s: &Segment) -> Self {
        Self::of(s.heading_v3(), s.side_v3())
    }

    pub fn out(&self, v: [f32; 3]) -> V3 {
        let [x, y, z] = from_f32(v);
        let Self([h, s, c]) = self;
        add(add(scale(*h, x), scale(*s, y)), scale(*c, z))
    }

    fn within(&self, v: V3) -> [f32; 3] {
        to_f32(self.0.map(|axis| dot(axis, v)))
    }
}

impl Arena {
    /// Which limbs were drawn only to their last living bud before `year` took
    /// any. Asked first, since a dead limb no longer tells.
    pub(super) fn ended_early(&self, year: u32) -> Vec<bool> {
        let segs = self.segs.iter();
        segs.map(|s| bury::ends_early(s, year - 1)).collect()
    }

    /// Takes the limbs `year` gave up into the dead wood, before they leave the
    /// arena, and lets go of what had worn away when the year began.
    pub(super) fn keep_dead(&mut self, ended: &[bool], year: u32, years_per_cm: f64) {
        if self.dead.is_empty() && self.segs.iter().all(Segment::alive) {
            return;
        }
        self.fell(|p| p.standing(worn(f64::from(year - p.year), years_per_cm)) > 0.0);
        // A stub that dies keeps the face its cut left.
        let faces = self.sawn.iter();
        let faces = faces.filter(|face| !self.segs[face.seg as usize].alive());
        let faces: Vec<Sawn> = faces.copied().collect();
        let saws = faces.iter().map(|face| {
            let made = (face.year, &face.tool, face.grain);
            let stroke = Stroke {
                drawn: face.drawn,
                ..Stroke::made(face.plane, made)
            };
            (face.seg, self.saw(stroke))
        });
        let saws = mapped(saws);
        let rings = std::mem::take(&mut self.dead_rings);
        (self.dead, self.dead_rings) = bury::Burial::of(self, ended, year, saws, rings).buried();
    }

    /// Lets go of the pieces that do not `stand`, and of all they bore.
    fn fell(&mut self, stand: impl Fn(&DeadPiece) -> bool) {
        let mut place = Vec::with_capacity(self.dead.len());
        let mut kept = 0u32;
        self.dead.retain_mut(|p| {
            if p.on_dead {
                p.on = place[p.on as usize];
            }
            let stands = p.on != u32::MAX && stand(p);
            place.push(if stands { kept } else { u32::MAX });
            kept += u32::from(stands);
            stands
        });
        let mut rings = Vec::with_capacity(self.dead_rings.len());
        for p in &mut self.dead {
            let held = p.rings.map(|at| at as usize);
            let from = rings.len() as u32;
            rings.extend_from_slice(&self.dead_rings[held[0]..held[1]]);
            p.rings = [from, rings.len() as u32];
        }
        self.dead_rings = rings;
    }

    /// The living segments moved to `place`, or are gone at `u32::MAX`.
    pub(super) fn dead_follow(&mut self, place: &[u32]) {
        for p in self.dead.iter_mut().filter(|p| !p.on_dead) {
            p.on = place[p.on as usize];
        }
        self.fell(|_| true);
    }

    /// Segment `i` keeps the share `t` of its length: what stood beyond goes.
    pub(super) fn dead_shorten(&mut self, i: usize, t: f64) {
        for p in &mut self.dead {
            if !p.on_dead && p.on == i as u32 {
                p.at = (f64::from(p.at) / t) as f32;
                if p.at > 1.0 {
                    p.on = u32::MAX;
                }
            }
        }
        self.fell(|_| true);
    }

    /// The face `stroke` leaves on dead piece `k`, for node `at`.
    pub(super) fn dead_face(&self, k: usize, stroke: &Stroke, at: u32) -> CutFace {
        let p = &self.dead[k];
        let face = Sawn {
            seg: k as u32,
            year: stroke.year,
            heartwood: p.heartwood.into(),
            taper: Taper::default(),
            drawn: stroke.drawn,
            plane: stroke.plane,
            tool: stroke.tool,
            seed: cut_seed(p.key, stroke.year, &stroke.plane),
            grain: stroke.grain,
        };
        let [from, to] = p.rings.map(|at| at as usize);
        let wood = (p.radius.into(), p.born, p.key);
        dead_face_of(&self.dead_rings[from..to], wood, &face, at)
    }

    /// Ends each piece where `met` says, at a share of it and along a plane, and
    /// takes what stood beyond. How many limbs were cut.
    pub(super) fn dead_cut(
        &mut self,
        met: &BTreeMap<u64, lay::Met>,
        made: (u32, &CutTool, Grain),
    ) -> u32 {
        // The share of each that is left, none where it went with another.
        let mut left: Vec<f64> = Vec::with_capacity(self.dead.len());
        let (mut cut, mut ends, mut moved) = (0, Vec::new(), Vec::new());
        let goes_on = goes_on(&self.dead);
        for (k, p) in self.dead.iter_mut().enumerate() {
            if p.on_dead {
                let bearer = left[p.on as usize];
                if f64::from(p.at) > bearer || bearer == 0.0 {
                    left.push(0.0);
                    continue;
                }
                p.at = (f64::from(p.at) / bearer) as f32;
            }
            let Some(&(share, plane, drawn)) = met.get(&p.key) else {
                left.push(1.0);
                continue;
            };
            cut += 1;
            let end = |[foot, end]: [f32; 2]| foot + (end - foot) * share as f32;
            (p.tip, p.wide[1]) = (end([p.radius, p.tip]), end(p.wide));
            p.way = p.way.map(|x| x * share as f32);
            let stub = p.length() >= crate::pipeline::SLIVER_M;
            left.push(if stub { share } else { 0.0 });
            let stroke = Stroke {
                drawn,
                ..Stroke::made(plane, made)
            };
            if stub {
                ends.push((k, stroke));
            } else if goes_on[k] {
                // Cut at its joint: the face is the end of the piece before it,
                // and as wide as this one was drawn there.
                moved.push((p.on as usize, stroke, p.tip));
            }
        }
        for (k, mut stroke, radius) in moved {
            stroke.drawn.girth *= f64::from(radius / self.dead[k].tip);
            ends.push((k, stroke));
        }
        for (k, stroke) in ends {
            self.dead[k].saw = self.saw(stroke);
        }
        let mut left = left.into_iter();
        for p in &mut self.dead {
            if left.next() == Some(0.0) {
                (p.on, p.on_dead) = (u32::MAX, false);
            }
        }
        self.fell(|_| true);
        cut
    }
}
