//! Pass 3 (non-compounding sink weights) and Pass 4 (pure tentative proposal,
//! two-sided `s >= 0` scale solve, and commit-only state mutation).

use crate::light::LightField;
use crate::mechanics::{
    solve_sections, AnnualSnapshot, Cohort, SectionSolve, Segment, TrialSeg, FLAG_ALIVE,
    FLAG_CONTINUATION, FLAG_TERMINAL_ALIVE,
};
use crate::rng::{
    add, any_perp, cross, dot, key_mix, norm, parallel_transport, rodrigues, scale, sub, unit_f64,
    unit_or, wander_perp, V3,
};
use crate::traits::{ModelConstants, Traits};

const TAG_WAKE: u64 = 0x5741_4B45;
const TAG_ABORT: u64 = 0x4142_4F52;
const TAG_WANDER: u64 = 0x5741_4E44;
const TAG_LAT_CNT: u64 = 0x4C41_5443;
const TAG_FINE_EXP: u64 = 0x4649_4E45;
const TAG_CONT_KEY: u64 = 0x434F_4E54;
const TAG_LAT_KEY: u64 = 0x4C41_544B;
const TAG_EPI_KEY: u64 = 0x4550_494B;

#[derive(Debug, Clone)]
pub struct SinkCandidate {
    pub seg_idx: usize,
    pub kind: SinkKind,
    pub ref_share: f64, // f_k at s = 1.0
    pub l_cap: f64,     // turgor-limited geometric shoot elongation ceiling (shoot_max_m * g)
    pub max_shoots: u32,
    pub u_draw: f64,     // fixed pre-drawn [0,1) for monotone scaling in s
    pub u_lat_draw: f64, // fixed pre-drawn [0,1) for lateral count
    pub fork_light: f64, // sunlit-shell forking factor in [0, 1]
    pub light_grad: V3,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SinkKind {
    Apex,
    Bearer,
    Epicormic,
}

#[derive(Debug, Clone)]
pub struct CommittedNewSeg {
    pub parent: usize,
    pub key: u64,
    pub base: V3,
    pub tip: V3,
    pub heading: V3,
    pub side: V3,
    pub length: f64,
    pub path_len: f64,
    pub order: u8,
    pub flags: u8,
    pub init_shoots: u32,
    pub is_epicormic: bool,
}

#[derive(Debug, Clone)]
pub struct Proposal {
    pub trial_segs: Vec<TrialSeg>,
    pub meta_segs: Vec<CommittedNewSeg>,
    pub bearer_adds: Vec<(usize, u32)>,
    pub total_new_shoots: u64,
}

pub struct Pass4Commit {
    pub solve: SectionSolve,
    pub proposal: Proposal,
    pub growth_cost: f64,
    pub new_leaf_area: f64,
    pub new_fine_vol: f64,
    pub solve_calls: usize,
}

/// Pass 3: compute non-compounding per-sink weights (`w_k = e_k^gamma * c_est * rho_lat^order`).
/// Pure read-only pass (zero mutations to `segs` or `dormant_buds`).
pub fn build_sink_candidates(
    segs: &[Segment],
    a_above_summer: &[f64],
    light: &LightField,
    r_ls: f64,
    n_sap: f64,
    year: u16,
    c_avail: f64,
    traits: &Traits,
    mc: &ModelConstants,
) -> Vec<SinkCandidate> {
    let rho_lat = traits.rho_lat();
    let c_shoot = traits.fine_shoot_build_cost(r_ls);
    let c_wood_cr = traits.c_wood() * (1.0 + traits.coarse_root_ratio);
    let pipe_cost_per_m2_m = c_wood_cr / (r_ls * 1e4);

    let mut raw: Vec<(SinkCandidate, f64, f64)> = Vec::new(); // (cand, weight, c_est)

    for (i, s) in segs.iter().enumerate() {
        if !s.alive() || s.is_fine_explicit() {
            continue;
        }
        let order_factor = rho_lat.powi(i32::from(s.order));

        // 1. Living terminal apex candidate
        if s.terminal_alive() {
            let l_tip = light.sample(s.tip);
            let g_tip = traits.hydraulic_g(s.tip[2], s.path_len, mc.alpha_p);
            let p_tip = traits.gross_per_m2(l_tip, s.tip[2], s.path_len, mc.alpha_p);
            let c_be = traits.break_even_c(s.path_len, r_ls, n_sap);
            if p_tip > c_be {
                let l_cap = traits.shoot_max_m * g_tip * order_factor.min(1.0);
                if l_cap >= mc.min_flush_m {
                    let e = ((p_tip - c_be) / traits.p_max).clamp(1e-9, 1.0);
                    let n_init = (l_cap / traits.fine_shoot_len_m).round().max(1.0);
                    let l_cap_child = l_cap * rho_lat.min(1.0);
                    let branch_factor = (l_cap_child / traits.fine_shoot_len_m - 1.0).clamp(0.0, 1.0);
                    let fork_light = ((l_tip - 0.30) / 0.40).clamp(0.0, 1.0) * branch_factor;
                    let lat_shoots = if p_tip > 1.35 * c_be && fork_light > 0.0 {
                        (traits.branch_readiness * l_cap * fork_light)
                            * ((mc.lat_flush_ratio * l_cap) / traits.fine_shoot_len_m)
                                .round()
                                .max(1.0)
                    } else {
                        0.0
                    };
                    let tot_shoots = n_init + lat_shoots;
                    let c_est = tot_shoots
                        * (c_shoot
                            + traits.fine_shoot_leaf_m2
                                * (s.path_len + l_cap)
                                * pipe_cost_per_m2_m);
                    let w = e.powf(mc.gamma) * c_est * order_factor;
                    let grad = light.gradient(s.tip);
                    raw.push((
                        SinkCandidate {
                            seg_idx: i,
                            kind: SinkKind::Apex,
                            ref_share: 0.0,
                            l_cap,
                            max_shoots: 0,
                            u_draw: unit_f64(key_mix(s.key, u64::from(year), TAG_WANDER, 0)),
                            u_lat_draw: unit_f64(key_mix(s.key, u64::from(year), TAG_LAT_CNT, 0)),
                            fork_light: if p_tip > 1.35 * c_be { fork_light } else { 0.0 },
                            light_grad: grad,
                        },
                        w,
                        c_est,
                    ));
                }
            }
        }

        // 2. Bearer fine-foliage expansion room (only on smooth twig wood <= 6 cm diameter).
        let twig_bark_area = std::f64::consts::PI * 0.03 * 0.03;
        let spray_leaf_cap = 4.5 * std::f64::consts::PI * 0.25 * 0.25 * s.length;
        let n_cap = (spray_leaf_cap / traits.fine_shoot_leaf_m2).ceil().max(1.0) as u32;
        let n_curr = s.total_shoots();
        let mid = s.midpoint();
        let mid_path = (s.path_len - 0.5 * s.length).max(0.0);
        let l_mid = light.sample(mid);
        let p_mid =
            traits.gross_per_m2(l_mid, mid[2], mid_path + 0.5 * traits.fine_shoot_len_m, mc.alpha_p);
        let c_be_mid = traits.break_even_c(mid_path + 0.5 * traits.fine_shoot_len_m, r_ls, n_sap);

        if s.section <= twig_bark_area && n_curr < n_cap && p_mid > c_be_mid {
            let room = n_cap - n_curr;
            let e = ((p_mid - c_be_mid) / traits.p_max).clamp(1e-9, 1.0);
            let c_est = f64::from(room)
                * (c_shoot + traits.fine_shoot_leaf_m2 * mid_path * pipe_cost_per_m2_m);
            let w = e.powf(mc.gamma) * c_est * order_factor;
            raw.push((
                SinkCandidate {
                    seg_idx: i,
                    kind: SinkKind::Bearer,
                    ref_share: 0.0,
                    l_cap: 0.0,
                    max_shoots: room,
                    u_draw: unit_f64(key_mix(s.key, u64::from(year), TAG_FINE_EXP, mc.fine_slot_salt)),
                    u_lat_draw: 0.0,
                    fork_light: 0.0,
                    light_grad: [0.0; 3],
                },
                w,
                c_est,
            ));
        }

        // 3. Epicormic wake candidate (read-only; buds decremented only on commit!)
        if s.dormant_buds >= 1.0 && p_mid > c_be_mid {
            let peak = s.peak_distal_leaf.max(1e-3);
            let d_loss = (1.0 - a_above_summer[i] / peak).clamp(0.0, 1.0);
            if d_loss > 0.0 {
                let g_bud = traits.hydraulic_g(mid[2], mid_path, mc.alpha_p);
                let p_wake = mc.r_wake * d_loss * (l_mid / (l_mid + traits.light_half)) * g_bud;
                let u_wake = unit_f64(key_mix(s.key, u64::from(year), TAG_WAKE, 0));
                if u_wake < p_wake {
                    let l_cap = traits.shoot_max_m * g_bud * rho_lat.min(1.0);
                    if l_cap >= mc.min_flush_m {
                        let e = ((p_mid - c_be_mid) / traits.p_max).clamp(1e-9, 1.0);
                        let n_init = (l_cap / traits.fine_shoot_len_m).round().max(1.0);
                        let c_est = n_init
                            * (c_shoot + traits.fine_shoot_leaf_m2 * mid_path * pipe_cost_per_m2_m);
                        // Epicormic renewal enters at order 1.
                        let w = e.powf(mc.gamma) * c_est * rho_lat;
                        let bf = (l_cap * rho_lat.min(1.0) / traits.fine_shoot_len_m - 1.0).clamp(0.0, 1.0);
                        let fl = ((l_mid - 0.30) / 0.40).clamp(0.0, 1.0) * bf;
                        raw.push((
                            SinkCandidate {
                                seg_idx: i,
                                kind: SinkKind::Epicormic,
                                ref_share: 0.0,
                                l_cap,
                                max_shoots: 0,
                                u_draw: u_wake,
                                u_lat_draw: unit_f64(key_mix(s.key, u64::from(year), TAG_LAT_CNT, 1)),
                                fork_light: if p_mid > 1.35 * c_be_mid { fl } else { 0.0 },
                                light_grad: light.gradient(mid),
                            },
                            w,
                            c_est,
                        ));
                    }
                }
            }
        }
    }

    let w_total: f64 = raw.iter().map(|r| r.1).sum();
    if w_total <= 0.0 {
        return Vec::new();
    }

    let mut out = Vec::with_capacity(raw.len());
    for (mut cand, w, c_est) in raw {
        cand.ref_share = (c_avail * (w / w_total)) / c_est.max(1e-9);
        out.push(cand);
    }
    out
}

/// Compute 3D steered heading for a continuing apex (`BENCH-DESIGN.md` Pass 4).
fn steered_heading(
    seg: &Segment,
    len: f64,
    grad: V3,
    year: u16,
    traits: &Traits,
) -> (V3, V3) {
    let h = seg.heading;
    // Smoothly saturated perpendicular light gradient: strong local gaps steer strongly,
    // while weak ambient vertical sky gradient does not yank horizontal boughs vertical.
    let g_perp_raw = sub(grad, scale(h, dot(grad, h)));
    let g_norm = norm(g_perp_raw);
    let g_unit = if g_norm > 1e-6 {
        scale(g_perp_raw, 1.0 / (g_norm + 0.15))
    } else {
        [0.0; 3]
    };

    // Tropism: trunk steers orthotropically toward +Z; higher orders hold plagiotropic
    // elevation `lateral_angle_target` (prevents upward broom-curling on spreading boughs).
    let (tau, u_trop) = if seg.order == 0 {
        let up_perp = sub([0.0, 0.0, 1.0], scale(h, h[2]));
        (traits.tropism, unit_or(up_perp, [0.0; 3]))
    } else {
        let horiz = h[0].hypot(h[1]);
        let elev = h[2].atan2(horiz);
        let diff = traits.lateral_angle_target - elev;
        let up_perp = sub([0.0, 0.0, 1.0], scale(h, h[2]));
        let up_dir = unit_or(up_perp, [0.0; 3]);
        // Gentle restoring rate toward target elevation so spreading boughs hold an oak dome
        // without collapsing flat or curling straight vertical.
        let rate = traits.tropism * (1.0 - traits.apical_control);
        (rate * diff.clamp(-1.2, 1.2), up_dir)
    };

    let w_key = key_mix(seg.key, u64::from(year), TAG_WANDER, 1);
    let wander = wander_perp(w_key, h, seg.side);

    let delta = add(
        add(scale(u_trop, tau), scale(g_unit, traits.phototropism)),
        scale(wander, traits.wander_rad_per_m),
    );
    let new_h = unit_or(add(h, scale(delta, len)), h);
    let new_side = parallel_transport(seg.side, h, new_h);
    (new_h, new_side)
}

/// Pure proposal generator `BuildProposal(s)` for any scalar `s >= 0` (`s = 0` -> empty).
pub fn build_proposal(
    s_scale: f64,
    segs: &[Segment],
    cands: &[SinkCandidate],
    r_ls: f64,
    year: u16,
    traits: &Traits,
    mc: &ModelConstants,
) -> Proposal {
    let mut trial_segs = Vec::new();
    let mut meta_segs = Vec::new();
    let mut bearer_adds = Vec::new();
    let mut total_new_shoots = 0u64;

    if s_scale <= 0.0 {
        return Proposal {
            trial_segs,
            meta_segs,
            bearer_adds,
            total_new_shoots,
        };
    }

    let n_base = segs.len();
    let a_f = traits.fine_shoot_leaf_m2;
    let v_f = traits.fine_shoot_wood_vol(r_ls);

    for cand in cands {
        let seg = &segs[cand.seg_idx];
        match cand.kind {
            SinkKind::Bearer => {
                let x = (s_scale * cand.ref_share * f64::from(cand.max_shoots))
                    .clamp(0.0, f64::from(cand.max_shoots));
                let floor_n = x.floor() as u32;
                let frac = x - f64::from(floor_n);
                let n_add = floor_n + u32::from(cand.u_draw < frac);
                let n_add = n_add.min(cand.max_shoots);
                if n_add > 0 {
                    bearer_adds.push((cand.seg_idx, n_add));
                    total_new_shoots += u64::from(n_add);
                }
            }
            SinkKind::Apex | SinkKind::Epicormic => {
                let l_new = (s_scale * cand.ref_share * cand.l_cap).min(cand.l_cap);
                // Descendant closure: if below min flush, omit segment AND all its tentative laterals.
                if l_new < mc.min_flush_m {
                    continue;
                }
                let is_epi = cand.kind == SinkKind::Epicormic;
                let (base, heading, side, path_start, order, flags, key) = if is_epi {
                    let mid = seg.midpoint();
                    let raw_h = add(
                        scale([0.0, 0.0, 1.0], mc.epicormic_up_blend),
                        scale(seg.side, 1.0 - mc.epicormic_up_blend),
                    );
                    let h = unit_or(raw_h, [0.0, 0.0, 1.0]);
                    let sd = any_perp(h);
                    let p_len = (seg.path_len - 0.5 * seg.length).max(0.0);
                    let k = key_mix(seg.key, u64::from(year), TAG_EPI_KEY, 0);
                    (mid, h, sd, p_len, 1u8, FLAG_ALIVE | FLAG_TERMINAL_ALIVE, k)
                } else {
                    let (h, sd) = steered_heading(seg, l_new, cand.light_grad, year, traits);
                    let k = key_mix(seg.key, u64::from(year), TAG_CONT_KEY, 0);
                    (
                        seg.tip,
                        h,
                        sd,
                        seg.path_len,
                        seg.order,
                        FLAG_ALIVE | FLAG_TERMINAL_ALIVE | FLAG_CONTINUATION,
                        k,
                    )
                };

                let tip = add(base, scale(heading, l_new));
                let init_shoots = (l_new / traits.fine_shoot_len_m).round().max(1.0) as u32;
                let cont_idx = n_base + trial_segs.len();
                trial_segs.push(TrialSeg {
                    parent: cand.seg_idx,
                    base,
                    tip,
                    length: l_new,
                    leaf_area: f64::from(init_shoots) * a_f,
                    fine_vol: f64::from(init_shoots) * v_f,
                });
                meta_segs.push(CommittedNewSeg {
                    parent: cand.seg_idx,
                    key,
                    base,
                    tip,
                    heading,
                    side,
                    length: l_new,
                    path_len: path_start + l_new,
                    order,
                    flags,
                    init_shoots,
                    is_epicormic: is_epi,
                });
                total_new_shoots += u64::from(init_shoots);

                // Sympodial dichotomous crown fork (when `sympodial_abort` triggers above crown base):
                // instead of killing the stem into a single sideways stub, split into two codominant
                // ascending forks at +/-0.45 rad keeping the parent's vigor order (dormant at 0.0).
                let is_symp_fork = !is_epi
                    && tip[2] > mc.abort_min_h
                    && traits.sympodial_abort > 0.0
                    && unit_f64(key_mix(key, u64::from(year), TAG_ABORT, 0)) < traits.sympodial_abort;

                if is_symp_fork && cand.fork_light > 0.0 {
                    // Mark continuation apex aborted; spawn 2 codominant ascending fork limbs.
                    if let Some(last_meta) = meta_segs.last_mut() {
                        last_meta.flags &= !FLAG_TERMINAL_ALIVE;
                    }
                    let fork_len = (0.85 * l_new).max(mc.min_flush_m);
                    let phi0 = unit_f64(key_mix(key, u64::from(year), TAG_LAT_KEY, 777))
                        * 2.0
                        * std::f64::consts::PI;
                    let binorm = unit_or(cross(heading, side), any_perp(heading));
                    for j in 0..2u32 {
                        let phi = phi0 + f64::from(j) * std::f64::consts::PI;
                        let radial = add(scale(side, phi.cos()), scale(binorm, phi.sin()));
                        let rot_axis = unit_or(cross(heading, radial), binorm);
                        let fork_h = unit_or(rodrigues(heading, rot_axis, 0.48), radial);
                        let fork_side = parallel_transport(radial, heading, fork_h);
                        let fork_tip = add(tip, scale(fork_h, fork_len));
                        let fork_shoots =
                            (fork_len / traits.fine_shoot_len_m).round().max(1.0) as u32;
                        let fork_key = key_mix(key, u64::from(year), TAG_LAT_KEY, 100 + u64::from(j));
                        trial_segs.push(TrialSeg {
                            parent: cont_idx,
                            base: tip,
                            tip: fork_tip,
                            length: fork_len,
                            leaf_area: f64::from(fork_shoots) * a_f,
                            fine_vol: f64::from(fork_shoots) * v_f,
                        });
                        meta_segs.push(CommittedNewSeg {
                            parent: cont_idx,
                            key: fork_key,
                            base: tip,
                            tip: fork_tip,
                            heading: fork_h,
                            side: fork_side,
                            length: fork_len,
                            path_len: path_start + l_new + fork_len,
                            order: order.saturating_add(1),
                            flags: FLAG_ALIVE | FLAG_TERMINAL_ALIVE,
                            init_shoots: fork_shoots,
                            is_epicormic: false,
                        });
                        total_new_shoots += u64::from(fork_shoots);
                    }
                } else {
                    // Continuous sunlit-shell structural branching (`fork_light` tapers smoothly
                    // with both irradiance and child elongation capacity; zero binary switches).
                    let lat_len = mc.lat_flush_ratio * l_new;
                    if cand.fork_light > 0.0
                        && l_new >= 0.50 * cand.l_cap
                        && lat_len >= mc.min_flush_m
                    {
                        let m_exp = traits.branch_readiness * l_new * cand.fork_light;
                        let m_fl = m_exp.floor() as u32;
                        let m = m_fl + u32::from(cand.u_lat_draw < (m_exp - f64::from(m_fl)));
                        let phi0 = unit_f64(key_mix(key, u64::from(year), TAG_LAT_KEY, 999))
                            * 2.0
                            * std::f64::consts::PI;
                        let binorm = unit_or(cross(heading, side), any_perp(heading));
                        for j in 0..m {
                            let t_attach = mc.acrotony_start
                                + (1.0 - mc.acrotony_start) * (f64::from(j + 1) / f64::from(m + 1));
                            let lat_base = add(base, scale(heading, t_attach * l_new));
                            let phi = phi0 + f64::from(j) * traits.phyllotaxis_rad;
                            let radial = add(scale(side, phi.cos()), scale(binorm, phi.sin()));
                            let rot_axis = unit_or(cross(heading, radial), binorm);
                            let lat_h = unit_or(rodrigues(heading, rot_axis, traits.insertion_rad), radial);
                            let lat_side = parallel_transport(radial, heading, lat_h);
                            let lat_tip = add(lat_base, scale(lat_h, lat_len));
                            let lat_shoots =
                                (lat_len / traits.fine_shoot_len_m).round().max(1.0) as u32;
                            let lat_key = key_mix(key, u64::from(year), TAG_LAT_KEY, u64::from(j));
                            trial_segs.push(TrialSeg {
                                parent: cont_idx,
                                base: lat_base,
                                tip: lat_tip,
                                length: lat_len,
                                leaf_area: f64::from(lat_shoots) * a_f,
                                fine_vol: f64::from(lat_shoots) * v_f,
                            });
                            meta_segs.push(CommittedNewSeg {
                                parent: cont_idx,
                                key: lat_key,
                                base: lat_base,
                                tip: lat_tip,
                                heading: lat_h,
                                side: lat_side,
                                length: lat_len,
                                path_len: path_start + t_attach * l_new + lat_len,
                                order: order.saturating_add(1),
                                flags: FLAG_ALIVE | FLAG_TERMINAL_ALIVE,
                                init_shoots: lat_shoots,
                                is_epicormic: false,
                            });
                            total_new_shoots += u64::from(lat_shoots);
                        }
                    }
                }
            }
        }
    }

    Proposal {
        trial_segs,
        meta_segs,
        bearer_adds,
        total_new_shoots,
    }
}

/// Pass 4b: two-sided scale `s >= 0` solve against frozen `snapshot` (exudes only at saturation).
pub fn solve_and_select_proposal(
    snapshot: &AnnualSnapshot,
    segs: &[Segment],
    base_leaf: &[f64],
    base_fvol: &[f64],
    c_wood_base: f64,
    c_avail: f64,
    cands: &[SinkCandidate],
    r_ls: f64,
    year: u16,
    traits: &Traits,
    mc: &ModelConstants,
) -> Option<Pass4Commit> {
    if cands.is_empty() || c_avail <= 0.0 {
        return None;
    }

    let a_f = traits.fine_shoot_leaf_m2;
    let v_f = traits.fine_shoot_wood_vol(r_ls);
    let c_shoot = traits.fine_shoot_build_cost(r_ls);
    let mut trial_leaf = base_leaf.to_vec();
    let mut trial_fvol = base_fvol.to_vec();
    let mut solve_calls = 0usize;

    let mut eval = |s: f64| -> (f64, Proposal, SectionSolve) {
        let prop = build_proposal(s, segs, cands, r_ls, year, traits, mc);
        trial_leaf.copy_from_slice(base_leaf);
        trial_fvol.copy_from_slice(base_fvol);
        for &(idx, n_add) in &prop.bearer_adds {
            trial_leaf[idx] += f64::from(n_add) * a_f;
            trial_fvol[idx] += f64::from(n_add) * v_f;
        }
        let sol = solve_sections(snapshot, segs, &trial_leaf, &trial_fvol, &prop.trial_segs, r_ls, traits);
        solve_calls += 1;
        let wood_inc = (sol.c_wood - c_wood_base).max(0.0);
        let shoot_inc = (prop.total_new_shoots as f64) * c_shoot;
        (wood_inc + shoot_inc, prop, sol)
    };

    let s_sat = cands
        .iter()
        .map(|c| 1.0 / c.ref_share.max(1e-9))
        .fold(0.0f64, f64::max)
        .min(1e6);

    let mut best: Option<(f64, Proposal, SectionSolve)> = None;
    let (cost_1, prop_1, sol_1) = eval(1.0);
    let (mut lo, mut hi, mut c_lo, mut c_hi);

    if cost_1 <= c_avail {
        best = Some((cost_1, prop_1, sol_1));
        if s_sat <= 1.0 + 1e-6 || (c_avail - cost_1) <= 0.02 * c_avail {
            let (gc, prop, sol) = best.unwrap();
            return Some(make_commit(sol, prop, gc, a_f, v_f, solve_calls));
        }
        let (cost_sat, prop_sat, sol_sat) = eval(s_sat);
        if cost_sat <= c_avail {
            return Some(make_commit(sol_sat, prop_sat, cost_sat, a_f, v_f, solve_calls));
        }
        lo = 1.0;
        hi = s_sat;
        c_lo = cost_1;
        c_hi = cost_sat;
    } else {
        lo = 0.0;
        hi = 1.0;
        c_lo = 0.0;
        c_hi = cost_1;
    }

    for iter in 0..5 {
        if let Some((bc, _, _)) = &best {
            if (c_avail - bc) <= 0.02 * c_avail || (hi - lo) <= 2e-3 * hi.max(1.0) {
                break;
            }
        }
        // Safeguarded secant probe (falls back to midpoint on odd steps or flat slope).
        let mid = if iter % 2 == 0 && (c_hi - c_lo) > 1e-9 {
            let t = ((c_avail - c_lo) / (c_hi - c_lo)).clamp(0.15, 0.85);
            lo + t * (hi - lo)
        } else {
            0.5 * (lo + hi)
        };
        let (c_m, p_m, sol_m) = eval(mid);
        if c_m <= c_avail {
            lo = mid;
            c_lo = c_m;
            best = Some((c_m, p_m, sol_m));
        } else {
            hi = mid;
            c_hi = c_m;
        }
    }

    best.map(|(gc, prop, sol)| make_commit(sol, prop, gc, a_f, v_f, solve_calls))
}

fn make_commit(
    solve: SectionSolve,
    proposal: Proposal,
    growth_cost: f64,
    a_f: f64,
    v_f: f64,
    solve_calls: usize,
) -> Pass4Commit {
    let n = proposal.total_new_shoots as f64;
    Pass4Commit {
        solve,
        proposal,
        growth_cost,
        new_leaf_area: n * a_f,
        new_fine_vol: n * v_f,
        solve_calls,
    }
}

/// Apply Pass 4 commit-only mutations to the arena (sections, new segments, apex transfer,
/// sympodial abort, epicormic bud decrement, and disjoint same-year cohort merge).
pub fn apply_commit(
    segs: &mut Vec<Segment>,
    commit: Pass4Commit,
    year: u16,
    r_ls: f64,
    traits: &Traits,
    _mc: &ModelConstants,
) {
    let n_base = segs.len();
    for i in 0..n_base {
        segs[i].section = commit.solve.t_final[i];
        segs[i].sapwood = commit.solve.s_final[i];
    }

    let a_f = traits.fine_shoot_leaf_m2;
    let v_f = traits.fine_shoot_wood_vol(r_ls);

    // Merge bearer expansion shoots into existing `birth_year = year` cohort (slots n_rep..n_rep+n_exp).
    for &(idx, n_add) in &commit.proposal.bearer_adds {
        merge_year_cohort(&mut segs[idx].cohorts, year, n_add, a_f, v_f);
    }

    // Append new segments & apply parent apex transfer / epicormic bud decrement.
    for (k, meta) in commit.proposal.meta_segs.into_iter().enumerate() {
        let sol_idx = n_base + k;
        let flags = meta.flags;

        if meta.parent < n_base {
            if flags & FLAG_CONTINUATION != 0 {
                segs[meta.parent].flags &= !FLAG_TERMINAL_ALIVE;
            }
            if meta.is_epicormic {
                segs[meta.parent].dormant_buds = (segs[meta.parent].dormant_buds - 1.0).max(0.0);
            }
        }

        // Sympodial abort is now handled as a dichotomous codominant crown fork in `build_proposal`.
        let mut cohorts = Vec::new();
        if meta.init_shoots > 0 {
            merge_year_cohort(&mut cohorts, year, meta.init_shoots, a_f, v_f);
        }

        segs.push(Segment {
            parent: meta.parent as u32,
            key: meta.key,
            base: meta.base,
            tip: meta.tip,
            heading: meta.heading,
            side: meta.side,
            length: meta.length,
            path_len: meta.path_len,
            section: commit.solve.t_final[sol_idx],
            sapwood: commit.solve.s_final[sol_idx],
            cohorts,
            peak_distal_leaf: 0.0,
            dormant_buds: traits.bud_stock_per_m * meta.length,
            bare_years: 0,
            birth_year: year,
            order: meta.order,
            flags,
        });
    }
}

/// Disjoint same-year cohort merge: at most ONE `Cohort` per `(bearer, birth_year)`.
pub fn merge_year_cohort(cohorts: &mut Vec<Cohort>, year: u16, n_add: u32, a_f: f64, v_f: f64) {
    if n_add == 0 {
        return;
    }
    let add_leaf = f64::from(n_add) * a_f;
    let add_vol = f64::from(n_add) * v_f;
    if let Some(c) = cohorts.iter_mut().find(|c| c.birth_year == year) {
        c.shoot_count += n_add;
        c.orig_leaf_area += add_leaf;
        c.leaf_area += add_leaf;
        c.wood_vol += add_vol;
    } else {
        cohorts.push(Cohort {
            birth_year: year,
            shoot_count: n_add,
            orig_leaf_area: add_leaf,
            leaf_area: add_leaf,
            wood_vol: add_vol,
        });
    }
}
