//! A felled tree's fall (`forest-physical-felling`). Cut above its root
//! collar, the tree over the cut turns about it as a rod hinged at its foot,
//! `theta'' = (3g / 2L) sin(theta)`, until its envelope meets the ground,
//! bounces and rests on the slope. While it moves, the spheres of that
//! envelope carry its speed into every tree they pass.
//!
//! Nothing here draws or holds a mesh: a fall is a few numbers, stepped at a
//! fixed rate so it is the same fall however the frames divide it. The
//! forest writes its angle into the tree's descriptor (`stand`).
mod pick;
mod shape;
mod stand;
#[cfg(test)]
mod tests;

pub use pick::TreePick;
pub(crate) use stand::Fellings;
pub use stand::{FellCut, FellingSummary, TreeFell};

use std::f64::consts::FRAC_PI_2;

use telperion_core::math::Vec3;

/// Height of the cut above the root collar, in metres.
pub const DEFAULT_CUT_HEIGHT_M: f64 = 0.6;
/// The share of its height a short tree is cut at instead.
const CUT_SHARE: f64 = 0.25;
const GRAVITY: f64 = 9.81;
/// The share of its speed the tree keeps when it strikes the ground.
const RESTITUTION: f64 = 0.18;
/// A strike slower than this (rad/s) leaves the tree lying.
const SETTLE_SPEED: f64 = 0.06;
/// The feller's push, in rad/s, and the seconds a fall may take: a push
/// that would bring the tree down sooner or later is sized to the bound.
const KICK: f64 = 0.12;
const FALL_SECONDS: (f64, f64) = (2.2, 3.0);
/// The fixed step of the fall, in seconds.
const STEP: f64 = 1.0 / 240.0;
/// How much of a crown sphere's radius stays above ground under the lying
/// tree: its lower boughs fold and break.
const CROWN_REST: f64 = 0.25;
/// A slope gentler than this has no downhill to fall to.
const LEVEL_SLOPE: f64 = 0.02;
/// The steepest a tree may lie past straight down the slope, in radians.
const MAX_TILT: f64 = 2.8;
/// Force a moving envelope sphere presses with per metre a second, in the
/// units of the wind's drag on a limb (`wind::Contact`).
pub const PUSH_PER_SPEED: f64 = 0.35;

/// Height of the ground in metres at `(x, z)`.
pub type GroundHeight = Box<dyn Fn(f64, f64) -> f64 + Send + Sync>;

/// Where a tree is in its felling.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FellState {
    Standing,
    /// Turning on its hinge, the bounce on the ground included.
    Falling,
    /// Lying on the slope beside its stump.
    Resting,
    /// The log is cleared; the rooted stump stays.
    StumpOnly,
}

impl FellState {
    pub fn name(self) -> &'static str {
        match self {
            Self::Standing => "standing",
            Self::Falling => "falling",
            Self::Resting => "resting",
            Self::StumpOnly => "stump",
        }
    }
}

/// What a fall reads of its tree: where the root collar is and the envelope
/// over it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FellShape {
    pub base: Vec3,
    /// The top's height above the collar.
    pub height: f64,
    /// The height the crown begins at and its widest radius about the trunk.
    pub crown_base: f64,
    pub crown_radius: f64,
    /// The heights above the collar the trunk's last span runs between, low
    /// then high; none where the tree has no trunk to saw.
    pub trunk_top: Option<[f64; 2]>,
}

/// One sphere of a falling tree's envelope, in the world, with the velocity
/// `omega x r` it moves at.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FellSphere {
    pub tree: usize,
    pub centre: [f32; 3],
    pub radius: f32,
    pub velocity: [f32; 3],
}

/// A point of the envelope: its distance from the pivot along the trunk,
/// its radius and the share of that radius it rests on.
#[derive(Debug, Clone, Copy)]
struct Sample {
    along: f64,
    radius: f64,
    rest: f64,
}

/// One tree's fall.
#[derive(Debug, Clone, PartialEq)]
pub struct Fall {
    state: FellState,
    shape: FellShape,
    cut: f64,
    /// Unit horizontal direction the tree falls in.
    aim: [f64; 2],
    theta: f64,
    omega: f64,
    /// The angle the tree lies at.
    rest: f64,
    /// Time not yet stepped, under one `STEP`.
    bank: f64,
    /// Elapsed seconds before first ground strike, so a mid-fall `regrow`
    /// keeps the total fall within `FALL_SECONDS.1`.
    elapsed: f64,
    struck: bool,
}

/// The direction a tree at `base` falls in: `wanted` when it names one,
/// else downhill, else on level ground away from `eye`.
pub fn aim(base: Vec3, wanted: [f64; 2], eye: Vec3, ground: &dyn Fn(f64, f64) -> f64) -> [f64; 2] {
    let unit = |x: f64, z: f64| {
        let len = x.hypot(z);
        (len.is_finite() && len > 1e-9).then(|| [x / len, z / len])
    };
    if let Some(dir) = unit(wanted[0], wanted[1]) {
        return dir;
    }
    let slope = [
        0.5 * (ground(base.x - 1.0, base.z) - ground(base.x + 1.0, base.z)),
        0.5 * (ground(base.x, base.z - 1.0) - ground(base.x, base.z + 1.0)),
    ];
    if slope[0].hypot(slope[1]) > LEVEL_SLOPE {
        return unit(slope[0], slope[1]).unwrap_or([1.0, 0.0]);
    }
    unit(base.x - eye.x, base.z - eye.z).unwrap_or([1.0, 0.0])
}

impl Fall {
    /// Cuts the tree `cut_height` above its collar, or a quarter up a tree
    /// too short for that, and pushes it over toward the unit `aim`. A cut
    /// that would land inside the trunk's last span is made at its top.
    pub fn begin(
        shape: FellShape,
        cut_height: f64,
        aim: [f64; 2],
        ground: &dyn Fn(f64, f64) -> f64,
    ) -> Self {
        let cut = shape.sawn_at(cut_height.min(CUT_SHARE * shape.height).max(1e-3));
        let mut fall = Self {
            state: FellState::Falling,
            shape,
            cut,
            aim,
            theta: 0.0,
            omega: 0.0,
            rest: 0.0,
            bank: 0.0,
            elapsed: 0.0,
            struck: false,
        };
        fall.rest = fall.rest_angle(ground);
        fall.omega = fall.kick();
        fall
    }

    pub fn state(&self) -> FellState {
        self.state
    }
    pub fn cut_height(&self) -> f64 {
        self.cut
    }
    pub fn aim(&self) -> [f64; 2] {
        self.aim
    }
    /// The angle the tree has turned from upright, in radians.
    pub fn tilt(&self) -> f64 {
        self.theta
    }
    pub fn speed(&self) -> f64 {
        self.omega
    }
    pub fn rest_tilt(&self) -> f64 {
        self.rest
    }
    pub fn shape(&self) -> &FellShape {
        &self.shape
    }

    /// The rod's length: the tree over the cut.
    fn length(&self) -> f64 {
        (self.shape.height - self.cut).max(0.5)
    }

    fn pull(&self, theta: f64) -> f64 {
        1.5 * GRAVITY / self.length() * theta.sin()
    }

    /// The world pivot of the hinge.
    pub fn pivot(&self) -> Vec3 {
        self.shape.base + Vec3::new(0.0, self.cut, 0.0)
    }

    /// How far the falling tree reaches from its base, crown included.
    pub fn reach(&self) -> f64 {
        self.length() + self.shape.crown_radius
    }

    /// Three spheres up the bole and four through the crown.
    fn envelope(&self) -> [Sample; 7] {
        let len = self.length();
        let bole = (self.shape.crown_base - self.cut).clamp(0.2 * len, 0.6 * len);
        let trunk = pick::bole_radius(self.shape.height);
        let crown = self.shape.crown_radius.max(trunk);
        let wood = |share: f64| Sample {
            along: bole * share,
            radius: trunk,
            rest: 1.0,
        };
        let leaf = |share: f64| {
            let off = 2.0 * share - 1.0;
            Sample {
                along: bole + (len - bole) * share,
                radius: crown * (1.0 - off * off).sqrt().max(0.4),
                rest: CROWN_REST,
            }
        };
        [
            wood(1.0 / 3.0),
            wood(2.0 / 3.0),
            wood(1.0),
            leaf(0.125),
            leaf(0.375),
            leaf(0.625),
            leaf(0.875),
        ]
    }

    /// The centre of the envelope point `along` the trunk at tilt `theta`.
    fn point(&self, along: f64, theta: f64) -> Vec3 {
        let (sin, cos) = theta.sin_cos();
        self.pivot()
            + Vec3::new(
                along * sin * self.aim[0],
                along * cos,
                along * sin * self.aim[1],
            )
    }

    /// The least height of the envelope over the ground at tilt `theta`,
    /// each point standing on its resting share of its radius.
    pub fn clearance(&self, theta: f64, ground: &dyn Fn(f64, f64) -> f64) -> f64 {
        self.envelope()
            .iter()
            .map(|s| {
                let p = self.point(s.along, theta);
                p.y - s.rest * s.radius - ground(p.x, p.z)
            })
            .fold(f64::INFINITY, f64::min)
    }

    /// The first tilt at which the envelope comes down onto the ground. A
    /// crown hanging into a steep bank is in the ground where it stands,
    /// so the search starts at the first tilt that is clear of it.
    fn rest_angle(&self, ground: &dyn Fn(f64, f64) -> f64) -> f64 {
        let step = 0.25_f64.to_radians();
        let mut low = 0.0;
        while low < FRAC_PI_2 && self.clearance(low, ground) <= 0.0 {
            low += step;
        }
        while low < MAX_TILT && self.clearance(low + step, ground) > 0.0 {
            low += step;
        }
        if low >= MAX_TILT {
            return MAX_TILT;
        }
        let mut high = low + step;
        for _ in 0..32 {
            let mid = 0.5 * (low + high);
            if self.clearance(mid, ground) > 0.0 {
                low = mid;
            } else {
                high = mid;
            }
        }
        high
    }

    /// Seconds from `(theta, omega)` to the first strike.
    fn seconds_from(&self, mut theta: f64, mut omega: f64) -> f64 {
        let mut time = 0.0;
        while theta < self.rest && time < 60.0 {
            omega += self.pull(theta) * STEP;
            theta += omega * STEP;
            time += STEP;
        }
        time
    }

    /// Seconds from upright to the first strike under a push of `omega`.
    fn seconds_to_ground(&self, omega: f64) -> f64 {
        self.seconds_from(0.0, omega)
    }

    /// The push that brings the tree down within `FALL_SECONDS`.
    fn kick(&self) -> f64 {
        let natural = self.seconds_to_ground(KICK);
        let wanted = natural.clamp(FALL_SECONDS.0, FALL_SECONDS.1);
        if natural == wanted {
            return KICK;
        }
        // A harder push falls sooner; halve on the push's logarithm.
        let (mut soft, mut hard) = (1e-6_f64, 10.0_f64);
        for _ in 0..48 {
            let mid = (soft * hard).sqrt();
            if self.seconds_to_ground(mid) > wanted {
                soft = mid;
            } else {
                hard = mid;
            }
        }
        hard
    }

    /// Advances the fall by `dt` seconds, however long the frame was, and
    /// says whether the tree moved. A fall ends, so the steps do.
    pub fn step(&mut self, dt: f64) -> bool {
        if self.state != FellState::Falling || !(dt.is_finite() && dt > 0.0) {
            return false;
        }
        self.bank += dt;
        // A whole number of steps summed in floats may fall a hair short.
        while self.bank >= STEP * (1.0 - 1e-9) && self.state == FellState::Falling {
            self.bank -= STEP;
            if !self.struck {
                self.elapsed += STEP;
            }
            self.omega += self.pull(self.theta) * STEP;
            self.theta += self.omega * STEP;
            if self.theta >= self.rest {
                self.struck = true;
                self.theta = self.rest;
                self.omega *= -RESTITUTION;
                if self.omega.abs() < SETTLE_SPEED {
                    self.omega = 0.0;
                    self.state = FellState::Resting;
                }
            }
        }
        true
    }

    /// Refits the fall to the tree as it now stands in the forest: its
    /// envelope, and so the angle it lies at. If the refitted taller tree
    /// would miss `FALL_SECONDS.1`, its angular speed is nudged up to keep
    /// first strike inside the fall window.
    pub fn regrow(&mut self, shape: FellShape, ground: &dyn Fn(f64, f64) -> f64) {
        self.shape = shape;
        self.cut = shape.sawn_at(self.cut);
        self.rest = self.rest_angle(ground);
        self.theta = match self.state {
            FellState::Resting => self.rest,
            _ => self.theta.min(self.rest),
        };
        if self.state == FellState::Falling && !self.struck && self.theta < self.rest {
            let budget = (FALL_SECONDS.1 - self.elapsed).max(STEP);
            if self.seconds_from(self.theta, self.omega) > budget {
                let (mut soft, mut hard) = (self.omega.max(1e-6), 10.0_f64);
                for _ in 0..48 {
                    let mid = (soft * hard).sqrt();
                    if self.seconds_from(self.theta, mid) > budget {
                        soft = mid;
                    } else {
                        hard = mid;
                    }
                }
                self.omega = hard;
            }
        }
    }

    /// Clears a lying log and leaves the stump. A standing or still falling
    /// tree is left as it is.
    pub fn clear_log(&mut self) -> bool {
        let lying = self.state == FellState::Resting;
        if lying {
            self.state = FellState::StumpOnly;
        }
        lying
    }

    /// The envelope's spheres while the tree moves, each with the velocity
    /// `omega x r` of its centre; none once it lies.
    pub fn spheres(&self, tree: usize) -> Vec<FellSphere> {
        if self.state != FellState::Falling {
            return Vec::new();
        }
        let (sin, cos) = self.theta.sin_cos();
        let narrow = |v: Vec3| [v.x as f32, v.y as f32, v.z as f32];
        self.envelope()
            .iter()
            .map(|s| {
                let speed = self.omega * s.along;
                let along = Vec3::new(cos * self.aim[0], -sin, cos * self.aim[1]);
                FellSphere {
                    tree,
                    centre: narrow(self.point(s.along, self.theta)),
                    radius: s.radius as f32,
                    velocity: narrow(along * speed),
                }
            })
            .collect()
    }
}
