#![allow(dead_code)]
//! Standalone closed-loop growth-unit bench v2 CLI (`fn-376`).

mod adapter;
mod arena;
mod curve_ops;
mod deficit;
mod explicit;
mod foliage_pack;
mod grow;
mod light;
mod mechanics;
mod metrics;
mod pass2;
mod presets;
mod propose;
mod rng;
mod rosette;
mod sag;
mod sinks;
mod solver;
mod spray;
mod tests;
mod tests_r1a;
mod tests_r1b;
mod tests_v23;
mod trait_curves;
mod traits;
mod twigs;
mod walk;

#[cfg(feature = "stills")]
use std::path::PathBuf;

use grow::grow;
use metrics::{median, run_suite, SuiteSummary, SEEDS_12};
use traits::{ModelConstants, Traits};

pub fn read_peak_rss_mib() -> f64 {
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
    println!("| Case | Age | Tot ms | Lgt ms | Arn ms | Sag ms | Solves | Segs | H (m) | Sprd | DBH cm | Leaf m2 | LAI | Limbs | Slend | P/H | Exud% | Scarce% | Left% | Mech% | Sag dM p50/p90 | MaxMPa | MaxEps |");
    println!("|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|");
}

fn print_summary(label: &str, s: &SuiteSummary) {
    println!(
        "| {label:<18} | {:>3} | {:>7.1} | {:>6.1} | {:>6.1} | {:>6.1} | {:>5.0} | {:>6.0} | {:>5.1} | {:>5.1} | {:>6.1} | {:>7.1} | {:>4.1} | {:>5.1} | {:>5.1} | {:>4.2} | {:>5.1}% | {:>6.1}% | {:>4.1}% | {:>5.1}% | {:>4.1}%/{:>4.1}% | {:>5.1} | {:>8.1e} |",
        s.age,
        s.med_ms,
        s.med_light_ms,
        s.med_arena_ms,
        s.med_sag_ms,
        s.med_solve_calls,
        s.med_segs,
        s.med_h,
        s.med_spread,
        s.med_dbh,
        s.med_leaf,
        s.med_lai,
        s.med_qual_limbs,
        s.med_slenderness,
        s.med_path_over_h,
        s.med_exude_share * 100.0,
        s.med_scarcity_share * 100.0,
        s.med_leftover_share * 100.0,
        s.med_mech_share * 100.0,
        s.med_sag_p50 * 100.0,
        s.med_sag_p90 * 100.0,
        s.max_sag_stress_mpa,
        s.max_eps_flow.max(s.max_eps_stock),
    );
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(String::as_str).unwrap_or("smoke");
    let oak = Traits::oak();
    let spruce = Traits::spruce();
    let mc = ModelConstants::default();

    match cmd {
        "trace" => {
            let max_age: u32 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(40);
            let tr = if args.get(2).map(String::as_str) == Some("spruce") {
                spruce
            } else {
                oak
            };
            let t = grow(&tr, &mc, 1001, max_age);
            let m = metrics::measure(&t, 1001);
            println!(
                "Age {max_age}: tot={:.1}ms (lgt={:.1}ms, arn={:.1}ms, sag={:.1}ms, solves={}), segs={}, H={:.2}m, Sprd={:.2}m, DBH={:.1}cm, Leaf={:.1}m2, LAI={:.2}, Limbs={}, Slend={:.1}, Exud={:.1}%, Scarce={:.1}%, Left={:.2}%, Mech={:.1}%, MaxMPa={:.1}, MaxEps={:.2e}, PeakRSS={:.1} MiB",
                m.total_ms, m.light_ms, m.arena_ms, m.sag_ms, m.solve_calls, m.seg_count,
                m.height_m, m.spread_m, m.dbh_cm, m.leaf_area_m2, m.crown_lai,
                m.qual_limb_count, m.limb_slenderness_med, m.exudation_share * 100.0,
                m.scarcity_year_share * 100.0, m.solver_leftover_share * 100.0,
                m.mech_bound_share * 100.0, m.max_post_sag_stress_mpa,
                m.max_eps_flow.max(m.max_eps_stock), read_peak_rss_mib(),
            );
            for h in &t.history {
                if h.year % 10 == 0 || h.year == max_age {
                    println!(
                        "  y={:>3}: segs={:>6} leaf={:>7.1} gross={:>6.1} exud={:>5.1} res={:>5.1} left={:>4.2} sc={} def={} solves={:>2} mech={:>4.1}%",
                        h.year, h.seg_count, h.leaf_area, h.gross_c, h.exude_c, h.res_c,
                        h.solver_leftover_c, u8::from(h.scarce), u8::from(h.deficit),
                        h.solve_calls, h.mech_bound_share * 100.0
                    );
                }
            }
        }
        "smoke" => {
            let seeds = [1001, 1007, 1012];
            print_header();
            let mut s120 = 0.0;
            for age in [40, 120, 200, 300] {
                let s = run_suite(&oak, &mc, &seeds, age);
                print_summary("oak-3seed", &s);
                if age == 120 {
                    s120 = s.med_spread;
                }
                if age == 300 && s120 > 0.0 {
                    println!(
                        "Oak 3-seed spread 300/120 = {:.3}, collapsed={}/3, peak RSS = {:.1} MiB",
                        s.med_spread / s120,
                        s.collapsed_count,
                        read_peak_rss_mib()
                    );
                }
            }
            let sp = run_suite(&spruce, &mc, &seeds, 40);
            print_summary("spruce-3seed", &sp);
            println!("Peak RSS after smoke = {:.1} MiB", read_peak_rss_mib());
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
                    println!(
                        "\nSpread ratio 300/120 = {:.3} (collapsed: {}/12, med segs: {:.0}, peak RSS: {:.1} MiB)",
                        s.med_spread / s120_spread,
                        s.collapsed_count,
                        s.med_segs,
                        read_peak_rss_mib()
                    );
                    let mut b1 = Vec::new();
                    let mut b2 = Vec::new();
                    let mut b3 = Vec::new();
                    let mut b4 = Vec::new();
                    for &sd in &SEEDS_12 {
                        let t = grow(&oak, &mc, sd, 300);
                        b1.push(t.history.iter().filter(|h| h.year <= 40 && h.scarce).count() as f64);
                        b2.push(t.history.iter().filter(|h| h.year > 40 && h.year <= 120 && h.scarce).count() as f64);
                        b3.push(t.history.iter().filter(|h| h.year > 120 && h.year <= 200 && h.scarce).count() as f64);
                        b4.push(t.history.iter().filter(|h| h.year > 200 && h.scarce).count() as f64);
                    }
                    println!(
                        "Oak scarce years by band (12-seed median): 1..40={:.1}, 41..120={:.1}, 121..200={:.1}, 201..300={:.1}",
                        median(&mut b1), median(&mut b2), median(&mut b3), median(&mut b4)
                    );
                }
            }
        }
        "spruce" => {
            print_header();
            for age in [20, 40] {
                let s = run_suite(&spruce, &mc, &SEEDS_12, age);
                print_summary("spruce-12seed", &s);
            }
            println!(
                "\nSpruce 12-seed peak RSS: {:.1} MiB",
                read_peak_rss_mib()
            );
        }
        "perturb" => {
            let base = run_suite(&oak, &mc, &SEEDS_12, 300);
            // Null-salt noise baseline (fine_slot_salt 0 vs 1).
            let salt1 = run_suite(
                &oak,
                &ModelConstants {
                    fine_slot_salt: 1,
                    ..mc
                },
                &SEEDS_12,
                300,
            );
            let mut dh_n: Vec<f64> = base
                .rows
                .iter()
                .zip(&salt1.rows)
                .map(|(a, b)| (a.height_m - b.height_m).abs() / a.height_m.max(1e-6) * 100.0)
                .collect();
            let mut dd_n: Vec<f64> = base
                .rows
                .iter()
                .zip(&salt1.rows)
                .map(|(a, b)| (a.dbh_cm - b.dbh_cm).abs() / a.dbh_cm.max(1e-6) * 100.0)
                .collect();
            let mut ds_n: Vec<f64> = base
                .rows
                .iter()
                .zip(&salt1.rows)
                .map(|(a, b)| (a.spread_m - b.spread_m).abs() / a.spread_m.max(1e-6) * 100.0)
                .collect();
            let mut dl_n: Vec<f64> = base
                .rows
                .iter()
                .zip(&salt1.rows)
                .map(|(a, b)| {
                    (a.leaf_area_m2 - b.leaf_area_m2).abs() / a.leaf_area_m2.max(1e-6) * 100.0
                })
                .collect();
            println!(
                "=== Null-salt noise (salt 0 vs 1, 12 oak seeds @300): dH={:.2}%, dDBH={:.2}%, dSprd={:.2}%, dLeaf={:.2}% ===",
                median(&mut dh_n),
                median(&mut dd_n),
                median(&mut ds_n),
                median(&mut dl_n),
            );

            println!("\n=== 7-Lever 1.3x Perturbation Check at Age 300 (12 oak seeds) ===");
            print_header();
            print_summary("base", &base);
            let cases: [(&str, ModelConstants); 14] = [
                ("alpha_p / 1.3", ModelConstants { alpha_p: mc.alpha_p / 1.3, ..mc }),
                ("alpha_p * 1.3", ModelConstants { alpha_p: mc.alpha_p * 1.3, ..mc }),
                ("beta_hyd / 1.3", ModelConstants { beta_hyd: mc.beta_hyd / 1.3, ..mc }),
                ("beta_hyd * 1.3", ModelConstants { beta_hyd: mc.beta_hyd * 1.3, ..mc }),
                ("gamma / 1.3", ModelConstants { gamma: mc.gamma / 1.3, ..mc }),
                ("gamma * 1.3", ModelConstants { gamma: mc.gamma * 1.3, ..mc }),
                ("r_wake / 1.3", ModelConstants { r_wake: mc.r_wake / 1.3, ..mc }),
                ("r_wake * 1.3", ModelConstants { r_wake: mc.r_wake * 1.3, ..mc }),
                ("pa_step / 1.3", ModelConstants { pa_step_mult: mc.pa_step_mult / 1.3, ..mc }),
                ("pa_step * 1.3", ModelConstants { pa_step_mult: mc.pa_step_mult * 1.3, ..mc }),
                ("pa_rate / 1.3", ModelConstants { pa_rate_mult: mc.pa_rate_mult / 1.3, ..mc }),
                ("pa_rate * 1.3", ModelConstants { pa_rate_mult: mc.pa_rate_mult * 1.3, ..mc }),
                ("relay_pa / 1.3", ModelConstants { relay_pa_frac: mc.relay_pa_frac / 1.3, ..mc }),
                ("relay_pa * 1.3", ModelConstants { relay_pa_frac: mc.relay_pa_frac * 1.3, ..mc }),
            ];
            for (name, c) in cases {
                let s = run_suite(&oak, &c, &SEEDS_12, 300);
                print_summary(name, &s);
                let dh = (s.med_h - base.med_h) / base.med_h.max(1e-6) * 100.0;
                let dd = (s.med_dbh - base.med_dbh) / base.med_dbh.max(1e-6) * 100.0;
                let ds = (s.med_spread - base.med_spread) / base.med_spread.max(1e-6) * 100.0;
                let dl = (s.med_leaf - base.med_leaf) / base.med_leaf.max(1e-6) * 100.0;
                let mut ph: Vec<f64> = base.rows.iter().zip(&s.rows).map(|(a, b)| (b.height_m - a.height_m) / a.height_m.max(1e-6) * 100.0).collect();
                let mut pd: Vec<f64> = base.rows.iter().zip(&s.rows).map(|(a, b)| (b.dbh_cm - a.dbh_cm) / a.dbh_cm.max(1e-6) * 100.0).collect();
                let mut ps: Vec<f64> = base.rows.iter().zip(&s.rows).map(|(a, b)| (b.spread_m - a.spread_m) / a.spread_m.max(1e-6) * 100.0).collect();
                let mut pl: Vec<f64> = base.rows.iter().zip(&s.rows).map(|(a, b)| (b.leaf_area_m2 - a.leaf_area_m2) / a.leaf_area_m2.max(1e-6) * 100.0).collect();
                let mut ah: Vec<f64> = ph.iter().map(|v| v.abs()).collect();
                let mut ad: Vec<f64> = pd.iter().map(|v| v.abs()).collect();
                let mut asp: Vec<f64> = ps.iter().map(|v| v.abs()).collect();
                let mut al: Vec<f64> = pl.iter().map(|v| v.abs()).collect();
                println!(
                    "  -> {name}: med_shift(H={dh:+.2}%, DBH={dd:+.2}%, Sprd={ds:+.2}%, Leaf={dl:+.2}%) | paired_signed(H={:+.2}%, DBH={:+.2}%, Sprd={:+.2}%, Leaf={:+.2}%) | paired_abs(H={:.2}%, DBH={:.2}%, Sprd={:.2}%, Leaf={:.2}%), collapsed={}/12",
                    median(&mut ph), median(&mut pd), median(&mut ps), median(&mut pl),
                    median(&mut ah), median(&mut ad), median(&mut asp), median(&mut al),
                    s.collapsed_count
                );
            }
            println!("\nPerturb peak RSS: {:.1} MiB", read_peak_rss_mib());
        }
        "birch" => {
            let birch = Traits::birch();
            print_header();
            let mut clps40 = 0usize;
            for age in [20u32, 40] {
                let s = run_suite(&birch, &mc, &SEEDS_12, age);
                print_summary("birch-12seed", &s);
                if age == 40 {
                    clps40 = s.collapsed_count;
                }
            }
            println!(
                "\nBirch 12-seed @40 collapsed: {clps40}/12, peak RSS: {:.1} MiB",
                read_peak_rss_mib()
            );
        }
        "beech" => {
            let beech = Traits::beech();
            print_header();
            let mut clps40 = 0usize;
            for age in [20u32, 40] {
                let s = run_suite(&beech, &mc, &SEEDS_12, age);
                print_summary("beech-12seed", &s);
                if age == 40 {
                    clps40 = s.collapsed_count;
                }
            }
            println!(
                "\nBeech 12-seed @40 collapsed: {clps40}/12, peak RSS: {:.1} MiB",
                read_peak_rss_mib()
            );
        }
        "control" => {
            explicit::run_stage2_control(&oak, &mc);
        }
        "stills" => {
            #[cfg(feature = "stills")]
            {
                let out_dir = args
                    .get(1)
                    .map(PathBuf::from)
                    .unwrap_or_else(|| PathBuf::from("stills-out"));
                let oak_trees: Vec<_> = [40u32, 120, 200, 300]
                    .into_iter()
                    .flat_map(|age| [1001u64, 1007, 1012].into_iter().map(move |s| (age, s, grow(&oak, &mc, s, age))))
                    .collect();
                adapter::render_stills::render_species_stills(
                    "oregon-white-oak", "oak", &oak_trees, &oak, &out_dir, 960, 720, (8.0, 14.0),
                ).expect("render oak stills failed");
                for (id, pfx, tr, frame) in [
                    ("norway-spruce", "spruce", spruce, (8.0, 14.0)),
                    ("silver-birch", "birch", Traits::birch(), (10.0, 20.0)),
                    ("european-beech", "beech", Traits::beech(), (9.0, 16.0)),
                    ("date-palm", "palm", Traits::palm(), (10.0, 22.0)),
                ] {
                    let trees: Vec<_> = [1001u64, 1007, 1012]
                        .into_iter()
                        .map(|s| (40u32, s, grow(&tr, &mc, s, 40)))
                        .collect();
                    adapter::render_stills::render_species_stills(
                        id, pfx, &trees, &tr, &out_dir, 960, 720, frame,
                    ).expect("render stills failed");
                }
                println!("Stills peak RSS: {:.1} MiB", read_peak_rss_mib());
            }
            #[cfg(not(feature = "stills"))]
            {
                eprintln!("Rebuild with `--features stills` to render PNGs.");
                std::process::exit(1);
            }
        }
        "palm" => {
            print_header();
            for age in [20u32, 40] {
                print_summary("palm-12seed", &run_suite(&Traits::palm(), &mc, &SEEDS_12, age));
            }
            println!("\nPalm 12-seed peak RSS: {:.1} MiB", read_peak_rss_mib());
        }
        "walk" => walk::run_walk_report(&mc),
        "stills-palm" => {
            #[cfg(feature = "stills")]
            {
                let out_dir = args.get(1).map(PathBuf::from).unwrap_or_else(|| PathBuf::from("stills-palm"));
                let palm = Traits::palm();
                let trees: Vec<_> = [1001u64, 1007, 1012].into_iter().map(|s| (40u32, s, grow(&palm, &mc, s, 40))).collect();
                adapter::render_stills::render_species_stills(
                    "date-palm", "palm", &trees, &palm, &out_dir, 960, 720, (10.0, 22.0),
                ).expect("render palm stills failed");
            }
            #[cfg(not(feature = "stills"))]
            { eprintln!("Rebuild with `--features stills`."); std::process::exit(1); }
        }
        "walk-stills" => {
            #[cfg(feature = "stills")]
            {
                let out_dir = args.get(1).map(PathBuf::from).unwrap_or_else(|| PathBuf::from("walk-stills"));
                walk::walk_stills::render_walk_strips(&mc, &out_dir).expect("walk-stills failed");
            }
            #[cfg(not(feature = "stills"))]
            { eprintln!("Rebuild with `--features stills`."); std::process::exit(1); }
        }
        "realize-bench" => {
            #[cfg(feature = "stills")]
            adapter::render_stills::run_realize_bench(&mc).expect("realize-bench failed");
            #[cfg(not(feature = "stills"))]
            {
                eprintln!("Rebuild with `--features stills` to run realize-bench.");
                std::process::exit(1);
            }
        }
        other => {
            eprintln!("Unknown command `{other}`. Use: trace | smoke | oak | spruce | birch | beech | palm | walk | perturb | control | realize-bench | stills <dir>");
            std::process::exit(1);
        }
    }
}
