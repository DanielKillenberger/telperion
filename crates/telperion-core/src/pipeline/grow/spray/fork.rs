//! How a shoot forks once its leaves close on it.
//!
//! A leaf pressed to its shoot leaves the light to it, so the shoot divides
//! where a needled one only lengthens. `scaleAppress` alone opens the forks.
//! `sprayFlatten` says in which plane they stand: the shoot's own at one, and
//! all round it at nought.

use super::{key_mix, unit_f64, FanLaw};
use crate::math::{smoothstep, Transcendental, Vec3};
use std::f64::consts::{PI, TAU};

/// A leaf stands every third of its length along a branch, so each covers the
/// foot of the next.
const OVERLAP: f64 = 0.34;
const GOLDEN: f64 = 2.399963229728653;

/// Across, along and out of the shoot's plane.
#[derive(Clone, Copy)]
pub(super) struct Frame {
    pub side: Vec3,
    pub along: Vec3,
    pub face: Vec3,
}

impl Frame {
    const SHOOT: Self = Self {
        side: Vec3::X,
        along: Vec3::Y,
        face: Vec3::Z,
    };

    pub fn out(&self, v: Vec3) -> Vec3 {
        self.side * v.x + self.along * v.y + self.face * v.z
    }

    /// Bent by `angle` toward the side at `azimuth`, without a twist.
    fn bent(&self, azimuth: f64, angle: f64) -> Self {
        let (sa, ca) = azimuth.sin_cos_fixed();
        let (s, c) = angle.sin_cos_fixed();
        let toward = self.side * ca + self.face * sa;
        let turn = |v: Vec3, share: f64| v + (toward * (c - 1.) - self.along * s) * share;
        Self {
            side: turn(self.side, ca),
            along: self.along * c + toward * s,
            face: turn(self.face, sa),
        }
    }
}

/// The branches a shoot bears in turn, and those of them that fork again, each
/// into two.
const FIRST: usize = 9;
const AGAIN: usize = 6;
pub(super) const BRANCHES: usize = 1 + FIRST + 2 * AGAIN;

/// One branch of the pattern: its parent, how far along it stands, to which
/// side, at what angle, and its share of the shoot's length.
struct Fork {
    parent: usize,
    attach: f64,
    side: f64,
    angle: f64,
    share: f64,
}

/// The pattern, from the foot of the shoot up: the lower a branch, the longer
/// it has grown. No two are alike, as no two branches of a shoot are.
fn fork(k: usize) -> Fork {
    let either = |n: usize| if n.is_multiple_of(2) { 1. } else { -1. };
    let first = |k: usize| {
        let attach = 0.08 + 0.80 * (k as f64 + 0.6 * draw(k, 0)) / FIRST as f64;
        (
            attach,
            0.52 * (1. - 0.72 * attach) * (1. + 0.4 * draw(k, 2)),
        )
    };
    let angle = 1. + 0.3 * draw(k, 1);
    if k < FIRST {
        let (attach, share) = first(k);
        return Fork {
            parent: 0,
            attach,
            side: either(k),
            angle: angle * (0.85 - 0.25 * attach),
            share,
        };
    }
    let (on, second) = ((k - FIRST) / 2, (k - FIRST) % 2);
    Fork {
        parent: 1 + on,
        attach: 0.28 + 0.26 * second as f64 + 0.10 * draw(k, 0),
        side: either(on + second),
        angle: 0.62 * angle,
        share: first(on).1 * (0.46 - 0.12 * second as f64) * (1. + 0.4 * draw(k, 2)),
    }
}

impl Fork {
    /// The share of open buds at which this one starts to open. The shoot's own
    /// buds open before those on its branches, and on both the nearest to the
    /// tip first, as buds do.
    fn waits(&self) -> f64 {
        let low = 1. - self.attach;
        match self.parent {
            0 => 0.5 * low,
            on => 0.5 + 0.25 * (low + 1. - fork(on - 1).attach),
        }
    }

    /// How far its bud is open where `share` of all are: none at nought, every
    /// one wholly at one.
    fn open(&self, share: f64) -> f64 {
        /// The share of buds that open while one does.
        const WHILE: f64 = 0.25;
        let waits = self.waits();
        smoothstep(waits, waits + WHILE, share * (1. + WHILE))
    }
}

/// How far a branch bends back toward the tip.
const BEND: f64 = 0.35;

#[derive(Clone, Copy)]
pub(super) struct Branch {
    start: Vec3,
    frame: Frame,
    /// Toward which side it bends, and how far.
    bend: (f64, f64),
    pub length: f64,
    /// Its leaves, the way from one to the next, and how far it has grown out
    /// of its bud. One with room for a few leaves only stays a bud.
    leaves: f64,
    step: f64,
    pub grown: f64,
}

impl Branch {
    /// The shoot itself, bare of leaves.
    pub fn shoot(length: f64) -> Self {
        Self {
            start: Vec3::new(0., 0.003, 0.),
            frame: Frame::SHOOT,
            bend: (0., 0.),
            length,
            leaves: 0.,
            step: 0.,
            grown: 1.,
        }
    }

    /// Places for its leaves, which come two by two. None in a closed bud.
    fn places(&self) -> usize {
        if self.grown > 0. {
            2 * (0.5 * self.leaves).ceil() as usize
        } else {
            0
        }
    }

    /// The place `u` of the way along, and the frame there.
    pub fn at(&self, u: f64) -> (Vec3, Frame) {
        let (azimuth, bend) = self.bend;
        let chord = self.frame.bent(azimuth, 0.5 * bend * u).along;
        (
            self.start + chord * (self.length * u),
            self.frame.bent(azimuth, bend * u),
        )
    }
}

pub(super) struct Forks {
    pub branches: [Branch; BRANCHES],
    /// How far the shoot is a forked one: as far as its largest branch.
    pub share: f64,
}

/// A leaf as it stands on the shoot.
#[derive(Clone, Copy)]
pub(super) struct Leaf {
    pub origin: Vec3,
    pub dir: Vec3,
    pub roll_up: Vec3,
    pub size: f64,
}

impl Leaf {
    /// The same with `share` of its area.
    pub fn sized(&self, share: f64) -> Self {
        Self {
            size: self.size * share.sqrt(),
            ..*self
        }
    }
}

/// The shorter way round from `from` to `to`.
fn turn(from: f64, to: f64) -> f64 {
    let d = (to - from).rem_euclid(TAU);
    d - TAU * f64::from(u8::from(d > PI))
}

/// A draw about nought, a half to either side.
fn draw(k: usize, which: u64) -> f64 {
    unit_f64(key_mix(0x464F_524B, k as u64, which, 0)) - 0.5
}

impl Forks {
    /// The pattern on a shoot `length` long that had `n` leaves of the length
    /// `leaf` before it forked, `open` of the way out. None where the leaves
    /// are too long for a branch of it.
    pub fn new(length: f64, leaf: f64, n: f64, open: f64, law: &FanLaw) -> Option<Self> {
        let lap = OVERLAP * leaf;
        let long = |k: usize| length * fork(k).share;
        let room = |k: usize| smoothstep(7., 13., long(k) / lap);
        // A bud that stays closed takes its branch away.
        let out = |k: usize| room(k) * fork(k).open(law.buds);
        let all = length
            + (0..BRANCHES - 1)
                .map(|k| long(k) * out(k).powi(2))
                .sum::<f64>();
        let share = (0..BRANCHES - 1).map(room).fold(0., f64::max);
        // A shoot loses no leaf by forking: they stand closer where the
        // branches give each more room than it covers. A bud bears as many as
        // its branch will, each as much smaller as the bud is, so it counts by
        // the square.
        let step = lap.min(all / n);
        let shoot = Branch {
            leaves: (length / step + 1.).max(1. + law.opposite),
            step,
            ..Branch::shoot(length)
        };
        let mut branches = [shoot; BRANCHES];
        for k in 0..BRANCHES - 1 {
            let Fork {
                parent,
                attach,
                side,
                angle,
                ..
            } = fork(k);
            let flat = if side > 0. { 0. } else { PI };
            let round = GOLDEN * k as f64;
            let azimuth = flat + (1. - law.flatten) * turn(flat, round) + 0.3 * draw(k, 3);
            let parent = branches[parent];
            let grown = out(k) * parent.grown;
            let (start, frame) = parent.at(attach);
            branches[k + 1] = Branch {
                start,
                frame: frame.bent(azimuth, angle * open),
                bend: (azimuth, -BEND * open),
                length: long(k) * grown,
                leaves: long(k) / step + 1.,
                step: step * grown,
                grown,
            };
        }
        (share > 0.).then_some(Self { branches, share })
    }

    /// How many leaves they bear, those that only begin to grow counted whole.
    pub fn count(&self) -> usize {
        self.branches.iter().map(Branch::places).sum()
    }

    /// Every leaf, branch by branch from its foot up, with its branch and its
    /// number there.
    pub fn leaves<'a>(
        &'a self,
        law: &'a FanLaw,
    ) -> impl Iterator<Item = (usize, usize, Leaf)> + 'a {
        let of = move |branch: usize| {
            let places = 0..self.branches[branch].places();
            places.map(move |number| (branch, number, self.leaf(branch, number, law)))
        };
        (0..BRANCHES).flat_map(of)
    }

    /// One leaf of a branch, by the law of the leaves on any shoot, in the
    /// frame of its own branch.
    fn leaf(&self, branch: usize, number: usize, law: &FanLaw) -> Leaf {
        let b = &self.branches[branch];
        let (opp, pair) = (law.opposite, number / 2);
        let alone = number as f64 * b.step;
        let paired = (2 * pair) as f64 * b.step;
        let u = ((alone + opp * (paired - alone)) / b.length.max(1e-9)).min(1.);
        let grown = {
            let alone = (b.leaves - number as f64).clamp(0., 1.);
            let paired = (0.5 * b.leaves - pair as f64).clamp(0., 1.);
            alone + opp * (paired - alone)
        };
        let k = key_mix(0x5345_4154, branch as u64, number as u64, 0);
        let j = |which| unit_f64(key_mix(k, which, 0, 0)) - 0.5;
        let spiral = number as f64 * GOLDEN + 0.3 * j(0);
        // A pair at the sides, the next on the faces.
        let cross = pair as f64 * 0.5 * PI + (number % 2) as f64 * PI;
        let (s, c) = (spiral + opp * turn(spiral, cross)).sin_cos_fixed();
        let dir = law.stands(c, s, u, number) + Vec3::new(j(1), j(2), j(3)) * 0.08;
        let (origin, frame) = b.at(u);
        // Its upper face to the shoot, or to the light on a flat one.
        let inward = Vec3::new(-c, 0.5, -s).lerp(Vec3::Z, law.flatten);
        Leaf {
            origin,
            dir: frame.out(dir),
            roll_up: frame.out(inward),
            size: (1.02 - 0.20 * u * u) * (0.85 + 0.26 * (j(4) + 0.5)) * grown * b.grown,
        }
    }
}

#[cfg(test)]
mod tests;
