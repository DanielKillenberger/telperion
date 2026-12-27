//! Lightweight per-tree 1-cantilever trunk spring-damper ODE for Mid/Far tiers.

use telperion_core::{motion::MotionRig, surface::Bounds};
use telperion_materials::inputs::bark_place;

use super::ForestTreeGpu;
use crate::forest::TreePlacement;

/// Horizontal gust convection speed (m/s) for upwind-to-downwind phase lag.
pub(crate) const FAR_WIND_WAVE_SPEED: f32 = 8.0;

/// Per-tree 1-cantilever trunk ODE integrating local tip bend `(bend_x, bend_z)`
/// with upwind-to-downwind spatial gust lag (`FAR_WIND_WAVE_SPEED = 8.0 m/s`).
#[derive(Clone, Copy, Debug)]
pub(crate) struct FarWindState {
    pub bend_x: f32,
    pub bend_z: f32,
    pub vel_x: f32,
    pub vel_z: f32,
    pub omega0: f32,
    pub zeta: f32,
    pub compliance: f32,
    pub max_rad: f32,
    pub inv_height: f32,
    pos_x: f32,
    pos_z: f32,
    sin_yaw: f32,
    cos_yaw: f32,
    bark: f32,
    last_time: f32,
    active: bool,
}

impl FarWindState {
    /// Carry the spring state across growth while adopting the new trunk's rig.
    pub(crate) fn resume(&mut self, old: Self) {
        self.bend_x = old.bend_x;
        self.bend_z = old.bend_z;
        self.vel_x = old.vel_x;
        self.vel_z = old.vel_z;
        self.last_time = old.last_time;
        self.active = old.active;
    }

    pub(crate) fn new(
        placement: TreePlacement,
        motion: MotionRig,
        local_bounds: Bounds,
        bark_seed: u32,
    ) -> Self {
        let [turn, rise] = bark_place(bark_seed);
        let height = motion
            .height
            .max((local_bounds.max.y - local_bounds.min.y) as f32)
            .max(0.5);
        let (sin_y, cos_y) = placement.yaw_rad.sin_cos();
        let omega0 = motion.trunk_freq.clamp(0.55, 2.8);
        let compliance = ((motion.trunk_compliance / height) * 4.0).clamp(0.08, 0.28);
        let max_rad = (0.18 + compliance * 0.55).clamp(0.20, 0.36);
        Self {
            bend_x: 0.0,
            bend_z: 0.0,
            vel_x: 0.0,
            vel_z: 0.0,
            omega0,
            zeta: 0.24,
            compliance,
            max_rad,
            inv_height: 1.0 / height,
            pos_x: placement.position.x as f32,
            pos_z: placement.position.z as f32,
            sin_yaw: sin_y as f32,
            cos_yaw: cos_y as f32,
            // Two whole numbers under 4096 (`chart.wgsl`, `bark_place`).
            bark: 4096.0 * (4096.0 * turn) + 512.0 * rise,
            last_time: 0.0,
            active: false,
        }
    }

    pub(crate) fn wind_sway(&self) -> [f32; 4] {
        [self.bend_x, self.bend_z, self.bark, self.inv_height]
    }

    pub(crate) fn reset(&mut self) -> bool {
        self.last_time = 0.0;
        if !self.active {
            return false;
        }
        self.active = false;
        self.bend_x = 0.0;
        self.bend_z = 0.0;
        self.vel_x = 0.0;
        self.vel_z = 0.0;
        true
    }

    /// Advances the 1-cantilever ODE to world clock `seconds` using precomputed
    /// world wind unit vector `(world_dx, world_dz) = (cos θ, sin θ)`.
    #[inline]
    pub(crate) fn step_with_dir(
        &mut self,
        seconds: f32,
        strength: f32,
        world_dx: f32,
        world_dz: f32,
        gust: f32,
    ) {
        if strength <= 0.0 {
            self.reset();
            return;
        }
        let lag = (self.pos_x * world_dx + self.pos_z * world_dz) * (1.0 / FAR_WIND_WAVE_SPEED);
        let t_local = seconds - lag;
        let local_dx = world_dx * self.cos_yaw - world_dz * self.sin_yaw;
        let local_dz = world_dx * self.sin_yaw + world_dz * self.cos_yaw;
        let cross_eta = (-world_dz * self.pos_x + world_dx * self.pos_z) * 0.1;

        let first_jump = !self.active && seconds > 0.1;
        let was_active = self.active;
        self.active = true;

        if first_jump {
            let span = seconds.min(3.0);
            let steps = ((span * 15.0).ceil() as u32).clamp(1, 32);
            let dt = span / steps as f32;
            let start = t_local - span;
            for k in 1..=steps {
                self.substep(
                    dt,
                    start + dt * k as f32,
                    cross_eta,
                    strength,
                    local_dx,
                    local_dz,
                    gust,
                );
            }
        } else {
            let mut dt = if was_active {
                (t_local - self.last_time).clamp(0.0, 0.1)
            } else {
                seconds.clamp(0.0, 0.1)
            };
            if dt <= 0.0 {
                dt = 1.0 / 60.0;
            }
            if dt > 0.04 {
                let half = 0.5 * dt;
                self.substep(
                    half,
                    t_local - half,
                    cross_eta,
                    strength,
                    local_dx,
                    local_dz,
                    gust,
                );
                self.substep(half, t_local, cross_eta, strength, local_dx, local_dz, gust);
            } else {
                self.substep(dt, t_local, cross_eta, strength, local_dx, local_dz, gust);
            }
        }
        self.last_time = t_local;
    }

    #[allow(clippy::too_many_arguments)]
    #[inline]
    fn substep(&mut self, dt: f32, xi: f32, eta: f32, strength: f32, dx: f32, dz: f32, gust: f32) {
        let macro_raw = 0.5 + 0.5 * (0.68 * xi + 0.55 * (0.29 * xi + 1.3).sin()).sin();
        let macro_front = macro_raw * macro_raw;
        let eddy = (1.23 * xi + 1.3 * eta).sin();
        let g = 0.45 + 0.95 * gust;
        let v_along =
            (strength * (0.52 + g * (1.25 * macro_front + 0.40 * (0.5 + 0.5 * eddy)))).max(0.0);
        let v_perp = strength * (0.28 + 0.48 * gust) * (0.45 + 0.85 * macro_front) * eddy;
        let v_mag = (v_along * v_along + v_perp * v_perp).sqrt();
        let drag = 1.65 * v_mag.sqrt();
        let fa = drag * v_along;
        let fp = drag * v_perp;
        let fx = (dx * fa - dz * fp) * self.compliance;
        let fz = (dz * fa + dx * fp) * self.compliance;

        let fm = (fx * fx + fz * fz).sqrt();
        let sat = if fm > 1e-6 {
            (fm / (1.0 + fm / self.max_rad)) / fm
        } else {
            0.0
        };
        let tx = fx * sat;
        let tz = fz * sat;

        let w0 = self.omega0;
        let w2 = w0 * w0;
        let damp = 2.0 * self.zeta * w0;
        self.vel_x += (w2 * (tx - self.bend_x) - damp * self.vel_x) * dt;
        self.vel_z += (w2 * (tz - self.bend_z) - damp * self.vel_z) * dt;
        self.bend_x += self.vel_x * dt;
        self.bend_z += self.vel_z * dt;
        let cap = self.max_rad * 1.25;
        let bm = (self.bend_x * self.bend_x + self.bend_z * self.bend_z).sqrt();
        if bm > cap && bm > 1e-6 {
            let s = cap / bm;
            self.bend_x *= s;
            self.bend_z *= s;
        }
    }
}

impl AsMut<FarWindState> for FarWindState {
    fn as_mut(&mut self) -> &mut FarWindState {
        self
    }
}

/// Steps all far-wind states and writes updated `wind_sway` into `trees`.
/// Returns `true` if any tree's wind pose changed.
pub(crate) fn step_far_wind<S: AsMut<FarWindState>>(
    states: &mut [S],
    trees: &mut [ForestTreeGpu],
    seconds: f32,
    strength: f32,
    world_dir_rad: f32,
    gust: f32,
) -> bool {
    if strength <= 0.0 {
        let mut any = false;
        for (state, tree) in states.iter_mut().zip(trees.iter_mut()) {
            let state = state.as_mut();
            if state.reset() {
                tree.wind_sway = state.wind_sway();
                any = true;
            }
        }
        return any;
    }
    let (world_dz, world_dx) = world_dir_rad.sin_cos();
    for (state, tree) in states.iter_mut().zip(trees.iter_mut()) {
        let state = state.as_mut();
        state.step_with_dir(seconds, strength, world_dx, world_dz, gust);
        tree.wind_sway = state.wind_sway();
    }
    !states.is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;
    use bytemuck::Zeroable;
    use telperion_core::math::Vec3;

    #[test]
    fn far_wind_leans_world_downwind_across_yaws_and_steps_1024_trees() {
        let bounds = Bounds {
            min: Vec3::new(-3.0, 0.0, -3.0),
            max: Vec3::new(3.0, 14.0, 3.0),
        };
        let motion = MotionRig::compute(10.0, 0.0, bounds, 0.22);

        let p_a = TreePlacement::new(Vec3::ZERO, 0.0);
        let p_b = TreePlacement::new(Vec3::ZERO, 1.37);
        let mut s_a = FarWindState::new(p_a, motion, bounds, 1);
        let mut s_b = FarWindState::new(p_b, motion, bounds, 1);
        let dir = 0.55f32;
        let (dz, dx) = dir.sin_cos();
        s_a.step_with_dir(1.5, 0.7, dx, dz, 0.5);
        s_b.step_with_dir(1.5, 0.7, dx, dz, 0.5);
        let wa = p_a.world_point(Vec3::new(f64::from(s_a.bend_x), 0.0, f64::from(s_a.bend_z)));
        let wb = p_b.world_point(Vec3::new(f64::from(s_b.bend_x), 0.0, f64::from(s_b.bend_z)));
        assert!(wa.length() > 1e-3, "wind must produce non-zero bend");
        assert!(
            (wa - wb).length() < 1e-4,
            "world bend must be yaw-invariant: wa={wa:?} wb={wb:?}"
        );

        let mut states: Vec<FarWindState> = (0..1_024)
            .map(|i| {
                let x = (i % 32) as f64 * 14.0 - 224.0;
                let z = (i / 32) as f64 * 14.0 - 224.0;
                FarWindState::new(
                    TreePlacement::new(Vec3::new(x, 0.0, z), i as f64 * 0.37),
                    motion,
                    bounds,
                    i,
                )
            })
            .collect();
        let mut trees: Vec<ForestTreeGpu> = (0..1_024).map(|_| ForestTreeGpu::zeroed()).collect();
        step_far_wind(&mut states, &mut trees, 1.0, 0.6, dir, 0.5);
        step_far_wind(&mut states, &mut trees, 1.016, 0.6, dir, 0.5);
        assert_ne!(trees[0].wind_sway[0], trees[1023].wind_sway[0]);
        assert!(step_far_wind(&mut states, &mut trees, 1.032, 0.0, dir, 0.5));
        assert!(trees
            .iter()
            .all(|t| t.wind_sway[0] == 0.0 && t.wind_sway[1] == 0.0));
        for (seed, tree) in trees.iter().enumerate() {
            let word = tree.wind_sway[2];
            let turn = (word / 4096.0).floor();
            let read = [turn / 4096.0, (word - 4096.0 * turn) / 512.0];
            assert_eq!(read, bark_place(seed as u32), "wind moved the bark");
        }
    }
}
