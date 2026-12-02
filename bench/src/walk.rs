//! Fixed-seed continuous parameter walks (`Traits::lerp`) and numeric continuity verification (`fn-382`).

use crate::grow::grow;
use crate::metrics::measure;
use crate::traits::{ModelConstants, Traits};

#[inline]
fn mix(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

impl Traits {
    /// Linearly interpolate every continuous trait from `a` (`t = 0`) to `b` (`t = 1`).
    /// Returns exact `a` at `t <= 0` and exact `b` at `t >= 1`.
    pub fn lerp(a: &Self, b: &Self, t: f64) -> Self {
        if t <= 0.0 {
            return *a;
        }
        if t >= 1.0 {
            return *b;
        }
        Self {
            rho_dry: mix(a.rho_dry, b.rho_dry, t),
            rho_green: mix(a.rho_green, b.rho_green, t),
            moe_gpa: mix(a.moe_gpa, b.moe_gpa, t),
            working_stress_mpa: mix(a.working_stress_mpa, b.working_stress_mpa, t),
            carbon_fraction: mix(a.carbon_fraction, b.carbon_fraction, t),
            growth_resp: mix(a.growth_resp, b.growth_resp, t),
            sapwood_resp: mix(a.sapwood_resp, b.sapwood_resp, t),
            nsc_cap_frac: mix(a.nsc_cap_frac, b.nsc_cap_frac, t),
            leaf_per_sapwood_lo: mix(a.leaf_per_sapwood_lo, b.leaf_per_sapwood_lo, t),
            leaf_per_sapwood_hi: mix(a.leaf_per_sapwood_hi, b.leaf_per_sapwood_hi, t),
            r_ls_h_lo: mix(a.r_ls_h_lo, b.r_ls_h_lo, t),
            r_ls_h_hi: mix(a.r_ls_h_hi, b.r_ls_h_hi, t),
            sapwood_rings_lo: mix(a.sapwood_rings_lo, b.sapwood_rings_lo, t),
            sapwood_rings_hi: mix(a.sapwood_rings_hi, b.sapwood_rings_hi, t),
            n_sap_y_lo: mix(a.n_sap_y_lo, b.n_sap_y_lo, t),
            n_sap_y_hi: mix(a.n_sap_y_hi, b.n_sap_y_hi, t),
            lma_c: mix(a.lma_c, b.lma_c, t),
            leaf_wet_kg_m2: mix(a.leaf_wet_kg_m2, b.leaf_wet_kg_m2, t),
            leaf_dark_resp_rate: mix(a.leaf_dark_resp_rate, b.leaf_dark_resp_rate, t),
            froot_maint_rate: mix(a.froot_maint_rate, b.froot_maint_rate, t),
            leaf_years: mix(a.leaf_years, b.leaf_years, t),
            p_max: mix(a.p_max, b.p_max, t),
            light_half: mix(a.light_half, b.light_half, t),
            extinction_k: mix(a.extinction_k, b.extinction_k, t),
            fine_root_ratio: mix(a.fine_root_ratio, b.fine_root_ratio, t),
            coarse_root_ratio: mix(a.coarse_root_ratio, b.coarse_root_ratio, t),
            height_scale: mix(a.height_scale, b.height_scale, t),
            shoot_max_m: mix(a.shoot_max_m, b.shoot_max_m, t),
            apical_control: mix(a.apical_control, b.apical_control, t),
            branch_readiness: mix(a.branch_readiness, b.branch_readiness, t),
            pa_step_branch: mix(a.pa_step_branch, b.pa_step_branch, t),
            pa_aging_rate: mix(a.pa_aging_rate, b.pa_aging_rate, t),
            insertion_rad: mix(a.insertion_rad, b.insertion_rad, t),
            insertion_pa_slope: mix(a.insertion_pa_slope, b.insertion_pa_slope, t),
            lateral_angle_target: mix(a.lateral_angle_target, b.lateral_angle_target, t),
            lateral_pitch_hi: mix(a.lateral_pitch_hi, b.lateral_pitch_hi, t),
            tropism: mix(a.tropism, b.tropism, t),
            tropism_hi: mix(a.tropism_hi, b.tropism_hi, t),
            phototropism: mix(a.phototropism, b.phototropism, t),
            wander_rad_per_m: mix(a.wander_rad_per_m, b.wander_rad_per_m, t),
            wander_hi: mix(a.wander_hi, b.wander_hi, t),
            sympodial_abort: mix(a.sympodial_abort, b.sympodial_abort, t),
            phyllotaxis_rad: mix(a.phyllotaxis_rad, b.phyllotaxis_rad, t),
            acrotony_start: mix(a.acrotony_start, b.acrotony_start, t),
            whorl_strength: mix(a.whorl_strength, b.whorl_strength, t),
            lateral_planarity: mix(a.lateral_planarity, b.lateral_planarity, t),
            bough_upturn: mix(a.bough_upturn, b.bough_upturn, t),
            upturn_half_m: mix(a.upturn_half_m, b.upturn_half_m, t),
            twig_radial_scale: mix(a.twig_radial_scale, b.twig_radial_scale, t),
            crown_clear_frac: mix(a.crown_clear_frac, b.crown_clear_frac, t),
            primary_radius_m: mix(a.primary_radius_m, b.primary_radius_m, t),
            secondary_growth: mix(a.secondary_growth, b.secondary_growth, t),
            cauline_frac: mix(a.cauline_frac, b.cauline_frac, t),
            rosette_leaf_cap: mix(a.rosette_leaf_cap, b.rosette_leaf_cap, t),
            bud_stock_per_m: mix(a.bud_stock_per_m, b.bud_stock_per_m, t),
            bud_decay_rate: mix(a.bud_decay_rate, b.bud_decay_rate, t),
            fine_shoot_len_m: mix(a.fine_shoot_len_m, b.fine_shoot_len_m, t),
            fine_shoot_leaf_m2: mix(a.fine_shoot_leaf_m2, b.fine_shoot_leaf_m2, t),
            twig_droop_lo: mix(a.twig_droop_lo, b.twig_droop_lo, t),
            twig_droop_hi: mix(a.twig_droop_hi, b.twig_droop_hi, t),
            twig_reach_m: mix(a.twig_reach_m, b.twig_reach_m, t),
            twig_plagiotropy: mix(a.twig_plagiotropy, b.twig_plagiotropy, t),
            twig_light_seek: mix(a.twig_light_seek, b.twig_light_seek, t),
            twig_fork_prob: mix(a.twig_fork_prob, b.twig_fork_prob, t),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct WalkPoint {
    pub t: f64,
    pub alive: bool,
    pub ms: f64,
    pub segs: usize,
    pub height_m: f64,
    pub spread_m: f64,
    pub dbh_cm: f64,
    pub leaf_m2: f64,
    pub max_eps: f64,
}

/// Evaluate one fixed-seed walk point `t in [0, 1]` between `a` and `b`.
pub fn eval_walk_point(
    a: &Traits,
    b: &Traits,
    t: f64,
    mc: &ModelConstants,
    seed: u64,
    age: u32,
) -> WalkPoint {
    let tr = Traits::lerp(a, b, t);
    let tree = grow(&tr, mc, seed, age);
    let m = measure(&tree, seed);
    WalkPoint {
        t,
        alive: tree.alive,
        ms: tree.timings.total_ms,
        segs: m.seg_count,
        height_m: m.height_m,
        spread_m: m.spread_m,
        dbh_cm: m.dbh_cm,
        leaf_m2: m.leaf_area_m2,
        max_eps: tree.max_eps_flow.max(tree.max_eps_stock),
    }
}

/// Relative shift `|x - base| / max(|base|, floor)` for endpoint convergence checks.
pub fn rel_diff(x: f64, base: f64, floor: f64) -> f64 {
    (x - base).abs() / base.abs().max(floor)
}

/// Print numeric walk diagnostics across all four Rung 1B pairs at fixed seed `1001`, age `40`.
pub fn run_walk_report(mc: &ModelConstants) {
    let pairs: [(&str, Traits, Traits); 4] = [
        ("oak->spruce", Traits::oak(), Traits::spruce()),
        ("oak->birch", Traits::oak(), Traits::birch()),
        ("beech->spruce", Traits::beech(), Traits::spruce()),
        ("oak->palm", Traits::oak(), Traits::palm()),
    ];
    let ts = [0.0, 1e-5, 0.125, 0.25, 0.375, 0.5, 0.625, 0.75, 0.875, 1.0 - 1e-5, 1.0];
    println!("=== Rung 1B Fixed-Seed Walk Continuity (seed 1001, age 40) ===");
    println!("| Pair | t | Alive | ms | Segs | H (m) | Sprd (m) | DBH (cm) | Leaf (m2) | MaxEps |");
    println!("|---|--:|---|--:|--:|--:|--:|--:|--:|--:|");
    for (name, a, b) in pairs {
        for &t in &ts {
            let p = eval_walk_point(&a, &b, t, mc, 1001, 40);
            println!(
                "| {name:<13} | {:7.5} | {:<5} | {:5.1} | {:5} | {:5.2} | {:8.2} | {:8.1} | {:9.1} | {:7.1e} |",
                p.t, p.alive, p.ms, p.segs, p.height_m, p.spread_m, p.dbh_cm, p.leaf_m2, p.max_eps
            );
        }
    }
}
