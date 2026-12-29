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
use super::rng::{add, any_perp, cross, dot, from_f32, norm, scale, sub, to_f32, unit_or, V3};
pub(super) use lay::{lay, meets, Living};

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
        self.dead = bury::Burial::of(self, ended, year).buried();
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

    /// Ends each piece at the share of it that `met` gives, and takes what
    /// stood beyond. How many limbs were cut.
    pub(super) fn dead_cut(&mut self, met: &[Option<f64>]) -> u32 {
        // The share of each that is left, none where it went with another.
        let mut left: Vec<f64> = Vec::with_capacity(self.dead.len());
        let mut cut = 0;
        for (p, met) in self.dead.iter_mut().zip(met) {
            if p.on_dead {
                let bearer = left[p.on as usize];
                if f64::from(p.at) > bearer || bearer == 0.0 {
                    left.push(0.0);
                    continue;
                }
                p.at = (f64::from(p.at) / bearer) as f32;
            }
            let Some(share) = *met else {
                left.push(1.0);
                continue;
            };
            cut += 1;
            let end = |[foot, end]: [f32; 2]| foot + (end - foot) * share as f32;
            (p.tip, p.wide[1]) = (end([p.radius, p.tip]), end(p.wide));
            p.way = p.way.map(|x| x * share as f32);
            let stub = p.length() >= crate::pipeline::SLIVER_M;
            left.push(if stub { share } else { 0.0 });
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
