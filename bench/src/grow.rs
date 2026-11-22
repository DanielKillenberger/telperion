//! 5-pass closed-loop annual cycle (`BENCH-DESIGN.md` §4) with arena-recomputed
//! stock and flow carbon conservation verified every year.

use std::time::Instant;

use crate::light::LightField;
use crate::mechanics::{
    measure_sag_delta, sag_tree, solve_sections, AnnualSnapshot, SagStressDelta, SaggedPose,
    Segment, FLAG_ALIVE, FLAG_TERMINAL_ALIVE,
};
use crate::propose::{apply_commit, build_sink_candidates, merge_year_cohort, solve_and_select_proposal};
use crate::rng::key_mix;
use crate::traits::{ModelConstants, Traits};

#[derive(Debug, Clone, Copy, Default)]
pub struct ArenaStocks {
    pub b_wood: f64,
    pub b_fine: f64,
    pub b_croot: f64,
    pub b_leaf: f64,
    pub b_froot: f64,
    pub total: f64,
}

pub fn compute_arena_stocks(segs: &[Segment], traits: &Traits) -> ArenaStocks {
    let rho_c = traits.rho_c();
    let mut b_wood = 0.0;
    let mut b_fine = 0.0;
    let mut b_leaf = 0.0;
    for s in segs {
        if !s.alive() {
            continue;
        }
        b_wood += s.section * s.length * rho_c;
        b_fine += s.total_fine_vol() * rho_c;
        b_leaf += s.total_leaf_area() * traits.lma_c;
    }
    let b_croot = (b_wood + b_fine) * traits.coarse_root_ratio;
    let b_froot = b_leaf * traits.fine_root_ratio;
    ArenaStocks {
        b_wood,
        b_fine,
        b_croot,
        b_leaf,
        b_froot,
        total: b_wood + b_fine + b_croot + b_leaf + b_froot,
    }
}

/// Identify geometric main stem: path from root collar (`seg 0`) to highest living tip.
pub fn mark_main_stem(segs: &[Segment]) -> Vec<bool> {
    let mut is_main = vec![false; segs.len()];
    let mut best_tip: Option<usize> = None;
    let mut best_z = f64::NEG_INFINITY;
    let mut best_t = -1.0f64;
    for (i, s) in segs.iter().enumerate() {
        if !s.alive() {
            continue;
        }
        if s.tip[2] > best_z + 1e-6 || ((s.tip[2] - best_z).abs() <= 1e-6 && s.section > best_t) {
            best_z = s.tip[2];
            best_t = s.section;
            best_tip = Some(i);
        }
    }
    let mut cur = best_tip;
    while let Some(idx) = cur {
        is_main[idx] = true;
        cur = if segs[idx].parent == u32::MAX {
            None
        } else {
            Some(segs[idx].parent as usize)
        };
    }
    is_main
}

fn finalize_reserve_and_exude(
    c_left: f64,
    segs: &[Segment],
    traits: &Traits,
) -> (f64, f64) {
    let rho_c = traits.rho_c();
    let live_sap_c: f64 = segs
        .iter()
        .filter(|s| s.alive())
        .map(|s| (s.sapwood * s.length + s.total_fine_vol()) * rho_c)
        .sum();
    let c_res_max = traits.nsc_cap_frac * live_sap_c;
    let c_res_next = c_left.max(0.0).min(c_res_max);
    let c_exude = (c_left - c_res_next).max(0.0);
    (c_res_next, c_exude)
}

#[derive(Debug, Clone)]
pub struct YearDiagnostics {
    pub year: u32,
    pub gross_c: f64,
    pub exude_c: f64,
    pub res_c: f64,
    pub eps_flow: f64,
    pub eps_stock: f64,
    pub solve_calls: usize,
    pub mech_bound_share: f64,
    pub leaf_area: f64,
    pub seg_count: usize,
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
    pub segs: Vec<Segment>,
    pub sagged: SaggedPose,
    pub sag_delta: SagStressDelta,
    pub alive: bool,
    pub age: u32,
    pub c_res: f64,
    pub max_eps_flow: f64,
    pub max_eps_stock: f64,
    pub last_mech_bound_share: f64,
    pub history: Vec<YearDiagnostics>,
    pub timings: GrowTimings,
}

/// Grow one tree for `age` years under the closed-loop growth-unit economy.
pub fn grow(traits: &Traits, mc: &ModelConstants, seed: u64, age: u32) -> BenchTree {
    let t_start = Instant::now();
    let mut light_ns = 0u128;
    let mut total_solve_calls = 0usize;

    let r_ls_0 = traits.r_ls(traits.shoot_max_m);
    let a_f = traits.fine_shoot_leaf_m2;
    let v_f_0 = traits.fine_shoot_wood_vol(r_ls_0);
    let mut init_cohorts = Vec::new();
    merge_year_cohort(&mut init_cohorts, 0, mc.seed_init_shoots, a_f, v_f_0);

    let mut segs = vec![Segment {
        parent: u32::MAX,
        key: key_mix(seed, 0, 0x524F_4F54, 0),
        base: [0.0, 0.0, 0.0],
        tip: [0.0, 0.0, traits.shoot_max_m],
        heading: [0.0, 0.0, 1.0],
        side: [1.0, 0.0, 0.0],
        length: traits.shoot_max_m,
        path_len: traits.shoot_max_m,
        section: 0.0,
        sapwood: 0.0,
        cohorts: init_cohorts,
        peak_distal_leaf: 0.0,
        dormant_buds: traits.bud_stock_per_m * traits.shoot_max_m,
        bare_years: 0,
        birth_year: 0,
        order: 0,
        flags: FLAG_ALIVE | FLAG_TERMINAL_ALIVE,
    }];

    // Zero-aging seed sizing (`y = 0`).
    let init_snap = AnnualSnapshot::zero_aging(1);
    let init_leaf = vec![segs[0].total_leaf_area()];
    let init_fvol = vec![segs[0].total_fine_vol()];
    let init_sol = solve_sections(&init_snap, &segs, &init_leaf, &init_fvol, &[], r_ls_0, traits);
    segs[0].section = init_sol.t_final[0];
    segs[0].sapwood = init_sol.s_final[0];
    total_solve_calls += 1;

    let mut stocks = compute_arena_stocks(&segs, traits);
    let mut c_res = mc.seed_init_nsc;
    let mut alive = true;
    let mut max_eps_flow = 0.0f64;
    let mut max_eps_stock = 0.0f64;
    let mut last_mech_bound_share = 0.0f64;
    let mut history = Vec::with_capacity(age as usize);

    let mut deposits: Vec<([f64; 3], f64)> = Vec::new();

    for y in 1..=age {
        if !alive {
            break;
        }
        let year_u16 = y as u16;
        let year_solve_start = total_solve_calls;

        // Pass 1: 3D 0.5 m Beer-Lambert light lattice on summer standing foliage.
        let tl0 = Instant::now();
        deposits.clear();
        let mut h_tree = 0.0f64;
        for s in &segs {
            if !s.alive() {
                continue;
            }
            h_tree = h_tree.max(s.tip[2].max(0.0));
            let a = s.total_leaf_area();
            if a > 0.0 {
                deposits.push((s.midpoint(), a));
            }
        }
        let light = LightField::build(&deposits, traits.extinction_k);
        light_ns += tl0.elapsed().as_nanos();

        let r_ls = traits.r_ls(h_tree);
        let n_sap = traits.n_sap(y);
        let rho_c = traits.rho_c();
        let v_f = traits.fine_shoot_wood_vol(r_ls);
        let c_shoot = traits.fine_shoot_build_cost(r_ls);

        // Pass 2a: summer assimilation, summer A_above & peak update BEFORE litterfall.
        let n = segs.len();
        let mut a_above_summer = vec![0.0f64; n];
        let mut p_mid_vec = vec![0.0f64; n];
        let mut c_be_mid_vec = vec![0.0f64; n];
        let mut c_gross = 0.0f64;
        let mut r_maint_due = 0.0f64;

        for i in (0..n).rev() {
            let s = &segs[i];
            if !s.alive() {
                continue;
            }
            let a_i = s.total_leaf_area();
            a_above_summer[i] += a_i;
            if s.parent != u32::MAX {
                a_above_summer[s.parent as usize] += a_above_summer[i];
            }
            let mid = s.midpoint();
            let mid_path = (s.path_len - 0.5 * s.length).max(0.0) + 0.5 * traits.fine_shoot_len_m;
            let l_mid = light.sample(mid);
            let p_i = traits.gross_per_m2(l_mid, mid[2], mid_path, mc.alpha_p);
            let c_be_i = traits.break_even_c(mid_path, r_ls, n_sap);
            p_mid_vec[i] = p_i;
            c_be_mid_vec[i] = c_be_i;

            c_gross += a_i * p_i;
            r_maint_due += (s.sapwood * s.length + s.total_fine_vol()) * rho_c * traits.sapwood_resp
                + a_i * traits.leaf_resp_m2 * (1.0 + traits.fine_root_ratio);
        }
        for i in 0..n {
            if segs[i].alive() && a_above_summer[i] > segs[i].peak_distal_leaf {
                segs[i].peak_distal_leaf = a_above_summer[i];
            }
        }

        let c_in = c_gross + c_res;
        let mut l_litter = 0.0f64;

        if c_in < r_maint_due {
            // Insolvency: pay what exists, export all remaining living foliage + fine roots, halt.
            let r_maint_paid = c_in;
            for s in &mut segs {
                if !s.alive() {
                    continue;
                }
                let a = s.total_leaf_area();
                l_litter += a * traits.lma_c * (1.0 + traits.fine_root_ratio);
                for c in &mut s.cohorts {
                    c.leaf_area = 0.0;
                }
            }
            c_res = 0.0;
            alive = false;
            let stocks_next = compute_arena_stocks(&segs, traits);
            let eps_flow = (c_in - r_maint_paid).abs() / c_in.max(1e-9);
            let eps_stock =
                (stocks_next.total - (stocks.total - l_litter)).abs() / stocks.total.max(1e-9);
            max_eps_flow = max_eps_flow.max(eps_flow);
            max_eps_stock = max_eps_stock.max(eps_stock);
            assert!(eps_flow < 1e-6 && eps_stock < 1e-6);
            history.push(YearDiagnostics {
                year: y,
                gross_c: c_gross,
                exude_c: 0.0,
                res_c: 0.0,
                eps_flow,
                eps_stock,
                solve_calls: 0,
                mech_bound_share: 0.0,
                leaf_area: 0.0,
                seg_count: segs.len(),
            });
            break;
        }

        let r_maint_paid = r_maint_due;
        let c_pool = c_in - r_maint_paid;

        // Pass 2b: unconditional annual updates (bud decay, shaded apex death, cohort aging).
        let mut shed_leaf_by_seg = vec![0.0f64; n];
        for i in 0..n {
            let s = &mut segs[i];
            if !s.alive() {
                continue;
            }
            s.dormant_buds *= 1.0 - traits.bud_decay_rate;

            if s.terminal_alive() {
                let l_tip = light.sample(s.tip);
                let p_tip = traits.gross_per_m2(l_tip, s.tip[2], s.path_len, mc.alpha_p);
                let c_be_tip = traits.break_even_c(s.path_len, r_ls, n_sap);
                if p_tip <= c_be_tip {
                    s.flags &= !FLAG_TERMINAL_ALIVE;
                }
            }

            let mut seg_shed_leaf = 0.0;
            let mut seg_shed_fvol = 0.0;
            s.cohorts.retain_mut(|c| {
                let cohort_age = f64::from(year_u16.saturating_sub(c.birth_year));
                let surv = (traits.leaf_years - cohort_age).clamp(0.0, 1.0);
                let new_leaf = c.orig_leaf_area * surv;
                let d_leaf = (c.leaf_area - new_leaf).max(0.0);
                seg_shed_leaf += d_leaf;
                c.leaf_area = new_leaf;
                if surv <= 0.0 {
                    seg_shed_fvol += c.wood_vol;
                    false
                } else {
                    true
                }
            });
            shed_leaf_by_seg[i] = seg_shed_leaf;
            l_litter += seg_shed_leaf * traits.lma_c * (1.0 + traits.fine_root_ratio)
                + seg_shed_fvol * rho_c * (1.0 + traits.coarse_root_ratio);
        }

        // Pass 2c: bare non-main-stem shedding using `A_above_summer == 0` (BEFORE litterfall!).
        let is_main = mark_main_stem(&segs);
        let mut has_live_apex = vec![false; n];
        for i in (0..n).rev() {
            if !segs[i].alive() {
                continue;
            }
            if segs[i].terminal_alive() {
                has_live_apex[i] = true;
            }
            if segs[i].parent != u32::MAX && has_live_apex[i] {
                has_live_apex[segs[i].parent as usize] = true;
            }
        }
        let mut detach = vec![false; n];
        for i in 0..n {
            if !segs[i].alive() {
                continue;
            }
            if segs[i].parent != u32::MAX && detach[segs[i].parent as usize] {
                detach[i] = true;
                continue;
            }
            if !is_main[i] && a_above_summer[i] <= 0.0 && !has_live_apex[i] {
                segs[i].bare_years = segs[i].bare_years.saturating_add(1);
                if segs[i].bare_years >= mc.bare_shed_years {
                    detach[i] = true;
                }
            } else {
                segs[i].bare_years = 0;
            }
        }
        for i in 0..n {
            if detach[i] && segs[i].alive() {
                let s = &mut segs[i];
                l_litter += s.section * s.length * rho_c * (1.0 + traits.coarse_root_ratio)
                    + s.total_fine_vol() * rho_c * (1.0 + traits.coarse_root_ratio)
                    + s.total_leaf_area() * traits.lma_c * (1.0 + traits.fine_root_ratio);
                s.cohorts.clear();
                s.flags &= !(FLAG_ALIVE | FLAG_TERMINAL_ALIVE);
            }
        }

        // Compact arena when dead share > 25%, keeping aligned per-segment arrays.
        let dead_count = segs.iter().filter(|s| !s.alive()).count();
        if dead_count * 4 > segs.len() {
            compact_arena(
                &mut segs,
                &mut a_above_summer,
                &mut p_mid_vec,
                &mut c_be_mid_vec,
                &mut shed_leaf_by_seg,
            );
        }

        // Freeze annual retirement snapshot ONCE for all Pass 2 & Pass 4b sizing evaluations!
        let snapshot = AnnualSnapshot::from_segments(&segs, n_sap);
        let n_cur = segs.len();

        // Compute profitable integer replacement demands (only on smooth twig/branchlet wood
        // below bark-closure diameter 6 cm; thicker barked trunk/boughs carry leaves via sub-branches).
        let twig_bark_area = std::f64::consts::PI * 0.03 * 0.03;
        let mut rep_demands: Vec<(usize, u32, f64, u64)> = Vec::new();
        let mut surv_leaf = vec![0.0f64; n_cur];
        let mut surv_fvol = vec![0.0f64; n_cur];
        for i in 0..n_cur {
            if !segs[i].alive() {
                continue;
            }
            surv_leaf[i] = segs[i].total_leaf_area();
            surv_fvol[i] = segs[i].total_fine_vol();
            let margin = p_mid_vec[i] - c_be_mid_vec[i];
            if margin > 0.0 && shed_leaf_by_seg[i] > 0.0 && segs[i].section <= twig_bark_area {
                let n_rep = (shed_leaf_by_seg[i] / a_f).round() as u32;
                if n_rep > 0 {
                    rep_demands.push((i, n_rep, margin, segs[i].key));
                }
            }
        }

        let mut base_leaf = surv_leaf.clone();
        let mut base_fvol = surv_fvol.clone();
        let mut tot_rep_shoots = 0u64;
        for &(idx, n_rep, _, _) in &rep_demands {
            base_leaf[idx] += f64::from(n_rep) * a_f;
            base_fvol[idx] += f64::from(n_rep) * v_f;
            tot_rep_shoots += u64::from(n_rep);
        }

        let sol_base = solve_sections(&snapshot, &segs, &base_leaf, &base_fvol, &[], r_ls, traits);
        total_solve_calls += 1;
        let c_fol_rep = (tot_rep_shoots as f64) * c_shoot;
        let c_base_full = c_fol_rep + sol_base.c_wood;

        let d_b_built: f64;
        let r_growth: f64;
        let c_exude: f64;

        if c_pool < c_base_full {
            // Realizable integer deficit branch.
            let sol_min = solve_sections(&snapshot, &segs, &surv_leaf, &surv_fvol, &[], r_ls, traits);
            total_solve_calls += 1;
            if c_pool < sol_min.c_wood {
                let beta = (c_pool / sol_min.c_wood.max(1e-12)).clamp(0.0, 1.0);
                let mut d_b_w = 0.0;
                for i in 0..n_cur {
                    if !segs[i].alive() {
                        continue;
                    }
                    let d_t = (sol_min.t_final[i] - snapshot.t_prev[i]).max(0.0) * beta;
                    segs[i].section = snapshot.t_prev[i] + d_t;
                    segs[i].sapwood = snapshot.s_kept[i] + d_t;
                    d_b_w += d_t * segs[i].length * rho_c;
                }
                d_b_built = d_b_w * (1.0 + traits.coarse_root_ratio);
                r_growth = d_b_built * traits.growth_resp;
                let c_left = (c_pool - (d_b_built + r_growth)).max(0.0);
                let (rn, ex) = finalize_reserve_and_exude(c_left, &segs, traits);
                c_res = rn;
                c_exude = ex;
                last_mech_bound_share = sol_min.mech_bound_count as f64 / sol_min.total_evaluated.max(1) as f64;
            } else {
                // Deterministic sort: margin DESC, key ASC; bisect integer shoot count K.
                rep_demands.sort_by(|a, b| b.2.total_cmp(&a.2).then_with(|| a.3.cmp(&b.3)));
                let mut lo_k = 0u64;
                let mut hi_k = tot_rep_shoots;
                let mut best_sol = sol_min;
                let mut best_k = 0u64;
                let mut trial_leaf = surv_leaf.clone();
                let mut trial_fvol = surv_fvol.clone();

                while lo_k <= hi_k {
                    let mid_k = lo_k + (hi_k - lo_k) / 2;
                    trial_leaf.copy_from_slice(&surv_leaf);
                    trial_fvol.copy_from_slice(&surv_fvol);
                    let mut rem = mid_k;
                    for &(idx, n_rep, _, _) in &rep_demands {
                        if rem == 0 {
                            break;
                        }
                        let take = rem.min(u64::from(n_rep)) as u32;
                        trial_leaf[idx] += f64::from(take) * a_f;
                        trial_fvol[idx] += f64::from(take) * v_f;
                        rem -= u64::from(take);
                    }
                    let sol_m = solve_sections(&snapshot, &segs, &trial_leaf, &trial_fvol, &[], r_ls, traits);
                    total_solve_calls += 1;
                    let cost_m = sol_m.c_wood + (mid_k as f64) * c_shoot;
                    if cost_m <= c_pool {
                        best_k = mid_k;
                        best_sol = sol_m;
                        lo_k = mid_k + 1;
                    } else if mid_k == 0 {
                        break;
                    } else {
                        hi_k = mid_k - 1;
                    }
                }

                // Commit funded integer K shoots and sections.
                for i in 0..n_cur {
                    segs[i].section = best_sol.t_final[i];
                    segs[i].sapwood = best_sol.s_final[i];
                }
                let mut rem = best_k;
                for &(idx, n_rep, _, _) in &rep_demands {
                    if rem == 0 {
                        break;
                    }
                    let take = rem.min(u64::from(n_rep)) as u32;
                    merge_year_cohort(&mut segs[idx].cohorts, year_u16, take, a_f, v_f);
                    rem -= u64::from(take);
                }
                let d_b_w = best_sol.d_b_wood;
                let d_b_f = (best_k as f64) * v_f * rho_c;
                let d_b_l = (best_k as f64) * a_f * traits.lma_c;
                d_b_built = (d_b_w + d_b_f) * (1.0 + traits.coarse_root_ratio)
                    + d_b_l * (1.0 + traits.fine_root_ratio);
                r_growth = d_b_built * traits.growth_resp;
                let c_left = (c_pool - (d_b_built + r_growth)).max(0.0);
                let (rn, ex) = finalize_reserve_and_exude(c_left, &segs, traits);
                c_res = rn;
                c_exude = ex;
                last_mech_bound_share = best_sol.mech_bound_count as f64 / best_sol.total_evaluated.max(1) as f64;
            }
        } else {
            // Surplus branch: record replacement cohorts (slots 0..n_rep) for birth_year = y.
            for &(idx, n_rep, _, _) in &rep_demands {
                merge_year_cohort(&mut segs[idx].cohorts, year_u16, n_rep, a_f, v_f);
            }
            let c_avail = c_pool - c_base_full;

            let cands = if c_avail > 0.0 {
                build_sink_candidates(&segs, &a_above_summer, &light, r_ls, n_sap, year_u16, c_avail, traits, mc)
            } else {
                Vec::new()
            };

            let maybe_commit = solve_and_select_proposal(
                &snapshot,
                &segs,
                &base_leaf,
                &base_fvol,
                sol_base.c_wood,
                c_avail,
                &cands,
                r_ls,
                year_u16,
                traits,
                mc,
            );

            if let Some(commit) = maybe_commit {
                total_solve_calls += commit.solve_calls;
                let d_b_w = commit.solve.d_b_wood;
                let tot_shoots_all = tot_rep_shoots + commit.proposal.total_new_shoots;
                let d_b_f = (tot_shoots_all as f64) * v_f * rho_c;
                let d_b_l = (tot_shoots_all as f64) * a_f * traits.lma_c;
                d_b_built = (d_b_w + d_b_f) * (1.0 + traits.coarse_root_ratio)
                    + d_b_l * (1.0 + traits.fine_root_ratio);
                r_growth = d_b_built * traits.growth_resp;
                last_mech_bound_share =
                    commit.solve.mech_bound_count as f64 / commit.solve.total_evaluated.max(1) as f64;
                apply_commit(&mut segs, commit, year_u16, r_ls, traits, mc);
                let c_left = (c_pool - (d_b_built + r_growth)).max(0.0);
                let (rn, ex) = finalize_reserve_and_exude(c_left, &segs, traits);
                c_res = rn;
                c_exude = ex;
            } else {
                // Zero candidates or C_avail == 0: commit Pass 2 baseline sections directly.
                for i in 0..n_cur {
                    segs[i].section = sol_base.t_final[i];
                    segs[i].sapwood = sol_base.s_final[i];
                }
                let d_b_w = sol_base.d_b_wood;
                let d_b_f = (tot_rep_shoots as f64) * v_f * rho_c;
                let d_b_l = (tot_rep_shoots as f64) * a_f * traits.lma_c;
                d_b_built = (d_b_w + d_b_f) * (1.0 + traits.coarse_root_ratio)
                    + d_b_l * (1.0 + traits.fine_root_ratio);
                r_growth = d_b_built * traits.growth_resp;
                let c_left = (c_pool - (d_b_built + r_growth)).max(0.0);
                let (rn, ex) = finalize_reserve_and_exude(c_left, &segs, traits);
                c_res = rn;
                c_exude = ex;
                last_mech_bound_share =
                    sol_base.mech_bound_count as f64 / sol_base.total_evaluated.max(1) as f64;
            }
        }

        // Independently recompute stocks from the arena and verify exact conservation.
        let stocks_next = compute_arena_stocks(&segs, traits);
        let flow_rhs = r_maint_paid + r_growth + d_b_built + c_res + c_exude;
        let eps_flow = (c_in - flow_rhs).abs() / c_in.max(1e-9);
        let eps_stock = (stocks_next.total - (stocks.total + d_b_built - l_litter)).abs()
            / (stocks.total + d_b_built).max(1e-9);
        max_eps_flow = max_eps_flow.max(eps_flow);
        max_eps_stock = max_eps_stock.max(eps_stock);
        assert!(
            eps_flow < 1e-6,
            "year {y} seed {seed}: flow conservation failed: eps={eps_flow:.3e} (in={c_in}, rhs={flow_rhs})"
        );
        assert!(
            eps_stock < 1e-6,
            "year {y} seed {seed}: stock conservation failed: eps={eps_stock:.3e}"
        );
        stocks = stocks_next;

        let leaf_area_end: f64 = segs.iter().filter(|s| s.alive()).map(|s| s.total_leaf_area()).sum();
        history.push(YearDiagnostics {
            year: y,
            gross_c: c_gross,
            exude_c: c_exude,
            res_c: c_res,
            eps_flow,
            eps_stock,
            solve_calls: total_solve_calls - year_solve_start,
            mech_bound_share: last_mech_bound_share,
            leaf_area: leaf_area_end,
            seg_count: segs.iter().filter(|s| s.alive()).count(),
        });
    }

    let tsag0 = Instant::now();
    let sagged = sag_tree(&segs, traits);
    let sag_delta = measure_sag_delta(&segs, &sagged, traits);
    let sag_ms = tsag0.elapsed().as_secs_f64() * 1e3;
    let total_ms = t_start.elapsed().as_secs_f64() * 1e3;
    let light_ms = (light_ns as f64) * 1e-6;
    let arena_ms = (total_ms - light_ms - sag_ms).max(0.0);

    BenchTree {
        segs,
        sagged,
        sag_delta,
        alive,
        age,
        c_res,
        max_eps_flow,
        max_eps_stock,
        last_mech_bound_share,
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

fn compact_arena(
    segs: &mut Vec<Segment>,
    a_above: &mut Vec<f64>,
    p_mid: &mut Vec<f64>,
    c_be: &mut Vec<f64>,
    shed_leaf: &mut Vec<f64>,
) {
    let mut remap = vec![u32::MAX; segs.len()];
    let mut write = 0usize;
    for read in 0..segs.len() {
        if !segs[read].alive() {
            continue;
        }
        remap[read] = write as u32;
        if write != read {
            segs.swap(write, read);
            a_above[write] = a_above[read];
            p_mid[write] = p_mid[read];
            c_be[write] = c_be[read];
            shed_leaf[write] = shed_leaf[read];
        }
        if segs[write].parent != u32::MAX {
            segs[write].parent = remap[segs[write].parent as usize];
        }
        write += 1;
    }
    segs.truncate(write);
    a_above.truncate(write);
    p_mid.truncate(write);
    c_be.truncate(write);
    shed_leaf.truncate(write);
}
