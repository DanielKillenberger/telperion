//! Deterministic, light-guided multi-order meso-twig realization into `Tree` (`fn-384`).
//! Expands carried cohorts into 2-order curved `NodeKind::Twig` runs attached to structural
//! nodes, records outer-tip `Bloom` seats when flowering is active, and populates `CarriedCrown`
//! spans for Stage 4 optical-area foliage packing. Zero species branches.

use super::arena::{try_mark_main_stem, Arena};
use super::foliage_pack::{CarriedBearer, CarriedCrown, CarriedSpan};
use super::light::LightField;
use super::rng::{
    add, any_perp, cross, dot, key_mix, norm, rodrigues, scale, sub, unit_f64, unit_or, V3,
};
use super::sag::SaggedPose;
use super::traits::{ModelConstants, Traits};
use crate::math::{Transcendental, Vec3};
use crate::tree::{Bloom, BudFate, Node, NodeIdentity, NodeKind, ShootState, Tree};
use crate::{Error, Result};

const TAG_TWIG: u64 = 0x5457_4947;
const TAG_SUB: u64 = 0x5355_4254;

#[derive(Clone, Copy)]
pub struct SegSpan {
    pub p0: V3,
    pub pm: V3,
    pub p1: V3,
}

impl SegSpan {
    #[inline]
    pub fn sample(&self, frac: f64, fallback_h: V3) -> (V3, V3) {
        let f = frac.clamp(0.0, 1.0);
        let (a, b, t) = if f <= 0.5 {
            (self.p0, self.pm, 2.0 * f)
        } else {
            (self.pm, self.p1, 2.0 * (f - 0.5))
        };
        let p = [
            a[0] + t * (b[0] - a[0]),
            a[1] + t * (b[1] - a[1]),
            a[2] + t * (b[2] - a[2]),
        ];
        let h = unit_or([b[0] - a[0], b[1] - a[1], b[2] - a[2]], fallback_h);
        (p, h)
    }
}

#[inline]
fn to_yup(p: V3) -> Vec3 {
    Vec3::new(p[0], p[2], -p[1])
}

/// Reference reach above which coarse LOD collapses long primary twigs into one
/// span, and the reference step length used to conserve calibrated fork density.
const COARSE_COLLAPSE_REACH: f64 = 0.36;

/// Adaptive internode step count for a full-detail primary shoot.
/// `step_length` stays strictly below `COARSE_COLLAPSE_REACH` (`<= 0.33 m < 0.36 m`)
/// across all non-negative `reach_extra` (including the catalogue maximum `twig_reach_m = 5.0`)
/// and `evergreen in [0, 1]` via smooth hyperbolic saturation, so adaptive stepping
/// never drops below the calibrated `0.36 m` reference step count and imposes no
/// upper cap on growth.
#[inline]
fn adaptive_twig_steps(len: f64, reach_extra: f64, evergreen: f64) -> usize {
    let reach_blend = if reach_extra > 0.0 {
        reach_extra / (reach_extra + 1.25)
    } else {
        0.0
    };
    let step_length = 0.19 + 0.14 * (reach_blend * (1.0 - evergreen) + evergreen);
    let raw = (len / step_length).round() as usize;
    let min_steps = if evergreen < 0.5 && len >= 0.46 { 3 } else { 2 };
    if raw < min_steps {
        min_steps
    } else {
        raw
    }
}

/// Per-joint fork probability conserving exact expected fork density against the
/// calibrated `COARSE_COLLAPSE_REACH` step baseline (`ref_steps = (len / 0.36).round()`,
/// `ref_joints = (ref_steps - 1).max(1)`) without imposing any upper cap on adaptive
/// stepping.
#[inline]
fn fork_prob_per_joint(len: f64, n_steps: usize, twig_fork_prob: f64) -> f64 {
    let ref_steps = (len / COARSE_COLLAPSE_REACH).round() as usize;
    let ref_joints = if ref_steps > 1 {
        (ref_steps - 1) as f64
    } else {
        1.0
    };
    let cur_joints = if n_steps > 1 {
        (n_steps - 1) as f64
    } else {
        1.0
    };
    let fork_scale = if cur_joints > ref_joints {
        ref_joints / cur_joints
    } else {
        1.0
    };
    twig_fork_prob * fork_scale
}

/// Continuous organic twig steering state carried along a single primary or
/// secondary shoot so internodes curve coherently rather than zig-zagging with
/// uncorrelated white noise.
#[derive(Clone, Copy)]
struct ShootMotion {
    /// Twig-local starting phyllotactic azimuth (rad).
    phi0: f64,
    /// Persistent lateral arch curvature (rad/m, signed per twig).
    sweep_lat: f64,
    /// Persistent vertical arch / wave curvature (rad/m, signed per twig).
    sweep_up: f64,
    /// Low-frequency wave phase (rad) for silky undulation along long/weeping shoots.
    wave_phase: f64,
    /// Effective lateral planarity in `[0, 1]` (`planarity_at(pa).max(twig_plagiotropy)`).
    planarity: f64,
    /// Evergreen conifer factor in `[0, 1]` (`0` deciduous broadleaf, `1` persistent conifer).
    evergreen: f64,
    /// Per-shoot droop multiplier (flank vs pendant curtain, whorl leaders).
    droop_mult: f64,
    /// Local bearer sky-light level in `[0, 1]`; phototropic tip curl rises in sunlit crown.
    light_level: f64,
}

/// Advance the smooth curving spine heading of a shoot (accumulating light
/// seeking, plagiotropy, catenary droop, phototropic upward tip lift, coherent
/// arch/S-curve sweep, and organic wander), and return both `(new_spine, step_dir)`
/// where `step_dir` applies true alternating/spiral sympodial nodal zig-zag
/// around `new_spine` so consecutive internodes visibly inflect at every bud node
/// instead of canceling back to a straight line.
#[inline]
#[allow(clippy::too_many_arguments)]
fn steer_step(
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
    // Plagiotropy eases the proximal shoot outward while allowing outer tips
    // to arch and cup organically in 3D instead of pinning flat.
    let plag_pull = scale(
        sub(horiz, scale(spine, dot(horiz, spine))),
        traits.twig_plagiotropy * (0.62 - 0.34 * step_frac),
    );
    let droop_raw = traits.twig_droop_at(pa) * motion.droop_mult;
    let droop_frac = droop_raw / (droop_raw + 1.10);
    // Smooth catenary droop that intensifies gradually from collar to tip.
    let droop = droop_raw * (0.38 + 0.96 * step_frac);
    let grav = [0.0, 0.0, -droop];

    // Phototropic upward tip curl on sunlit, non-weeping broadleaves:
    // horizontal/arching shoots curl gracefully upward toward a ~20 deg
    // sunlit cup without pushing already-ascending shoots vertical.
    let tip_curve = step_frac * step_frac;
    let sky_deficit = if spine[2] < 0.32 {
        let d = (0.32 - spine[2]) / 0.32;
        d / (1.0 + 0.75 * d)
    } else {
        0.0
    };
    let phototropic_lift = (0.44 * traits.twig_light_seek + 0.22 * traits.tropism_at(pa))
        * motion.light_level
        * sky_deficit
        * (1.0 - droop_frac)
        * (1.0 - 0.72 * motion.evergreen)
        * (0.14 + 1.15 * tip_curve);
    let lift_vec = [0.0, 0.0, phototropic_lift];

    // Twig-local orthonormal side / up frame perpendicular to `spine`,
    // matching `side_ax = cross(d_main, +Z)` in the fork loop so unilateral
    // recoil opposes the fork direction directly.
    let side = unit_or(cross(spine, [0.0, 0.0, 1.0]), any_perp(spine));
    let up_p = unit_or(cross(spine, side), any_perp(spine));

    // Coherent sweeping arch along the twig + silky low-frequency lateral wave
    // on weeping curtains so hanging whips sway organically instead of hanging
    // like vertical plumb lines. Keep vertical S-wave undulation clearly alive
    // even on planar sprays so eye-level views show real organic brushwork,
    // without monotonically hooking ascending shoots upward.
    let wave = (std::f64::consts::PI * 1.15 * step_frac + motion.wave_phase).sin_fixed();
    let sweep_scale = 1.0 - 0.74 * motion.evergreen;
    let lat_curve = motion.sweep_lat * (0.85 + 0.45 * wave)
        + droop_frac * 0.90 * wave * (0.55 + 0.45 * traits.wander_at(pa));
    let up_curve = motion.sweep_up * (1.0 - 0.18 * motion.planarity) * (0.32 + 0.74 * wave);
    let sweep_vec = scale(
        add(scale(side, lat_curve), scale(up_p, up_curve)),
        sweep_scale,
    );

    // Accumulating organic wander along the spine (scaled by species wander).
    let wander = traits.wander_at(pa);
    let w_phi = unit_f64(step_key) * std::f64::consts::TAU;
    let w_vec = scale(
        add(
            scale(side, w_phi.cos_fixed()),
            scale(up_p, w_phi.sin_fixed() * (1.0 - 0.18 * motion.planarity)),
        ),
        (0.75 * wander + 0.22) * (1.0 - 0.74 * motion.evergreen),
    );

    // Subtle permanent spine recoil opposite a unilateral fork -> organic Y-forks.
    let recoil_amp = (0.11 + 0.15 * traits.sympodial_abort + 0.08 * wander)
        * (1.0 - 0.62 * droop_frac)
        * (1.0 - 0.75 * motion.evergreen);
    let recoil_vec = scale(side, fork_recoil_sgn * recoil_amp);

    let phys = scale(
        add(
            add(scale(g_dir, traits.twig_light_seek), plag_pull),
            add(grav, lift_vec),
        ),
        ds,
    );
    // Smoothly saturate per-step organic perturbation (`sweep + wander + recoil`)
    // via `m / sqrt(1 + (m / M)^2)` so aligned random kicks never fold a living
    // woody shoot into an 80-110 deg bent-wire elbow while preserving physical
    // gravity droop and light response.
    let org_raw = add(scale(add(sweep_vec, w_vec), ds), recoil_vec);
    let org_perp = sub(org_raw, scale(spine, dot(org_raw, spine)));
    let om = norm(org_perp);
    let org_sat = if om > 1e-9 {
        let ratio = om / 0.40;
        let scaled = om / (1.0 + ratio * ratio).sqrt();
        scale(org_perp, scaled / om)
    } else {
        [0.0; 3]
    };
    let next_spine = unit_or(add(spine, add(phys, org_sat)), spine);

    // True sympodial / phyllotactic nodal zig-zag evaluated as an alternating
    // or spiral offset around `next_spine` (so consecutive internodes deflect
    // left-right and subtly up-down around the curving arc rather than canceling
    // back to a straight line).
    let symp_raw = 0.20 + 0.34 * traits.sympodial_abort + 0.18 * wander;
    let symp_sat = symp_raw / (1.0 + 2.15 * symp_raw);
    let symp_amp = symp_sat * (1.0 - 0.66 * droop_frac) * (1.0 - 0.78 * motion.evergreen);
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

/// The radius a shoot of radius `own` leaves wood of radius `bearer`
/// with: their geometric mean, at most half again its own, so thin wood eases
/// out of thick over its first internode and never starts as a step.
#[inline]
fn flare(own: f64, bearer: f64) -> f64 {
    if bearer > own {
        (own * bearer).sqrt().min(1.5 * own)
    } else {
        own
    }
}

/// Keep synthesized fine twigs above the ground clearance plane (`z >= 0.22 m`
/// so hanging foliage stays above `y = 0`) by smoothly tilting `dir` upward
/// while preserving exact segment length. Strictly dormant when `next[2] >= 0.22`.
#[inline]
fn keep_above_ground(origin: V3, dir: V3, step: f64) -> (V3, V3) {
    let next = add(origin, scale(dir, step));
    let clearance = 0.22;
    let below = step > 1e-9 && next[2] < clearance;
    if below {
        let raw_z = (clearance - origin[2]) / step;
        let need_z = if raw_z < -0.95 {
            -0.95
        } else if raw_z > 0.95 {
            0.95
        } else {
            raw_z
        };
        let xy_sq = 1.0 - need_z * need_z;
        let xy = if xy_sq > 0.0 { xy_sq.sqrt() } else { 0.0 };
        let cur_xy = dir[0].hypot_fixed(dir[1]);
        let lifted = if cur_xy > 1e-9 {
            [dir[0] * (xy / cur_xy), dir[1] * (xy / cur_xy), need_z]
        } else {
            [xy, 0.0, need_z]
        };
        let d_u = unit_or(lifted, [0.0, 0.0, 1.0]);
        (d_u, add(origin, scale(d_u, step)))
    } else {
        (dir, next)
    }
}

struct ActiveMeta {
    seg_idx: usize,
    total_shoots: u32,
    eff_leaf: f64,
    l_seg: f64,
    r_par: f64,
    is_end: bool,
}

fn collect_active_bearers(
    arena: &Arena,
    light: &LightField,
    traits: &Traits,
) -> Result<(Vec<ActiveMeta>, f64)> {
    if traits.cauline_frac <= 0.0 {
        return Ok((Vec::new(), 0.0));
    }
    let segs = &arena.segs;
    let n = segs.len();
    let mut has_child = Vec::new();
    has_child.try_reserve_exact(n).map_err(|_| Error::Memory {
        store: "twig layer",
        needed: n as u64,
    })?;
    has_child.resize(n, false);
    for s in segs {
        if s.alive() && s.parent != u32::MAX {
            has_child[s.parent as usize] = true;
        }
    }
    let mc_def = ModelConstants::default();
    let is_main = if traits.rosette_leaf_cap > 0.0 {
        try_mark_main_stem(segs)?
    } else {
        Vec::new()
    };
    let mut tree_total_leaf = 0.0_f64;
    let mut active_leaf = 0.0_f64;
    let mut bearers = Vec::new();
    let est = n / 2 + 1;
    bearers.try_reserve(est).map_err(|_| Error::Memory {
        store: "twig layer",
        needed: (est as u64).saturating_mul(std::mem::size_of::<ActiveMeta>() as u64),
    })?;
    for i in 0..n {
        let s = &segs[i];
        let cohorts = arena.seg_cohorts(i);
        if !s.alive() || cohorts.is_empty() {
            continue;
        }
        let total_shoots: u32 = cohorts.iter().map(|c| c.shoot_count).sum();
        let r_par = (s.section / std::f64::consts::PI).sqrt();
        let is_stem_apex = s.terminal_alive() && !is_main.is_empty() && is_main[i];
        let ros_sh = traits.rosette_share(s.length, 2.0 * r_par, is_stem_apex, &mc_def);
        let seg_leaf: f64 = cohorts.iter().map(|c| c.leaf_area).sum::<f64>() * (1.0 - ros_sh);
        if total_shoots == 0 || seg_leaf <= 1e-6 {
            continue;
        }
        tree_total_leaf += seg_leaf;
        let is_end = !has_child[i];
        let l_seg = light.sample(s.midpoint_v3());
        if !is_end && r_par > 0.068 && l_seg < 0.22 {
            continue;
        }
        active_leaf += seg_leaf;
        bearers.try_reserve(1).map_err(|_| Error::Memory {
            store: "twig layer",
            needed: ((bearers.len() + 1) as u64)
                .saturating_mul(std::mem::size_of::<ActiveMeta>() as u64),
        })?;
        bearers.push(ActiveMeta {
            seg_idx: i,
            total_shoots,
            eff_leaf: seg_leaf,
            l_seg,
            r_par,
            is_end,
        });
    }
    if bearers.is_empty() && tree_total_leaf > 0.0 {
        for i in 0..n {
            let s = &segs[i];
            let cohorts = arena.seg_cohorts(i);
            if !s.alive() || cohorts.is_empty() {
                continue;
            }
            let total_shoots: u32 = cohorts.iter().map(|c| c.shoot_count).sum();
            let seg_leaf: f64 = cohorts.iter().map(|c| c.leaf_area).sum();
            if total_shoots > 0 && seg_leaf > 0.0 {
                active_leaf += seg_leaf;
                bearers.try_reserve(1).map_err(|_| Error::Memory {
                    store: "twig layer",
                    needed: ((bearers.len() + 1) as u64)
                        .saturating_mul(std::mem::size_of::<ActiveMeta>() as u64),
                })?;
                bearers.push(ActiveMeta {
                    seg_idx: i,
                    total_shoots,
                    eff_leaf: seg_leaf,
                    l_seg: light.sample(s.midpoint_v3()),
                    r_par: (s.section / std::f64::consts::PI).sqrt(),
                    is_end: !has_child[i],
                });
            }
        }
    }
    if active_leaf > 0.0 && (tree_total_leaf - active_leaf).abs() > 1e-12 {
        let redist = tree_total_leaf / active_leaf;
        for b in &mut bearers {
            b.eff_leaf *= redist;
        }
    }
    Ok((bearers, tree_total_leaf))
}

/// The most a shoot turns at one node, in radians: 18°.
const BEND_FROM: f64 = 0.314_159_265_358_979_3;
/// A bend's radius at a hard turn, as a share of the shorter internode
/// at its joint.
const BEND_RADIUS: f64 = 0.75;
/// The most of an internode a bend at one end may take, preserving generous
/// straight bearing length for rigid sprays and conifer shootlets.
const BEND_MOST: f64 = 0.18;

/// Joint `j` of a shoot as the nodes it is laid with: itself, or, where
/// it turns past `BEND_FROM`, the nodes of its smooth C¹ bend, from where
/// the wood leaves the straight internode before it to where it meets
/// the next, no node turning more than `BEND_FROM`. Rigid sprays need
/// straight wood under them, so a shoot turns smoothly between its internodes.
/// The bend grows from nothing at `BEND_FROM`, so no shoot changes shape by a step.
fn bend(pts: &[(V3, f64, V3)], j: usize, out: &mut Vec<(V3, f64, V3)>) {
    out.clear();
    let (at, r, _) = pts[j];
    let (a, b) = (sub(at, pts[j - 1].0), sub(pts[j + 1].0, at));
    let (la, lb) = (norm(a), norm(b));
    let (ua, ub) = (unit_or(a, pts[j].2), unit_or(b, pts[j + 1].2));
    // Half the turn, from the two headings' sum and difference.
    let (along, across) = (norm(add(ua, ub)), norm(sub(ub, ua)));
    let turn = 2.0 * across.atan2_fixed(along);
    // A shoot doubling back on itself has no plane to bend in.
    if turn <= BEND_FROM || along < 1e-6 {
        out.push(pts[j]);
        return;
    }
    let half = across / along;
    let share = (BEND_RADIUS * (half - (0.5 * BEND_FROM).tan_fixed())).min(BEND_MOST);
    let t = share * la.min(lb);
    let (r0, r1) = (
        r + (pts[j - 1].1 - r) * t / la,
        r + (pts[j + 1].1 - r) * t / lb,
    );
    // Equal edges, each turned at most `BEND_FROM`, close the gap smoothly
    // between the two straight internodes (`n >= 2` keeps one continuous run).
    let n_raw = (turn / BEND_FROM).ceil() as usize;
    let n = if n_raw < 2 { 2 } else { n_raw };
    let heading = |k: usize| {
        let u = k as f64 / n as f64;
        let (wa, wb) = (((1.0 - u) * turn).sin_fixed(), (u * turn).sin_fixed());
        unit_or(add(scale(ua, wa), scale(ub, wb)), ub)
    };
    let reach: f64 = (1..n)
        .map(|k| ((k as f64 / n as f64 - 0.5) * turn).cos_fixed())
        .sum();
    let edge = t * along / reach;
    let mut p = sub(at, scale(ua, t));
    out.push((p, r0, ua));
    for k in 1..n {
        let u = k as f64 / (n - 1) as f64;
        if k + 1 == n {
            out.push((add(at, scale(ub, t)), r1, ub));
        } else {
            p = add(p, scale(heading(k), edge));
            out.push((p, r0 + (r1 - r0) * u, heading(k)));
        }
    }
}

/// Record bearing edges only after their wood exists. The first point
/// connects to the structural branch, or is the shared node at a fork.
/// A joint between is laid as the nodes of its bend, and the internode
/// into the first of them bears. `seats` takes that first node of every
/// joint and of the tip, with its place and radius: where a fork leaves.
#[allow(clippy::too_many_arguments)]
fn push_twig_chain(
    tree: &mut Tree,
    parent_node: u32,
    pts: &[(V3, f64, V3)],
    fallback_sd: V3,
    base_key: u64,
    flowering_share: f64,
    spans: &mut Vec<CarriedSpan>,
    first_weight: f64,
    seats: &mut Vec<(u32, V3, f64)>,
) -> Result<()> {
    seats.clear();
    let mut ends = Vec::with_capacity(4);
    // A joint's turn is under a half turn: ten nodes at most.
    let add = 10 * pts.len();
    let per_node = std::mem::size_of::<Node>()
        + std::mem::size_of::<[f32; 6]>()
        + std::mem::size_of::<u32>()
        + std::mem::size_of::<f64>();
    let needed = ((tree.nodes.len() + add) as u64) * (per_node as u64);
    let refused = |_| Error::Memory {
        store: "twig layer",
        needed,
    };
    tree.nodes.try_reserve(add).map_err(refused)?;
    tree.frames.try_reserve(add).map_err(refused)?;
    tree.keys.try_reserve(add).map_err(refused)?;
    tree.grown.try_reserve(add).map_err(refused)?;
    let run_branch = tree.nodes.len() as u32;
    let base_r = pts[0].1.max(0.0003);
    let mut parent = parent_node;
    let mut prev_pos = tree.nodes[parent_node as usize].position;
    let last = pts.len() - 1;
    for idx in 0..=last {
        if idx > 0 && idx < last {
            bend(pts, idx, &mut ends);
        } else {
            ends.clear();
            ends.push(pts[idx]);
        }
        for (end, &(pt, rad, dir)) in ends.iter().enumerate() {
            let pos = to_yup(pt);
            if idx == 0 && pos == prev_pos {
                continue;
            }
            let seg_len = (pos - prev_pos).length().max(0.002);
            let r = rad.max(0.00025);
            let h_y = to_yup(dir);
            let s_y = to_yup(unit_or(any_perp(dir), fallback_sd));
            let node_idx = tree.nodes.len() as u32;
            let mut node = Node::root();
            node.identity =
                NodeIdentity::lineage(key_mix(base_key, idx as u64, 0x7477, end as u64));
            node.shoot = ShootState {
                bud_fate: if parent == parent_node {
                    BudFate::Lateral
                } else {
                    BudFate::Terminal
                },
            };
            node.position = pos;
            node.parent = Some(parent);
            node.radius = r;
            // A fork's first point is its bearer's node: its wood starts
            // from the radius it has there.
            node.start_radius = if parent == parent_node {
                r.max(pts[0].1)
            } else {
                tree.nodes[parent as usize].radius.max(r)
            };
            node.base_radius = base_r;
            node.branch = run_branch;
            node.kind = NodeKind::Twig;
            node.stem = false;
            tree.nodes.push(node);
            tree.frames.push([
                h_y.x as f32,
                h_y.y as f32,
                h_y.z as f32,
                s_y.x as f32,
                s_y.y as f32,
                s_y.z as f32,
            ]);
            tree.keys
                .push((key_mix(base_key, idx as u64, 0x6B65, end as u64) & 0xFFFF_FFFF) as u32);
            tree.grown.push(seg_len);
            if idx > 0 && end == 0 {
                seats.push((node_idx, pt, rad));
                let weight = if idx == 1 { first_weight } else { 1.0 };
                if weight > 0.0 {
                    spans.push(CarriedSpan {
                        node: node_idx,
                        weight,
                    });
                }
            }
            parent = node_idx;
            prev_pos = pos;
        }
    }
    if flowering_share > 0.0 && parent != parent_node {
        tree.blooms.try_reserve(1).map_err(|_| Error::Memory {
            store: "twig layer",
            needed: ((tree.blooms.len() + 1) * std::mem::size_of::<Bloom>()) as u64,
        })?;
        tree.blooms.push(Bloom {
            node: parent,
            share: flowering_share,
        });
    }
    Ok(())
}

/// Append carried light-guided meso-twigs to `tree` and return the `CarriedCrown` for Stage 4.
/// Below the detail floor long primaries become one straight run.
/// Short primaries retain their joints and the forks seated on them, so
/// spray eligibility stays the same.
/// Dropping whole shoots would thin the crown before prefix selection.
#[allow(clippy::too_many_arguments)]
pub fn append_carried_twigs(
    arena: &Arena,
    pose: &SaggedPose,
    spans: &[Option<SegSpan>],
    seg_nodes: &[u32],
    light: &LightField,
    traits: &Traits,
    flowering_share: f64,
    scale_factor: f64,
    min_wood_radius: f64,
    tree: &mut Tree,
) -> Result<Option<CarriedCrown>> {
    let (bearers, tree_total_leaf) = collect_active_bearers(arena, light, traits)?;
    if bearers.is_empty() || tree_total_leaf <= 0.0 {
        return Ok(None);
    }
    // Twig radii are in grower metres; the supernatural scale enlarges them later.
    let floor = if min_wood_radius > 0.0 {
        min_wood_radius / scale_factor.max(1e-6)
    } else {
        0.0
    };
    let segs = &arena.segs;
    let mut r_h_max = 0.5_f64;
    for (idx, s) in segs.iter().enumerate() {
        if s.alive() {
            let t = pose.tips[idx];
            r_h_max = r_h_max.max(t[0].hypot_fixed(t[1]));
        }
    }

    let mut carried_bearers = Vec::new();
    carried_bearers
        .try_reserve(bearers.len())
        .map_err(|_| Error::Memory {
            store: "twig layer",
            needed: (bearers.len() * std::mem::size_of::<CarriedBearer>()) as u64,
        })?;
    let mut chain: Vec<(V3, f64, V3)> = Vec::with_capacity(16);
    let mut sub_chain: Vec<(V3, f64, V3)> = Vec::with_capacity(8);
    let (mut seats, mut fork_seats) = (Vec::with_capacity(12), Vec::with_capacity(4));
    let mut skipped_any = false;

    for b_info in &bearers {
        let i = b_info.seg_idx;
        let par_node = seg_nodes[i];
        if par_node == u32::MAX {
            skipped_any = true;
            continue;
        }
        let s = &segs[i];
        let sd = pose.sides[i];
        let h_base = pose.headings[i];
        let span = spans[i].unwrap_or_else(|| {
            let b = pose.bases[i];
            let t = pose.tips[i];
            SegSpan {
                p0: b,
                pm: [
                    0.5 * (b[0] + t[0]),
                    0.5 * (b[1] + t[1]),
                    0.5 * (b[2] + t[2]),
                ],
                p1: t,
            }
        });
        // Persistent evergreen foliage clothes 1st- and 2nd-degree branches along
        // living branch wood (`r_par < 0.036 m`), naturally thinning only on thick,
        // heavily shaded basal collars right against the lower trunk (`S1`/`S3`).
        let r_frac = b_info.r_par / 0.036;
        let young = if r_frac >= 1.0 || (b_info.r_par > 0.022 && b_info.l_seg < 0.24) {
            0.0
        } else {
            let taper = 1.0 - r_frac * r_frac;
            taper * (0.60 + 0.40 * b_info.l_seg)
        };
        let evergreen: f64 = if s.order == 0 || traits.leaf_years <= 1.0 {
            0.0
        } else if traits.leaf_years >= 5.0 {
            young
        } else {
            young * (traits.leaf_years - 1.0) / 4.0
        };
        let g_seg = light.gradient(s.midpoint_v3());
        let wood_factor = if b_info.is_end {
            1.0
        } else {
            let base_wf = (1.0 - (b_info.r_par / 0.042).min(0.75)) * (0.45 + 0.55 * b_info.l_seg);
            base_wf + evergreen * (0.85 - base_wf) * (if base_wf < 0.85 { 1.0 } else { 0.0 })
        };
        let max_tw = if b_info.is_end {
            4usize + (2.0 * evergreen).round() as usize
        } else {
            1usize + (3.0 * evergreen).round() as usize
        };
        let min_tw = if b_info.is_end {
            2usize
        } else {
            1usize + (2.0 * evergreen).round() as usize
        };
        let n_twigs_raw = (f64::from(b_info.total_shoots).sqrt()
            * (1.05 + 0.45 * evergreen)
            * wood_factor)
            .ceil() as usize;
        let n_twigs = if n_twigs_raw < min_tw {
            min_tw
        } else if n_twigs_raw > max_tw {
            max_tw
        } else {
            n_twigs_raw
        };
        let phi0 = unit_f64(key_mix(s.key, TAG_TWIG, 999, 0)) * std::f64::consts::TAU;
        let ins_tw = traits.insertion_at(s.pa.max(0.55));
        let sub_pa = (s.pa + 0.15).min(1.0);
        let sub_droop_eff = traits.twig_droop_at(sub_pa).min(1.5);
        let p_eff = traits.planarity_at(s.pa);
        let r_pipe = (b_info.eff_leaf
            / ((n_twigs as f64)
                * std::f64::consts::PI
                * traits.leaf_per_sapwood_lo.max(0.05)
                * 1e4))
            .sqrt();
        let r_floor = if 0.09 * traits.primary_radius_m > 0.0003 {
            0.09 * traits.primary_radius_m
        } else {
            0.0003
        };
        // A shoot is never thinner at its base than a living tip.
        let r_least = r_floor.max(0.0010);
        let r0 = r_pipe.clamp(r_least, b_info.r_par.min(0.0038).max(r_least));
        let mut leaf_spans = Vec::with_capacity(16);
        // Retain the joints of short primaries. Even one merged step
        // would admit a shootlet too long for either natural internode.
        let long = traits.twig_reach_m >= COARSE_COLLAPSE_REACH;
        let coarse = floor > r0 && long;
        // Adaptive organic internode step: deciduous broadleaves use ~17.5 cm
        // mean internodes with botanical acropetal shortening (yielding 3-4
        // curved woody segments per mature shoot and short ~8-13 cm outer tips,
        // never 2-stick wires), scaling smoothly on long weeping whips and
        // staying wider on evergreen conifers so rigid needle shootlets fit.
        let reach_extra = if traits.twig_reach_m > 0.80 {
            traits.twig_reach_m - 0.80
        } else {
            0.0
        };
        let shoot_planarity = p_eff.max(traits.twig_plagiotropy);
        let wander_s = traits.wander_at(s.pa);
        for tw in 0..n_twigs {
            let k = key_mix(s.key, TAG_TWIG, tw as u64, 0);
            let u_al = ((tw as f64) + 0.25 + 0.5 * unit_f64(k)) / (n_twigs as f64);
            let frac = if b_info.is_end {
                0.42 + 0.58 * u_al
            } else {
                0.32 + 0.68 * u_al
            };
            let (mut p, h) = span.sample(frac, h_base);
            if coarse {
                p = span.p1;
            }
            let bn = unit_or(cross(h, sd), any_perp(h));
            let sd_orth = unit_or(cross(bn, h), sd);
            let phi_sp = phi0 + (tw as f64) * traits.phyllotaxis_rad;
            let phi_base = if p_eff > 0.0 {
                let flank = unit_or(cross([0.0, 0.0, 1.0], h), sd_orth);
                let phi_f = dot(flank, bn).atan2_fixed(dot(flank, sd_orth));
                let target = phi_f + std::f64::consts::PI * f64::from((tw as u32) & 1);
                let mut d_ang = (target - phi_sp).rem_euclid(std::f64::consts::TAU);
                if d_ang > std::f64::consts::PI {
                    d_ang -= std::f64::consts::TAU;
                }
                phi_sp + p_eff * d_ang
            } else {
                phi_sp
            };
            // Subtle organic azimuth spread prevents laser-aligned combs on planar boughs.
            let phi_jitter = (unit_f64(key_mix(k, 17, 19, 23)) - 0.5)
                * (0.28 + 0.34 * (1.0 - p_eff))
                * (1.0 - 0.50 * evergreen);
            let phi = phi_base + phi_jitter;
            let radial = add(scale(sd_orth, phi.cos_fixed()), scale(bn, phi.sin_fixed()));
            let rot_ax = unit_or(cross(h, radial), bn);
            let tilt = ins_tw * (0.70 + 0.42 * unit_f64(key_mix(k, 1, 2, 3)));
            let mut d = unit_or(rodrigues(h, rot_ax, tilt), radial);

            let r_h = p[0].hypot_fixed(p[1]);
            let rad_scale = if traits.twig_radial_scale > 0.0 {
                let rf = (r_h / (0.5 * r_h_max).max(0.25)).clamp(0.08, 1.0);
                1.0 + traits.twig_radial_scale.clamp(0.0, 1.0) * (rf - 1.0)
            } else {
                1.0
            };
            let droop_base = if s.order == 0 && traits.whorl_strength > 0.0 {
                1.0 - traits.whorl_strength.clamp(0.0, 1.0)
            } else if evergreen > 0.0 && (tw & 1) == 0 {
                // Alternate outward flanking side-sprays with hanging pendant
                // curtains so 1st-degree branches stay clothed along both sides
                // and top, not bare wooden poles above dangling threads (S3).
                1.0 - 0.72 * evergreen
            } else {
                1.0
            };
            let len = traits.twig_reach_m
                * rad_scale
                * (0.55 + 0.65 * unit_f64(key_mix(k, 4, 5, 6)))
                * (0.55 + 0.45 * wood_factor);
            let n_steps = if coarse {
                1
            } else {
                adaptive_twig_steps(len, reach_extra, evergreen)
            };
            let mean_ds = len / (n_steps as f64);
            // Botanical acropetal internode shortening: proximal internodes are
            // longer and sturdier while distal internodes shorten smoothly toward
            // the terminal bud; symmetric weights sum to exact `len`.
            let acropetal = if n_steps >= 3 {
                0.44 * (1.0 - evergreen)
            } else if n_steps == 2 {
                0.24 * (1.0 - evergreen)
            } else {
                0.0
            };
            // Conserve calibrated fork density smoothly as internodes refine.
            let fork_prob_node = fork_prob_per_joint(len, n_steps, traits.twig_fork_prob);

            let sweep_mag = 0.72 + 0.62 * wander_s + 0.38 * traits.sympodial_abort;
            let motion = ShootMotion {
                phi0: unit_f64(key_mix(k, 29, 31, 37)) * std::f64::consts::TAU,
                sweep_lat: (unit_f64(key_mix(k, 41, 43, 47)) * 2.0 - 1.0) * sweep_mag,
                sweep_up: (unit_f64(key_mix(k, 53, 59, 61)) * 2.0 - 1.0) * (0.44 * sweep_mag),
                wave_phase: unit_f64(key_mix(k, 67, 71, 73)) * std::f64::consts::TAU,
                planarity: shoot_planarity,
                evergreen,
                droop_mult: droop_base,
                light_level: b_info.l_seg,
            };

            chain.clear();
            let r_collar = flare(r0, b_info.r_par);
            chain.push((p, r_collar, d));

            let mut spine = d;
            let mut prev_r = r_collar;
            let mut fork_taper = 1.0_f64;
            let mut s_frac = 0.0_f64;
            let inv_n = 1.0 / (n_steps as f64);
            for st in 1..=n_steps {
                let u_step = if n_steps > 1 {
                    (st - 1) as f64 / (n_steps - 1) as f64
                } else {
                    0.5
                };
                let w_step = 1.0 + acropetal * (1.0 - 2.0 * u_step);
                let ds = mean_ds * w_step;
                s_frac += w_step * inv_n;
                let sf = s_frac;
                // Check whether the previous joint (`st - 1`) produced a unilateral
                // fork so the continuing shoot recoils subtly opposite it and steps
                // down in girth per the pipe model.
                let mut recoil_sgn = 0.0_f64;
                if st > 1 && st <= n_steps {
                    let fk_prev = key_mix(k, TAG_SUB, (st - 1) as u64, 0);
                    if unit_f64(fk_prev) < fork_prob_node {
                        let both = unit_f64(key_mix(fk_prev, 9, 10, 11)) <= traits.twig_fork_prob;
                        if !both {
                            let first_sgn = if (fk_prev & 1) == 0 { -1.0 } else { 1.0 };
                            recoil_sgn = -first_sgn;
                            fork_taper *= 0.92;
                        } else {
                            fork_taper *= 0.87;
                        }
                    }
                }
                let (next_spine, d_raw) = steer_step(
                    spine,
                    g_seg,
                    ds,
                    st,
                    sf,
                    s.pa,
                    traits,
                    key_mix(k, st as u64, 7, 8),
                    motion,
                    recoil_sgn,
                );
                let (d_cl, p_next) = keep_above_ground(p, d_raw, ds);
                spine = next_spine;
                d = d_cl;
                // Progressive living-shoot taper: woody body near the collar tapering
                // smoothly into a crisp terminal bud tip, never thickening outward.
                let profile = 1.0 - 0.58 * sf - 0.22 * sf * sf;
                let r_target = r0 * profile * fork_taper;
                let r_bounded = if r_target > prev_r { prev_r } else { r_target };
                let r_st = if r_bounded > r_floor {
                    r_bounded
                } else {
                    r_floor
                };
                prev_r = r_st;
                chain.push((p_next, r_st, d));
                p = p_next;
            }
            if n_steps == 1 {
                chain[0].2 = chain[1].2;
            }
            let tip_bloom = if b_info.is_end && floor <= r0 {
                flowering_share
            } else {
                0.0
            };
            // A collapsed primary loses all its fork bearings. Beyond the
            // first step, carry one expected flank on the surviving wood.
            // On multi-step shoots, keep the sturdy basal internode clothed
            // inversely with droop so broadleaf/conifer shoots retain full
            // proximal bearing capacity while weeping whips hang bare near the limb.
            let basal_droop = traits.twig_droop_at(s.pa) * droop_base;
            let droop_ratio = basal_droop / 1.10;
            let non_weeping = 1.0 / (1.0 + droop_ratio * droop_ratio);
            let first_weight = if coarse && len > COARSE_COLLAPSE_REACH {
                1.0 + traits.twig_fork_prob * (len - COARSE_COLLAPSE_REACH) / len
            } else if n_steps <= 2 {
                1.0
            } else if non_weeping > evergreen {
                non_weeping
            } else {
                evergreen
            };
            push_twig_chain(
                tree,
                par_node,
                &chain,
                sd,
                k,
                tip_bloom,
                &mut leaf_spans,
                first_weight,
                &mut seats,
            )?;
            let sub_step_len = 0.155 + 0.15 * evergreen;
            let sub_wander = traits.wander_at(sub_pa);
            let sub_planarity = traits.planarity_at(sub_pa).max(traits.twig_plagiotropy);
            for st in 1..n_steps {
                let d_main = chain[st].2;
                // A fork leaves where the internode into its joint ends.
                let (parent, p_next, r_st) = seats[st - 1];
                let sf = st as f64 / n_steps as f64;
                let bn = any_perp(d_main);
                let fk = key_mix(k, TAG_SUB, st as u64, 0);
                if unit_f64(fk) < fork_prob_node {
                    let side_ax = unit_or(cross(d_main, [0.0, 0.0, 1.0]), any_perp(d_main));
                    let up_ax = unit_or(cross(side_ax, d_main), bn);
                    let min_sub = 0.10 + 0.10 * evergreen;
                    let sub_raw =
                        len * (1.0 - 0.55 * sf) * (0.45 + 0.30 * unit_f64(key_mix(fk, 1, 2, 3)));
                    let sub_len = if sub_raw > min_sub { sub_raw } else { min_sub };
                    let first_sgn = if (fk & 1) == 0 { -1.0_f64 } else { 1.0_f64 };
                    let signs = [first_sgn, -first_sgn];
                    for (si, &sgn) in signs.iter().enumerate() {
                        if si == 1 && unit_f64(key_mix(fk, 9, 10, 11)) > traits.twig_fork_prob {
                            continue;
                        }
                        let sr0_raw = r_st * 0.65;
                        let sr0 = if sr0_raw > r_floor { sr0_raw } else { r_floor };
                        // A short primary's forks bear most of its sprays.
                        if long && floor > sr0 {
                            continue;
                        }
                        let sk = key_mix(fk, si as u64, 0x5355, 0);
                        // Organic fork departure angle variation instead of uniform 46° fishbones.
                        let splay = 0.44 + 0.42 * unit_f64(key_mix(sk, 1, 2, 3));
                        let fwd = 0.54 + 0.28 * unit_f64(key_mix(sk, 4, 5, 6));
                        let pitch_j = (unit_f64(key_mix(sk, 7, 8, 9)) - 0.5)
                            * (0.48 * (1.0 - 0.35 * sub_planarity));
                        let s_d0 = unit_or(
                            add(
                                add(scale(d_main, fwd), scale(side_ax, splay * sgn)),
                                scale(
                                    up_ax,
                                    0.22 * (1.0 - traits.twig_plagiotropy) - 0.25 * sub_droop_eff
                                        + pitch_j,
                                ),
                            ),
                            d_main,
                        );
                        let sub_steps_raw = (sub_len / sub_step_len).round() as usize;
                        let sub_min = if evergreen < 0.5 && sub_len >= 0.16 {
                            2
                        } else {
                            1
                        };
                        let sub_steps = if sub_steps_raw < sub_min {
                            sub_min
                        } else {
                            sub_steps_raw
                        };
                        let sub_mean_ds = sub_len / (sub_steps as f64);
                        let sub_acro = if sub_steps >= 2 {
                            0.24 * (1.0 - evergreen)
                        } else {
                            0.0
                        };
                        let sub_sweep = 0.78 + 0.64 * sub_wander + 0.36 * traits.sympodial_abort;
                        let sub_motion = ShootMotion {
                            phi0: unit_f64(key_mix(sk, 11, 13, 17)) * std::f64::consts::TAU,
                            sweep_lat: (unit_f64(key_mix(sk, 19, 23, 29)) * 2.0 - 1.0) * sub_sweep,
                            sweep_up: (unit_f64(key_mix(sk, 31, 37, 41)) * 2.0 - 1.0)
                                * (0.50 * sub_sweep),
                            wave_phase: unit_f64(key_mix(sk, 43, 47, 53)) * std::f64::consts::TAU,
                            planarity: sub_planarity,
                            evergreen,
                            droop_mult: 0.85,
                            light_level: b_info.l_seg,
                        };
                        sub_chain.clear();
                        let sr_collar = flare(sr0, r_st);
                        sub_chain.push((p_next, sr_collar, s_d0));
                        let mut sp = p_next;
                        let mut s_spine = s_d0;
                        let mut sprev_r = sr_collar;
                        let mut sub_frac = 0.0_f64;
                        let inv_sub = 1.0 / (sub_steps as f64);
                        for sst in 1..=sub_steps {
                            let su = if sub_steps > 1 {
                                (sst - 1) as f64 / (sub_steps - 1) as f64
                            } else {
                                0.5
                            };
                            let sw = 1.0 + sub_acro * (1.0 - 2.0 * su);
                            let sub_ds = sub_mean_ds * sw;
                            sub_frac += sw * inv_sub;
                            let ssf = sub_frac;
                            let (next_s_spine, sd_raw) = steer_step(
                                s_spine,
                                g_seg,
                                sub_ds,
                                sst,
                                ssf,
                                sub_pa,
                                traits,
                                key_mix(sk, sst as u64, 12, 13),
                                sub_motion,
                                0.0,
                            );
                            let (sd_next, sp_next) = keep_above_ground(sp, sd_raw, sub_ds);
                            s_spine = next_s_spine;
                            let sr_raw = sr0 * (1.0 - 0.45 * ssf - 0.16 * ssf * ssf);
                            let sr_b = if sr_raw > sprev_r { sprev_r } else { sr_raw };
                            let sr_cur = if sr_b > r_floor { sr_b } else { r_floor };
                            sprev_r = sr_cur;
                            sub_chain.push((sp_next, sr_cur, sd_next));
                            sp = sp_next;
                        }
                        if sub_steps == 1 {
                            sub_chain[0].2 = sub_chain[1].2;
                        }
                        push_twig_chain(
                            tree,
                            parent,
                            &sub_chain,
                            sd,
                            sk,
                            if floor > sr0 { 0.0 } else { tip_bloom },
                            &mut leaf_spans,
                            1.0,
                            &mut fork_seats,
                        )?;
                    }
                }
            }
        }

        carried_bearers.push(CarriedBearer {
            seg_key: s.key,
            node_idx: par_node as usize,
            pa: s.pa,
            eff_leaf: b_info.eff_leaf,
            sd,
            spans: leaf_spans,
        });
    }

    let total_leaf = if skipped_any {
        carried_bearers.iter().map(|b| b.eff_leaf).sum()
    } else {
        tree_total_leaf
    };
    Ok(Some(CarriedCrown {
        traits: *traits,
        bearers: carried_bearers,
        total_leaf,
        scale: scale_factor,
        season_leaf_keep: 1.0,
        season_leaf_scale: 1.0,
    }))
}

#[cfg(test)]
mod fork_density_tests {
    use super::*;

    #[test]
    fn expected_fork_density_is_conserved_across_shoot_lengths() {
        let base_probs = [0.60, 0.85, 0.90, 0.94];
        // Both on-grid and off-grid shoot lengths across the full supported
        // `twig_reach_m` range up to the 5.0 m maximum (`reach_extra = 4.2`),
        // with no upper step cap.
        let lengths = [
            0.24, 0.36, 0.50, 0.72, 0.78, 0.80, 0.95, 1.08, 1.25, 1.44, 2.16, 5.0,
        ];
        for &evergreen in &[0.0, 0.5, 0.95, 1.0] {
            for &reach_extra in &[0.0, 0.5, 1.0, 4.2] {
                for &len in &lengths {
                    let n_steps = adaptive_twig_steps(len, reach_extra, evergreen);
                    let ref_steps = ((len / COARSE_COLLAPSE_REACH).round() as usize).max(2);
                    assert!(
                        n_steps >= ref_steps,
                        "len {len} ev {evergreen} re {reach_extra}: adaptive n_steps {n_steps} < ref_steps {ref_steps}"
                    );
                    let expected_ref_joints = (ref_steps - 1) as f64;
                    for &base_prob in &base_probs {
                        let p_joint = fork_prob_per_joint(len, n_steps, base_prob);
                        let expected_fork_joints = ((n_steps - 1) as f64) * p_joint;
                        let expected_sub_shoots = expected_fork_joints * (1.0 + base_prob);
                        let target_fork_joints = expected_ref_joints * base_prob;
                        let target_sub_shoots = target_fork_joints * (1.0 + base_prob);
                        assert!(
                            (expected_fork_joints - target_fork_joints).abs() < 1e-12,
                            "len {len} ev {evergreen} re {reach_extra} p {base_prob}: expected fork joints {expected_fork_joints} != {target_fork_joints}"
                        );
                        assert!(
                            (expected_sub_shoots - target_sub_shoots).abs() < 1e-12,
                            "len {len} ev {evergreen} re {reach_extra} p {base_prob}: expected sub shoots {expected_sub_shoots} != {target_sub_shoots}"
                        );
                    }
                }
            }
        }
    }
}
