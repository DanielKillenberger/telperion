//! Arbitrary tree body frame and inertial deceleration coupling (`R1`).
//!
//! When a tree tilts, falls, or slams into terrain, the rigid-body orientation
//! and local linear/angular accelerations inject gravity-tilt and D'Alembert
//! inertial forces (`-a_body - alpha x r_mid - omega x (omega x r_mid)`) into
//! every limb's cantilever ODE. At default stationary upright state, `active`
//! is false so the solver runs zero extra arithmetic and stays bit-identical.

use super::math::{Quat, V3};
use crate::{Error, Result};

/// Standard gravity in m/s² along world `-Y`.
const GRAVITY: f32 = 9.81;
/// Converts m/s² of specific inertial acceleration into the wind solver's
/// dimensionless force units (`1g` lateral ≈ `0.48` wind-drag units, so a
/// `3-5g` impact slam drives strong downward crown whip and elastic rebound).
pub(super) const INERTIAL_GAIN: f32 = 0.48 / GRAVITY;
/// Direct angular-acceleration torque coupling into local limb bend.
const ANGULAR_INERTIA_GAIN: f32 = 0.08;

/// Rigid-body motion of the tree's root frame, used to couple felling,
/// swinging, and ground-impact deceleration into per-limb cantilever dynamics.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BodyMotion {
    /// Unit quaternion `(x, y, z, w)` rotating world directions into tree-local space.
    pub world_to_local_quat: [f32; 4],
    /// Linear acceleration of the tree root in tree-local space (m/s²).
    pub linear_accel_local: [f32; 3],
    /// Angular velocity of the tree body in tree-local space (rad/s).
    pub angular_vel_local: [f32; 3],
    /// Angular acceleration of the tree body in tree-local space (rad/s²).
    pub angular_accel_local: [f32; 3],
}

impl Default for BodyMotion {
    fn default() -> Self {
        Self {
            world_to_local_quat: [0.0, 0.0, 0.0, 1.0],
            linear_accel_local: [0.0; 3],
            angular_vel_local: [0.0; 3],
            angular_accel_local: [0.0; 3],
        }
    }
}

impl BodyMotion {
    /// Validates finiteness and unit-normalizable quaternion; returns normalized state.
    pub fn new(
        world_to_local_quat: [f32; 4],
        linear_accel_local: [f32; 3],
        angular_vel_local: [f32; 3],
        angular_accel_local: [f32; 3],
    ) -> Result<Self> {
        let refused = |field, value| Err(Error::InvalidValue { field, value });
        if !world_to_local_quat.iter().all(|v| v.is_finite()) {
            return refused(
                "body_motion.world_to_local_quat",
                format!("{world_to_local_quat:?}"),
            );
        }
        let qn = (world_to_local_quat[0] * world_to_local_quat[0]
            + world_to_local_quat[1] * world_to_local_quat[1]
            + world_to_local_quat[2] * world_to_local_quat[2]
            + world_to_local_quat[3] * world_to_local_quat[3])
            .sqrt();
        if !qn.is_finite() || qn <= 1e-8 {
            return refused(
                "body_motion.world_to_local_quat",
                format!("{world_to_local_quat:?}"),
            );
        }
        if !linear_accel_local.iter().all(|v| v.is_finite()) {
            return refused(
                "body_motion.linear_accel_local",
                format!("{linear_accel_local:?}"),
            );
        }
        if !angular_vel_local.iter().all(|v| v.is_finite()) {
            return refused(
                "body_motion.angular_vel_local",
                format!("{angular_vel_local:?}"),
            );
        }
        if !angular_accel_local.iter().all(|v| v.is_finite()) {
            return refused(
                "body_motion.angular_accel_local",
                format!("{angular_accel_local:?}"),
            );
        }
        let inv = 1.0 / qn;
        let q = [
            world_to_local_quat[0] * inv,
            world_to_local_quat[1] * inv,
            world_to_local_quat[2] * inv,
            world_to_local_quat[3] * inv,
        ];
        Ok(Self {
            world_to_local_quat: q,
            linear_accel_local,
            angular_vel_local,
            angular_accel_local,
        })
    }

    /// True whenever the tree is tilted away from upright or undergoing
    /// linear/angular acceleration or rotation.
    #[inline]
    pub fn is_active(&self) -> bool {
        let [qx, qy, qz, _] = self.world_to_local_quat;
        let tilted = qx * qx + qy * qy + qz * qz > 1e-12;
        let moving = self
            .linear_accel_local
            .iter()
            .chain(&self.angular_vel_local)
            .chain(&self.angular_accel_local)
            .any(|&v| v != 0.0);
        tilted || moving
    }

    #[inline]
    pub(super) fn quat(&self) -> Quat {
        let [x, y, z, w] = self.world_to_local_quat;
        Quat(x, y, z, w)
    }

    /// Inertial + gravity-tilt cantilever torque on one limb in its rest space.
    ///
    /// Computes the D'Alembert fictitious acceleration at the limb's deformed
    /// midpoint `r_mid` (in tree-local coordinates relative to the root) plus
    /// the gravity shift `q_w2l * g_world - g_rest`, then converts it via
    /// `dir x f_rest * compliance` and adds the rotational Euler torque `-alpha`.
    pub(super) fn torque(
        &self,
        r_mid: V3,
        base_quat: Quat,
        dir: V3,
        compliance: f32,
        len: f32,
    ) -> V3 {
        let q_w2l = self.quat();
        let a_body = V3(
            self.linear_accel_local[0],
            self.linear_accel_local[1],
            self.linear_accel_local[2],
        );
        let omega = V3(
            self.angular_vel_local[0],
            self.angular_vel_local[1],
            self.angular_vel_local[2],
        );
        let alpha = V3(
            self.angular_accel_local[0],
            self.angular_accel_local[1],
            self.angular_accel_local[2],
        );

        // Gravity shift relative to rest upright (zero when upright).
        let g_rest = V3(0.0, -GRAVITY, 0.0);
        let g_local = q_w2l.rotate(g_rest);
        let delta_g = g_local.sub(g_rest);

        // Rigid-body point acceleration at limb midpoint: a + alpha x r + omega x (omega x r).
        let a_rot = alpha.cross(r_mid);
        let a_centrip = omega.cross(omega.cross(r_mid));
        let a_point = a_body.add(a_rot).add(a_centrip);

        // D'Alembert inertial force per unit mass + gravity tilt delta.
        let f_local = delta_g.sub(a_point).scale(INERTIAL_GAIN);
        let f_rest = base_quat.conj().rotate(f_local);

        // Rotational inertia resistance to body angular acceleration (projected off limb axis).
        let alpha_rest = base_quat.conj().rotate(alpha);
        let alpha_perp = alpha_rest.sub(dir.scale(alpha_rest.dot(dir)));
        let rot_torque = alpha_perp.scale(-ANGULAR_INERTIA_GAIN * compliance * len.sqrt());

        dir.cross(f_rest).scale(compliance).add(rot_torque)
    }
}
