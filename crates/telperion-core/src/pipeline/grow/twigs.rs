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

#[inline]
fn steer_step(
    dir: V3,
    g_raw: V3,
    ds: f64,
    step_frac: f64,
    pa: f64,
    traits: &Traits,
    step_key: u64,
    droop_mult: f64,
) -> V3 {
    let g_perp = sub(g_raw, scale(dir, dot(g_raw, dir)));
    let gm = norm(g_perp);
    let g_dir = if gm > 1e-6 {
        scale(g_perp, 1.0 / (gm + 0.25))
    } else {
        [0.0; 3]
    };
    let horiz = unit_or([dir[0], dir[1], 0.0], any_perp(dir));
    let plag_pull = scale(
        sub(horiz, scale(dir, dot(horiz, dir))),
        traits.twig_plagiotropy,
    );
    let droop = traits.twig_droop_at(pa) * droop_mult * (0.35 + 0.95 * step_frac);
    let grav = [0.0, 0.0, -droop];
    let w_phi = unit_f64(step_key) * std::f64::consts::TAU;
    let sd = any_perp(dir);
    let bn = unit_or(cross(dir, sd), sd);
    let w_vec = scale(
        add(scale(sd, w_phi.cos_fixed()), scale(bn, w_phi.sin_fixed())),
        0.42 * traits.wander_at(pa),
    );
    let delta = scale(
        add(
            add(scale(g_dir, traits.twig_light_seek), plag_pull),
            add(grav, w_vec),
        ),
        ds,
    );
    unit_or(add(dir, delta), dir)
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

/// Appends one twig chain as wood nodes, unless its widest node stays below
/// `floor` (grower metres; zero realizes every chain).
#[allow(clippy::too_many_arguments)]
fn push_twig_chain(
    tree: &mut Tree,
    parent_node: u32,
    pts: &[(V3, f64, V3)],
    fallback_sd: V3,
    base_key: u64,
    flowering_share: f64,
    floor: f64,
) -> Result<()> {
    if pts.len() < 2 {
        return Ok(());
    }
    if floor > 0.0 && pts.iter().all(|p| p.1.max(0.00025) < floor) {
        return Ok(());
    }
    let add = pts.len();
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
    let mut prev_pos = to_yup(pts[0].0);
    for (idx, &(pt, rad, dir)) in pts.iter().enumerate() {
        let pos = to_yup(pt);
        let seg_len = if idx == 0 {
            (pos - tree.nodes[parent_node as usize].position)
                .length()
                .max(0.002)
        } else {
            (pos - prev_pos).length().max(0.002)
        };
        if idx == 0 && (pos - tree.nodes[parent_node as usize].position).length() < 1e-4 {
            continue;
        }
        let r = rad.max(0.00025);
        let h_y = to_yup(dir);
        let s_y = to_yup(unit_or(any_perp(dir), fallback_sd));
        let node_idx = tree.nodes.len() as u32;
        let mut node = Node::root();
        node.identity = NodeIdentity::lineage(key_mix(base_key, idx as u64, 0x7477, 0));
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
        node.start_radius = if parent == parent_node {
            r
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
            .push((key_mix(base_key, idx as u64, 0x6B65, 0) & 0xFFFF_FFFF) as u32);
        tree.grown.push(seg_len);
        parent = node_idx;
        prev_pos = pos;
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
/// Twig chains thinner than `min_wood_radius` world metres are walked and keep their
/// foliage spans, so the crown packs the same envelope, but add no wood nodes.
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
    let mut chain: Vec<(V3, f64, V3)> = Vec::with_capacity(8);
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
        let r0 = r_pipe.clamp(0.0010, b_info.r_par.min(0.0038).max(0.0010));
        let mut leaf_spans = Vec::with_capacity(16);
        // On persistent evergreen shoots, 1st- and 2nd-degree branch wood itself
        // bears needles directly along its length (`S3`/`S5`); weight ramps smoothly
        // in both `evergreen` and `r_par` so there is zero step discontinuity.
        let r_ramp_raw = (0.028 - b_info.r_par) / 0.012;
        let r_ramp = if r_ramp_raw < 0.0 {
            0.0
        } else if r_ramp_raw > 1.0 {
            1.0
        } else {
            r_ramp_raw
        };
        let w_branch = evergreen * r_ramp;
        if w_branch > 0.0 {
            let span_d = sub(span.p1, span.p0);
            let span_l =
                (span_d[0] * span_d[0] + span_d[1] * span_d[1] + span_d[2] * span_d[2]).sqrt();
            if span_l < 0.40 {
                let h_all = unit_or(span_d, h_base);
                leaf_spans.push(CarriedSpan {
                    a: span.p0,
                    b: span.p1,
                    dir: h_all,
                    radius: b_info.r_par * 0.92,
                    weight: w_branch,
                });
            } else {
                let h0 = unit_or(sub(span.pm, span.p0), h_base);
                let h1 = unit_or(sub(span.p1, span.pm), h_base);
                leaf_spans.push(CarriedSpan {
                    a: span.p0,
                    b: span.pm,
                    dir: h0,
                    radius: b_info.r_par,
                    weight: w_branch,
                });
                leaf_spans.push(CarriedSpan {
                    a: span.pm,
                    b: span.p1,
                    dir: h1,
                    radius: b_info.r_par * 0.85,
                    weight: w_branch,
                });
            }
        }

        if floor > r0 {
            let span_d = sub(span.p1, span.p0);
            let h_all = unit_or(span_d, h_base);
            let bn = unit_or(cross(h_all, sd), any_perp(h_all));
            let sd_orth = unit_or(cross(bn, h_all), sd);
            let reach = traits.twig_reach_m * 0.65;
            let droop_z = -0.25 * sub_droop_eff * reach;
            if leaf_spans.is_empty() {
                leaf_spans.push(CarriedSpan {
                    a: span.p0,
                    b: span.p1,
                    dir: h_all,
                    radius: b_info.r_par * 0.9,
                    weight: 1.0,
                });
            }
            for sgn in [-1.0_f64, 1.0_f64] {
                let off = [
                    sd_orth[0] * sgn * reach + h_all[0] * 0.35 * reach,
                    sd_orth[1] * sgn * reach + h_all[1] * 0.35 * reach,
                    sd_orth[2] * sgn * reach + h_all[2] * 0.35 * reach + droop_z,
                ];
                let tip = add(span.pm, off);
                let d_lat = unit_or(off, h_all);
                leaf_spans.push(CarriedSpan {
                    a: span.pm,
                    b: tip,
                    dir: d_lat,
                    radius: r0,
                    weight: 1.0,
                });
            }
            carried_bearers.push(CarriedBearer {
                seg_key: s.key,
                node_idx: par_node as usize,
                pa: s.pa,
                eff_leaf: b_info.eff_leaf,
                sd,
                spans: leaf_spans,
            });
            continue;
        }

        for tw in 0..n_twigs {
            let k = key_mix(s.key, TAG_TWIG, tw as u64, 0);
            let u_al = ((tw as f64) + 0.25 + 0.5 * unit_f64(k)) / (n_twigs as f64);
            let frac = if b_info.is_end {
                0.42 + 0.58 * u_al
            } else {
                0.32 + 0.68 * u_al
            };
            let (mut p, h) = span.sample(frac, h_base);
            let bn = unit_or(cross(h, sd), any_perp(h));
            let sd_orth = unit_or(cross(bn, h), sd);
            let phi_sp = phi0 + (tw as f64) * traits.phyllotaxis_rad;
            let phi = if p_eff > 0.0 {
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
            let n_steps = ((len / 0.36).round() as usize).clamp(2, 4);
            let ds = len / (n_steps as f64);
            chain.clear();
            chain.push((p, r0, d));

            for st in 1..=n_steps {
                let sf = (st as f64) / (n_steps as f64);
                let d_raw = steer_step(
                    d,
                    g_seg,
                    ds,
                    sf,
                    s.pa,
                    traits,
                    key_mix(k, st as u64, 7, 8),
                    droop_base,
                );
                let (d_cl, p_next) = keep_above_ground(p, d_raw, ds);
                d = d_cl;
                let r_st_raw = r0 * (1.0 - 0.65 * sf);
                let r_st = if r_st_raw > r_floor {
                    r_st_raw
                } else {
                    r_floor
                };
                chain.push((p_next, r_st, d));
                let w_step = if st >= 2 || n_steps <= 2 {
                    1.0
                } else {
                    evergreen
                };
                if w_step > 0.0 {
                    leaf_spans.push(CarriedSpan {
                        a: p,
                        b: p_next,
                        dir: d,
                        radius: r_st,
                        weight: w_step,
                    });
                }

                if st < n_steps {
                    let fk = key_mix(k, TAG_SUB, st as u64, 0);
                    if unit_f64(fk) < traits.twig_fork_prob {
                        let side_ax = unit_or(cross(d, [0.0, 0.0, 1.0]), any_perp(d));
                        let up_ax = unit_or(cross(side_ax, d), bn);
                        let min_sub = 0.10 + 0.10 * evergreen;
                        let sub_raw = len
                            * (1.0 - 0.55 * sf)
                            * (0.45 + 0.30 * unit_f64(key_mix(fk, 1, 2, 3)));
                        let sub_len = if sub_raw > min_sub { sub_raw } else { min_sub };
                        for (si, &sgn) in [-1.0_f64, 1.0_f64].iter().enumerate() {
                            if si == 1 && unit_f64(key_mix(fk, 9, 10, 11)) > traits.twig_fork_prob {
                                continue;
                            }
                            let s_d0 = unit_or(
                                add(
                                    add(scale(d, 0.65), scale(side_ax, 0.68 * sgn)),
                                    scale(
                                        up_ax,
                                        0.22 * (1.0 - traits.twig_plagiotropy)
                                            - 0.25 * sub_droop_eff,
                                    ),
                                ),
                                d,
                            );
                            let sd1_raw = steer_step(
                                s_d0,
                                g_seg,
                                0.5 * sub_len,
                                0.4,
                                sub_pa,
                                traits,
                                key_mix(fk, si as u64, 12, 13),
                                0.75,
                            );
                            let (sd1, sp1) = keep_above_ground(p_next, sd1_raw, 0.5 * sub_len);
                            let sd2_raw = steer_step(
                                sd1,
                                g_seg,
                                0.5 * sub_len,
                                0.9,
                                sub_pa,
                                traits,
                                key_mix(fk, si as u64, 14, 15),
                                0.95,
                            );
                            let (sd2, sp2) = keep_above_ground(sp1, sd2_raw, 0.5 * sub_len);
                            let sr0_raw = r_st * 0.65;
                            let sr0 = if sr0_raw > r_floor { sr0_raw } else { r_floor };
                            let sr1_raw = sr0 * 0.68;
                            let sr1 = if sr1_raw > 0.85 * r_floor {
                                sr1_raw
                            } else {
                                0.85 * r_floor
                            };
                            let sr2_raw = sr0 * 0.42;
                            let sr2 = if sr2_raw > 0.72 * r_floor {
                                sr2_raw
                            } else {
                                0.72 * r_floor
                            };
                            let tip_bloom = if b_info.is_end { flowering_share } else { 0.0 };
                            if sub_len < 0.28 {
                                // Emit a single straight woody sub-twig + matching foliage span
                                // so wood and needle shootlet follow the exact same path.
                                let d_comb = unit_or(sub(sp2, p_next), sd1);
                                let sp_end = add(p_next, scale(d_comb, sub_len));
                                leaf_spans.push(CarriedSpan {
                                    a: p_next,
                                    b: sp_end,
                                    dir: d_comb,
                                    radius: sr1,
                                    weight: 1.0,
                                });
                                push_twig_chain(
                                    tree,
                                    par_node,
                                    &[(p_next, sr0, d_comb), (sp_end, sr2, d_comb)],
                                    sd,
                                    key_mix(fk, si as u64, 0x5355, 0),
                                    tip_bloom,
                                    floor,
                                )?;
                            } else {
                                leaf_spans.push(CarriedSpan {
                                    a: p_next,
                                    b: sp1,
                                    dir: sd1,
                                    radius: sr1,
                                    weight: 1.0,
                                });
                                leaf_spans.push(CarriedSpan {
                                    a: sp1,
                                    b: sp2,
                                    dir: sd2,
                                    radius: sr2,
                                    weight: 1.0,
                                });
                                push_twig_chain(
                                    tree,
                                    par_node,
                                    &[(p_next, sr0, sd1), (sp1, sr1, sd1), (sp2, sr2, sd2)],
                                    sd,
                                    key_mix(fk, si as u64, 0x5355, 0),
                                    tip_bloom,
                                    floor,
                                )?;
                            }
                        }
                    }
                }
                p = p_next;
            }
            let tip_bloom = if b_info.is_end { flowering_share } else { 0.0 };
            push_twig_chain(tree, par_node, &chain, sd, k, tip_bloom, floor)?;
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
        omitted_wood: floor > 0.0,
    }))
}
