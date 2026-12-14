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

/// The lowest a shoot grows over the ground, in metres.
const CLEARANCE: f64 = 0.22;
/// The radius a falling shoot levels off at over the ground, in metres: a
/// fifth wider than the tightest wood bends, so the turn is always there.
const LEVEL_RADIUS: f64 = 1.2 / TURN_RATE;

/// The heading an internode of length `ds` takes from `origin` when it
/// wants `to` after `from`: `to` itself, unless that falls steeper than
/// the shoot can still level off from over `CLEARANCE`. Then it is lifted
/// to the steepest slope that can, and swung towards `from` until the
/// turn is within `TURN_RATE`. The slope allowed grows smoothly to plumb
/// a radius and an internode over the clearance, where this is dormant.
///
/// Only a shoot born under the clearance is ever under it. It rises to
/// the clearance within the internode, plumb where that is too short:
/// its launch heading is no wood, so no turn is spared for it.
pub(super) fn level_off(origin: V3, from: V3, to: V3, ds: f64) -> V3 {
    let height = origin[2] - CLEARANCE;
    if height >= LEVEL_RADIUS + ds {
        return to;
    }
    let floor_z = if height < 0.0 {
        (-height / ds).min(1.0)
    } else {
        // The slope whose level-off arc, begun at this internode's end,
        // just touches the clearance: level on it, plumb where dormant.
        let reach = LEVEL_RADIUS.hypot_fixed(ds);
        let x = (height - LEVEL_RADIUS) / reach;
        -(LEVEL_RADIUS * (1.0 - x * x).sqrt() + ds * x) / reach
    };
    if to[2] >= floor_z {
        return to;
    }
    let flat = (1.0 - floor_z * floor_z).sqrt();
    let level = |v: V3| {
        let xy = v[0].hypot_fixed(v[1]);
        (xy > 1e-9).then(|| [v[0] / xy, v[1] / xy])
    };
    let wanted = level(to).or(level(from)).unwrap_or([1.0, 0.0]);
    let came = level(from).unwrap_or(wanted);
    // How near `from`'s azimuth the lifted heading must stay to turn no
    // more than wood does: the cosine of the most they may differ by.
    let from_xy = from[0].hypot_fixed(from[1]) * flat;
    let near = if from_xy > 1e-9 {
        ((TURN_RATE * ds).cos_fixed() - floor_z * from[2]) / from_xy
    } else {
        -1.0
    };
    let [ax, ay] = if wanted[0] * came[0] + wanted[1] * came[1] >= near {
        wanted
    } else if near >= 1.0 {
        came
    } else {
        let side = (came[0] * wanted[1] - came[1] * wanted[0]).signum();
        let (cos, sin) = (near, side * (1.0 - near * near).sqrt());
        [came[0] * cos - came[1] * sin, came[0] * sin + came[1] * cos]
    };
    [ax * flat, ay * flat, floor_z]
}

/// How long a tree keeps a leaf, from 0 at one season to 1 at five years:
/// the share of a needled tree's rule its shoots are laid by.
#[inline]
pub(super) fn leaf_persistence(traits: &Traits) -> f64 {
    ((traits.leaf_years - 1.0) / 4.0).clamp(0.0, 1.0)
}

/// The internode a fork is laid at, in metres: 17 cm, longer on a tree
/// that keeps its leaves for years, whose rigid sprays need the length
/// under them.
#[inline]
fn fork_internode(traits: &Traits) -> f64 {
    0.17 + 0.165 * leaf_persistence(traits)
}

/// The internode a shoot off a limb is laid at, in metres: a fork's, and
/// longer on a long whip.
#[inline]
pub(super) fn internode(traits: &Traits) -> f64 {
    fork_internode(traits) + 0.2 * (traits.twig_reach_m - 0.80).max(0.0)
}

/// The internodes a fork of length `len` is laid with: its shoot's, and
/// two as soon as each would still carry its spray. That is from 0.88 of
/// a fork's internode where leaves seat anywhere along it, to 1.05 under
/// the rigid sprays of a tree that keeps its needles.
#[inline]
pub(super) fn fork_internodes(traits: &Traits, len: f64) -> usize {
    let round = 0.62 - 0.17 * leaf_persistence(traits);
    let jointed = ((len / fork_internode(traits) + round).round() as usize).min(2);
    ((len / internode(traits) + round).round() as usize)
        .max(jointed)
        .max(1)
}

/// The share either side of their mean a shoot's internodes lengthen by
/// from its base to its tip, so it curves most where it is stoutest and
/// its outer sprays keep their length. Long-lived needled shoots stay even.
#[inline]
pub(super) fn lengthening(traits: &Traits) -> f64 {
    0.25 * (1.0 - leaf_persistence(traits))
}

/// The shortest internode a shoot of three or more is laid with, in
/// metres: the first of a fork rounded down to its count. A rigid spray
/// is sized to it (`spray::shootlet_spacing`).
#[inline]
pub(super) fn shortest_internode(traits: &Traits) -> f64 {
    fork_internode(traits) * (5.0 / 6.0) * (1.0 - lengthening(traits))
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

#[cfg(test)]
mod tests {
    use super::*;

    fn turn(a: V3, b: V3) -> f64 {
        norm(cross(a, b)).atan2(dot(a, b))
    }

    /// A shoot that wants to fall plumb while it swings round, laid at
    /// internodes from 6 to 50 cm, comes down to the clearance and runs
    /// along it. No internode turns more than wood does, none ends under
    /// the clearance, and the rule is dormant until the ground is near.
    #[test]
    fn a_falling_shoot_levels_off_over_the_ground_without_folding() {
        for ds in [0.06, 0.17, 0.3, 0.5] {
            let (mut p, mut d) = ([0.0, 0.0, 3.0], unit_or([1.0, 0.0, -0.2], [1.0, 0.0, 0.0]));
            let mut lowest = f64::INFINITY;
            for k in 0..120 {
                let swing = 0.9 * f64::from(k);
                let want = unit_or([swing.cos(), swing.sin(), -3.0], d);
                let eased = ease_turn(d, want, ds);
                let next = level_off(p, d, eased, ds);
                if p[2] - CLEARANCE >= LEVEL_RADIUS + ds {
                    assert_eq!(next, eased, "dormant {:.2} m up", p[2]);
                }
                assert!((norm(next) - 1.0).abs() < 1e-12);
                assert!(
                    turn(d, next) <= TURN_RATE * ds + 1e-9,
                    "an internode of {ds} m turns {:.1} deg at {:.3} m up",
                    turn(d, next).to_degrees(),
                    p[2]
                );
                p = add(p, scale(next, ds));
                d = next;
                assert!(p[2] >= CLEARANCE - 1e-9, "{ds} m: ends at {:.4} m", p[2]);
                lowest = lowest.min(p[2]);
            }
            assert!(lowest < CLEARANCE + 0.03, "{ds} m: stays {lowest:.3} m up");
        }
    }

    /// A shoot born under the clearance, level or heading down, ends its
    /// first internode on the clearance where that is long enough and
    /// grows plumb where not. Every internode after turns no more than
    /// wood does, and none ends under the clearance once it is reached.
    #[test]
    fn a_shoot_born_under_the_clearance_rises_to_it() {
        let launches = [
            [1.0, 0.0, 0.0],
            unit_or([0.5, 0.0, -0.866], [1.0, 0.0, 0.0]),
        ];
        for (ds, depth) in [
            (0.17, 0.075),
            (0.17, 0.2),
            (0.06, 0.01),
            (0.3, 0.2),
            (0.5, 0.2),
        ] {
            for launch in launches {
                let born = [0.0, 0.0, CLEARANCE - depth];
                let first = level_off(born, launch, launch, ds);
                assert!((norm(first) - 1.0).abs() < 1e-12);
                let rise = (depth / ds).min(1.0);
                assert!((first[2] - rise).abs() < 1e-12, "{ds} m at {depth} m under");
                let (mut p, mut d) = (add(born, scale(first, ds)), first);
                for _ in 0..40 {
                    let reached = p[2] >= CLEARANCE - 1e-9;
                    let want = unit_or([1.0, 0.0, -3.0], d);
                    let next = level_off(p, d, ease_turn(d, want, ds), ds);
                    assert!(
                        turn(d, next) <= TURN_RATE * ds + 1e-9,
                        "{ds} m at {:.3} m",
                        p[2]
                    );
                    p = add(p, scale(next, ds));
                    d = next;
                    assert!(
                        !reached || p[2] >= CLEARANCE - 1e-9,
                        "{ds} m: back to {:.4}",
                        p[2]
                    );
                }
                assert!(
                    p[2] >= CLEARANCE - 1e-9,
                    "{ds} m, {depth} m under: never up"
                );
            }
        }
    }

    /// The slope allowed opens to plumb as the dormant height is reached:
    /// no step in a shoot's heading where the rule wakes.
    #[test]
    fn levelling_off_wakes_without_a_step() {
        let (ds, down) = (0.2, [0.0, 0.0, -1.0]);
        let from = unit_or([0.3, 0.0, -1.0], down);
        let woken = [0.0, 0.0, CLEARANCE + LEVEL_RADIUS + ds - 1e-6];
        assert!(turn(level_off(woken, from, down, ds), down) < 2e-3);
    }
}
