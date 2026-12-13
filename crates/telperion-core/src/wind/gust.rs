//! The wind a limb stands in: travelling gust fronts, rolling eddies and the
//! drag they put on wood.
use super::math::V3;

/// Evaluate asymmetric turbulent wind force vector `(fx, fy, fz)` and scalar
/// instantaneous local gust intensity at world position `pos` and elapsed `t`.
pub(super) fn turbulent_wind(
    pos: V3,
    t: f32,
    strength: f32,
    dir: (f32, f32),
    gust: f32,
) -> (V3, f32) {
    let (dx, dz) = dir;
    let (px, pz) = (-dz, dx);
    // Gust fronts travel across the crown at physical wind convection speed (m/s).
    let advect = 3.5 + 8.5 * strength;
    let xi = t - (pos.0 * dx + pos.2 * dz) / advect;
    let eta = (pos.0 * px + pos.2 * pz) / 10.0;
    let h_phase = pos.1 * 0.09;

    // Asymmetric macro gust wave (~7-10 s irregular fronts): quiet lulls,
    // steep rising gust fronts, slower trailing decay (fast multiply, no powf).
    let macro_raw = 0.5 + 0.5 * (0.68 * xi + 0.55 * (0.29 * xi + 1.3).sin()).sin();
    let macro_front = macro_raw * macro_raw;
    // Secondary rolling eddies at incommensurate ratios (never loops periodically).
    let mid_raw = 0.5 + 0.5 * (1.23 * xi + 1.3 * eta + 0.5 * (0.53 * xi - 0.8 * eta).sin()).sin();
    let mid_front = mid_raw * mid_raw.sqrt();
    // Fine canopy-scale eddy turbulence.
    let eddy =
        0.55 * (2.13 * xi + 2.1 * eta + h_phase).sin() + 0.45 * (3.37 * xi - 1.7 * eta + 0.7).sin();

    // Wind speed along prevailing direction: strictly >= 0 (never reverses upwind).
    let g = 0.45 + 0.95 * gust;
    let base_speed = strength * 0.52;
    let gust_surge = strength * g * (1.25 * macro_front + 0.58 * mid_front + 0.18 * eddy);
    let v_along = (base_speed + gust_surge).max(0.0);

    // Crosswind vortex shedding and buffeting (zero-mean lateral eddies).
    let cross_eddy = 0.58 * (1.03 * xi + 1.7 * eta + 2.4).sin()
        + 0.42 * (1.97 * xi - 2.1 * eta + 0.5 + h_phase).sin();
    let v_perp = strength * (0.28 + 0.48 * gust) * (0.45 + 0.85 * macro_front) * cross_eddy;

    // Aerodynamic drag F ∝ |V|^0.5 * V (~V^1.5): strong gusts slam heavily into
    // trunk and boughs, then drop cleanly in lulls so timber swings back with weight.
    let v_mag = (v_along * v_along + v_perp * v_perp).sqrt();
    let drag_scale = 1.65 * v_mag.sqrt();
    let drag_along = drag_scale * v_along;
    let drag_perp = drag_scale * v_perp;

    // Vertical aerodynamic down-push + turbulent buffeting so boughs aligned
    // directly with or against the wind visibly dip and bob in 3D.
    let vert_eddy = 0.6 * (1.47 * xi - 1.5 * eta + 1.7).sin() + 0.4 * (2.61 * xi + 2.1 * eta).sin();
    let f_y = -0.28 * drag_along + 0.30 * drag_scale * strength * g * vert_eddy;

    let force = V3(
        dx * drag_along + px * drag_perp,
        f_y,
        dz * drag_along + pz * drag_perp,
    );
    let local_gust = (v_along + 0.4 * v_perp.abs()).clamp(0.0, 2.8);
    (force, local_gust)
}
