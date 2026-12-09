//! Pass 4b bracketed two-sided `s >= 0` solver (`solver_max_probes = 8`, probe-2 reuse,
//! safeguarded secant + bisection with `SectionScratch` reuse) and Pass 4c atomic commit.

use super::arena::{merge_year_cohort, Arena, Cohort, Segment, FLAG_TERMINAL_ALIVE};
use super::mechanics::{solve_sections_with_scratch, AnnualSnapshot, SectionScratch, SectionSolve};
use super::propose::{build_proposal, plan_proposals, CandPlan, Proposal};
use super::rng::to_f32;
use super::sinks::SinkCandidate;
use super::traits::{ModelConstants, Traits};

pub struct GrowthSolveOutcome {
    pub s_best: f64,
    pub proposal: Proposal,
    pub sections: SectionSolve,
    pub cost_growth: f64,
    pub solve_calls: usize,
    pub saturated: bool,
    pub solver_leftover_c: f64,
}

/// What the solver's probes reuse, within a year and from one year to the next.
#[derive(Default)]
pub struct SolverScratch {
    sections: SectionScratch,
    plan: Vec<CandPlan>,
    trial: Proposal,
    leaf: Vec<f64>,
    fvol: Vec<f64>,
}

/// Probes `s` until the bracket closes; only the winning scale's proposal is
/// recorded in full, built once more after the search (it is a pure function of `s`).
#[allow(clippy::too_many_arguments)]
pub fn solve_and_select_proposal(
    snapshot: &AnnualSnapshot,
    segs: &[Segment],
    base_leaf: &[f64],
    base_fvol: &[f64],
    base_sections: SectionSolve,
    c_wood_base: f64,
    cands: &[SinkCandidate],
    c_avail: f64,
    r_ls: f64,
    year: u32,
    traits: &Traits,
    mc: &ModelConstants,
    scratch: &mut SolverScratch,
) -> GrowthSolveOutcome {
    let a_f = traits.fine_shoot_leaf_m2;
    let v_f = traits.fine_shoot_wood_vol(r_ls);
    let max_probes = mc.solver_max_probes.max(2);
    let mut probes = 0usize;
    let SolverScratch {
        sections,
        plan,
        trial,
        leaf: leaf_buf,
        fvol: fvol_buf,
    } = scratch;
    plan_proposals(plan, segs, cands, year, traits, mc);
    let plan: &[CandPlan] = plan;

    let mut eval = |s_val: f64, probes_ref: &mut usize| -> (SectionSolve, f64) {
        build_proposal(
            trial, plan, s_val, segs, cands, r_ls, year, traits, mc, false,
        );
        leaf_buf.clear();
        leaf_buf.extend_from_slice(base_leaf);
        fvol_buf.clear();
        fvol_buf.extend_from_slice(base_fvol);
        for &(idx, n_add) in &trial.bearer_add {
            leaf_buf[idx] += f64::from(n_add) * a_f;
            fvol_buf[idx] += f64::from(n_add) * v_f;
        }
        let sec = solve_sections_with_scratch(
            snapshot,
            segs,
            leaf_buf,
            fvol_buf,
            &trial.extras,
            r_ls,
            mc.wind_drag_pa,
            traits,
            sections,
        );
        *probes_ref += 1;
        let cost = (sec.c_wood - c_wood_base).max(0.0) + trial.c_fol_fine_new;
        (sec, cost)
    };

    let next_probe = |s_lo: f64, c_lo: f64, s_hi: f64, c_hi: f64, step: usize| -> f64 {
        let span = s_hi - s_lo;
        if step % 2 == 0 && c_hi > c_lo + 1e-12 && c_avail > c_lo && c_avail < c_hi {
            let frac = ((c_avail - c_lo) / (c_hi - c_lo)).clamp(0.08, 0.92);
            s_lo + frac * span
        } else {
            0.5 * (s_lo + s_hi)
        }
    };

    let mut best_s = 0.0f64;
    let mut best_sec = base_sections;
    let mut best_cost = 0.0f64;

    let mut best_cost_cur = 0.0f64;
    let mut consider = |s_val: f64, sec: SectionSolve, cost: f64| -> Option<f64> {
        if cost <= c_avail + 1e-12 && s_val >= best_s {
            best_s = s_val;
            best_sec = sec;
            best_cost = cost.min(c_avail);
            Some(best_cost)
        } else {
            None
        }
    };

    // Probe 1: s = 1.0
    let (sec1, c1) = eval(1.0, &mut probes);
    let ok1 = if let Some(bc) = consider(1.0, sec1, c1) {
        best_cost_cur = bc;
        true
    } else {
        false
    };

    let saturated = if ok1 {
        'search: {
            let s_sat = cands
                .iter()
                .map(|c| 1.0 / c.ref_share.max(mc.eps_div))
                .fold(1.0f64, f64::max);

            // Probe 2: s = s_sat (if s_sat > 1.0)
            if s_sat <= 1.0 + 1e-12 {
                break 'search true;
            }
            let (secs, cs) = eval(s_sat, &mut probes);
            if consider(s_sat, secs, cs).is_some() {
                break 'search true;
            }

            // Bracket tightly above 1.0 reusing probe 2 when s_hi == s_sat.
            let mut s_lo = 1.0f64;
            let mut c_lo = c1;
            let mut s_hi = (mc.solver_bracket_grow * s_lo)
                .max(c_avail / c1.max(mc.eps_div))
                .min(s_sat);
            let mut c_hi = cs;
            while probes < max_probes && (s_hi - s_sat).abs() > 1e-12 {
                let (secb, cb) = eval(s_hi, &mut probes);
                if let Some(bc) = consider(s_hi, secb, cb) {
                    best_cost_cur = bc;
                    s_lo = s_hi;
                    c_lo = cb;
                    s_hi = (mc.solver_bracket_grow * s_lo).min(s_sat);
                    c_hi = cs;
                } else {
                    c_hi = cb;
                    break;
                }
            }
            // Safeguarded secant + bisection on [s_lo, s_hi] (early-stop at <= 1.5% leftover).
            let mut step = 0usize;
            while probes < max_probes
                && (s_hi - s_lo) > 1e-3 * s_hi.max(1.0)
                && (c_avail - best_cost_cur) > 0.015 * c_avail
            {
                let mid = next_probe(s_lo, c_lo, s_hi, c_hi, step);
                step += 1;
                let (secm, cm) = eval(mid, &mut probes);
                if let Some(bc) = consider(mid, secm, cm) {
                    best_cost_cur = bc;
                    s_lo = mid;
                    c_lo = cm;
                } else {
                    s_hi = mid;
                    c_hi = cm;
                }
            }
            false
        }
    } else {
        // Bracket [0.0, 1.0], initial linear probe s_1 replacing the end it lands on.
        let mut s_lo = 0.0f64;
        let mut c_lo = 0.0f64;
        let mut s_hi = 1.0f64;
        let mut c_hi = c1;
        let s1 = (c_avail / c1.max(mc.eps_div)).clamp(0.0, 1.0);
        if probes < max_probes && s1 > 1e-6 && s1 < 1.0 - 1e-6 {
            let (secm, cm) = eval(s1, &mut probes);
            if let Some(bc) = consider(s1, secm, cm) {
                best_cost_cur = bc;
                s_lo = s1;
                c_lo = cm;
            } else {
                s_hi = s1;
                c_hi = cm;
            }
        }
        let mut step = 0usize;
        while probes < max_probes
            && (s_hi - s_lo) > 1e-3
            && (c_avail - best_cost_cur) > 0.015 * c_avail
        {
            let mid = next_probe(s_lo, c_lo, s_hi, c_hi, step);
            step += 1;
            let (secm, cm) = eval(mid, &mut probes);
            if let Some(bc) = consider(mid, secm, cm) {
                best_cost_cur = bc;
                s_lo = mid;
                c_lo = cm;
            } else {
                s_hi = mid;
                c_hi = cm;
            }
        }
        false
    };

    let mut proposal = Proposal::default();
    build_proposal(
        &mut proposal,
        plan,
        best_s,
        segs,
        cands,
        r_ls,
        year,
        traits,
        mc,
        true,
    );
    let solver_leftover_c = if saturated {
        0.0
    } else {
        (c_avail - best_cost).max(0.0)
    };
    GrowthSolveOutcome {
        s_best: best_s,
        proposal,
        sections: best_sec,
        cost_growth: best_cost,
        solve_calls: probes,
        saturated,
        solver_leftover_c,
    }
}

/// Pass 4c: commit-only state mutation rebuilding the flat `Vec<Cohort>` sidecar once.
#[allow(clippy::too_many_arguments)]
pub fn apply_commit(
    arena: &mut Arena,
    mut per_seg_cohorts: Vec<Vec<Cohort>>,
    outcome: GrowthSolveOutcome,
    r_ls: f64,
    year: u16,
    traits: &Traits,
) {
    let n_base = arena.segs.len();
    let a_f = traits.fine_shoot_leaf_m2;
    let v_f = traits.fine_shoot_wood_vol(r_ls);

    for i in 0..n_base {
        if arena.segs[i].alive() {
            arena.segs[i].section = outcome.sections.t_final[i];
            arena.segs[i].sapwood = outcome.sections.s_final[i];
        }
    }
    for &p in &outcome.proposal.cont_parents {
        arena.segs[p].flags &= !FLAG_TERMINAL_ALIVE;
    }
    for &p in &outcome.proposal.epi_parents {
        arena.segs[p].dormant_buds = (arena.segs[p].dormant_buds - 1.0).max(0.0);
    }
    for &(idx, n_add) in &outcome.proposal.bearer_add {
        merge_year_cohort(&mut per_seg_cohorts[idx], year, n_add, a_f, v_f);
    }

    let mc_def = ModelConstants::default();
    let is_main = if traits.rosette_leaf_cap > 0.0 {
        super::arena::mark_main_stem(&arena.segs)
    } else {
        Vec::new()
    };
    let mut moved_parent = vec![
        false;
        if traits.rosette_leaf_cap > 0.0 {
            n_base
        } else {
            0
        }
    ];
    for (k, m) in outcome.proposal.meta_segs.into_iter().enumerate() {
        let g_idx = n_base + k;
        let mut init_list = Vec::new();
        if traits.rosette_leaf_cap > 0.0
            && !m.is_epicormic
            && m.parent < n_base
            && is_main[m.parent]
            && !moved_parent[m.parent]
        {
            moved_parent[m.parent] = true;
            let par = &arena.segs[m.parent];
            let diam_m = 2.0 * (par.section / std::f64::consts::PI).sqrt();
            let ros_move = traits.rosette_share(par.length, diam_m, true, &mc_def);
            let mut stay = Vec::new();
            for c in per_seg_cohorts[m.parent].drain(..) {
                let n_mv = super::traits::round_half_up_u32(ros_move * f64::from(c.shoot_count))
                    .min(c.shoot_count);
                let n_st = c.shoot_count - n_mv;
                if n_mv == c.shoot_count {
                    init_list.push(c);
                } else if n_mv == 0 {
                    stay.push(c);
                } else {
                    let frac = f64::from(n_mv) / f64::from(c.shoot_count);
                    let mv_oa = c.orig_leaf_area * frac;
                    let mv_la = c.leaf_area * frac;
                    let mv_wv = c.wood_vol * frac;
                    init_list.push(Cohort {
                        birth_year: c.birth_year,
                        shoot_count: n_mv,
                        orig_leaf_area: mv_oa,
                        leaf_area: mv_la,
                        wood_vol: mv_wv,
                    });
                    stay.push(Cohort {
                        birth_year: c.birth_year,
                        shoot_count: n_st,
                        orig_leaf_area: c.orig_leaf_area - mv_oa,
                        leaf_area: c.leaf_area - mv_la,
                        wood_vol: c.wood_vol - mv_wv,
                    });
                }
            }
            per_seg_cohorts[m.parent] = stay;
        }
        merge_year_cohort(&mut init_list, year, m.init_shoots, a_f, v_f);
        per_seg_cohorts.push(init_list);
        arena.segs.push(Segment {
            parent: m.parent as u32,
            key: m.key,
            base: to_f32(m.base),
            tip: to_f32(m.tip),
            heading: to_f32(m.heading),
            side: to_f32(m.side),
            length: m.length,
            path_len: m.path_len,
            section: outcome.sections.t_final[g_idx],
            sapwood: outcome.sections.s_final[g_idx],
            pa: m.pa,
            peak_distal_leaf: 0.0,
            dormant_buds: traits.bud_stock_per_m * m.length,
            cohort_start: 0,
            cohort_len: 0,
            birth_year: year,
            bare_years: 0,
            order: m.order,
            flags: m.flags,
        });
    }

    arena.replace_all_cohorts(per_seg_cohorts);
}
