//! How a carried shoot steers from one internode to the next. Light,
//! plagiotropy and droop bend its spine, its own arch and wander sweep
//! it, and each node sets the next internode a little off the spine.
//! Every term is a trait by degree. Zero species branches.

use super::rng::{add, any_perp, cross, dot, norm, rodrigues, scale, sub, unit_f64, unit_or, V3};
use super::traits::Traits;
use crate::math::Transcendental;

/// What one shoot carries along its length, so its internodes curve
/// together instead of each drawing its own turn.
#[derive(Clone, Copy)]
pub(super) struct ShootMotion {
    /// The azimuth of the shoot's first node, in radians.
    pub phi0: f64,
    /// The shoot's own arch to its side, in radians a metre, signed.
    pub sweep_lat: f64,
    /// The shoot's own arch up or down, in radians a metre, signed.
    pub sweep_up: f64,
    /// The phase of the slow wave along the shoot, in radians.
    pub wave_phase: f64,
    /// How flat the shoot's spray lies, in `[0, 1]`.
    pub planarity: f64,
    /// `0` on a deciduous shoot, up to `1` on one clothed in old needles.
    pub evergreen: f64,
    /// The share of the species' droop this shoot takes.
    pub droop_mult: f64,
    /// The light at the shoot's bearer, in `[0, 1]`.
    pub light_level: f64,
}

/// The most a living shoot turns over a metre of itself, in radians:
/// wood bends at a radius, so a long internode may turn further than a
/// short one and a weeping whip still falls to plumb.
const TURN_RATE: f64 = 2.9;

/// The heading a shoot on `from` takes towards `to` over an internode of
/// length `ds`: the same turn while it is small, eased smoothly up to
/// `TURN_RATE` times that length. Wood does not fold, so the rest of a
/// hard turn is left to the internodes after it.
#[inline]
pub(super) fn ease_turn(from: V3, to: V3, ds: f64) -> V3 {
    let axis = cross(from, to);
    let (across, most) = (norm(axis), TURN_RATE * ds);
    if across < 1e-9 || most < 1e-9 {
        return from;
    }
    let turn = across.atan2_fixed(dot(from, to)) / most;
    let eased = most * turn / (1.0 + turn * turn).sqrt();
    unit_or(rodrigues(from, scale(axis, 1.0 / across), eased), to)
}

/// A shoot's own arch from its draw `u` in `[0, 1)`: to either side, and
/// never under two fifths of the most, so no shoot is drawn ruler straight.
#[inline]
pub(super) fn arch(u: f64) -> f64 {
    let side = 2.0 * u - 1.0;
    side.signum() * (0.4 + 0.6 * side.abs())
}

/// Advance a shoot's spine over internode `step_idx`, of length `ds` and
/// ending `step_frac` of the way along the shoot, and return the spine
/// and the internode's heading. The heading stands off the spine by the
/// node's place in the phyllotaxis, to alternate sides on a flat spray,
/// so consecutive internodes zig-zag about the curve the spine draws.
/// `fork_recoil_sgn` is the side a fork left the last joint on, or zero.
#[inline]
#[allow(clippy::too_many_arguments)]
pub(super) fn steer_step(
    spine: V3,
    g_raw: V3,
    ds: f64,
    step_idx: usize,
    step_frac: f64,
    pa: f64,
    traits: &Traits,
    step_key: u64,
    motion: ShootMotion,
    fork_recoil_sgn: f64,
) -> (V3, V3) {
    let g_perp = sub(g_raw, scale(spine, dot(g_raw, spine)));
    let gm = norm(g_perp);
    let g_dir = if gm > 1e-6 {
        scale(g_perp, 1.0 / (gm + 0.25))
    } else {
        [0.0; 3]
    };
    let horiz = unit_or([spine[0], spine[1], 0.0], any_perp(spine));
    // Plagiotropy holds the base of a shoot level and lets its tip rise.
    let plag_pull = scale(
        sub(horiz, scale(spine, dot(horiz, spine))),
        traits.twig_plagiotropy * (0.62 - 0.34 * step_frac),
    );
    let droop_raw = traits.twig_droop_at(pa) * motion.droop_mult;
    let droop_frac = droop_raw / (droop_raw + 1.10);
    // Droop grows from the collar to the tip, as on a loaded beam.
    let grav = [0.0, 0.0, -droop_raw * (0.38 + 0.96 * step_frac)];
    // A lit shoot lying low turns its tip up; one already rising, or
    // weeping, does not.
    let sky_deficit = if spine[2] < 0.32 {
        (0.32 - spine[2]) / 0.32
    } else {
        0.0
    };
    let lift = (1.6 * traits.twig_light_seek + 0.8 * traits.tropism_at(pa))
        * motion.light_level
        * sky_deficit
        * (1.0 - droop_frac)
        * (1.0 - 0.72 * motion.evergreen)
        * (0.25 + step_frac);

    // The frame across the spine: `side` level, `up_p` in the vertical
    // plane, as the fork loop builds it.
    let side = unit_or(cross(spine, [0.0, 0.0, 1.0]), any_perp(spine));
    let up_p = unit_or(cross(spine, side), any_perp(spine));

    // The shoot's own arch, and a slow wave along it that sways a weeping
    // whip off the plumb line.
    let wander = traits.wander_at(pa);
    let stiff = 1.0 - 0.74 * motion.evergreen;
    let flat = 1.0 - 0.18 * motion.planarity;
    let wave = (std::f64::consts::PI * 1.15 * step_frac + motion.wave_phase).sin_fixed();
    let lat_curve =
        motion.sweep_lat * (0.85 + 0.45 * wave) + droop_frac * 0.90 * wave * (0.55 + 0.45 * wander);
    let up_curve = motion.sweep_up * flat * (0.45 + 0.55 * wave);
    let sweep_vec = scale(add(scale(side, lat_curve), scale(up_p, up_curve)), stiff);

    let w_phi = unit_f64(step_key) * std::f64::consts::TAU;
    let w_vec = scale(
        add(
            scale(side, w_phi.cos_fixed()),
            scale(up_p, w_phi.sin_fixed() * flat),
        ),
        (0.75 * wander + 0.22) * stiff,
    );

    // The leader leans away from a fork that left on one side.
    let recoil_amp = (0.11 + 0.15 * traits.sympodial_abort + 0.08 * wander)
        * (1.0 - 0.62 * droop_frac)
        * (1.0 - 0.75 * motion.evergreen);
    let recoil_vec = scale(side, fork_recoil_sgn * recoil_amp);

    let phys = scale(
        add(
            add(scale(g_dir, traits.twig_light_seek), plag_pull),
            add(grav, [0.0, 0.0, lift]),
        ),
        ds,
    );
    // Arch, wander and recoil together saturate smoothly at half a radian,
    // so draws that happen to agree cannot fold the shoot. Light and droop
    // are not held back here.
    let org_raw = add(scale(add(sweep_vec, w_vec), ds), recoil_vec);
    let org_perp = sub(org_raw, scale(spine, dot(org_raw, spine)));
    let om = norm(org_perp);
    let org_sat = if om > 1e-9 {
        let ratio = om / 0.5;
        scale(org_perp, 1.0 / (1.0 + ratio * ratio).sqrt())
    } else {
        [0.0; 3]
    };
    let next_spine = unit_or(add(spine, add(phys, org_sat)), spine);

    // The node's offset: a spiral by the phyllotaxis, flattened to an
    // alternation as the spray is planar, and smaller as the shoot weeps
    // or carries needles.
    let symp_raw = 0.05 + 0.16 * traits.sympodial_abort + 0.04 * wander;
    let symp_amp = symp_raw / (1.0 + 2.0 * symp_raw)
        * (1.0 - 0.66 * droop_frac)
        * (1.0 - 0.78 * motion.evergreen);
    let s_side = unit_or(cross(next_spine, [0.0, 0.0, 1.0]), any_perp(next_spine));
    let s_up = unit_or(cross(next_spine, s_side), any_perp(next_spine));
    let node_phi = motion.phi0 + (step_idx as f64) * traits.phyllotaxis_rad;
    let alt_sgn = if (step_idx & 1) == 0 { 1.0 } else { -1.0 };
    let lat_comp = node_phi.cos_fixed() * (1.0 - motion.planarity) + alt_sgn * motion.planarity;
    let vert_comp =
        node_phi.sin_fixed() * (1.0 - 0.28 * motion.planarity) + 0.22 * alt_sgn * motion.planarity;
    let zig_dir = unit_or(add(scale(s_side, lat_comp), scale(s_up, vert_comp)), s_side);
    let step_dir = unit_or(add(next_spine, scale(zig_dir, symp_amp)), next_spine);
    (next_spine, step_dir)
}
