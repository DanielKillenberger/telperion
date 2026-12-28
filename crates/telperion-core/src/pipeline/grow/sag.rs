//! Pass 5 integrated Euler-Bernoulli cantilever sag (`sag/turn.rs` hanging-settle map)
//! and pre-vs-post-sag moment/stress delta measurement.

use super::arena::Arena;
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

#[derive(Debug, Clone, Default)]
pub struct SaggedPose {
    pub bases: Vec<V3>,
    pub tips: Vec<V3>,
    pub headings: Vec<V3>,
    pub sides: Vec<V3>,
}

/// The sag pass's buffers, which a growth session's annual creep reuses year to year.
#[derive(Clone, Debug, Default)]
pub struct SagScratch {
    w_dist: Vec<f64>,
    q_dist_tip: Vec<V3>,
    pub(super) w_local: Vec<f64>,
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

/// The tree as it stands in full leaf.
pub fn sag_tree(arena: &Arena, traits: &Traits) -> SaggedPose {
    try_sag_tree_at_load(arena, traits, 1.0).expect("native sag allocation")
}

/// Fallible `sag_tree`.
pub fn try_sag_tree(arena: &Arena, traits: &Traits) -> crate::Result<SaggedPose> {
    try_sag_tree_at_load(arena, traits, 1.0)
}

/// The tree with `leaf_load` of its leaves, in `[0, 1]`. Its wood has grown
/// under a full crown, so a full one leaves it as it stands and a bare one
/// lets it spring up by what the leaves weighed.
pub fn try_sag_tree_at_load(
    arena: &Arena,
    traits: &Traits,
    leaf_load: f64,
) -> crate::Result<SaggedPose> {
    let mut scratch = SagScratch::default();
    sag_into(&mut scratch, arena, traits, leaf_load, None)?;
    Ok(scratch.pose)
}

/// What each segment last bore: the level part of its bending moment, in
/// newton metres, the radius of the wood that bore it, and the pitch the
/// segment was laid at, in radians.
pub type Borne = [f32; 4];

/// How far wood must stand off its own pitch, in radians, before its new ring
/// pulls with all its strength. Leaning sugi stems pulled harder up to 30
/// degrees and no harder past it (Yamashita et al. 2007, Annals of Botany
/// 99:487, abstract).
const FULL_LEAN: f64 = std::f64::consts::FRAC_PI_6;

/// A pass over what each segment last bore, and whether the wood gives to
/// what changed since.
struct Year<'a> {
    borne: &'a mut Vec<Borne>,
    bends: bool,
    /// Whether the wood only springs, with no year going by.
    springs: bool,
}

/// Bends the living wood by one year. The load the year added bends the wood
/// that is there to bear it, and the bend stays, since the next ring is laid
/// round a limb already bent. The ring laid this year pulls as it matures, by
/// `reactionStrain`, and turns the limb back towards the pitch it was laid at.
/// A limb whose rings still widen holds itself up; one that starves sinks
/// under what it carries. Both follow the curvature of a branch that widens
/// under load, `d(curvature)/dR = 4 (dM/dR) / (pi E R^4) - 2 strain / R^2`
/// (Van Rooij et al. 2023, Peer Community Journal 3:e78, eqs 10 and 17: the
/// ring's strain swings by half the difference between its two sides).
/// Lengths and sections stay as they are, so no carbon moves.
pub fn bend_year(
    arena: &mut Arena,
    traits: &Traits,
    borne: &mut Vec<Borne>,
    scratch: &mut SagScratch,
) -> crate::Result<()> {
    bend(arena, traits, borne, scratch, false)
}

/// `bend_year`, or where the wood only `springs` the same with no year in it.
fn bend(
    arena: &mut Arena,
    traits: &Traits,
    borne: &mut Vec<Borne>,
    scratch: &mut SagScratch,
    springs: bool,
) -> crate::Result<()> {
    if arena.segs.is_empty() {
        return Ok(());
    }
    let n = arena.segs.len();
    borne
        .try_reserve_exact(n - borne.len())
        .map_err(|_| crate::Error::Memory {
            store: "wood strain",
            needed: (n * std::mem::size_of::<Borne>()) as u64,
        })?;
    borne.resize(n, [0.; 4]);
    let year = Year {
        borne,
        bends: true,
        springs,
    };
    sag_into(scratch, arena, traits, 1.0, Some(year))?;
    let pose = &scratch.pose;
    for (i, s) in arena.segs.iter_mut().enumerate() {
        if !s.alive() {
            continue;
        }
        s.base = pose.bases[i].map(|x| x as f32);
        s.tip = pose.tips[i].map(|x| x as f32);
        s.face(pose.headings[i], pose.sides[i]);
    }
    Ok(())
}

/// What each segment bears as it stands, after `borne`. Nothing moves.
pub(super) fn weigh(
    arena: &Arena,
    traits: &Traits,
    borne: &[Borne],
    scratch: &mut SagScratch,
) -> crate::Result<Vec<Borne>> {
    let mut now = Vec::new();
    let n = arena.segs.len();
    let needed = (n * std::mem::size_of::<Borne>()) as u64;
    refill(&mut now, n, [0.; 4], needed)?;
    now[..borne.len()].copy_from_slice(borne);
    let year = Year {
        borne: &mut now,
        bends: false,
        springs: true,
    };
    sag_into(scratch, arena, traits, 1.0, Some(year))?;
    Ok(now)
}

/// Springs the wood back from what a cut took off it. `held` is what each
/// segment left bore just before the cut (`weigh`).
pub(super) fn spring_back(
    arena: &mut Arena,
    traits: &Traits,
    borne: &mut Vec<Borne>,
    held: Vec<Borne>,
    scratch: &mut SagScratch,
) -> crate::Result<()> {
    let mut bears = held.clone();
    bend(arena, traits, &mut bears, scratch, true)?;
    for ((b, now), was) in borne.iter_mut().zip(bears).zip(held) {
        b[0] += now[0] - was[0];
        b[1] += now[1] - was[1];
    }
    Ok(())
}

/// How far a lever at `from` radians off the plumb line swings towards it
/// under a load that would turn it by `turn` if it stood level, or away from
/// it as a load is lifted. It never passes the plumb line, however slender
/// the wood: without this a year's weight would wind a thin shoot round.
fn swing(from: f64, turn: f64) -> f64 {
    let (s, c) = (0.5 * from).sin_cos_fixed();
    let left = (-turn.abs()).exp_fixed();
    let (s, c) = if turn > 0.0 {
        (s * left, c)
    } else {
        (s, c * left)
    };
    from - 2.0 * s.atan2_fixed(c)
}

/// The turn the moment `added` gives a segment of heading `h`, as a rotation
/// vector: a bend across it and a twist along it. `lever` is the arm the load
/// hangs on, in kilogram metres, and `bend` turns newton metres into radians
/// at once. A load that comes to stay bends the wood `creep` times as much
/// again; one that goes gives back only what bent at once.
fn yielded(added: V3, h: V3, lever: V3, bend: f64, creep: f64) -> V3 {
    // Wood is some fourteen times softer in shear than along the grain, and
    // a round section twice as stiff against twist as against bending.
    const TWIST: f64 = 7.0;
    let along = dot(added, h);
    let across = sub(added, scale(h, along));
    let arm = sub(lever, scale(h, dot(lever, h)));
    let run = fast_hypot(arm[0], arm[1]);
    let twist = if run > 1e-9 {
        let side = (arm[1] * h[0] - arm[0] * h[1]).signum();
        let turn = side * along * TWIST * bend;
        let slow = if turn > 0.0 { 1.0 + creep } else { 1.0 };
        side * swing(run.atan2_fixed(-arm[2]), turn * slow)
    } else {
        0.0
    };
    add(
        bent(
            across,
            if norm(lever) > 0.0 { lever } else { h },
            bend,
            creep,
        ),
        scale(h, twist),
    )
}

/// The turn a moment `across` a segment gives it, about that moment's own
/// axis. The arm its load hangs on swings towards the plumb line or away from
/// it: a crown to one side bends an upright stem as it bends a level one.
fn bent(across: V3, lever: V3, bend: f64, creep: f64) -> V3 {
    let size = norm(across);
    if size == 0.0 {
        return [0.0; 3];
    }
    let axis = scale(across, 1.0 / size);
    let flat = |v: V3| sub(v, scale(axis, dot(v, axis)));
    let (arm, down) = (flat(lever), flat([0.0, 0.0, -1.0]));
    // The way round to the plumb line, below zero where the moment lifts.
    let fall = dot(cross(arm, down), axis).atan2_fixed(dot(arm, down));
    let turned = if fall > 0.0 {
        fallen(
            fall,
            size * bend * (1.0 + creep),
            norm(arm) * bend * (1.0 + creep),
        )
    } else {
        lifted(-fall, size * bend, norm(arm) * bend)
    };
    scale(axis, turned)
}

/// What a moment that would turn an arm by `turn` were it stiff swings one
/// that stands `from` off the plumb line towards it. `mass` is what the arm
/// carries, in the same measure: never more than all of it would, unless the
/// moment is more than that.
fn fallen(from: f64, turn: f64, mass: f64) -> f64 {
    swing(from, levelled(from, turn, mass))
}

/// The same for a load that goes, away from the plumb line. What went may
/// have weighed far more than the `mass` that is left, so a hanging arm rises
/// at least as far as a level one would.
fn lifted(from: f64, turn: f64, mass: f64) -> f64 {
    if from < std::f64::consts::FRAC_PI_2 {
        let least = -swing(std::f64::consts::FRAC_PI_2, -turn);
        least.max(-swing(from, -levelled(from, turn, mass)))
    } else {
        // It never passes upright, so what is left sets no bound.
        -swing(from, -turn / from.sin_cos_fixed().0.max(1e-9))
    }
}

/// What `turn` would be if the arm stood level.
fn levelled(from: f64, turn: f64, mass: f64) -> f64 {
    let (all, level) = (GRAVITY * mass, from.sin_cos_fixed().0);
    if turn >= all {
        turn
    } else if turn < all * level {
        turn / level
    } else {
        all
    }
}

/// How far a new ring that pulls with `lift` turns wood that stands `off` its
/// own pitch, both in radians: evenly while it stands off by `FULL_LEAN` or
/// more, then ever less the nearer it comes, so it never passes it.
fn righted(off: f64, lift: f64) -> f64 {
    let far = off.abs() - FULL_LEAN;
    let turned = if far >= lift {
        lift
    } else {
        let (even, near) = if far > 0.0 {
            (far, FULL_LEAN)
        } else {
            (0.0, off.abs())
        };
        even + near * (1.0 - (-(lift - even) / FULL_LEAN).exp_fixed())
    };
    turned.copysign(off)
}

/// The sag pass written into `scratch.pose`, every buffer refilled before it is read.
fn sag_into(
    scratch: &mut SagScratch,
    arena: &Arena,
    traits: &Traits,
    leaf_load: f64,
    mut year: Option<Year>,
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
        let leaf = arena.seg_leaf_area(i) * traits.leaf_wet_kg_m2;
        w_local[i] = if year.is_some() {
            let wood = arena.seg_fine_vol(i) + s.section * s.length;
            leaf + wood * traits.rho_green
        } else {
            leaf * (1.0 - leaf_load)
        };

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
            let mut rot = rots[p];
            // It keeps its place along its bearer, whose far end moved by half
            // its turn, and turns with it by the whole.
            let off = sub(b, segs[p].base_v3());
            let line = sub(segs[p].tip_v3(), segs[p].base_v3());
            let along = dot(off, line) / dot(line, line).max(1e-18);
            let beside = mat_vec(&rot, sub(off, scale(line, along)));
            let moved = scale(sub(tips[p], bases[p]), along);
            let mut pos = add(bases[p], add(moved, beside));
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
        let q_tip_turned = mat_vec(&r_parent, q_dist_tip[i]);

        let reit = arena.seg_reiter(i);
        // The bend a load gives a beam fixed at its base, as the turn of its
        // whole length: half the load past its end and a sixth of its own.
        let lever = add(
            q_tip_turned,
            scale(d_turned, 0.5 * w_dist[i] + w_local[i] / 6.0),
        );
        // The wood lies round the shoot's own first body and bends with it.
        // Storage parenchyma bears nothing, yet the fibres run all through it:
        // they bear as thinned wood of the whole width does.
        let wood = s.section.max(0.0) / std::f64::consts::PI;
        let radius_now = (wood + traits.first_body_m2(s.order)).sqrt();
        let fibre = 1.0 - arena.seg_storage(i) / s.section.max(1e-18);
        // The way the segment's far end points.
        let grown = mat_vec(&r_parent, h_v);
        let mut turn = [0.0; 3];
        let mut pitch_laid = 0.0;
        if radius_now > 0.0 && fibre > 0.0 && s.length > 0.0 {
            let pa = fibre * traits.wood_pa(s.order, reit);
            let stiff = |r: f64| pa * std::f64::consts::PI * r.powi(4) / 4.0;
            let moment = scale(cross(lever, [0.0, 0.0, -1.0]), GRAVITY);
            if let Some(Year { borne, bends, .. }) = &mut year {
                let [mx, my, was, laid] = borne[i].map(f64::from);
                let laid = if was > 0.0 {
                    laid
                } else {
                    grown[2].clamp(-1.0, 1.0).asin_fixed()
                };
                pitch_laid = laid;
                let grew = was > 0.0 && radius_now > was;
                let from = if was > 0.0 { was } else { radius_now };
                let bend = s.length / (stiff(from) * stiff(radius_now)).sqrt();
                turn = yielded(
                    sub(moment, [mx, my, 0.0]),
                    grown,
                    lever,
                    bend,
                    traits.creep_ratio,
                );
                if grew {
                    let ring = 2.0 * traits.reaction_strain * 1e-6 * s.length;
                    let lift = ring * (1.0 / was - 1.0 / radius_now);
                    let off = traits.held_pitch(s, laid, base_pos[2], reit)
                        - grown[2].clamp(-1.0, 1.0).asin_fixed();
                    let up = unit_or(cross(grown, [0.0, 0.0, 1.0]), [0.0; 3]);
                    turn = add(turn, scale(up, righted(off, lift)));
                }
                if !*bends {
                    turn = [0.0; 3];
                }
            } else if w_local[i] + w_dist[i] > 0.0 {
                // What was gathered is the leaves that are gone.
                let gone = scale(moment, -1.0);
                turn = yielded(gone, grown, lever, s.length / stiff(radius_now), 0.0);
            }
        }
        let angle = norm(turn);
        let has_rot = angle > 1e-12;
        let d_rot = if has_rot {
            rot_axis_angle_fast(scale(turn, 1.0 / angle), angle)
        } else {
            MAT3_ID
        };

        if let Some(Year { borne, .. }) = &mut year {
            // A limb that sank bears its load on a shorter arm from now on.
            // Its chord takes half the turn its tip does.
            let arm = add(lever, mat_vec(&d_rot, lever));
            let arm = scale(unit_or(arm, [0.0; 3]), norm(lever));
            borne[i] = [
                (-GRAVITY * arm[1]) as f32,
                (GRAVITY * arm[0]) as f32,
                radius_now as f32,
                pitch_laid as f32,
            ];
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
            let mut need_z = if raw_need > 1.0 { 1.0 } else { raw_need };
            // A year on the ground turns wood up towards its clearance. Wood
            // that springs from a cut is only kept from sinking: each pass of
            // the cut would else turn a leaning foot up by one year more.
            if year.as_ref().is_some_and(|year| year.springs) {
                need_z = need_z.min(d_unbent[2] / s.length);
            }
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
#[path = "sag_tests.rs"]
mod tests;
