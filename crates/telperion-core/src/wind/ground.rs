//! Continuous terrain and surface-plane contact response (`R2`).
//!
//! When a tree is standing on a slope, tilting, or felled across uneven terrain,
//! local ground planes push every penetrating limb outward along the surface
//! normal and damp tangential sliding via friction so branches compress and bend
//! visibly against the ground instead of clipping through it.

use super::math::{Quat, V3};
use crate::{Error, Result};

/// Restoring contact gain per metre of penetration into a surface plane.
const GROUND_RESTORE_GAIN: f32 = 16.0;
/// Tangential sliding friction damping gain against the plane.
const GROUND_FRICTION_GAIN: f32 = 2.5;
/// Maximum cantilever bend permitted under hard terrain compression (~66 deg),
/// wider than wind's gentle `max_rad` so underside branches flatten against terrain.
pub(super) const GROUND_MAX_RAD: f32 = 1.15;

/// One local terrain or solid surface plane in tree-local Y-up metres.
/// Free space lies on the positive side `(p - point) . normal >= 0`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GroundPlane {
    pub point: [f32; 3],
    pub normal: [f32; 3],
    pub stiffness: f32,
    pub friction: f32,
}

impl GroundPlane {
    /// Refuses non-finite values, a zero normal, non-positive stiffness, or negative friction.
    pub fn new(point: [f32; 3], normal: [f32; 3], stiffness: f32, friction: f32) -> Result<Self> {
        let refused = |field, value| Err(Error::InvalidValue { field, value });
        if !point.iter().all(|v| v.is_finite()) {
            return refused("ground_plane.point", format!("{point:?}"));
        }
        if !normal.iter().all(|v| v.is_finite()) {
            return refused("ground_plane.normal", format!("{normal:?}"));
        }
        let nlen = (normal[0] * normal[0] + normal[1] * normal[1] + normal[2] * normal[2]).sqrt();
        if !nlen.is_finite() || nlen <= 1e-8 {
            return refused("ground_plane.normal", format!("{normal:?}"));
        }
        if !stiffness.is_finite() || stiffness <= 0.0 {
            return refused("ground_plane.stiffness", format!("{stiffness}"));
        }
        if !friction.is_finite() || friction < 0.0 {
            return refused("ground_plane.friction", format!("{friction}"));
        }
        let inv = 1.0 / nlen;
        Ok(Self {
            point,
            normal: [normal[0] * inv, normal[1] * inv, normal[2] * inv],
            stiffness,
            friction,
        })
    }
}

/// Evaluates the restoring + friction moment contributed by `planes` on one
/// limb in its rest space, returning `None` when no sample along the deformed
/// limb penetrates any plane.
#[allow(clippy::too_many_arguments)]
pub(super) fn moment(
    planes: &[GroundPlane],
    base: V3,
    quat: Quat,
    dir: V3,
    bend: V3,
    vel: V3,
    len: f32,
    radius: f32,
    compliance: f32,
) -> Option<V3> {
    if planes.is_empty() {
        return None;
    }
    let mut sum = V3::ZERO;
    let mut hit = false;
    let inv_q = quat.conj();

    for plane in planes {
        let pt = V3(plane.point[0], plane.point[1], plane.point[2]);
        let n = V3(plane.normal[0], plane.normal[1], plane.normal[2]);

        for s in [0.35_f32, 0.70_f32, 1.0_f32] {
            let q_chord = Quat::from_rotvec(bend.scale(0.5 * s));
            let chord = quat.rotate(q_chord.rotate(dir.scale(s * len)));
            let p_s = base.add(chord);
            let signed_dist = p_s.sub(pt).dot(n);
            let r_s = radius * (1.0 - 0.5 * s);
            let pen = r_s - signed_dist;
            if pen <= 0.0 {
                continue;
            }
            hit = true;
            // Nonlinear stiffening cushion prevents deep ground clipping.
            let cushion = 1.0 + pen / (0.25 + r_s);
            let f_normal = n.scale(pen * cushion * GROUND_RESTORE_GAIN * plane.stiffness);

            // Tangential sliding velocity at sample `s` resisted by friction.
            let v_local = quat.rotate(vel.cross(dir.scale(s * len)));
            let v_n = n.scale(v_local.dot(n));
            let v_tan = v_local.sub(v_n);
            let fric_weight = if pen < 1.0 { pen } else { 1.0 };
            let f_fric = v_tan.scale(-plane.friction * fric_weight * GROUND_FRICTION_GAIN);

            let f_rest = inv_q.rotate(f_normal.add(f_fric));
            let sample_torque = dir.cross(f_rest).scale(2.0 * s * compliance / 3.0);
            sum = sum.add(sample_torque);
        }
    }

    hit.then_some(sum)
}
