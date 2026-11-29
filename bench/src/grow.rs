//! Top-level 5-pass closed-loop annual cycle (`BENCH-V2-DESIGN.md` §5).

use std::time::Instant;

use crate::arena::{
    compute_arena_stocks, merge_year_cohort, Arena, Cohort, Segment, FLAG_ALIVE,
    FLAG_TERMINAL_ALIVE,
};
use crate::deficit::{finalize_reserve_and_exude, run_deficit_branch};
use crate::explicit::{collect_light_deposits, FineMode};
use crate::light::LightField;
use crate::mechanics::{solve_sections, AnnualSnapshot};
use crate::pass2::{run_pass2a_summer_mode, run_pass2b_turnover_mode};
use crate::rng::{key_mix, V3};
use crate::sag::{measure_sag_delta, sag_tree, SagStressDelta, SaggedPose};
use crate::sinks::build_sink_candidates;
use crate::solver::{apply_commit, solve_and_select_proposal};
use crate::traits::{ModelConstants, Traits};

#[derive(Debug, Clone)]
pub struct YearDiagnostics {
    pub year: u32,
    pub gross_c: f64,
    pub exude_c: f64,
    pub res_c: f64,
    pub solver_leftover_c: f64,
    pub eps_flow: f64,
    pub eps_stock: f64,
    pub solve_calls: usize,
    pub mech_bound_share: f64,
    pub leaf_area: f64,
    pub seg_count: usize,
    pub scarce: bool,
    pub deficit: bool,
}

#[derive(Debug, Clone)]
pub struct GrowTimings {
    pub total_ms: f64,
    pub light_ms: f64,
    pub arena_ms: f64,
    pub sag_ms: f64,
    pub total_solve_calls: usize,
}

#[derive(Debug, Clone)]
pub struct BenchTree {
    pub arena: Arena,
    pub light: LightField,
    pub sagged: SaggedPose,
    pub sag_delta: SagStressDelta,
    pub alive: bool,
    pub age: u32,
    pub c_res: f64,
    pub max_eps_flow: f64,
    pub max_eps_stock: f64,
    pub last_mech_bound_share: f64,
    pub deficit_years: u32,
    pub scarcity_years: u32,
    pub history: Vec<YearDiagnostics>,
    pub timings: GrowTimings,
}

/// Grow one tree for `age` years under the Bench v2 closed-loop growth-unit economy (`Carried`).
pub fn grow(traits: &Traits, mc: &ModelConstants, seed: u64, age: u32) -> BenchTree {
    grow_with_mode(traits, mc, seed, age, FineMode::Carried)
}

/// Grow one tree for `age` years under either `Carried` or `ExplicitFine` fine-shoot mode.
pub fn grow_with_mode(
    traits: &Traits,
    mc: &ModelConstants,
    seed: u64,
    age: u32,
    mode: FineMode,
) -> BenchTree {
    let t_start = Instant::now();
    let mut light_ns = 0u128;
    let mut total_solve_calls = 0usize;

    let r_ls_0 = traits.r_ls(traits.shoot_max_m, mc);
    let a_f = traits.fine_shoot_leaf_m2;
    let v_f_0 = traits.fine_shoot_wood_vol(r_ls_0);
    let mut init_list = Vec::new();
    merge_year_cohort(&mut init_list, 0, mc.seed_init_shoots, a_f, v_f_0);

    let mut arena = Arena {
        segs: vec![Segment {
            parent: u32::MAX,
            key: key_mix(seed, 0, 0x524F_4F54, 0),
            base: [0.0, 0.0, 0.0],
            tip: [0.0, 0.0, traits.shoot_max_m as f32],
            heading: [0.0, 0.0, 1.0],
            side: [1.0, 0.0, 0.0],
            length: traits.shoot_max_m,
            path_len: traits.shoot_max_m,
            section: 0.0,
            sapwood: 0.0,
            pa: 0.0,
            peak_distal_leaf: 0.0,
            dormant_buds: traits.bud_stock_per_m * traits.shoot_max_m,
            cohort_start: 0,
            cohort_len: init_list.len() as u16,
            birth_year: 0,
            bare_years: 0,
            order: 0,
            flags: FLAG_ALIVE | FLAG_TERMINAL_ALIVE,
        }],
        cohorts: init_list,
    };

    let init_snap = AnnualSnapshot::zero_aging(1);
    let init_sol = solve_sections(
        &init_snap, &arena.segs, &[arena.seg_leaf_area(0)], &[arena.seg_fine_vol(0)], &[], r_ls_0, mc.wind_drag_pa, traits,
    );
    arena.segs[0].section = init_sol.t_final[0];
    arena.segs[0].sapwood = init_sol.s_final[0];
    total_solve_calls += 1;

    let mut stocks = compute_arena_stocks(&arena, traits);
    let mut c_res = mc.seed_init_nsc;
    let mut alive = true;
    let mut max_eps_flow = 0.0f64;
    let mut max_eps_stock = 0.0f64;
    let mut last_mech_bound_share = 0.0f64;
    let mut deficit_years = 0u32;
    let mut scarcity_years = 0u32;
    let mut history = Vec::with_capacity(age as usize);
    let mut deposits: Vec<(V3, f64)> = Vec::new();
    let mut last_light = LightField::build(&[], traits.extinction_k);

    for y in 1..=age {
        if !alive {
            break;
        }
        let year_u16 = y as u16;
        let year_solve_start = total_solve_calls;

        // Pass 1: 0.5 m 9-direction Beer-Lambert light lattice.
        let tl0 = Instant::now();
        let h_tree = collect_light_deposits(&arena, traits, mc, mode, &mut deposits);
        let light = LightField::build(&deposits, traits.extinction_k);
        light_ns += tl0.elapsed().as_nanos();

        let r_ls = traits.r_ls(h_tree, mc);
        let n_sap = traits.n_sap(y, mc);
        let v_f = traits.fine_shoot_wood_vol(r_ls);
        let c_shoot = traits.fine_shoot_build_cost(r_ls);

        let summer = run_pass2a_summer_mode(&mut arena, &light, h_tree, r_ls, n_sap, traits, mc, mode);
        let c_in = summer.c_gross + c_res;

        if c_in < summer.r_maint_due {
            let n = arena.segs.len();
            let mut l_litter = 0.0f64;
            let mut empty_cohorts = vec![Vec::new(); n];
            for i in 0..n {
                if !arena.segs[i].alive() {
                    continue;
                }
                let a = arena.seg_leaf_area(i);
                let fv = arena.seg_fine_vol(i);
                l_litter += a * traits.lma_c * (1.0 + traits.fine_root_ratio);
                if fv > 0.0 {
                    empty_cohorts[i].push(Cohort {
                        birth_year: year_u16,
                        shoot_count: 0,
                        orig_leaf_area: 0.0,
                        leaf_area: 0.0,
                        wood_vol: fv,
                    });
                }
            }
            arena.replace_all_cohorts(empty_cohorts);
            alive = false;
            c_res = 0.0;
            let new_stocks = compute_arena_stocks(&arena, traits);
            let eps_flow = 0.0;
            let eps_stock = (new_stocks.total - (stocks.total - l_litter)).abs()
                / stocks.total.max(mc.eps_div);
            max_eps_flow = max_eps_flow.max(eps_flow);
            max_eps_stock = max_eps_stock.max(eps_stock);
            history.push(YearDiagnostics {
                year: y,
                gross_c: summer.c_gross,
                exude_c: 0.0,
                res_c: 0.0,
                solver_leftover_c: 0.0,
                eps_flow,
                eps_stock,
                solve_calls: 0,
                mech_bound_share: last_mech_bound_share,
                leaf_area: 0.0,
                seg_count: arena.segs.iter().filter(|s| s.alive()).count(),
                scarce: true,
                deficit: true,
            });
            break;
        }

        let r_maint_paid = summer.r_maint_due;
        let c_pool = c_in - r_maint_paid;
        let p2b = run_pass2b_turnover_mode(&mut arena, &summer, &light, h_tree, r_ls, n_sap, y, traits, mc, mode);
        let n = arena.segs.len();

        let base_full = solve_sections(
            &p2b.snapshot, &arena.segs, &p2b.rep_leaf, &p2b.rep_fvol, &[], r_ls, mc.wind_drag_pa, traits,
        );
        total_solve_calls += 1;
        let c_fol_rep = (p2b.total_rep_shoots as f64) * c_shoot;
        let c_base_full = c_fol_rep + base_full.c_wood;

        let (d_b_built, r_growth, c_exude, c_res_next, solver_leftover_c, is_scarce, is_deficit) =
            if c_pool < c_base_full {
                deficit_years += 1;
                scarcity_years += 1;
                let dc = run_deficit_branch(
                    &mut arena,
                    &p2b.snapshot,
                    p2b.per_seg_cohorts,
                    &p2b.surv_leaf,
                    &p2b.surv_fvol,
                    &p2b.n_rep,
                    p2b.total_rep_shoots,
                    &summer.p_mid,
                    &summer.c_be_mid,
                    c_pool,
                    r_ls,
                    year_u16,
                    traits,
                    mc,
                );
                total_solve_calls += dc.solve_calls;
                last_mech_bound_share = dc.mech_bound_share;
                (dc.d_b_built, dc.r_growth, dc.c_exude, dc.c_res_next, 0.0, true, true)
            } else {
                let mut per_seg_cohorts = p2b.per_seg_cohorts;
                let mut shoots_after_p2 = vec![0u32; n];
                for i in 0..n {
                    if !arena.segs[i].alive() {
                        continue;
                    }
                    if p2b.n_rep[i] > 0 {
                        merge_year_cohort(&mut per_seg_cohorts[i], year_u16, p2b.n_rep[i], a_f, v_f);
                    }
                    shoots_after_p2[i] = per_seg_cohorts[i].iter().map(|c| c.shoot_count).sum();
                }
                let c_avail = (c_pool - c_base_full).max(0.0);
                let cands = if c_avail > mc.eps_div {
                    build_sink_candidates(
                        &arena,
                        &summer.is_main,
                        &summer.a_above_summer,
                        &summer.path_sap_mid,
                        &summer.path_sap_tip,
                        &p2b.n_cap_by_seg,
                        &shoots_after_p2,
                        &light,
                        h_tree,
                        r_ls,
                        n_sap,
                        y,
                        c_avail,
                        traits,
                        mc,
                    )
                } else {
                    Vec::new()
                };

                if cands.is_empty() {
                    for i in 0..n {
                        if arena.segs[i].alive() {
                            arena.segs[i].section = base_full.t_final[i];
                            arena.segs[i].sapwood = base_full.s_final[i];
                        }
                    }
                    arena.replace_all_cohorts(per_seg_cohorts);
                    let d_b = base_full.d_b_wood * (1.0 + traits.coarse_root_ratio)
                        + c_fol_rep / (1.0 + traits.growth_resp);
                    let r_g = d_b * traits.growth_resp;
                    let (rn, ex) = finalize_reserve_and_exude(c_avail, &arena, traits);
                    last_mech_bound_share = if base_full.total_evaluated > 0 {
                        base_full.mech_bound_count as f64 / base_full.total_evaluated as f64
                    } else {
                        0.0
                    };
                    (d_b, r_g, ex, rn, 0.0, false, false)
                } else {
                    let c_wood_base = base_full.c_wood;
                    let outcome = solve_and_select_proposal(
                        &p2b.snapshot,
                        &arena.segs,
                        &p2b.rep_leaf,
                        &p2b.rep_fvol,
                        base_full,
                        c_wood_base,
                        &cands,
                        c_avail,
                        r_ls,
                        y,
                        traits,
                        mc,
                    );
                    total_solve_calls += outcome.solve_calls;
                    let scarce = !outcome.saturated;
                    if scarce {
                        scarcity_years += 1;
                    }
                    let leftover = outcome.solver_leftover_c;
                    let d_b = outcome.sections.d_b_wood * (1.0 + traits.coarse_root_ratio)
                        + (c_fol_rep + outcome.proposal.c_fol_fine_new)
                            / (1.0 + traits.growth_resp);
                    let r_g = d_b * traits.growth_resp;
                    let spent = c_base_full + outcome.cost_growth;
                    last_mech_bound_share = if outcome.sections.total_evaluated > 0 {
                        outcome.sections.mech_bound_count as f64
                            / outcome.sections.total_evaluated as f64
                    } else {
                        0.0
                    };
                    apply_commit(&mut arena, per_seg_cohorts, outcome, r_ls, year_u16, traits);
                    let c_left = (c_pool - spent).max(0.0);
                    let (rn, ex) = finalize_reserve_and_exude(c_left, &arena, traits);
                    (d_b, r_g, ex, rn, leftover, scarce, false)
                }
            };

        if p2b.live_count > 0 && p2b.detached_count * 4 > p2b.live_count {
            arena.compact_dead();
        }

        let new_stocks = compute_arena_stocks(&arena, traits);
        let flow_rhs = r_maint_paid + r_growth + d_b_built + c_res_next + c_exude;
        let eps_flow = (c_in - flow_rhs).abs() / c_in.max(mc.eps_div);
        let eps_stock = (new_stocks.total - (stocks.total + d_b_built - p2b.l_litter)).abs()
            / (stocks.total + d_b_built).max(mc.eps_div);
        max_eps_flow = max_eps_flow.max(eps_flow);
        max_eps_stock = max_eps_stock.max(eps_stock);
        stocks = new_stocks;
        c_res = c_res_next;

        let leaf_now: f64 = (0..arena.segs.len())
            .filter(|&i| arena.segs[i].alive())
            .map(|i| arena.seg_leaf_area(i))
            .sum();
        let segs_now = arena.segs.iter().filter(|s| s.alive()).count();
        history.push(YearDiagnostics {
            year: y,
            gross_c: summer.c_gross,
            exude_c: c_exude,
            res_c: c_res,
            solver_leftover_c,
            eps_flow,
            eps_stock,
            solve_calls: total_solve_calls - year_solve_start,
            mech_bound_share: last_mech_bound_share,
            leaf_area: leaf_now,
            seg_count: segs_now,
            scarce: is_scarce,
            deficit: is_deficit,
        });
        last_light = light;
    }

    let t_sag0 = Instant::now();
    let sagged = sag_tree(&arena, traits);
    let sag_delta = measure_sag_delta(&arena, &sagged, traits);
    let sag_ms = t_sag0.elapsed().as_secs_f64() * 1e3;
    let total_ms = t_start.elapsed().as_secs_f64() * 1e3;
    let light_ms = (light_ns as f64) * 1e-6;
    let arena_ms = (total_ms - light_ms - sag_ms).max(0.0);

    BenchTree {
        arena,
        light: last_light,
        sagged,
        sag_delta,
        alive,
        age,
        c_res,
        max_eps_flow,
        max_eps_stock,
        last_mech_bound_share,
        deficit_years,
        scarcity_years,
        history,
        timings: GrowTimings {
            total_ms,
            light_ms,
            arena_ms,
            sag_ms,
            total_solve_calls,
        },
    }
}
