//! Bench v2 measurement contract (`BENCH-V2-DESIGN.md` §7.3): geometric main stem,
//! cross-z=1.3m DBH, height, spread, primary-limb slenderness, scarcity/leftover shares,
//! collapse checks, 12-seed suite, and null-salt noise baseline.

use crate::arena::mark_main_stem;
use crate::grow::{grow, BenchTree};
use crate::rng::{norm, sub};
use crate::traits::{ModelConstants, Traits};

pub const SEEDS_12: [u64; 12] = [
    1001, 1002, 1003, 1004, 1005, 1006, 1007, 1008, 1009, 1010, 1011, 1012,
];

#[derive(Debug, Clone)]
pub struct TreeMetrics {
    pub seed: u64,
    pub age: u32,
    pub alive: bool,
    pub height_m: f64,
    pub spread_m: f64,
    pub dbh_cm: f64,
    pub leaf_area_m2: f64,
    pub crown_lai: f64,
    pub seg_count: usize,
    pub qual_limb_count: usize,
    pub limb_slenderness_med: f64,
    pub max_limb_leaf_share: f64,
    pub collapsed: bool,
    pub main_stem_path_over_h: f64,
    pub exudation_share: f64,
    pub scarcity_year_share: f64,
    pub solver_leftover_share: f64,
    pub mech_bound_share: f64,
    pub max_eps_flow: f64,
    pub max_eps_stock: f64,
    pub p50_sag_moment_diff: f64,
    pub p90_sag_moment_diff: f64,
    pub max_post_sag_stress_mpa: f64,
    pub total_ms: f64,
    pub light_ms: f64,
    pub arena_ms: f64,
    pub sag_ms: f64,
    pub solve_calls: usize,
}

pub fn measure(tree: &BenchTree, seed: u64) -> TreeMetrics {
    let arena = &tree.arena;
    let segs = &arena.segs;
    let pose = &tree.sagged;
    let n = segs.len();

    let mut height_m = 0.0f64;
    let mut min_x = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    let mut dbh_area = 0.0f64;
    let mut leaf_area_m2 = 0.0f64;
    let mut seg_count = 0usize;

    for i in 0..n {
        let s = &segs[i];
        if !s.alive() {
            continue;
        }
        seg_count += 1;
        let b = pose.bases[i];
        let t = pose.tips[i];
        height_m = height_m.max(t[2].max(b[2]).max(0.0));

        let a = arena.seg_leaf_area(i);
        leaf_area_m2 += a;
        if a > 0.0 {
            min_x = min_x.min(t[0]).min(b[0]);
            max_x = max_x.max(t[0]).max(b[0]);
            min_y = min_y.min(t[1]).min(b[1]);
            max_y = max_y.max(t[1]).max(b[1]);
        }

        let z_lo = b[2].min(t[2]);
        let z_hi = b[2].max(t[2]);
        if z_lo <= 1.3 && z_hi > 1.3 {
            dbh_area += s.section;
        }
    }

    if dbh_area <= 0.0 && !segs.is_empty() && segs[0].alive() {
        dbh_area = segs[0].section;
    }
    let dbh_cm = 200.0 * (dbh_area / std::f64::consts::PI).sqrt();
    let spread_m = if max_x >= min_x && max_y >= min_y {
        (max_x - min_x).max(max_y - min_y)
    } else {
        0.0
    };
    let crown_proj = std::f64::consts::FRAC_PI_4 * spread_m * spread_m;
    let crown_lai = if crown_proj > 1e-3 {
        leaf_area_m2 / crown_proj
    } else {
        0.0
    };

    let is_main = mark_main_stem(segs);
    let mut main_stem_path = 0.0f64;
    let mut main_stem_h = 0.0f64;
    for i in 0..n {
        if is_main[i] && segs[i].alive() {
            main_stem_path += segs[i].length;
            main_stem_h = main_stem_h.max(pose.tips[i][2].max(0.0));
        }
    }
    let main_stem_path_over_h = if main_stem_h > 0.1 {
        main_stem_path / main_stem_h
    } else {
        1.0
    };

    let mut children: Vec<Vec<usize>> = vec![Vec::new(); n];
    let mut sub_leaf = vec![0.0f64; n];
    for i in (0..n).rev() {
        if !segs[i].alive() {
            continue;
        }
        sub_leaf[i] += arena.seg_leaf_area(i);
        if segs[i].parent != u32::MAX {
            let p = segs[i].parent as usize;
            children[p].push(i);
            sub_leaf[p] += sub_leaf[i];
        }
    }

    let mut slenderness_vals = Vec::new();
    let mut total_non_main_leaf = 0.0f64;
    let mut max_limb_leaf = 0.0f64;

    for i in 0..n {
        if !segs[i].alive() || is_main[i] || segs[i].parent == u32::MAX {
            continue;
        }
        let p = segs[i].parent as usize;
        if !is_main[p] {
            continue;
        }
        total_non_main_leaf += sub_leaf[i];
        max_limb_leaf = max_limb_leaf.max(sub_leaf[i]);

        let basal_diam = 2.0 * (segs[i].section / std::f64::consts::PI).sqrt();
        if basal_diam >= 0.10 {
            let mut run_len = 0.0f64;
            let mut cur = Some(i);
            while let Some(u) = cur {
                run_len += norm(sub(pose.tips[u], pose.bases[u])).max(segs[u].length);
                cur = children[u]
                    .iter()
                    .copied()
                    .max_by(|&a, &b| segs[a].section.total_cmp(&segs[b].section));
            }
            slenderness_vals.push(run_len / basal_diam);
        }
    }

    let qual_limb_count = slenderness_vals.len();
    let limb_slenderness_med = median(&mut slenderness_vals);
    let max_limb_leaf_share = if total_non_main_leaf > 1e-6 {
        max_limb_leaf / total_non_main_leaf
    } else {
        0.0
    };
    let collapsed = !tree.alive || leaf_area_m2 < 50.0 || max_limb_leaf_share > 0.75;

    let tot_gross: f64 = tree.history.iter().map(|h| h.gross_c).sum();
    let tot_exude: f64 = tree.history.iter().map(|h| h.exude_c).sum();
    let tot_leftover: f64 = tree.history.iter().map(|h| h.solver_leftover_c).sum();
    let exudation_share = if tot_gross > 1e-9 {
        tot_exude / tot_gross
    } else {
        0.0
    };
    let solver_leftover_share = if tot_gross > 1e-9 {
        tot_leftover / tot_gross
    } else {
        0.0
    };
    let scarcity_year_share = if !tree.history.is_empty() {
        f64::from(tree.scarcity_years) / (tree.history.len() as f64)
    } else {
        0.0
    };

    TreeMetrics {
        seed,
        age: tree.age,
        alive: tree.alive,
        height_m,
        spread_m,
        dbh_cm,
        leaf_area_m2,
        crown_lai,
        seg_count,
        qual_limb_count,
        limb_slenderness_med,
        max_limb_leaf_share,
        collapsed,
        main_stem_path_over_h,
        exudation_share,
        scarcity_year_share,
        solver_leftover_share,
        mech_bound_share: tree.last_mech_bound_share,
        max_eps_flow: tree.max_eps_flow,
        max_eps_stock: tree.max_eps_stock,
        p50_sag_moment_diff: tree.sag_delta.p50_rel_moment_diff,
        p90_sag_moment_diff: tree.sag_delta.p90_rel_moment_diff,
        max_post_sag_stress_mpa: tree.sag_delta.max_post_sag_stress_mpa,
        total_ms: tree.timings.total_ms,
        light_ms: tree.timings.light_ms,
        arena_ms: tree.timings.arena_ms,
        sag_ms: tree.timings.sag_ms,
        solve_calls: tree.timings.total_solve_calls,
    }
}

pub fn median(vals: &mut [f64]) -> f64 {
    if vals.is_empty() {
        return 0.0;
    }
    vals.sort_by(|a, b| a.total_cmp(b));
    let m = vals.len();
    if m % 2 == 1 {
        vals[m / 2]
    } else {
        0.5 * (vals[m / 2 - 1] + vals[m / 2])
    }
}

#[derive(Debug, Clone)]
pub struct SuiteSummary {
    pub age: u32,
    pub med_ms: f64,
    pub med_light_ms: f64,
    pub med_arena_ms: f64,
    pub med_sag_ms: f64,
    pub med_solve_calls: f64,
    pub med_h: f64,
    pub med_spread: f64,
    pub med_dbh: f64,
    pub med_leaf: f64,
    pub med_lai: f64,
    pub med_segs: f64,
    pub med_qual_limbs: f64,
    pub med_slenderness: f64,
    pub med_path_over_h: f64,
    pub med_exude_share: f64,
    pub med_scarcity_share: f64,
    pub med_leftover_share: f64,
    pub med_mech_share: f64,
    pub med_sag_p50: f64,
    pub med_sag_p90: f64,
    pub max_sag_stress_mpa: f64,
    pub max_eps_flow: f64,
    pub max_eps_stock: f64,
    pub collapsed_count: usize,
    pub rows: Vec<TreeMetrics>,
}

pub fn run_suite(traits: &Traits, mc: &ModelConstants, seeds: &[u64], age: u32) -> SuiteSummary {
    let _ = grow(traits, mc, seeds[0], age);
    let mut rows = Vec::with_capacity(seeds.len());
    for &seed in seeds {
        let tree = grow(traits, mc, seed, age);
        rows.push(measure(&tree, seed));
    }

    let med_of = |f: fn(&TreeMetrics) -> f64| -> f64 {
        let mut v: Vec<f64> = rows.iter().map(f).collect();
        median(&mut v)
    };

    SuiteSummary {
        age,
        med_ms: med_of(|r| r.total_ms),
        med_light_ms: med_of(|r| r.light_ms),
        med_arena_ms: med_of(|r| r.arena_ms),
        med_sag_ms: med_of(|r| r.sag_ms),
        med_solve_calls: med_of(|r| r.solve_calls as f64),
        med_h: med_of(|r| r.height_m),
        med_spread: med_of(|r| r.spread_m),
        med_dbh: med_of(|r| r.dbh_cm),
        med_leaf: med_of(|r| r.leaf_area_m2),
        med_lai: med_of(|r| r.crown_lai),
        med_segs: med_of(|r| r.seg_count as f64),
        med_qual_limbs: med_of(|r| r.qual_limb_count as f64),
        med_slenderness: med_of(|r| r.limb_slenderness_med),
        med_path_over_h: med_of(|r| r.main_stem_path_over_h),
        med_exude_share: med_of(|r| r.exudation_share),
        med_scarcity_share: med_of(|r| r.scarcity_year_share),
        med_leftover_share: med_of(|r| r.solver_leftover_share),
        med_mech_share: med_of(|r| r.mech_bound_share),
        med_sag_p50: med_of(|r| r.p50_sag_moment_diff),
        med_sag_p90: med_of(|r| r.p90_sag_moment_diff),
        max_sag_stress_mpa: rows
            .iter()
            .map(|r| r.max_post_sag_stress_mpa)
            .fold(0.0, f64::max),
        max_eps_flow: rows.iter().map(|r| r.max_eps_flow).fold(0.0, f64::max),
        max_eps_stock: rows.iter().map(|r| r.max_eps_stock).fold(0.0, f64::max),
        collapsed_count: rows.iter().filter(|r| r.collapsed).count(),
        rows,
    }
}
