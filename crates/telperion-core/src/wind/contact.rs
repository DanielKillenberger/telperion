//! Contacts an actor presses into a tree: spheres with a push, held by the
//! wind solver and turned into a moment on every limb whose deformed chord
//! passes inside them (`interactive-limb-contact-response`).

use super::math::{Quat, V3};
use crate::{math::Vec3, Error, Result};

#[cfg(test)]
mod tests;

/// Floats per packed contact: `cx, cy, cz, radius, px, py, pz`.
const PACKED: usize = 7;

/// One sphere pressing on a tree, in the space of the solver that holds it.
/// `push` is a force in the units of the wind's drag on a limb. Centre and
/// push are held in `f64`, so a forest turning a valid contact into a
/// tree's frame never leaves the range it was given in.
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
type D3 = [f64; 3];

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

/// The moment the contacts put on one limb, in its rest space, or `None`
/// when none reaches its deformed chord. A contact weighs `(1 - d/r)^2` at
/// distance `d` from the chord; the wind's drag acts at the limb's midpoint,
/// so a push at chord fraction `s` carries `2s` times its moment.
pub(super) fn moment(
    contacts: &[Contact],
    base: V3,
    quat: Quat,
    dir: V3,
    bend: V3,
    len: f32,
    compliance: f32,
) -> Option<D3> {
    let mut sum = None;
    for c in contacts {
        let chord = d3(quat.rotate(Quat::from_rotvec(bend.scale(0.5)).rotate(dir.scale(len))));
        let rel = add(c.centre, scale(d3(base), -1.0));
        let s = (dot(rel, chord) / dot(chord, chord).max(1e-12)).clamp(0.0, 1.0);
        let off = add(rel, scale(chord, -s));
        let d = dot(off, off).sqrt();
        let r = c.radius as f64;
        if d >= r {
            continue;
        }
        let push = scale(c.push, (1.0 - d / r).powi(2));
        let m = scale(
            cross(d3(dir), rotate(quat.conj(), push)),
            2.0 * s * compliance as f64,
        );
        sum = Some(sum.map_or(m, |a| add(a, m)));
    }
    sum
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
