#![allow(dead_code)]
//! Standalone closed-loop growth-unit bench CLI (`fn-374`).

mod adapter;
mod grow;
mod light;
mod mechanics;
mod metrics;
mod propose;
mod rng;
mod tests;
mod traits;

#[cfg(feature = "stills")]
use std::path::PathBuf;

use grow::grow;
use metrics::{run_suite, SuiteSummary, SEEDS_12};
use traits::{ModelConstants, Traits};

fn print_summary(label: &str, s: &SuiteSummary) {
    println!(
        "| {label:<18} | {:>3} | {:>7.1} | {:>6.1} | {:>6.1} | {:>6.1} | {:>5.0} | {:>5.1} | {:>5.1} | {:>6.1} | {:>7.1} | {:>4.1} | {:>5.1} | {:>5.1} | {:>4.2} | {:>5.1}% | {:>5.1}% | {:>4.1}%/{:>4.1}% | {:>5.1} | {:>8.1e} |",
        s.age,
        s.med_ms,
        s.med_light_ms,
        s.med_arena_ms,
        s.med_sag_ms,
        s.med_solve_calls,
        s.med_h,
        s.med_spread,
        s.med_dbh,
        s.med_leaf,
        s.med_lai,
        s.med_qual_limbs,
        s.med_slenderness,
        s.med_path_over_h,
        s.med_exude_share * 100.0,
        s.med_mech_share * 100.0,
        s.med_sag_p50 * 100.0,
        s.med_sag_p90 * 100.0,
        s.max_sag_stress_mpa,
        s.max_eps_flow.max(s.max_eps_stock),
    );
}

fn read_peak_rss_mib() -> f64 {
    let Ok(text) = std::fs::read_to_string("/proc/self/status") else {
        return 0.0;
    };
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("VmHWM:") {
            if let Some(kb) = rest.split_whitespace().next().and_then(|s| s.parse::<f64>().ok()) {
                return kb / 1024.0;
            }
        }
    }
    0.0
}

fn print_header() {
    println!("| Case | Age | Tot ms | Lgt ms | Arn ms | Sag ms | Solves | H (m) | Sprd | DBH cm | Leaf m2 | LAI | Limbs | Slend | P/H | Exud% | Mech% | Sag dM p50/p90 | MaxMPa | MaxEps |");
    println!("|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|");
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(String::as_str).unwrap_or("smoke");
    let oak = Traits::oak();
    let mc = ModelConstants::default();

    match cmd {
        "trace" => {
            let max_age: u32 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(40);
            let t = grow(&oak, &mc, 1001, max_age);
            let m = metrics::measure(&t, 1001);
            println!(
                "Age {max_age}: tot={:.1}ms (lgt={:.1}ms, arn={:.1}ms, sag={:.1}ms, solves={}), segs={}, H={:.2}m, Sprd={:.2}m, DBH={:.1}cm, Leaf={:.1}m2, LAI={:.2}, Limbs={}, Slend={:.1}, Exud={:.1}%, Mech={:.1}%, MaxEps={:.2e}",
                m.total_ms, m.light_ms, m.arena_ms, m.sag_ms, m.solve_calls, m.seg_count,
                m.height_m, m.spread_m, m.dbh_cm, m.leaf_area_m2, m.crown_lai,
                m.qual_limb_count, m.limb_slenderness_med, m.exudation_share * 100.0,
                m.mech_bound_share * 100.0, m.max_eps_flow.max(m.max_eps_stock),
            );
            for h in &t.history {
                if h.year % 5 == 0 || h.year == max_age {
                    println!(
                        "  y={:>3}: segs={:>7} leaf={:>7.1} gross={:>6.1} exud={:>6.1} res={:>5.1} solves={:>2} mech={:>4.1}%",
                        h.year, h.seg_count, h.leaf_area, h.gross_c, h.exude_c, h.res_c, h.solve_calls, h.mech_bound_share * 100.0
                    );
                }
            }
        }
        "smoke" => {
            let seeds = [1001, 1007, 1012];
            print_header();
            for age in [40, 120, 200, 300] {
                let s = run_suite(&oak, &mc, &seeds, age);
                print_summary("oak-3seed", &s);
            }
        }
        "oak" => {
            print_header();
            let mut s120_spread = 0.0;
            for age in [40, 120, 200, 300] {
                let s = run_suite(&oak, &mc, &SEEDS_12, age);
                print_summary("oak-12seed", &s);
                if age == 120 {
                    s120_spread = s.med_spread;
                }
                if age == 300 && s120_spread > 0.0 {
                    let rss = read_peak_rss_mib();
                    println!(
                        "\nSpread ratio 300/120 = {:.3} (collapsed: {}/12, med segs: {:.0}, peak RSS: {:.1} MiB)",
                        s.med_spread / s120_spread,
                        s.collapsed_count,
                        s.med_segs,
                        rss
                    );
                }
            }
        }
        "perturb" => {
            let base = run_suite(&oak, &mc, &SEEDS_12, 300);
            println!("\n=== 1.3x Perturbation Check at Age 300 (12 oak seeds) ===");
            print_header();
            print_summary("base", &base);
            let cases: [(&str, ModelConstants); 6] = [
                ("alpha_p / 1.3", ModelConstants { alpha_p: mc.alpha_p / 1.3, ..mc }),
                ("alpha_p * 1.3", ModelConstants { alpha_p: mc.alpha_p * 1.3, ..mc }),
                ("gamma / 1.3", ModelConstants { gamma: mc.gamma / 1.3, ..mc }),
                ("gamma * 1.3", ModelConstants { gamma: mc.gamma * 1.3, ..mc }),
                ("r_wake / 1.3", ModelConstants { r_wake: mc.r_wake / 1.3, ..mc }),
                ("r_wake * 1.3", ModelConstants { r_wake: mc.r_wake * 1.3, ..mc }),
            ];
            for (name, c) in cases {
                let s = run_suite(&oak, &c, &SEEDS_12, 300);
                print_summary(name, &s);
                let dh = (s.med_h - base.med_h).abs() / base.med_h.max(1e-6) * 100.0;
                let dd = (s.med_dbh - base.med_dbh).abs() / base.med_dbh.max(1e-6) * 100.0;
                let ds = (s.med_spread - base.med_spread).abs() / base.med_spread.max(1e-6) * 100.0;
                println!(
                    "  -> {name}: dH={dh:.1}%, dDBH={dd:.1}%, dSprd={ds:.1}%, collapsed={}/12",
                    s.collapsed_count
                );
            }
        }
        "stills" => {
            #[cfg(feature = "stills")]
            {
                let out_dir = args
                    .get(1)
                    .map(PathBuf::from)
                    .unwrap_or_else(|| PathBuf::from("stills-out"));
                let mut trees = Vec::new();
                for age in [40u32, 120, 200, 300] {
                    for seed in [1001u64, 1007, 1012] {
                        trees.push((age, seed, grow(&oak, &mc, seed, age)));
                    }
                }
                adapter::render_stills::render_oak_stills(&trees, &oak, &out_dir, 960, 720)
                    .expect("render stills failed");
            }
            #[cfg(not(feature = "stills"))]
            {
                eprintln!("Rebuild with `--features stills` to render PNGs.");
                std::process::exit(1);
            }
        }
        other => {
            eprintln!("Unknown command `{other}`. Use: smoke | oak | perturb | stills <dir>");
            std::process::exit(1);
        }
    }
}
