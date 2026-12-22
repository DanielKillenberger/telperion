//! Pass 2 deficit path (uniform beta-scaling & integer-K replacement bisection)
//! and unified `finalize_reserve_and_exude`.

use super::arena::{Arena, FlatCohorts};
use super::mechanics::{solve_sections, AnnualSnapshot, SectionSolve};
use super::traits::{ModelConstants, Traits};

pub fn finalize_reserve_and_exude(c_left: f64, arena: &Arena, traits: &Traits) -> (f64, f64) {
    let rho_c = traits.rho_c();
    let live_sap_c: f64 = arena
        .segs
        .iter()
        .enumerate()
        .filter(|(_, s)| s.alive())
        .map(|(i, s)| arena.copies(i) * ((s.sapwood * s.length + arena.seg_fine_vol(i)) * rho_c))
        .sum();
    let c_res_max = traits.nsc_cap_frac * live_sap_c;
    let c_res_next = c_left.max(0.0).min(c_res_max);
    let c_exude = (c_left - c_res_next).max(0.0);
    (c_res_next, c_exude)
}

pub struct DeficitCommit {
    pub d_b_built: f64,
    pub r_growth: f64,
    pub c_exude: f64,
    pub c_res_next: f64,
    pub mech_bound_share: f64,
    pub solve_calls: usize,
}

#[allow(clippy::too_many_arguments)]
pub fn run_deficit_branch(
    arena: &mut Arena,
    snapshot: &AnnualSnapshot,
    cohorts: &FlatCohorts,
    surv_leaf: &[f64],
    surv_fvol: &[f64],
    n_rep: &[u32],
    total_rep_shoots: u64,
    p_mid: &[f64],
    c_be_mid: &[f64],
    c_pool: f64,
    r_ls: f64,
    year_u16: u16,
    traits: &Traits,
    mc: &ModelConstants,
) -> DeficitCommit {
    let n = arena.segs.len();
    let rho_c = traits.rho_c();
    let rho_st = traits.rho_storage_c();
    let a_f = traits.fine_shoot_leaf_m2;
    let v_f = traits.fine_shoot_wood_vol(r_ls);
    let c_shoot = traits.fine_shoot_build_cost(r_ls);
    let mut solve_calls = 0usize;

    let min_sol = solve_sections(
        snapshot,
        &arena.segs,
        surv_leaf,
        surv_fvol,
        &[],
        r_ls,
        mc.wind_drag_pa,
        traits,
    );
    solve_calls += 1;

    if c_pool < min_sol.c_wood {
        let beta = (c_pool / min_sol.c_wood.max(mc.eps_div)).clamp(0.0, 1.0);
        let mut scaled = min_sol.st_final.clone();
        let mut d_b_w = 0.0f64;
        for i in 0..n {
            if !arena.segs[i].alive() {
                continue;
            }
            let dt = (min_sol.t_final[i] - snapshot.t_prev[i]).max(0.0) * beta;
            // The parenchyma's share of the scaled increment, and the wood's.
            let st_prev = snapshot.st_prev.get(i).copied().unwrap_or(0.0);
            let d_st = min_sol
                .st_final
                .get(i)
                .map_or(0.0, |st| (st - st_prev) * beta);
            let d_wood = dt - d_st;
            arena.segs[i].section = snapshot.t_prev[i] + dt;
            arena.segs[i].sapwood = snapshot.s_kept[i] + d_wood;
            d_b_w += arena.copies(i)
                * (d_wood * arena.segs[i].length * rho_c + d_st * arena.segs[i].length * rho_st);
            if let Some(st) = scaled.get_mut(i) {
                *st = st_prev + d_st;
            }
        }
        arena.commit_storage(&scaled);
        arena.commit_flat_cohorts(cohorts, &[], year_u16, a_f, v_f);
        let d_b = d_b_w * (1.0 + traits.coarse_root_ratio);
        let r_g = d_b * traits.growth_resp;
        let c_left = (c_pool - (d_b + r_g)).max(0.0);
        let (rn, ex) = finalize_reserve_and_exude(c_left, arena, traits);
        let mech_share = if min_sol.total_evaluated > 0 {
            min_sol.mech_bound_count as f64 / min_sol.total_evaluated as f64
        } else {
            0.0
        };
        return DeficitCommit {
            d_b_built: d_b,
            r_growth: r_g,
            c_exude: ex,
            c_res_next: rn,
            mech_bound_share: mech_share,
            solve_calls,
        };
    }

    // Integer-K replacement bisection across bearers sorted by margin DESC, key ASC.
    let mut order_b: Vec<usize> = (0..n)
        .filter(|&i| arena.segs[i].alive() && n_rep[i] > 0)
        .collect();
    order_b.sort_by(|&a, &b| {
        let ma = p_mid[a] - c_be_mid[a];
        let mb = p_mid[b] - c_be_mid[b];
        mb.total_cmp(&ma)
            .then_with(|| arena.segs[a].key.cmp(&arena.segs[b].key))
    });

    let eval_k = |k_tot: u64, calls: &mut usize| -> (Vec<(usize, u32)>, SectionSolve, f64, f64) {
        let mut rem = k_tot;
        let mut built = 0.0f64;
        let mut picks = Vec::new();
        let mut lf = surv_leaf.to_vec();
        let mut fv = surv_fvol.to_vec();
        for &idx in &order_b {
            if rem == 0 {
                break;
            }
            let take = rem.min(u64::from(n_rep[idx])) as u32;
            picks.push((idx, take));
            built += arena.copies(idx) * f64::from(take);
            lf[idx] += f64::from(take) * a_f;
            fv[idx] += f64::from(take) * v_f;
            rem -= u64::from(take);
        }
        let sol = solve_sections(
            snapshot,
            &arena.segs,
            &lf,
            &fv,
            &[],
            r_ls,
            mc.wind_drag_pa,
            traits,
        );
        *calls += 1;
        let cost = sol.c_wood + built * c_shoot;
        (picks, sol, cost, built)
    };

    let mut lo = 0u64;
    let mut hi = total_rep_shoots;
    let mut best_built = 0.0f64;
    let mut best_picks = Vec::new();
    let mut best_sol = min_sol;
    let mut best_cost = best_sol.c_wood;
    while lo + 1 < hi {
        let mid = lo + (hi - lo) / 2;
        let (picks, sol, cost, built) = eval_k(mid, &mut solve_calls);
        if cost <= c_pool + 1e-12 {
            lo = mid;
            best_built = built;
            best_picks = picks;
            best_sol = sol;
            best_cost = cost;
        } else {
            hi = mid;
        }
    }

    for i in 0..n {
        if arena.segs[i].alive() {
            arena.segs[i].section = best_sol.t_final[i];
            arena.segs[i].sapwood = best_sol.s_final[i];
        }
    }
    arena.commit_storage(&best_sol.st_final);
    let mut add_shoots = vec![0u32; n];
    for (idx, take) in best_picks {
        add_shoots[idx] = add_shoots[idx].saturating_add(take);
    }
    arena.commit_flat_cohorts(cohorts, &add_shoots, year_u16, a_f, v_f);
    let d_b_fol = best_built * c_shoot / (1.0 + traits.growth_resp);
    let d_b = best_sol.d_b_wood * (1.0 + traits.coarse_root_ratio) + d_b_fol;
    let r_g = d_b * traits.growth_resp;
    let c_left = (c_pool - best_cost).max(0.0);
    let (rn, ex) = finalize_reserve_and_exude(c_left, arena, traits);
    let mech_share = if best_sol.total_evaluated > 0 {
        best_sol.mech_bound_count as f64 / best_sol.total_evaluated as f64
    } else {
        0.0
    };
    DeficitCommit {
        d_b_built: d_b,
        r_growth: r_g,
        c_exude: ex,
        c_res_next: rn,
        mech_bound_share: mech_share,
        solve_calls,
    }
}
