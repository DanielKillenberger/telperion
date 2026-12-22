//! Pass 4b bracketed two-sided `s >= 0` solver (`solver_max_probes = 8`, probe-2 reuse,
//! safeguarded secant + bisection with `SectionScratch` reuse) and Pass 4c atomic commit.

use super::arena::{merge_year_cohort, Arena, Cohort, FlatCohorts, Segment, FLAG_TERMINAL_ALIVE};
use super::mechanics::{
    solve_sections_into_scratch, AnnualSnapshot, SectionScratch, SectionSolve, SectionSummary,
};
use super::propose::{build_proposal_with_reiter, plan_proposals_with_reiter, CandPlan, Proposal};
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
    pub(crate) sections: SectionScratch,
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
    reiter: &[f64],
    base_leaf: &[f64],
    base_fvol: &[f64],
    mut base_sections: SectionSolve,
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
    plan_proposals_with_reiter(plan, segs, reiter, cands, year, traits, mc);
    let plan: &[CandPlan] = plan;

    let mut best_s = 0.0f64;
    let mut best_summary = SectionSummary {
        d_b_wood: base_sections.d_b_wood,
        c_wood: base_sections.c_wood,
        mech_bound_count: base_sections.mech_bound_count,
        total_evaluated: base_sections.total_evaluated,
    };
    let mut best_from_probe = false;
    let mut best_cost = 0.0f64;

    let mut eval_and_consider = |s_val: f64, probes_ref: &mut usize| -> (f64, Option<f64>) {
        build_proposal_with_reiter(
            trial, plan, s_val, segs, reiter, cands, r_ls, year, traits, mc, false,
        );
        leaf_buf.clear();
        leaf_buf.extend_from_slice(base_leaf);
        fvol_buf.clear();
        fvol_buf.extend_from_slice(base_fvol);
        for &(idx, n_add) in &trial.bearer_add {
            leaf_buf[idx] += f64::from(n_add) * a_f;
            fvol_buf[idx] += f64::from(n_add) * v_f;
        }
        let summary = solve_sections_into_scratch(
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
        trial.weigh(snapshot, a_f, traits.fine_shoot_build_cost(r_ls));
        let cost = (summary.c_wood - c_wood_base).max(0.0) + trial.c_fol_fine_new;
        if cost <= c_avail + 1e-12 && s_val >= best_s {
            best_s = s_val;
            best_summary = summary;
            best_cost = cost.min(c_avail);
            best_from_probe = true;
            std::mem::swap(&mut sections.t_final, &mut sections.best_t);
            std::mem::swap(&mut sections.s_final, &mut sections.best_s);
            std::mem::swap(&mut sections.st_final, &mut sections.best_st);
            (cost, Some(best_cost))
        } else {
            (cost, None)
        }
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

    let mut best_cost_cur = 0.0f64;

    // Probe 1: s = 1.0
    let (c1, accepted1) = eval_and_consider(1.0, &mut probes);
    let ok1 = if let Some(bc) = accepted1 {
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
            let (cs, accepteds) = eval_and_consider(s_sat, &mut probes);
            if accepteds.is_some() {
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
                let (cb, acceptedb) = eval_and_consider(s_hi, &mut probes);
                if let Some(bc) = acceptedb {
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
                let (cm, acceptedm) = eval_and_consider(mid, &mut probes);
                if let Some(bc) = acceptedm {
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
            let (cm, acceptedm) = eval_and_consider(s1, &mut probes);
            if let Some(bc) = acceptedm {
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
            let (cm, acceptedm) = eval_and_consider(mid, &mut probes);
            if let Some(bc) = acceptedm {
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

    if best_from_probe {
        std::mem::swap(&mut base_sections.t_final, &mut sections.best_t);
        std::mem::swap(&mut base_sections.s_final, &mut sections.best_s);
        std::mem::swap(&mut base_sections.st_final, &mut sections.best_st);
        base_sections.d_b_wood = best_summary.d_b_wood;
        base_sections.c_wood = best_summary.c_wood;
        base_sections.mech_bound_count = best_summary.mech_bound_count;
        base_sections.total_evaluated = best_summary.total_evaluated;
    }

    let mut proposal = Proposal::default();
    build_proposal_with_reiter(
        &mut proposal,
        plan,
        best_s,
        segs,
        reiter,
        cands,
        r_ls,
        year,
        traits,
        mc,
        true,
    );
    proposal.weigh(snapshot, a_f, traits.fine_shoot_build_cost(r_ls));
    let solver_leftover_c = if saturated {
        0.0
    } else {
        (c_avail - best_cost).max(0.0)
    };
    GrowthSolveOutcome {
        s_best: best_s,
        proposal,
        sections: base_sections,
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
    mut cohorts: FlatCohorts,
    mut add_shoots: Vec<u32>,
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
    arena.commit_storage(&outcome.sections.st_final);
    for &p in &outcome.proposal.cont_parents {
        arena.segs[p].flags &= !FLAG_TERMINAL_ALIVE;
    }
    for &p in &outcome.proposal.epi_parents {
        // A crown bud can replace itself at the base of its new shoot.
        let replacement = if p == 0 {
            traits.basitony * traits.basal_stool_spread
        } else {
            0.
        };
        arena.segs[p].dormant_buds = (arena.segs[p].dormant_buds - (1. - replacement)).max(0.0);
    }
    for &(idx, n_add) in &outcome.proposal.bearer_add {
        add_shoots[idx] = add_shoots[idx].saturating_add(n_add);
    }

    let mc_def = ModelConstants::default();
    let has_rosette = traits.rosette_leaf_cap > 0.0;
    let is_main = if has_rosette {
        super::arena::mark_main_stem(&arena.segs)
    } else {
        Vec::new()
    };
    let mut moved_parent = vec![false; if has_rosette { n_base } else { 0 }];
    let new_count = outcome.proposal.meta_segs.len();
    let meta_reiter = outcome.proposal.meta_reiter;
    let track_reiter = !arena.reiter.is_empty()
        || (!meta_reiter.is_empty() && meta_reiter.iter().any(|&r| r > 0.0));
    if track_reiter {
        arena.reiter.resize(n_base, 0.0);
        arena.reiter.reserve(new_count);
    }
    cohorts.ranges.reserve(new_count);
    add_shoots.reserve(new_count);
    arena.segs.reserve(new_count);
    for (k, m) in outcome.proposal.meta_segs.into_iter().enumerate() {
        let g_idx = n_base + k;
        let m_reiter = meta_reiter.get(k).copied().unwrap_or(0.0);
        let range = if has_rosette
            && !m.is_epicormic
            && m.parent < n_base
            && is_main[m.parent]
            && !moved_parent[m.parent]
        {
            moved_parent[m.parent] = true;
            let par = &arena.segs[m.parent];
            let diam_m = 2.0 * (par.section / std::f64::consts::PI).sqrt();
            let ros_move = traits.rosette_share(par.length, diam_m, true, &mc_def);
            let mut par_list = cohorts.slice(m.parent).to_vec();
            let par_add = std::mem::take(&mut add_shoots[m.parent]);
            merge_year_cohort(&mut par_list, year, par_add, a_f, v_f);
            let mut init_list = Vec::new();
            let mut stay = Vec::new();
            for c in par_list {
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
            cohorts.ranges[m.parent] = cohorts.push_slice(&stay);
            cohorts.push_slice(&init_list)
        } else {
            (0, 0)
        };
        cohorts.ranges.push(range);
        add_shoots.push(m.init_shoots);
        arena.segs.push(Segment {
            parent: m.parent as u32,
            key: m.key,
            drive: arena.segs[m.parent].child_drive(m.key, m.order),
            recruitment: arena.segs[m.parent].recruitment * m.share as f32,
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
            wound: 0,
        });
        if track_reiter {
            arena.reiter.push(m_reiter);
        }
        if let Some(count) = arena.counts.get(m.parent) {
            arena.counts.push(count.shoot());
        }
    }

    arena.commit_flat_cohorts(&cohorts, &add_shoots, year, a_f, v_f);
}
