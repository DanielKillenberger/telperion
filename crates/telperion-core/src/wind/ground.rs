//! Continuous terrain and surface-plane contact response (`R2`).
//!
//! When a tree is standing on a slope, tilting, or felled across uneven terrain,
//! local ground planes push every penetrating limb outward along the surface
//! normal, damp tangential sliding via friction, and enforce a unilateral
//! geometric projection so underside branches compress against the terrain
//! without sustained clipping.

use super::{
    math::{clamp_vec, Quat, V3},
    Limb,
};
use crate::{Error, Result};

/// Restoring contact gain per metre of penetration into a surface plane.
const GROUND_RESTORE_GAIN: f32 = 16.0;
/// Tangential sliding friction damping gain against the plane.
const GROUND_FRICTION_GAIN: f32 = 2.5;
/// Maximum cantilever bend permitted under hard terrain compression (~66 deg),
/// wider than wind's gentle `max_rad` so underside branches flatten against terrain.
const GROUND_MAX_RAD: f32 = 1.15;
/// How far the outermost fibres of green wood stretch before they tear. Set by
/// how a felled crown lies, not from a source. A thick limb is there long
/// before a thin one.
const TEARS: f32 = 0.01;

impl Limb {
    /// The most the ground bends this limb, in radians. Bent evenly, its
    /// outermost fibres stretch by its radius over the bend's.
    pub(super) fn ground_cap(&self) -> f32 {
        let tears = TEARS / (self.radius * self.inv_len);
        tears.min(GROUND_MAX_RAD).max(self.max_rad)
    }
}

/// One local terrain or solid surface plane in tree-local Y-up metres.
/// Free space lies on the positive side `(p - point) . normal >= 0`.
/// Fields are private so every `GroundPlane` is guaranteed validated and unit-normal.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GroundPlane {
    point: [f32; 3],
    normal: [f32; 3],
    stiffness: f32,
    friction: f32,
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

    pub fn point(&self) -> [f32; 3] {
        self.point
    }

    pub fn normal(&self) -> [f32; 3] {
        self.normal
    }

    pub(super) fn at(&self) -> V3 {
        V3(self.point[0], self.point[1], self.point[2])
    }

    pub(super) fn up(&self) -> V3 {
        V3(self.normal[0], self.normal[1], self.normal[2])
    }

    pub fn stiffness(&self) -> f32 {
        self.stiffness
    }

    pub fn friction(&self) -> f32 {
        self.friction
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

/// Unilateral geometric projection resolving residual penetration after ODE
/// integration so wood stays on the free side of every ground plane (`signed_dist >= r_s`)
/// rather than settling inside terrain under spring pullback.
#[allow(clippy::too_many_arguments)]
pub(super) fn project_clearance(
    planes: &[GroundPlane],
    base: V3,
    quat: Quat,
    dir: V3,
    len: f32,
    radius: f32,
    bend_cap: f32,
    bend: &mut V3,
    vel: &mut V3,
) -> bool {
    if planes.is_empty() {
        return false;
    }
    let inv_q = quat.conj();
    let mut projected = false;

    for _iter in [0u8, 1, 2, 3] {
        let mut any_pen = false;
        for plane in planes {
            let pt = V3(plane.point[0], plane.point[1], plane.point[2]);
            let n = V3(plane.normal[0], plane.normal[1], plane.normal[2]);
            let n_rest = inv_q.rotate(n);

            for s in [1.0_f32, 0.70_f32, 0.35_f32] {
                let q_chord = Quat::from_rotvec(bend.scale(0.5 * s));
                let local_chord = q_chord.rotate(dir.scale(s * len));
                let p_s = base.add(quat.rotate(local_chord));
                let r_s = radius * (1.0 - 0.5 * s);
                let pen = r_s - p_s.sub(pt).dot(n);
                if pen <= 1e-4 {
                    continue;
                }
                // Linearized sensitivity: d(p_s · n)/d(bend) = 0.5 * s * (local_chord × n_rest).
                let grad = local_chord.cross(n_rest).scale(0.5 * s);
                let g2 = grad.len_sq();
                if g2 <= 1e-8 {
                    continue;
                }
                any_pen = true;
                projected = true;
                let step = grad.scale(pen / g2);
                *bend = clamp_vec(bend.add(step), bend_cap);

                // Cancel inward velocity component driving the limb back into the plane.
                let v_in = vel.dot(grad);
                if v_in < 0.0 {
                    *vel = vel.sub(grad.scale(v_in / g2));
                }
            }
        }
        if !any_pen {
            break;
        }
    }
    projected
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{mesh, presets::Preset, wind::WindSolver};

    /// A felled oak lies with its boughs pressed flat, the thick ones less, and
    /// its trunk straight, however deep the ground stands over it.
    #[test]
    fn the_ground_bends_no_trunk_and_a_thick_bough_little() {
        let mut family = Preset::OregonWhiteOak.parameters();
        family.age = 30.0;
        let tree = mesh::drawn(&family).unwrap();
        for (up, deep) in [(1.0f32, 0.0f32), (1.0, 0.8), (-1.0, 0.8)] {
            let mut oak = WindSolver::default();
            oak.set_tree(&tree.curve, tree.motion, tree.bounds, None, None);
            let all: Vec<u32> = (0..oak.own as u32).collect();
            let (_, along) = oak.pick_limb([0.0, 1.3, 0.0], Some(&[0])).unwrap();
            oak.isolate_parted(&all, &[(0, along)]).unwrap();
            let half = std::f32::consts::FRAC_1_SQRT_2;
            let lies = [0.0, 0.0, -up * half, half];
            oak.set_body_motion(lies, [0.0; 3], [0.0; 3], [0.0; 3])
                .unwrap();
            let at = [up * deep, 1.3, 0.0];
            let ground = GroundPlane::new(at, [up, 0.0, 0.0], 1.0, 0.4).unwrap();
            oak.apply_ground_planes(&[ground]);
            for frame in 0..600 {
                oak.advance(frame as f32 / 60.0, 0.0, 0.0, 0.0);
            }
            let trunk = oak.limbs[0].bend.len();
            assert!(trunk < 0.12, "{trunk} rad");
            let mut pressed = 0;
            for limb in &oak.limbs[1..] {
                pressed += usize::from(limb.bend.len() > limb.max_rad * 1.25);
                let stretched = limb.bend.len() * limb.radius * limb.inv_len;
                let held = limb.bend.len() <= limb.max_rad * 1.25 + 1e-4;
                assert!(held || stretched < 1.3 * TEARS, "{stretched}");
            }
            assert!(pressed > 5, "{pressed} boughs lie pressed");
        }
    }
}
