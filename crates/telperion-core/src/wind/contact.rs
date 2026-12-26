//! Contacts an actor presses into a tree: spheres with a push, held by the
//! wind solver and turned into a moment on every limb whose deformed chord
//! passes inside them (`interactive-limb-contact-response`).

use super::{
    math::{Quat, V3},
    Limb,
};
use crate::{math::Vec3, Error, Result};

#[cfg(test)]
mod tests;

/// Floats per packed contact: `cx, cy, cz, radius, px, py, pz`.
const PACKED: usize = 7;

/// One sphere pressing on a tree, in the space of the solver that holds it.
/// `push` is a force of 400 newtons a unit. Centre and push are held in `f64`,
/// so a forest turning a valid contact into a tree's frame never leaves the
/// range it was given in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Contact {
    pub(super) centre: [f64; 3],
    pub(super) radius: f32,
    pub(super) push: [f64; 3],
}

impl Contact {
    /// Refuses a non-finite centre or push, and a radius that is not finite
    /// and positive, naming the member and its value.
    pub fn new(centre: [f32; 3], radius: f32, push: [f32; 3]) -> Result<Self> {
        let refused = |field, value| Err(Error::InvalidValue { field, value });
        if !centre.iter().all(|v| v.is_finite()) {
            return refused("contact.centre", format!("{centre:?}"));
        }
        if !radius.is_finite() || radius <= 0.0 {
            return refused("contact.radius", format!("{radius}"));
        }
        if !push.iter().all(|v| v.is_finite()) {
            return refused("contact.push", format!("{push:?}"));
        }
        Ok(Self {
            centre: wide(centre),
            radius,
            push: wide(push),
        })
    }

    /// This contact as another frame sees it: its centre through `point` and
    /// its push through `direction`, both in `f64`, so a forest turning a
    /// valid world contact into a tree's own frame cannot overflow.
    pub fn in_frame(self, point: impl Fn(Vec3) -> Vec3, direction: impl Fn(Vec3) -> Vec3) -> Self {
        let v = |a: [f64; 3]| Vec3::new(a[0], a[1], a[2]);
        let a = |v: Vec3| [v.x, v.y, v.z];
        Self {
            centre: a(point(v(self.centre))),
            radius: self.radius,
            push: a(direction(v(self.push))),
        }
    }

    /// Centre, radius and push, for a solver on another thread: `from_parts`
    /// reads back this very contact.
    pub fn parts(&self) -> [f64; PACKED] {
        let ([x, y, z], [px, py, pz]) = (self.centre, self.push);
        [x, y, z, f64::from(self.radius), px, py, pz]
    }

    /// The contact `parts` names, refused as `new` refuses one.
    pub fn from_parts(parts: [f64; PACKED]) -> Result<Self> {
        let [x, y, z, radius, px, py, pz] = parts;
        let whole = parts.iter().all(|v| v.is_finite()) && radius as f32 > 0.0;
        whole
            .then_some(Self {
                centre: [x, y, z],
                radius: radius as f32,
                push: [px, py, pz],
            })
            .ok_or_else(|| Error::InvalidValue {
                field: "contact.parts",
                value: format!("{parts:?}"),
            })
    }

    /// Reads contacts packed as `PACKED` floats each, refusing the whole
    /// array when its length is not a multiple of `PACKED` or any contact
    /// is invalid.
    pub fn unpack(packed: &[f32]) -> Result<Vec<Self>> {
        if packed.len() % PACKED != 0 {
            return Err(Error::InvalidValue {
                field: "packed contacts",
                value: format!("{} floats, not {PACKED} each", packed.len()),
            });
        }
        packed
            .chunks_exact(PACKED)
            .map(|c| Self::new([c[0], c[1], c[2]], c[3], [c[4], c[5], c[6]]))
            .collect()
    }
}

/// Contact arithmetic runs in `f64`: any finite `f32` centre or push, and
/// any number of them, then squares and sums without overflow.
pub(super) type D3 = [f64; 3];

fn d3(v: V3) -> D3 {
    [v.0 as f64, v.1 as f64, v.2 as f64]
}
fn wide(a: [f32; 3]) -> D3 {
    a.map(f64::from)
}
fn add(a: D3, b: D3) -> D3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn scale(a: D3, s: f64) -> D3 {
    a.map(|v| v * s)
}
fn dot(a: D3, b: D3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: D3, b: D3) -> D3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn rotate(q: Quat, v: D3) -> D3 {
    let qv = [q.0 as f64, q.1 as f64, q.2 as f64];
    let t = scale(cross(qv, v), 2.0);
    add(add(v, scale(t, q.3 as f64)), cross(qv, t))
}

/// Newtons a unit of push presses a limb with: the Studio brush's 8 units,
/// held, lean a bough as thick as a forearm about half a metre at its tip,
/// the reach such a push had when a bough gave to it as it gives to wind.
pub(super) const NEWTONS: f32 = 400.0;
/// How fast a held limb follows the hand that holds it, in rad/s, without
/// overshoot. Its own slower swing takes over as the hand lets go.
const HAND: f32 = 10.0;

/// How far from the segment from `base` along `chord` contact `c` stands,
/// squared, and how far along the segment the nearest point is.
fn apart_sq(c: &Contact, base: D3, chord: D3) -> (f64, f64) {
    let rel = add(c.centre, scale(base, -1.0));
    let s = (dot(rel, chord) / dot(chord, chord).max(1e-12)).clamp(0.0, 1.0);
    let off = add(rel, scale(chord, -s));
    (dot(off, off), s)
}

/// Whether a contact reaches within `reach` of the segment from `base`
/// along `chord`.
pub(super) fn near(contacts: &[Contact], base: V3, chord: V3, reach: f32) -> bool {
    let (base, chord) = (d3(base), d3(chord));
    let within = |c: &Contact| f64::from(c.radius) + f64::from(reach);
    contacts
        .iter()
        .any(|c| apart_sq(c, base, chord).0 < within(c).powi(2))
}

impl Limb {
    /// From this limb's base to its tip, as it stands bent now.
    pub(super) fn chord(&self) -> V3 {
        let half = Quat::from_rotvec(self.bend.scale(0.5));
        let chord = half.rotate(self.dir.scale(1.0 / self.inv_len));
        self.base_quat.rotate(chord)
    }

    /// The moment the contacts put on this limb, in its rest space, or `None`
    /// when none reaches its deformed chord. A contact weighs `(1 - d/r)^2` at
    /// distance `d` from the chord, and turns the limb by `give` radians a
    /// unit of push at its midpoint, as the wind's drag acts there, so a push
    /// at chord fraction `s` carries `2s` times that. It holds the limb by
    /// `1 - d²/r²`.
    pub(super) fn pressed(&mut self, contacts: &[Contact], give: f32) -> Option<D3> {
        self.held = 0.0;
        if contacts.is_empty() {
            return None;
        }
        let (base, chord) = (d3(self.base_world), d3(self.chord()));
        let mut sum = None;
        for c in contacts {
            let (gap, s) = apart_sq(c, base, chord);
            let r = c.radius as f64;
            if gap >= r * r {
                continue;
            }
            let push = scale(c.push, 2.0 * s * (1.0 - gap.sqrt() / r).powi(2));
            sum = Some(sum.map_or(push, |a| add(a, push)));
            self.held = self.held.max((1.0 - gap / (r * r)) as f32);
        }
        let push = scale(rotate(self.base_quat.conj(), sum?), give as f64);
        Some(cross(d3(self.dir), push))
    }

    /// One step of `dt` seconds toward `target`, by semi-implicit Euler on
    /// the underdamped spring-damper θ'' = ω0² (target - θ) - 2 ζ ω0 θ'. A
    /// limb a contact holds follows it at the hand's rate, by how firmly it
    /// is held: a push moves wood as fast as the hand does, whatever rate the
    /// limb sways at once it is let go.
    pub(super) fn swing(&mut self, target: V3, omega0: f32, dt: f32) {
        let w0 = omega0 + self.held * (HAND - omega0).max(0.0);
        let zeta = self.zeta + self.held * (1.0 - self.zeta);
        let acc = target
            .sub(self.bend)
            .scale(w0 * w0)
            .sub(self.vel.scale(2.0 * zeta * w0));
        self.vel = self.vel.add(acc.scale(dt));
        self.bend = self.bend.add(self.vel.scale(dt));
    }
}

/// The wind's `torque` and the contacts' `moment`, saturated toward `cap`
/// as the wind's alone is (`saturate_vec`).
pub(super) fn saturate(torque: V3, moment: D3, cap: f32) -> V3 {
    let t = add(d3(torque), moment);
    let m = dot(t, t).sqrt();
    if m <= 1e-6 || cap <= 1e-6 {
        return V3::ZERO;
    }
    let k = 1.0 / (1.0 + m / cap as f64);
    V3((t[0] * k) as f32, (t[1] * k) as f32, (t[2] * k) as f32)
}
