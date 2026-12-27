//! Pass 5 integrated Euler-Bernoulli cantilever sag (`sag/turn.rs` hanging-settle map)
//! and pre-vs-post-sag moment/stress delta measurement.

use super::arena::Arena;
use super::light::LightField;
use super::mechanics::stress_of_section;
use super::rng::{
    add, cross, dot, mat_mul, mat_vec, norm, rot_axis_angle, scale, sub, unit_or, Mat3, MAT3_ID, V3,
};
use super::traits::{Traits, GRAVITY};
use crate::math::{sort_by, Transcendental};

/// Hardware-sqrt `hypot` for normal finite magnitudes, falling back to `hypot_fixed`
/// near overflow/underflow limits (`<= 1 ULP`, deterministic IEEE `f64`).
#[inline]
fn fast_hypot(x: f64, y: f64) -> f64 {
    let ax = x.abs();
    let ay = y.abs();
    if ax < 1e140 && ay < 1e140 && (ax > 1e-140 || ay > 1e-140 || (ax == 0.0 && ay == 0.0)) {
        (x * x + y * y).sqrt()
    } else {
        x.hypot_fixed(y)
    }
}

/// Deterministic small-angle `sin`/`cos` accurate to `< 1e-16` for `|a| <= 0.12`
/// (covers all annual creep, torsion, and shade-opening rotations with zero `libm` calls).
#[inline]
fn fast_sin_cos(a: f64) -> (f64, f64) {
    if a.abs() <= 0.12 {
        let a2 = a * a;
        let s = a
            * (1.0
                + a2 * (-1.0 / 6.0
                    + a2 * (1.0 / 120.0 + a2 * (-1.0 / 5040.0 + a2 * (1.0 / 362_880.0)))));
        let c = 1.0 + a2 * (-0.5 + a2 * (1.0 / 24.0 + a2 * (-1.0 / 720.0 + a2 * (1.0 / 40_320.0))));
        (s, c)
    } else {
        a.sin_cos_fixed()
    }
}

/// Deterministic `exp(-k)` accurate to `< 2e-15` for `0 <= k <= 0.15`, else `(-k).exp_fixed()`.
#[inline]
fn fast_exp_neg(k: f64) -> f64 {
    if (0.0..=0.15).contains(&k) {
        1.0 - k
            * (1.0
                - k * (0.5
                    - k * (1.0 / 6.0
                        - k * (1.0 / 24.0
                            - k * (1.0 / 120.0
                                - k * (1.0 / 720.0
                                    - k * (1.0 / 5040.0
                                        - k * (1.0 / 40_320.0 - k * (1.0 / 362_880.0)))))))))
    } else {
        (-k).exp_fixed()
    }
}

/// Deterministic `atan(t)` accurate to `< 1e-14` for `0 <= t <= 0.10`, else `t.atan2_fixed(1.0)`.
#[inline]
fn fast_atan_pos(t: f64) -> f64 {
    if (0.0..=0.10).contains(&t) {
        let t2 = t * t;
        t * (1.0
            + t2 * (-1.0 / 3.0
                + t2 * (0.2 + t2 * (-1.0 / 7.0 + t2 * (1.0 / 9.0 - t2 * (1.0 / 11.0))))))
    } else {
        t.atan2_fixed(1.0)
    }
}

/// Rodrigues 3x3 rotation matrix using `fast_sin_cos` for small creep angles.
#[inline]
fn rot_axis_angle_fast(axis: V3, angle: f64) -> Mat3 {
    let (s, c) = fast_sin_cos(angle);
    let t = 1.0 - c;
    let [x, y, z] = axis;
    [
        [t * x * x + c, t * x * y - z * s, t * x * z + y * s],
        [t * x * y + z * s, t * y * y + c, t * y * z - x * s],
        [t * x * z - y * s, t * y * z + x * s, t * z * z + c],
    ]
}

/// Analytic hanging-settle map matching `crates/telperion-space/src/sag/turn.rs`.
/// `fall0` is angle in [0, pi] from straight down (-Z); returns settled `fall` in [0, fall0].
#[inline]
pub fn settle_fall(fall0: f64, k: f64) -> f64 {
    if k <= 0.0 || fall0 <= 0.0 || fall0 >= std::f64::consts::PI - 1e-12 {
        return fall0;
    }
    let half = 0.5 * fall0;
    let s = half.sin_fixed() * (-k).exp_fixed();
    let c = half.cos_fixed().max(0.0);
    if s == 0.0 && c <= 0.0 {
        return 0.0;
    }
    2.0 * s.atan2_fixed(c)
}

#[derive(Debug, Clone, Default)]
pub struct SaggedPose {
    pub bases: Vec<V3>,
    pub tips: Vec<V3>,
    pub headings: Vec<V3>,
    pub sides: Vec<V3>,
}

/// The sag pass's buffers, which a growth session's annual creep reuses year to year.
#[derive(Debug, Default)]
pub struct SagScratch {
    w_dist: Vec<f64>,
    q_dist_tip: Vec<V3>,
    w_local: Vec<f64>,
    rots: Vec<Mat3>,
    pose: SaggedPose,
}

/// `v` cleared and refilled to `n` copies of `fill`, its reservation refused by name.
fn refill<T: Clone>(v: &mut Vec<T>, n: usize, fill: T, needed: u64) -> crate::Result<()> {
    v.clear();
    v.try_reserve_exact(n).map_err(|_| crate::Error::Memory {
        store: "sag pose",
        needed,
    })?;
    v.resize(n, fill);
    Ok(())
}

/// Pass 5: integrated cantilever Euler-Bernoulli sag with `sag/turn.rs` analytic settle.
pub fn sag_tree(arena: &Arena, traits: &Traits) -> SaggedPose {
    try_sag_tree_at_load(arena, traits, 1.0).expect("native sag allocation")
}

/// Fallible Pass 5 sag at full summer leaf load (`leaf_load = 1.0`).
pub fn try_sag_tree(arena: &Arena, traits: &Traits) -> crate::Result<SaggedPose> {
    try_sag_tree_at_load(arena, traits, 1.0)
}

/// Fallible Pass 5 elastic sag at seasonal foliage load (`leaf_load` in `[0, 1]`):
/// bare deciduous winter (`0.0`) relieves leaf mass so limbs visibly spring upward;
/// full summer (`1.0`) is bit-identical to `try_sag_tree`.
pub fn try_sag_tree_at_load(
    arena: &Arena,
    traits: &Traits,
    leaf_load: f64,
) -> crate::Result<SaggedPose> {
    let mut scratch = SagScratch::default();
    sag_into(&mut scratch, arena, traits, leaf_load, None)?;
    Ok(scratch.pose)
}

struct Creep<'a> {
    light: &'a LightField,
    year: u32,
    fraction: f64,
    strain: &'a mut [[f32; 3]],
}

/// Bake annual living wood biomechanics into `arena.segs` at each cycle end:
/// - green-wood viscoelastic creep (stronger on slender juvenile wood, stiffening as wood thickens),
/// - 3D asymmetric torsional roll around the branch axis under off-axis side-branch mass,
/// - shade-driven epinastic branch opening on lateral limbs,
/// - reaction-wood straightening on leaning main-stem leaders.
/// Every rotation is rigid and leaves segment `length` and `section` untouched (exact carbon conservation).
pub fn apply_annual_creep(
    arena: &mut Arena,
    light: &LightField,
    year: u32,
    traits: &Traits,
    creep: f64,
    strain: &mut Vec<[f32; 3]>,
    scratch: &mut SagScratch,
) -> crate::Result<()> {
    if creep <= 0.0 || arena.segs.is_empty() {
        return Ok(());
    }
    let n = arena.segs.len();
    strain
        .try_reserve_exact(n - strain.len())
        .map_err(|_| crate::Error::Memory {
            store: "wood strain",
            needed: (n * std::mem::size_of::<[f32; 3]>()) as u64,
        })?;
    strain.resize(n, [0.; 3]);
    let annual = Creep {
        light,
        year,
        fraction: creep,
        strain,
    };
    sag_into(scratch, arena, traits, 1.0, Some(annual))?;
    let pose = &scratch.pose;
    for (i, s) in arena.segs.iter_mut().enumerate() {
        if !s.alive() {
            continue;
        }
        let b = pose.bases[i];
        let t = pose.tips[i];
        let h = pose.headings[i];
        let sd = pose.sides[i];
        s.base = [b[0] as f32, b[1] as f32, b[2] as f32];
        s.tip = [t[0] as f32, t[1] as f32, t[2] as f32];
        s.heading = [h[0] as f32, h[1] as f32, h[2] as f32];
        s.side = [sd[0] as f32, sd[1] as f32, sd[2] as f32];
    }
    Ok(())
}

/// The sag pass written into `scratch.pose`, every buffer refilled before it is read.
fn sag_into(
    scratch: &mut SagScratch,
    arena: &Arena,
    traits: &Traits,
    leaf_load: f64,
    mut annual: Option<Creep<'_>>,
) -> crate::Result<()> {
    let segs = &arena.segs;
    let n = segs.len();
    let per_seg = 2 * std::mem::size_of::<f64>()
        + 5 * std::mem::size_of::<[f64; 3]>()
        + std::mem::size_of::<[[f64; 3]; 3]>();
    let needed = (n * per_seg) as u64;
    let SagScratch {
        w_dist,
        q_dist_tip,
        w_local,
        rots,
        pose,
    } = scratch;
    refill(w_dist, n, 0.0f64, needed)?;
    refill(q_dist_tip, n, [0.0f64; 3], needed)?;
    refill(w_local, n, 0.0f64, needed)?;

    // Bottom-up 3D mass & first-moment gather on unsagged geometry.
    for i in (0..n).rev() {
        let s = &segs[i];
        if !s.alive() {
            continue;
        }
        let w_org = arena.seg_leaf_area(i) * traits.probe.leaf * traits.leaf_wet_kg_m2 * leaf_load
            + arena.seg_fine_vol(i) * traits.rho_green;
        let w_own = traits.rho_green * s.section * s.length;
        w_local[i] = w_org + w_own;

        let b = s.base_v3();
        let t = s.tip_v3();
        let d = sub(t, b);
        let w_here = w_dist[i] + w_local[i];
        let q_about_base = add(
            q_dist_tip[i],
            add(scale(d, w_dist[i]), scale(d, 0.5 * w_local[i])),
        );

        if s.parent != u32::MAX {
            let p = s.parent as usize;
            let p_tip = segs[p].tip_v3();
            let off = sub(b, p_tip);
            let share = s.bearer_share(traits);
            w_dist[p] += share * w_here;
            q_dist_tip[p] = add(
                q_dist_tip[p],
                scale(add(q_about_base, scale(off, w_here)), share),
            );
        }
    }

    let SaggedPose {
        bases,
        tips,
        headings,
        sides,
    } = pose;
    refill(bases, n, [0.0; 3], needed)?;
    refill(tips, n, [0.0; 3], needed)?;
    refill(headings, n, [0.0, 0.0, 1.0], needed)?;
    refill(sides, n, [1.0, 0.0, 0.0], needed)?;
    refill(rots, n, MAT3_ID, needed)?;

    let e_pa = traits.moe_pa();
    for i in 0..n {
        let s = &segs[i];
        if !s.alive() {
            continue;
        }
        let b = s.base_v3();
        let t = s.tip_v3();
        let h_v = s.heading_v3();
        let sd_v = s.side_v3();

        let (r_parent, base_pos) = if s.parent == u32::MAX {
            (MAT3_ID, b)
        } else {
            let p = s.parent as usize;
            let local_off = sub(b, segs[p].base_v3());
            let mut rot = rots[p];
            let mut pos = add(bases[p], mat_vec(&rot, local_off));
            if s.flags & super::arena::FLAG_STOOL != 0 {
                let w = super::trait_curves::smoothstep(0., 0.5, traits.basal_stool_spread);
                pos = add(scale(pos, 1. - w), scale(b, w));
                // The collar inherits a fraction of the bearer's rotation,
                // preserving lengths even midway through the transfer.
                let skew = [
                    rot[2][1] - rot[1][2],
                    rot[0][2] - rot[2][0],
                    rot[1][0] - rot[0][1],
                ];
                let trace = rot[0][0] + rot[1][1] + rot[2][2];
                let angle = norm(skew).atan2_fixed(trace - 1.);
                rot = rot_axis_angle(unit_or(skew, [1., 0., 0.]), angle * (1. - w));
            }
            (rot, pos)
        };

        let d_unbent = sub(t, b);
        let d_turned = mat_vec(&r_parent, d_unbent);
        let h_turned = unit_or(d_turned, mat_vec(&r_parent, h_v));
        let q_tip_turned = mat_vec(&r_parent, q_dist_tip[i]);

        // Integrated effective cantilever 3D lever: matches FL^2/(2EI), wL^3/(6EI), M0*L/(EI).
        let q_eff = add(
            q_tip_turned,
            add(
                scale(d_turned, 0.5 * w_dist[i]),
                scale(d_turned, (1.0 / 6.0) * w_local[i]),
            ),
        );
        let q_unbent_eff = add(
            q_dist_tip[i],
            add(
                scale(d_unbent, 0.5 * w_dist[i]),
                scale(d_unbent, (1.0 / 6.0) * w_local[i]),
            ),
        );

        let r_eff = norm(q_eff);
        let cap_horiz = fast_hypot(q_unbent_eff[0], q_unbent_eff[1]);
        let thin = if traits.probe.law > 0 && s.order > 0 { 0.001 } else { traits.primary_radius_m };
        let min_sec = std::f64::consts::PI * thin * thin;
        // Storage parenchyma adds weight above and no stiffness here.
        let sec_stiff = (s.section - arena.seg_storage(i)).max(min_sec);
        let inertia = (sec_stiff * sec_stiff) / (4.0 * std::f64::consts::PI);
        // Smooth juvenile green-wood compliance: slender shoots flex/creep much
        // more than thick lignified limbs and trunks (`0.5` at r = 1.8 cm).
        let r_m = (sec_stiff / std::f64::consts::PI).sqrt();
        let r_norm = r_m / 0.018;
        let greenness = 1.0 / (1.0 + r_norm * r_norm);

        let reit = arena.seg_reiter(i);
        let mut d_rot = MAT3_ID;
        let mut has_rot = false;
        let mut target = [0.; 3];
        let laid = traits.probe.law > 0 && s.order > 0;
        if !laid && r_eff > 1e-12 && inertia > 1e-18 && s.length > 0.0 {
            let horiz = fast_hypot(q_eff[0], q_eff[1]);
            let eff_reach = if horiz > 1e-12 {
                r_eff * (cap_horiz / horiz).min(1.0)
            } else {
                0.0
            };
            let k = (traits.probe.weight * GRAVITY * eff_reach * s.length) / (e_pa * inertia);
            let k_bend = (traits.probe.weight * GRAVITY * horiz.min(cap_horiz) * s.length) / (e_pa * inertia);
            // Exact half-angle identity for `fall0 - settle_fall(fall0, k)`:
            // tan((fall0 - fall1)/2) = (1 - e^{-k}) * horiz / ((r_eff - q_z) + e^{-k} * (r_eff + q_z)).
            let delta_el = if k > 1e-12 && k_bend > 1e-12 && horiz > 1e-12 {
                let ek = fast_exp_neg(k);
                let num = (1.0 - ek) * horiz;
                let den = (r_eff - q_eff[2]) + ek * (r_eff + q_eff[2]);
                if den > 1e-30 {
                    (2.0 * fast_atan_pos(num / den)).min(k_bend).max(0.0)
                } else {
                    0.0
                }
            } else {
                0.0
            };
            let axis = unit_or(cross(q_eff, [0.0, 0.0, -1.0]), [1.0, 0.0, 0.0]);
            if annual.is_some() {
                // Finite delayed compliance, including off-axis torsion (G ~ E/14).
                let compliance = if s.order > 0 {
                    if reit > 0.0 {
                        5.0 + reit * (0.5 - 5.0)
                    } else {
                        5.0
                    }
                } else {
                    0.5
                };
                let bend = delta_el * (1.0 + compliance * greenness);
                target = scale(axis, bend / (1.0 + bend / 0.30));
                if s.order > 0 {
                    let tau = dot(cross(q_eff, [0.0, 0.0, -traits.probe.weight * GRAVITY]), h_turned);
                    let roll_raw =
                        (7.0 * tau * s.length / (e_pa * inertia)) * (1.0 + 6.0 * greenness);
                    let roll = if reit > 0.0 {
                        roll_raw * (1.0 - reit)
                    } else {
                        roll_raw
                    };
                    target = add(target, scale(h_turned, roll / (1.0 + roll.abs() / 0.35)));
                }
            } else if delta_el > 1e-12 {
                let flex_mult = if s.order > 0 {
                    if reit > 0.0 {
                        3.5 + reit * (1.0 - 3.5)
                    } else {
                        3.5
                    }
                } else {
                    1.0
                };
                let raw = delta_el * (1.0 + flex_mult * greenness * leaf_load);
                d_rot = rot_axis_angle_fast(axis, raw / (1.0 + raw / 0.30));
                has_rot = true;
            }
        }
        if laid {
            if let Some(creep) = &mut annual {
                let moment = scale(cross(q_eff, [0., 0., -1.]), GRAVITY * traits.probe.weight);
                let [mx, my, r_was] = creep.strain[i].map(f64::from);
                let added = sub(moment, [mx, my, 0.]);
                creep.strain[i] = [moment[0] as f32, moment[1] as f32, r_m as f32];
                let stiff = |r: f64| e_pa * std::f64::consts::PI * r.powi(4) / 4.;
                let ei = if r_was > 0. { (stiff(r_was) * stiff(r_m)).sqrt() } else { stiff(r_m) };
                let turn = scale(added, (1. + traits.probe.creep) * s.length / ei);
                let along = dot(turn, h_turned);
                let mut bend = add(turn, scale(h_turned, 6. * along));
                // The ring laid this year lifts the limb back to the angle it left at.
                let mid = add(base_pos, scale(d_turned, 0.5));
                let goal = traits.bough_pitch_at(s.pa, fast_hypot(mid[0], mid[1]));
                let off = goal - h_turned[2].clamp(-1., 1.).asin_fixed();
                let from = if r_was > 0. { r_was } else { traits.primary_radius_m };
                let ring = (1. / from.min(r_m) - 1. / r_m) * 4. * traits.probe.mature * s.length;
                let up = unit_or(cross(h_turned, [0., 0., 1.]), [1., 0., 0.]);
                bend = add(bend, scale(up, ring * off.sin_fixed()));
                let angle = norm(bend);
                if angle > 1e-9 {
                    let held = angle / (1. + angle / 0.6);
                    d_rot = rot_axis_angle_fast(scale(bend, 1. / angle), held);
                    has_rot = true;
                }
            }
        } else if let Some(creep) = &mut annual {
            // Rotate stored strain along with the parent before comparing
            // it to this year's moment. Unloading also relaxes a bent limb.
            let old = mat_vec(&r_parent, creep.strain[i].map(f64::from));
            let delta = scale(sub(target, old), creep.fraction);
            creep.strain[i] = add(old, delta).map(|x| x as f32);
            let angle = norm(delta);
            if angle > 1e-12 {
                d_rot = rot_axis_angle_fast(scale(delta, 1.0 / angle), angle);
                has_rot = true;
            }
        }

        // Living woody growth responses during annual creep:
        // - Main stem (`order == 0`): reaction-wood straightening back toward +Z.
        // - Lateral limbs (`order > 0`): gentle shade-driven epinastic opening.
        if let (Some(creep), false) = (&annual, laid) {
            if s.order == 0 {
                let h_xy = fast_hypot(h_turned[0], h_turned[1]);
                if h_xy > 1e-5 {
                    let lean = h_xy.atan2_fixed(h_turned[2]);
                    let response = 1.0
                        - traits.branch_activity()
                            * (1.0 - 0.55 * traits.whorl_strength)
                            * (0.72 - 0.20 * f64::from(s.drive));
                    // Lignified lower bole wood freezes juvenile sweep faster
                    // while columnar monocots (`secondary_growth == 0`) still stand upright.
                    let g_eff = greenness * (0.50 + 0.50 * greenness);
                    let active = g_eff + (1.0 - g_eff) * (1.0 - traits.secondary_growth);
                    let arrest_keep = if traits.crown_arrest > 0.0 {
                        1.0 - traits.crown_release_at(base_pos[2])
                    } else {
                        1.0
                    };
                    let raw_up = lean * 0.12 * active * response * arrest_keep;
                    let delta_up = raw_up / (1.0 + raw_up / 0.06);
                    if delta_up > 1e-12 {
                        let up_ax = unit_or(cross(h_turned, [0.0, 0.0, 1.0]), [1.0, 0.0, 0.0]);
                        let up_rot = rot_axis_angle_fast(up_ax, delta_up);
                        d_rot = if has_rot {
                            mat_mul(&up_rot, &d_rot)
                        } else {
                            up_rot
                        };
                        has_rot = true;
                    }
                }
            } else {
                let mid_p = add(base_pos, scale(d_turned, 0.5));
                let l_here = creep.light.sample(mid_p);
                let shade = if l_here < 0.75 {
                    (0.75 - l_here) / 0.75
                } else {
                    0.0
                };
                let open_env = if h_turned[2] > -0.25 {
                    (h_turned[2] + 0.25) / 1.25
                } else {
                    0.0
                };
                // Lateral posture responds to inclination independently of
                // how buds are arranged around the parent.
                let reach = fast_hypot(mid_p[0], mid_p[1]);
                let limb = traits.on_limb_of(segs, i, creep.year);
                let goal_raw = limb.bough_pitch_at(s.pa, reach).sin_fixed();
                let goal = if traits.crown_arrest > 0.0 && goal_raw > 0.0 {
                    goal_raw * (1.0 - traits.crown_ceiling_at(mid_p[2]))
                } else {
                    goal_raw
                };
                let (lift, recovery) = if h_turned[2] < goal {
                    let deficit = goal - h_turned[2];
                    let lift = traits.branch_activity()
                        * (1.0 - s.pa)
                        * (0.018 + 0.014 * f64::from(s.drive))
                        * deficit;
                    // Reaction wood can maintain pitch even in shade.
                    (lift, traits.limb_lift * (1.0 - s.pa) * deficit)
                } else {
                    (0.0, 0.0)
                };
                let delta_open_raw =
                    (0.014 * shade * open_env - lift * l_here - recovery) * greenness;
                let delta_open = if reit > 0.0 {
                    delta_open_raw * (1.0 - reit)
                } else {
                    delta_open_raw
                };
                if delta_open.abs() > 1e-12 {
                    let open_ax = unit_or(cross(h_turned, [0.0, 0.0, -1.0]), [1.0, 0.0, 0.0]);
                    let open_rot = rot_axis_angle_fast(open_ax, delta_open);
                    d_rot = if has_rot {
                        mat_mul(&open_rot, &d_rot)
                    } else {
                        open_rot
                    };
                    has_rot = true;
                }
                if reit > 0.0 {
                    let h_xy = fast_hypot(h_turned[0], h_turned[1]);
                    if h_xy > 1e-5 {
                        let lean = h_xy.atan2_fixed(h_turned[2]);
                        let response = 1.0
                            - traits.branch_activity()
                                * (1.0 - 0.55 * traits.whorl_strength)
                                * (0.72 - 0.20 * f64::from(s.drive));
                        let g_eff = greenness * (0.50 + 0.50 * greenness);
                        let active = g_eff + (1.0 - g_eff) * (1.0 - traits.secondary_growth);
                        // Gentle reaction-wood stabilization on reiterated basal stems,
                        // faded smoothly near the collar so natural outward clump splay persists.
                        let collar_fade = super::trait_curves::smoothstep(
                            0.5 * traits.shoot_max_m,
                            2.5 * traits.shoot_max_m,
                            s.path_len,
                        );
                        let arrest_keep = if traits.crown_arrest > 0.0 {
                            1.0 - traits.crown_release_at(base_pos[2])
                        } else {
                            1.0
                        };
                        let raw_up =
                            lean * 0.12 * active * response * reit * collar_fade * arrest_keep;
                        let delta_up = raw_up / (1.0 + raw_up / 0.06);
                        if delta_up > 1e-12 {
                            let up_ax = unit_or(cross(h_turned, [0.0, 0.0, 1.0]), [1.0, 0.0, 0.0]);
                            let up_rot = rot_axis_angle_fast(up_ax, delta_up);
                            d_rot = if has_rot {
                                mat_mul(&up_rot, &d_rot)
                            } else {
                                up_rot
                            };
                            has_rot = true;
                        }
                    }
                }
            }
        }

        let mut r_here = if has_rot {
            mat_mul(&d_rot, &r_parent)
        } else {
            r_parent
        };
        bases[i] = base_pos;
        let mut tip_pos = if !has_rot {
            add(base_pos, d_turned)
        } else {
            let h_mid = add(d_turned, mat_vec(&r_here, d_unbent));
            let dir = unit_or(h_mid, mat_vec(&r_here, h_v));
            add(base_pos, scale(dir, s.length))
        };
        // Ground contact acts on the lower wood surface and the fine shoot
        // extending beyond the tip. A descending branch must level out over
        // that remaining reach rather than pile its centerline onto the plane.
        // Keep the bark above soil even where a decumbent cane is
        // released from the usual clearance for lateral branches.
        let radius = (s.section / std::f64::consts::PI).sqrt();
        let base_clearance = 0.25 * traits.clearance_scale() + radius;
        let clearance = if s.order == 0 {
            radius
        } else {
            base_clearance * (1. - reit) + radius * reit * traits.basal_decumbency
        };
        let contact = if s.order == 0 {
            traits.basal_decumbency
        } else {
            1.
        };
        if contact > 0. && s.length > 1e-9 && tip_pos[2] < clearance + traits.fine_shoot_len_m {
            let cur_dir = unit_or(sub(tip_pos, base_pos), mat_vec(&r_here, h_v));
            let room = base_pos[2] - clearance;
            let reach = if room > 0.0 {
                s.length + traits.fine_shoot_len_m
            } else {
                s.length
            };
            let raw_need = -room / reach;
            // A need below -1 already clears the plane at every angle.
            let need_z = if raw_need > 1.0 { 1.0 } else { raw_need };
            let cur_z = if cur_dir[2] < -1.0 {
                -1.0
            } else if cur_dir[2] > 1.0 {
                1.0
            } else {
                cur_dir[2]
            };
            if need_z > cur_z {
                let lift_ang = contact * (need_z.asin_fixed() - cur_z.asin_fixed());
                if lift_ang > 1e-9 {
                    let lift_ax = unit_or(cross(cur_dir, [0.0, 0.0, 1.0]), [1.0, 0.0, 0.0]);
                    let r_lift = rot_axis_angle(lift_ax, lift_ang);
                    r_here = mat_mul(&r_lift, &r_here);
                    let lifted_dir = mat_vec(&r_lift, cur_dir);
                    tip_pos = add(base_pos, scale(lifted_dir, s.length));
                }
            }
        }
        tips[i] = tip_pos;
        headings[i] = mat_vec(&r_here, h_v);
        sides[i] = mat_vec(&r_here, sd_v);
        rots[i] = r_here;
    }
    Ok(())
}

#[derive(Debug, Clone, Copy, Default)]
pub struct SagStressDelta {
    pub p50_rel_moment_diff: f64,
    pub p90_rel_moment_diff: f64,
    pub max_post_sag_stress_mpa: f64,
}

/// Advisory check: compare horizontal bending moments & stress on unsagged vs sagged geometry.
pub fn measure_sag_delta(arena: &Arena, pose: &SaggedPose, traits: &Traits) -> SagStressDelta {
    let segs = &arena.segs;
    let compute = |use_sagged: bool| -> (Vec<f64>, Vec<f64>) {
        let n = segs.len();
        let mut w_sub = vec![0.0f64; n];
        let mut q_sub = vec![[0.0f64; 2]; n];
        let mut moments = vec![0.0f64; n];
        let mut stresses = vec![0.0f64; n];
        for i in (0..n).rev() {
            let s = &segs[i];
            if !s.alive() {
                continue;
            }
            let (b, t) = if use_sagged {
                (pose.bases[i], pose.tips[i])
            } else {
                (s.base_v3(), s.tip_v3())
            };
            let mx = 0.5 * (t[0] - b[0]);
            let my = 0.5 * (t[1] - b[1]);
            let w_here = arena.seg_leaf_area(i) * traits.leaf_wet_kg_m2
                + arena.seg_fine_vol(i) * traits.rho_green
                + traits.rho_green * s.section * s.length;
            let qx = q_sub[i][0] + w_here * mx;
            let qy = q_sub[i][1] + w_here * my;
            let m_nm = GRAVITY * qx.hypot_fixed(qy);
            moments[i] = m_nm;
            stresses[i] = stress_of_section(m_nm, s.section - arena.seg_storage(i)) * 1e-6;
            if s.parent != u32::MAX {
                let p = s.parent as usize;
                let pb = if use_sagged {
                    pose.bases[p]
                } else {
                    segs[p].base_v3()
                };
                let wt = w_sub[i] + w_here;
                w_sub[p] += wt;
                q_sub[p][0] += qx + wt * (b[0] - pb[0]);
                q_sub[p][1] += qy + wt * (b[1] - pb[1]);
            }
        }
        (moments, stresses)
    };

    let (m_pre, _) = compute(false);
    let (m_post, s_post) = compute(true);
    let mut diffs = Vec::new();
    let mut max_stress = 0.0f64;
    for i in 0..segs.len() {
        if !segs[i].alive() {
            continue;
        }
        max_stress = max_stress.max(s_post[i]);
        if m_pre[i] > 10.0 {
            diffs.push((m_post[i] - m_pre[i]).abs() / m_pre[i]);
        }
    }
    sort_by(&mut diffs, f64::total_cmp);
    let pct = |p: f64| -> f64 {
        if diffs.is_empty() {
            0.0
        } else {
            diffs[(((diffs.len() - 1) as f64 * p) + 0.5).floor() as usize]
        }
    };
    SagStressDelta {
        p50_rel_moment_diff: pct(0.50),
        p90_rel_moment_diff: pct(0.90),
        max_post_sag_stress_mpa: max_stress,
    }
}

#[cfg(test)]
mod fast_trig_tests {
    use super::*;

    #[test]
    fn half_angle_delta_el_matches_settle_fall() {
        for &angle in &[0.001_f64, 0.05, 0.4, 1.2, 1.570_796_3, 2.5, 3.1] {
            let horiz = angle.sin_fixed();
            let qz = -angle.cos_fixed();
            let r_eff = 1.0_f64;
            for &k in &[1e-6_f64, 1e-3, 0.04, 0.14, 0.5, 2.5] {
                let want = angle - settle_fall(angle, k);
                let ek = fast_exp_neg(k);
                let num = (1.0 - ek) * horiz;
                let den = (r_eff - qz) + ek * (r_eff + qz);
                let got = 2.0 * fast_atan_pos(num / den);
                assert!(
                    (got - want).abs() < 1e-11,
                    "angle={angle} k={k}: got={got} want={want}"
                );
            }
        }
    }

    #[test]
    fn fast_sin_cos_matches_fixed_within_ulp() {
        for i in -12..=12 {
            let a = f64::from(i) * 0.01;
            let (s, c) = fast_sin_cos(a);
            let (ws, wc) = a.sin_cos_fixed();
            assert!((s - ws).abs() < 1e-14, "sin({a}): {s} vs {ws}");
            assert!((c - wc).abs() < 1e-14, "cos({a}): {c} vs {wc}");
        }
    }
}
