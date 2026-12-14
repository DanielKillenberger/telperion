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
use super::twig_steer::{arch, ease_turn, steer_step, ShootMotion};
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

/// The reach from which the coarse draw lays a long primary as one span, and
/// the internode length the species' fork probability was fitted at.
const COARSE_COLLAPSE_REACH: f64 = 0.36;

/// The length of shoot, in metres, over which its radius halves: wood
/// thins with its distance from the bearer, so a short shoot ends stout
/// and a long whip fine.
const TAPER_LENGTH: f64 = 0.45;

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

/// The most one node of a bend turns, in radians: 18°.
const BEND_FROM: f64 = 0.314_159_265_358_979_3;
/// The radius wood bends at between two internodes, in metres.
const BEND_RADIUS: f64 = 0.2;
/// The most of an internode a bend at one end may take, so the bends at
/// its two ends leave two fifths of it straight under its rigid sprays.
const BEND_MOST: f64 = 0.3;

/// Joint `j` of a shoot as the nodes it is laid with: the two ends of
/// its smooth C¹ bend, from where the wood leaves the straight internode
/// before it to where it meets the next, and nodes between them where it
/// turns past `BEND_FROM`. Rigid sprays need straight wood under them, so
/// a shoot turns between its internodes, at the radius of the shorter
/// one. The bend grows from nothing with the turn, so no shoot changes
/// shape by a step, and a joint that does not turn stays one node.
fn bend(pts: &[(V3, f64, V3)], j: usize, out: &mut Vec<(V3, f64, V3)>) {
    out.clear();
    let (at, r, _) = pts[j];
    let (a, b) = (sub(at, pts[j - 1].0), sub(pts[j + 1].0, at));
    let (la, lb) = (norm(a), norm(b));
    let (ua, ub) = (unit_or(a, pts[j].2), unit_or(b, pts[j + 1].2));
    // Half the turn, from the two headings' sum and difference.
    let (along, across) = (norm(add(ua, ub)), norm(sub(ub, ua)));
    // A shoot doubling back on itself has no plane to bend in.
    if across < 1e-6 || along < 1e-6 {
        out.push(pts[j]);
        return;
    }
    let turn = 2.0 * across.atan2_fixed(along);
    let short = la.min(lb);
    let t = (BEND_RADIUS * across / along).min(BEND_MOST * short);
    let (r0, r1) = (
        r + (pts[j - 1].1 - r) * t / la,
        r + (pts[j + 1].1 - r) * t / lb,
    );
    // Equal edges, each turned at most `BEND_FROM`, close the gap smoothly
    // between the two straight internodes.
    let n = ((turn / BEND_FROM).ceil() as usize).max(2);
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
        // The internode a shoot is laid at: 17 cm, longer on a long whip and
        // on a needled shoot, whose rigid sprays need the length under them.
        let reach_extra = if traits.twig_reach_m > 0.80 {
            traits.twig_reach_m - 0.80
        } else {
            0.0
        };
        let step_length = 0.17 + 0.2 * reach_extra + 0.165 * evergreen;
        // Internodes lengthen from a shoot's base to its tip, a quarter
        // either side of their mean, so it curves most where it is stoutest
        // and its outer sprays keep their length. Needled shoots stay even.
        let lengthening = 0.25 * (1.0 - evergreen);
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
            // A little spread in azimuth, so a flat bough is no comb.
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
                ((len / step_length).round() as usize).max(2)
            };
            let mean_ds = len / (n_steps as f64);
            // Finer internodes fork less at each joint, and as often a shoot.
            let ref_joints = (len / COARSE_COLLAPSE_REACH - 0.12).max(1.0);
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
            let fork_prob_node = traits.twig_fork_prob * fork_scale;

            let sweep_mag = 1.1 + 0.9 * wander_s + 0.5 * traits.sympodial_abort;
            let motion = ShootMotion {
                phi0: unit_f64(key_mix(k, 29, 31, 37)) * std::f64::consts::TAU,
                sweep_lat: arch(unit_f64(key_mix(k, 41, 43, 47))) * sweep_mag,
                sweep_up: arch(unit_f64(key_mix(k, 53, 59, 61))) * (0.8 * sweep_mag),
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
            let mut sf = 0.0_f64;
            let inv_n = 1.0 / (n_steps as f64);
            for st in 1..=n_steps {
                let u_step = if n_steps > 1 {
                    (st - 1) as f64 / (n_steps - 1) as f64
                } else {
                    0.5
                };
                let w_step = 1.0 + lengthening * (2.0 * u_step - 1.0);
                let ds = mean_ds * w_step;
                sf += w_step * inv_n;
                // A fork at the last joint took wood with it, and one that
                // left on one side leans the leader the other way.
                let mut recoil_sgn = 0.0_f64;
                if st > 1 {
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
                let (d_cl, p_next) = keep_above_ground(p, ease_turn(d, d_raw, ds), ds);
                spine = next_spine;
                d = d_cl;
                // Wood thins with its distance from the collar, never thickens.
                let r_target = r0 * fork_taper / (1.0 + sf * len / TAPER_LENGTH);
                let r_st = r_target.min(prev_r).max(r_floor);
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
            // A longer shoot's basal internode bears less as the shoot
            // weeps, whose whips hang bare near the limb.
            let basal_droop = traits.twig_droop_at(s.pa) * droop_base;
            let non_weeping = 1.0 / (1.0 + basal_droop / 1.10);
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
                        let sr0_raw = r_st * 0.72;
                        let sr0 = if sr0_raw > r_floor { sr0_raw } else { r_floor };
                        // A short primary's forks bear most of its sprays.
                        if long && floor > sr0 {
                            continue;
                        }
                        let sk = key_mix(fk, si as u64, 0x5355, 0);
                        // A fork leaves at its own angle, not every one alike.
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
                        let sub_steps = ((sub_len / step_length + 0.25).round() as usize).max(1);
                        let sub_mean_ds = sub_len / (sub_steps as f64);
                        let sub_sweep = 1.1 + 0.9 * sub_wander + 0.5 * traits.sympodial_abort;
                        let sub_motion = ShootMotion {
                            phi0: unit_f64(key_mix(sk, 11, 13, 17)) * std::f64::consts::TAU,
                            sweep_lat: arch(unit_f64(key_mix(sk, 19, 23, 29))) * sub_sweep,
                            sweep_up: arch(unit_f64(key_mix(sk, 31, 37, 41))) * (0.8 * sub_sweep),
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
                        let (mut s_spine, mut s_dir) = (s_d0, s_d0);
                        let mut sprev_r = sr_collar;
                        let mut ssf = 0.0_f64;
                        let inv_sub = 1.0 / (sub_steps as f64);
                        for sst in 1..=sub_steps {
                            let su = if sub_steps > 1 {
                                (sst - 1) as f64 / (sub_steps - 1) as f64
                            } else {
                                0.5
                            };
                            let sw = 1.0 + lengthening * (2.0 * su - 1.0);
                            let sub_ds = sub_mean_ds * sw;
                            ssf += sw * inv_sub;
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
                            let (sd_next, sp_next) =
                                keep_above_ground(sp, ease_turn(s_dir, sd_raw, sub_ds), sub_ds);
                            s_dir = sd_next;
                            s_spine = next_s_spine;
                            let sr_raw = sr0 / (1.0 + ssf * sub_len / TAPER_LENGTH);
                            let sr_cur = sr_raw.min(sprev_r).max(r_floor);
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
