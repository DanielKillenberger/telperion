//! What the wood too fine to be a limb of its own does (`gpu-twig-brush-flex`).
//! Twigs, and the leaves on them, ride their limb's pose rigidly; here they
//! also turn about their foot on it, from two sources the solver integrates:
//!
//! - each limb's **whip**, one damped oscillator its twigs lag behind the
//!   limb's frame by, so they trail a bough that starts, overshoot one that
//!   stops and settle after it;
//! - a ring of eight **contact impulses**, each a contact's axis and radius
//!   with the deflection it presses in, ringing on after the contact lets go.
//!
//! A twig is known to a shader only as a point its limb poses, so its foot
//! is the nearest point of the limb's chord, moved out to the limb's own
//! wood (`TwigPose::core`), and the twig is the straight lever from there.
//! Everything on one such line bends as one cantilever: a contact weighs on
//! the whole line out to the limb's `reach`, and the line turns evenly over
//! the inner `BEND` of that reach, an arc that leaves the limb as it rests
//! on it, and runs straight beyond, so no length of it changes.
//!
//! The shaders draw both in `eval_limb` (`wind.wgsl`); `flex` is that
//! arithmetic on the CPU. All of it is exactly zero on a tree nothing moves.

use super::{
    math::{clamp_vec, Quat, V3},
    LimbPose,
};

mod ring;

pub use ring::TwigContactRing;

/// Contact impulses the ring holds at once.
pub const TWIG_SLOTS: usize = 8;
/// Damping ratio of a twig: it overshoots rest by about half and is still
/// within three swings.
const ZETA: f32 = 0.22;
/// A twig's natural frequency in rad/s (2.5 Hz) on wood of middling
/// stiffness; the tree's own stiffness scales it.
const OMEGA: f32 = 16.0;
/// The slowest a limb's twigs lag it at, as a share of `OMEGA`.
const SLOWEST: f32 = 0.3;
/// How far above its limb's frequency a limb's twigs swing.
const ABOVE_LIMB: f32 = 1.8;
/// The most a limb's twigs lag it by, in radians.
const MAX_WHIP: f32 = 0.35;
/// The most a twig turns from everything on it, in radians (`wind.wgsl`).
const MAX_FLEX: f32 = 0.6;
/// The share of a limb's reach its twigs bend over (`wind.wgsl`).
const BEND: f32 = 0.5;

/// One limb's twigs as a shader reads them beside its `LimbPose` (32 bytes).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(feature = "bytemuck", derive(bytemuck::Pod, bytemuck::Zeroable))]
pub struct TwigPose {
    /// The twigs' lag behind the limb: a rotation vector in radians, in
    /// rest-limb space.
    pub whip: [f32; 3],
    /// The radius round the limb's chord its own wood stays within, in
    /// metres. Nothing inside it flexes; a twig's lever starts on it.
    pub core: f32,
    /// How far past `core` the limb's twigs and their leaves reach, in
    /// metres: the length of the line a contact weighs on.
    pub reach: f32,
    /// How far along the limb's chord, from its collar, the root wood that
    /// rides it stands, in metres: wood at or before it is in the ground's
    /// hold and never flexes. Zero on a limb that bears no root.
    pub root: f32,
    pub reserved: [f32; 2],
}

/// One contact impulse as a shader reads it (48 bytes): a capsule in the
/// tree's space and the deflection ringing in it.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(feature = "bytemuck", derive(bytemuck::Pod, bytemuck::Zeroable))]
pub struct TwigImpulseSlot {
    /// Where the contact's axis starts (xyz) and its radius (w). A free slot
    /// is all zero.
    pub start: [f32; 4],
    /// The axis from its start to its end (xyz) and one over its squared
    /// length (w); all zero for a sphere.
    pub span: [f32; 4],
    /// The deflection at the axis, along the push: radians a twig standing
    /// across it turns by (xyz).
    pub flex: [f32; 4],
}

fn xyz(a: [f32; 4]) -> V3 {
    V3(a[0], a[1], a[2])
}

/// The squared distance between the segment from `p` along `u` and the one
/// from `q` along `v`, where `inverse` is one over `v`'s squared length, or
/// zero for a `v` of no length.
fn apart_sq(p: V3, u: V3, q: V3, v: V3, inverse: f32) -> f32 {
    let r = p.sub(q);
    let a = u.len_sq();
    let inv_a = if a > 0.0 { 1.0 / a } else { 0.0 };
    let (b, c, f) = (u.dot(v), u.dot(r), v.dot(r));
    let denom = a - b * b * inverse;
    let mut s = if denom > 1e-9 {
        ((b * f * inverse - c) / denom).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let mut t = (b * s + f) * inverse;
    if t < 0.0 {
        t = 0.0;
        s = (-c * inv_a).clamp(0.0, 1.0);
    } else if t > 1.0 {
        t = 1.0;
        s = ((b - c) * inv_a).clamp(0.0, 1.0);
    }
    r.add(u.scale(s)).sub(v.scale(t)).len_sq()
}

/// The rotation the impulses in `slots` turn a twig by: `foot` is where its
/// lever starts, `along` its unit direction and `reach` its length. A slot
/// weighs `(1 - d²/r²)²` at distance `d` between its axis and that line,
/// level under the brush's middle so a spray of twigs there turns together,
/// and turns the lever toward its deflection.
fn pressed_turn(slots: &[TwigImpulseSlot], foot: V3, along: V3, reach: f32) -> V3 {
    let mut turn = V3::ZERO;
    for slot in slots {
        let radius = slot.start[3];
        if radius <= 0.0 {
            continue;
        }
        let gap = apart_sq(
            foot,
            along.scale(reach),
            xyz(slot.start),
            xyz(slot.span),
            slot.span[3],
        );
        // Divided twice: a radius single precision cannot square still weighs.
        let weight = 1.0 - gap / radius / radius;
        if weight > 0.0 {
            turn = turn.add(along.cross(xyz(slot.flex)).scale(weight * weight));
        }
    }
    turn
}

/// Where the rest point `point` stands on its limb, in rest-limb space: how
/// far along the chord the nearest point of it lies, and the lever from
/// there to the point. `TwigPose::core` of that lever is the limb's own.
pub(super) fn lever(pose: &LimbPose, point: [f32; 3]) -> (f32, V3) {
    let dir = xyz(pose.dir);
    let rel = V3(point[0], point[1], point[2]).sub(xyz(pose.base_rest));
    let len = 1.0 / pose.base_rest[3].max(1e-6);
    let along = rel.dot(dir).clamp(0.0, len);
    (along, rel.sub(dir.scale(along)))
}

/// The share of its flex the wood standing `along` its limb's chord takes:
/// none at or before the limb's root wood, all of it a core's width past.
fn free(twig: &TwigPose, along: f32) -> f32 {
    if twig.root > 0.0 {
        ((along - twig.root) / twig.core).clamp(0.0, 1.0)
    } else {
        1.0
    }
}

/// Where a lever of `length` along `along` ends once `turn` bends it, and
/// the turn it has made there: a circular arc over its first `bend` metres,
/// turning evenly up to `turn`, and straight on from there.
fn bent(along: V3, length: f32, bend: f32, turn: V3) -> (V3, V3) {
    let arc = length.min(bend);
    let here = turn.scale(arc / bend);
    let half = 0.5 * here.len();
    let chord = if half > 1e-3 { half.sin() / half } else { 1.0 };
    let elbow = Quat::from_rotvec(here.scale(0.5)).rotate(along);
    let beyond = Quat::from_rotvec(here).rotate(along);
    let end = elbow.scale(arc * chord).add(beyond.scale(length - arc));
    (end, here)
}

/// Where a limb's `pose`, its twigs' lag and the contact impulses in `slots`
/// carry the rest point `point`, and the rotation they turn it by: what
/// `eval_limb` draws. Wood within the limb's `core`, and its root wood,
/// take the pose alone; past them a point rides its lever, which bends from
/// its foot on the core as a cantilever and keeps its length.
pub fn flex(
    pose: &LimbPose,
    twig: &TwigPose,
    slots: &[TwigImpulseSlot],
    point: [f32; 3],
) -> ([f32; 3], [f32; 4]) {
    pose.anchor(point, flex_bearer(pose, twig, slots, point))
}

fn flex_bearer(
    pose: &LimbPose,
    twig: &TwigPose,
    slots: &[TwigImpulseSlot],
    point: [f32; 3],
) -> ([f32; 3], [f32; 4]) {
    let (at, rot) = pose.bearer_pose(point);
    let (stands, out) = lever(pose, point);
    let far = out.len();
    let lever_len = far - twig.core;
    let free = free(twig, stands);
    let whip = V3(twig.whip[0], twig.whip[1], twig.whip[2]);
    let pressing = slots.iter().any(|s| s.start[3] > 0.0);
    if lever_len <= 0.0 || free == 0.0 || !(pressing || whip.len_sq() > 0.0) {
        return (at, rot);
    }
    let frame = Quat(rot[0], rot[1], rot[2], rot[3]);
    let foot = V3(at[0], at[1], at[2]);
    let along = frame.rotate(out.scale(1.0 / far));
    let lever = along.scale(lever_len);
    let reach = twig.reach.max(lever_len);
    let turn = frame
        .rotate(whip)
        .add(pressed_turn(slots, foot.sub(lever), along, reach));
    // A twig's twist about its own line moves nothing on it.
    let turn = clamp_vec(turn.sub(along.scale(turn.dot(along))), MAX_FLEX).scale(free);
    if turn.len_sq() == 0.0 {
        return (at, rot);
    }
    let (end, here) = bent(along, lever_len, BEND * reach, turn);
    let moved = foot.add(end.sub(lever));
    (
        [moved.0, moved.1, moved.2],
        Quat::from_rotvec(here).mul(frame).normalize().arr(),
    )
}

/// A turn of `turned` radians in `dt` seconds as a rate. A caller's step may
/// be any positive time: one under a microsecond is timed as a microsecond,
/// so the rate stays finite.
pub(super) fn rate(turned: V3, dt: f32) -> V3 {
    turned.scale(1.0 / dt.max(1e-6))
}

/// One limb's twigs in the solver: the oscillator behind `TwigPose::whip`
/// and the limb's frame rates it is driven by.
#[derive(Clone, Copy, Debug)]
pub(super) struct Twig {
    /// The natural frequency its twigs lag at (rad/s).
    omega: f32,
    whip: V3,
    rate: V3,
    /// The limb's frame's angular velocity a step ago, in its rest space.
    spin: V3,
    /// World angular velocity of the limb's collar, which its children ride.
    pub(super) base_spin: V3,
    /// How fast the limb's own bend turned this step, in its rest space.
    pub(super) bend_rate: V3,
}

impl Twig {
    /// The twigs of a limb swinging at `limb_omega` on wood of
    /// `stiffness_scale`: above their limb's frequency, within a twig's own.
    pub(super) fn new(limb_omega: f32, stiffness_scale: f32) -> Self {
        let own = OMEGA * stiffness_scale;
        Self::at((ABOVE_LIMB * limb_omega).clamp(SLOWEST * own, own))
    }

    pub(super) fn omega(&self) -> f32 {
        self.omega
    }

    /// Twigs of natural frequency `omega`, at rest.
    pub(super) fn at(omega: f32) -> Self {
        Self {
            omega,
            whip: V3::ZERO,
            rate: V3::ZERO,
            spin: V3::ZERO,
            base_spin: V3::ZERO,
            bend_rate: V3::ZERO,
        }
    }

    /// One step of the lag. `spin` is the limb's frame's angular velocity
    /// now, in its rest space: a twig keeps its own, so a change in the
    /// frame's is one in the lag's rate the other way, and the spring draws
    /// the lag back to nought.
    pub(super) fn step(&mut self, spin: V3, dt: f32) -> V3 {
        let kick = spin.sub(self.spin);
        self.spin = spin;
        let w = self.omega;
        let spring = self
            .whip
            .scale(w * w)
            .add(self.rate.scale(2.0 * ZETA * w))
            .scale(dt);
        self.rate = self.rate.sub(kick).sub(spring);
        self.whip = clamp_vec(self.whip.add(self.rate.scale(dt)), MAX_WHIP);
        self.whip
    }

    /// Goes on with a limb whose collar now turns at `base_spin` and stands at
    /// `turn`, without a kick from the change.
    pub(super) fn ride(&mut self, base_spin: V3, turn: Quat) {
        self.base_spin = base_spin;
        self.spin = turn.conj().rotate(base_spin).add(self.bend_rate);
    }

    /// Within a tenth of a milliradian of its limb and slower than a
    /// milliradian a second, as a limb is `settled`.
    pub(super) fn quiet(&self) -> bool {
        self.whip.len_sq() < 1e-8 && self.rate.len_sq() < 1e-6
    }

    pub(super) fn rest(&mut self) {
        *self = Self::at(self.omega);
    }
}
