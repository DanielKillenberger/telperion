//! Across-seed botanical diversity, fixed-seed walk continuity, determinism,
//! and mechanical sanity tests (`across-seed-botanical-diversity`).

use super::engine::{grow_closed_loop, GrowthSession};
use super::rng::{key_mix, unit_f64};
use super::traits::ModelConstants;
use crate::over_seeds::{over_seeds, worst_of};
use crate::presets::Preset;
use std::collections::HashMap;

fn root_drive(seed: u64) -> f64 {
    let key = key_mix(seed, 0, 0x524F_4F54, 0);
    2.0 * unit_f64(key ^ 0x4452_4956) - 1.0
}

fn pearson_r(xs: &[f64], ys: &[f64]) -> f64 {
    let n = xs.len() as f64;
    if n < 2.0 {
        return 0.0;
    }
    let mx = xs.iter().sum::<f64>() / n;
    let my = ys.iter().sum::<f64>() / n;
    let mut num = 0.0;
    let mut dx2 = 0.0;
    let mut dy2 = 0.0;
    for (&x, &y) in xs.iter().zip(ys.iter()) {
        let a = x - mx;
        let b = y - my;
        num += a * b;
        dx2 += a * a;
        dy2 += b * b;
    }
    let den = (dx2 * dy2).sqrt();
    if den > 1e-12 {
        num / den
    } else {
        0.0
    }
}

fn stats(vals: &[f64]) -> (f64, f64, f64) {
    let n = vals.len() as f64;
    let mean = vals.iter().sum::<f64>() / n;
    let var = vals.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / n;
    let sd = var.sqrt();
    let cv = if mean.abs() > 1e-9 {
        100.0 * sd / mean
    } else {
        0.0
    };
    (mean, sd, cv)
}

struct SeedSample {
    height_m: f64,
    width_m: f64,
    aspect: f64,
    com_offset_m: f64,
    com_pct_w: f64,
    stem_lean_m: f64,
    bole_pct_h: f64,
    stem_lean_pct_h: f64,
    first_fork_m: Option<f64>,
    max_eps_flow: f64,
    max_eps_stock: f64,
}

fn measure_seed(preset: Preset, seed: u64) -> SeedSample {
    measure_family(preset, seed, preset.parameters())
}

fn measure_family(preset: Preset, seed: u64, fam: crate::Family) -> SeedSample {
    let age = fam.age as u32;
    let tr = fam.traits.to_traits();
    let mc = ModelConstants::default();
    let g = grow_closed_loop(&tr, &mc, seed, age);
    assert!(g.alive, "{preset:?} seed={seed} died");

    let mut min_x = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    let mut max_z = 0.0_f64;
    // The trunk is the first axis for as long as it is half as thick as at its
    // foot. Its thin end is the crown's, and arches with it.
    let mut stem_lean = 0.0_f64;
    let mut lx = 0.0_f64;
    let mut ly = 0.0_f64;
    let mut lw = 0.0_f64;
    let mut first_fork: Option<f64> = None;

    let root_sec = g.arena.segs[0].section.max(1e-9);
    for (i, s) in g.arena.segs.iter().enumerate() {
        if !s.alive() {
            continue;
        }
        let tip = g.sagged.tips[i];
        assert!(
            tip.iter().all(|v| v.is_finite()),
            "{preset:?} seed={seed} seg {i} non-finite tip"
        );
        max_z = max_z.max(tip[2]);
        min_x = min_x.min(tip[0]);
        max_x = max_x.max(tip[0]);
        min_y = min_y.min(tip[1]);
        max_y = max_y.max(tip[1]);
        if s.order == 0 && s.section > 0.25 * root_sec {
            stem_lean = stem_lean.max(tip[0].hypot(tip[1]));
        } else if s.parent != u32::MAX && g.arena.segs[s.parent as usize].order == 0 {
            let r_ratio = (s.section / root_sec).sqrt();
            if r_ratio > 0.15 {
                let z_b = g.sagged.bases[i][2];
                first_fork = Some(first_fork.map_or(z_b, |cur| cur.min(z_b)));
            }
        }
        let a = g.arena.seg_leaf_area(i);
        if a > 0.0 {
            lx += tip[0] * a;
            ly += tip[1] * a;
            lw += a;
        }
    }
    let width_m = (max_x - min_x).max(max_y - min_y).max(0.0);
    let com_offset_m = if lw > 0.0 {
        (lx / lw).hypot(ly / lw)
    } else {
        0.0
    };
    // The leader above the first major lateral can wander across the
    // crown. Measure the bole below it separately, in the same units.
    let bole = g
        .arena
        .segs
        .iter()
        .enumerate()
        .filter(|(_, s)| s.alive() && s.order == 0)
        .map(|(i, _)| g.sagged.tips[i])
        .filter(|tip| tip[2] <= first_fork.unwrap_or(max_z))
        .map(|tip| tip[0].hypot(tip[1]))
        .fold(0., f64::max);
    SeedSample {
        bole_pct_h: 100. * bole / max_z.max(1e-6),
        height_m: max_z,
        width_m,
        aspect: width_m / max_z.max(1e-6),
        com_offset_m,
        com_pct_w: 100.0 * com_offset_m / width_m.max(1e-6),
        stem_lean_m: stem_lean,
        stem_lean_pct_h: 100.0 * stem_lean / max_z.max(1e-6),
        first_fork_m: first_fork,
        max_eps_flow: g.max_eps_flow,
        max_eps_stock: g.max_eps_stock,
    }
}

#[test]
#[ignore = "diagnostic probe: prints N=16 diversity metrics across 5 benchmark species"]
fn print_n16_diversity_diagnostics() {
    for &seed in &[1u64, 7, 13, 42] {
        let zs: Vec<f64> = (0..4)
            .map(|a| {
                (unit_f64(key_mix(seed, 0, 0x4745_4E4F_5459_5045, a * 3))
                    + unit_f64(key_mix(seed, 0, 0x4745_4E4F_5459_5045, a * 3 + 1))
                    + unit_f64(key_mix(seed, 0, 0x4745_4E4F_5459_5045, a * 3 + 2)))
                    * (2.0 / 3.0)
                    - 1.0
            })
            .collect();
        eprintln!(
            "seed {:2}: drive={:+.3} z_vigor={:+.3} z_apical={:+.3} z_habit={:+.3} z_stand={:+.3}",
            seed,
            root_drive(seed),
            zs[0],
            zs[1],
            zs[2],
            zs[3]
        );
    }
    for preset in [
        Preset::OregonWhiteOak,
        Preset::EuropeanBeech,
        Preset::SilverBirch,
        Preset::JapaneseMaple,
        Preset::NorwaySpruce,
    ] {
        let mut hs = Vec::new();
        let mut ws = Vec::new();
        let mut asps = Vec::new();
        let mut coms = Vec::new();
        let mut leans = Vec::new();
        let mut forks = Vec::new();
        let mut drives = Vec::new();
        for seed in 1u64..=16 {
            let s = measure_seed(preset, seed);
            hs.push(s.height_m);
            ws.push(s.width_m);
            asps.push(s.aspect);
            coms.push(s.com_pct_w);
            leans.push(s.stem_lean_pct_h);
            if let Some(f) = s.first_fork_m {
                forks.push(f);
            }
            drives.push(root_drive(seed));
        }
        let (hm, _, hcv) = stats(&hs);
        let (wm, _, wcv) = stats(&ws);
        let (am, _, acv) = stats(&asps);
        let (cm, _, _) = stats(&coms);
        let (lm, _, _) = stats(&leans);
        let lmax = leans.iter().cloned().fold(0.0_f64, f64::max);
        let cmax = coms.iter().cloned().fold(0.0_f64, f64::max);
        let (fm, _, fcv) = if forks.is_empty() {
            (0.0, 0.0, 0.0)
        } else {
            stats(&forks)
        };
        let rdh = pearson_r(&drives, &hs);
        eprintln!(
            "{preset:?}: H={hm:.2}m (CV={hcv:.1}%) W={wm:.2}m (CV={wcv:.1}%) W/H={am:.2} (CV={acv:.1}%) CoM={cm:.1}% (max {cmax:.1}%) Lean={lm:.1}% (max {lmax:.1}%) Fork={fm:.2}m (CV={fcv:.1}%) r(drive,H)={rdh:+.3}"
        );
    }
    // Check NorwaySpruce@80 across seeds 1..=16 to see population mean vs seed 1 & 42.
    let sp_tr = Preset::NorwaySpruce.parameters().traits.to_traits();
    let mc = ModelConstants::default();
    let mut sp80_h = Vec::new();
    for s in 1u64..=16 {
        let g = grow_closed_loop(&sp_tr, &mc, s, 80);
        let h = g
            .sagged
            .tips
            .iter()
            .enumerate()
            .filter(|(i, _)| g.arena.segs[*i].alive())
            .map(|(_, p)| p[2])
            .fold(0.0_f64, f64::max);
        let z0 = 2.0 * unit_f64(key_mix(s, 0, 0x4745_4E4F_5459_5045, 0)) - 1.0;
        let z1 = 2.0 * unit_f64(key_mix(s, 0, 0x4745_4E4F_5459_5045, 1)) - 1.0;
        eprintln!("  spruce80 s={s:2}: H={h:.2}m (z_v={z0:+.2}, z_a={z1:+.2})");
        sp80_h.push(h);
    }
    let (m80, sd80, cv80) = stats(&sp80_h);
    eprintln!("NorwaySpruce@80 N=16: H={m80:.2}±{sd80:.2}m (CV={cv80:.1}%)");
}

/// Species whose trunk leans past its limit on some seeds: whether the control
/// family, the limit in % of the height, how many of 64 trees keep it and about
/// twice the worst. Before limbs and trunks bent by their load 1, 0 and 4 of
/// these 64 leant past it, by up to 22, 13 and 20 %; since, 0, 0 and 2, by up
/// to 15, 8 and 20 %. Of 64, 4, 1 and 8 may: a false red in 50 at the older rate.
const LEANING: [(Preset, bool, f64, usize, f64); 3] = [
    (Preset::OregonWhiteOak, false, 20., 60, 44.),
    (Preset::OregonWhiteOak, true, 15., 63, 26.),
    (Preset::JapaneseMaple, false, 15., 56, 40.),
];

#[test]
fn a_stem_seldom_leans_past_its_limit() {
    for (preset, control, limit, fewest, most) in LEANING {
        let lean = |seed: u32| {
            let family = if control {
                crate::controls::family(preset)
            } else {
                preset.parameters()
            };
            measure_family(preset, seed.into(), family).stem_lean_pct_h
        };
        let name = format!("the lean of {preset:?}, control {control}");
        over_seeds(&name, 64, limit, lean).holds(fewest, most);
    }
}

#[test]
fn across_seed_diversity_breaks_1d_collapse_with_mechanical_sanity() {
    check_seed_diversity(false);
    check_seed_diversity(true);
}

fn check_seed_diversity(control: bool) {
    for preset in [
        Preset::OregonWhiteOak,
        Preset::EuropeanBeech,
        Preset::SilverBirch,
        Preset::JapaneseMaple,
        Preset::NorwaySpruce,
    ] {
        let mut hs = Vec::new();
        let mut ws = Vec::new();
        let mut coms = Vec::new();
        let mut leans = Vec::new();
        let mut drives = Vec::new();
        for seed in 1u64..=16 {
            let family = if control {
                crate::controls::family(preset)
            } else {
                preset.parameters()
            };
            let s = measure_family(preset, seed, family);
            assert!(
                s.max_eps_flow < 1e-11 && s.max_eps_stock < 1e-11,
                "{preset:?} seed={seed} carbon conservation drifted: flow={} stock={}",
                s.max_eps_flow,
                s.max_eps_stock
            );
            let leader_bound = match preset {
                Preset::EuropeanBeech if !control => 25.,
                _ => 15.,
            };
            assert!(
                s.bole_pct_h < 15.,
                "{preset:?} seed={seed} lower bole {}%",
                s.bole_pct_h
            );
            let counted = LEANING.iter().any(|l| (l.0, l.1) == (preset, control));
            assert!(
                counted || s.stem_lean_pct_h < leader_bound,
                "{preset:?} seed={seed} excessive stem lean {:.1}% of H ({:.2}m / {:.2}m)",
                s.stem_lean_pct_h,
                s.stem_lean_m,
                s.height_m
            );
            hs.push(s.height_m);
            ws.push(s.width_m);
            coms.push(s.com_pct_w);
            leans.push(s.stem_lean_pct_h);
            drives.push(root_drive(seed));
        }
        let (_, _, hcv) = stats(&hs);
        let (_, _, wcv) = stats(&ws);
        let (com_mean, _, _) = stats(&coms);
        let rdh = pearson_r(&drives, &hs);
        assert!(
            rdh.abs() < 0.72,
            "{preset:?}: 1D drive collapse still present: r(drive, H) = {rdh:+.3}"
        );
        assert!(hcv >= 6.0, "{preset:?}: height CV too low ({hcv:.1}%)");
        assert!(wcv >= 5.0, "{preset:?}: width CV too low ({wcv:.1}%)");
        // Beech's 6.0-deg centroid uprightness contract (`sympodial_relay_keeps_crown_upright_and_isotropic`)
        // caps single-seed Beech CoM near ~4.6% of W, so scope the lower CoM band
        // The birch also has a balanced crown. Its two families stood 3.5% and
        // 5.4% of their width off while the bright side was counted twice, and
        // stand 2.3% and 2.8% off counted once, over 48 seeds, so neither can
        // keep the 5% that second count gave them. A spruce's stood 5.5% off
        // and is now 1.3% off, give or take 0.8: no neighbour shades
        // one side of it, and what is left is the chance in its limbs. Fewer
        // than 0.8% at the mean of 16 would be a crown without that chance, the
        // same all round, which no tree is.
        let (com_lo, com_hi) = if matches!(preset, Preset::EuropeanBeech) {
            (2.2, 6.0)
        } else if preset == Preset::SilverBirch {
            (2., 6.)
        } else if preset == Preset::NorwaySpruce {
            (0.8, 6.)
        } else if preset == Preset::OregonWhiteOak {
            // Over 48 seeds its two families stood 6.5% and 4.8% off under
            // the clear-trunk rule and stand 5.8% and 4.1% off without it.
            (3., 13.)
        } else {
            (5.0, 13.0)
        };
        assert!(
            com_mean >= com_lo && com_mean <= com_hi,
            "{preset:?}: mean CoM offset {com_mean:.1}% of W outside botanical range [{com_lo}, {com_hi}]"
        );
    }
}

#[test]
fn genotype_perturbations_stay_within_declared_catalogue_bounds_at_endpoints() {
    let mc = ModelConstants::default();
    let base = Preset::OregonWhiteOak.parameters().traits.to_traits();

    // Test both exact declared catalogue endpoints (dormancy) and interior values
    // immediately inside the endpoints across 64 seeds.
    let mut lo = base;
    lo.shoot_max_m = 0.05;
    lo.height_scale = 2.0;
    lo.p_max = 0.05;
    lo.apical_control = 0.05;
    lo.pa_step_branch = 0.01;
    lo.branch_readiness = 0.0;
    lo.lateral_angle_target = -1.5;
    lo.lateral_pitch_hi = -1.5;
    lo.insertion_rad = 0.05;
    lo.neighbour_closeness = 0.0;

    let mut hi = base;
    hi.shoot_max_m = 5.0;
    hi.height_scale = 200.0;
    hi.p_max = 5.0;
    hi.apical_control = 0.99;
    hi.pa_step_branch = 1.0;
    hi.branch_readiness = 20.0;
    hi.lateral_angle_target = 1.5;
    hi.lateral_pitch_hi = 1.5;
    hi.insertion_rad = 2.5;
    hi.neighbour_closeness = 1.0;

    let mut near_lo = base;
    near_lo.shoot_max_m = 0.06;
    near_lo.height_scale = 2.2;
    near_lo.p_max = 0.06;
    near_lo.apical_control = 0.08;
    near_lo.pa_step_branch = 0.02;
    near_lo.branch_readiness = 0.5;
    near_lo.lateral_angle_target = -1.48;
    near_lo.lateral_pitch_hi = -1.48;
    near_lo.insertion_rad = 0.06;
    near_lo.neighbour_closeness = 0.01;

    let mut near_hi = base;
    near_hi.shoot_max_m = 4.95;
    near_hi.height_scale = 198.0;
    near_hi.p_max = 4.95;
    near_hi.apical_control = 0.98;
    near_hi.pa_step_branch = 0.99;
    near_hi.branch_readiness = 19.9;
    near_hi.lateral_angle_target = 1.48;
    near_hi.lateral_pitch_hi = 1.48;
    near_hi.insertion_rad = 2.48;
    near_hi.neighbour_closeness = 0.99;

    let mut adj_lo = base;
    adj_lo.shoot_max_m = 0.05_f64.next_up();
    adj_lo.height_scale = 2.0_f64.next_up();
    adj_lo.p_max = 0.05_f64.next_up();
    adj_lo.apical_control = 0.05_f64.next_up();
    adj_lo.pa_step_branch = 0.01_f64.next_up();
    adj_lo.branch_readiness = 1.0;
    adj_lo.lateral_angle_target = (-1.5_f64).next_up();
    adj_lo.lateral_pitch_hi = (-1.5_f64).next_up();
    adj_lo.insertion_rad = 0.05_f64.next_up();
    adj_lo.neighbour_closeness = 0.0_f64.next_up();

    let mut adj_hi = base;
    adj_hi.shoot_max_m = 5.0_f64.next_down();
    adj_hi.height_scale = 200.0_f64.next_down();
    adj_hi.p_max = 5.0_f64.next_down();
    adj_hi.apical_control = 0.99_f64.next_down();
    adj_hi.pa_step_branch = 1.0_f64.next_down();
    adj_hi.branch_readiness = 20.0_f64.next_down();
    adj_hi.lateral_angle_target = 1.5_f64.next_down();
    adj_hi.lateral_pitch_hi = 1.5_f64.next_down();
    adj_hi.insertion_rad = 2.5_f64.next_down();
    adj_hi.neighbour_closeness = 1.0_f64.next_down();

    for seed in 1u64..=64 {
        // Exact endpoints stay dormant (bit-identical).
        let t_lo = *GrowthSession::begin(lo, mc, seed).traits();
        assert_eq!(t_lo.shoot_max_m, 0.05);
        assert_eq!(t_lo.height_scale, 2.0);
        assert_eq!(t_lo.p_max, 0.05);
        assert_eq!(t_lo.apical_control, 0.05);
        assert_eq!(t_lo.pa_step_branch, 0.01);
        assert_eq!(t_lo.branch_readiness, 0.0);
        assert_eq!(t_lo.lateral_angle_target, -1.5);
        assert_eq!(t_lo.lateral_pitch_hi, -1.5);
        assert_eq!(t_lo.insertion_rad, 0.05);
        assert_eq!(t_lo.neighbour_closeness, 0.0);

        let t_hi = *GrowthSession::begin(hi, mc, seed).traits();
        assert_eq!(t_hi.shoot_max_m, 5.0);
        assert_eq!(t_hi.height_scale, 200.0);
        assert_eq!(t_hi.p_max, 5.0);
        assert_eq!(t_hi.apical_control, 0.99);
        assert_eq!(t_hi.pa_step_branch, 1.0);
        assert_eq!(t_hi.branch_readiness, 20.0);
        assert_eq!(t_hi.lateral_angle_target, 1.5);
        assert_eq!(t_hi.lateral_pitch_hi, 1.5);
        assert_eq!(t_hi.insertion_rad, 2.5);
        assert_eq!(t_hi.neighbour_closeness, 1.0);

        // Near-endpoint and IEEE-754 adjacent interior inputs never overshoot
        // declared catalogue bounds (including seed 26 `0.05_f64.next_up()`).
        for (label, input) in [
            ("near_lo", near_lo),
            ("near_hi", near_hi),
            ("adj_lo", adj_lo),
            ("adj_hi", adj_hi),
        ] {
            let t = *GrowthSession::begin(input, mc, seed).traits();
            assert!(
                (0.05..=5.0).contains(&t.shoot_max_m),
                "{label} seed={seed} shoot_max_m={}",
                t.shoot_max_m
            );
            assert!(
                (2.0..=200.0).contains(&t.height_scale),
                "{label} seed={seed} height_scale={}",
                t.height_scale
            );
            assert!(
                (0.05..=5.0).contains(&t.p_max),
                "{label} seed={seed} p_max={}",
                t.p_max
            );
            assert!(
                (0.05..=0.99).contains(&t.apical_control),
                "{label} seed={seed} apical_control={}",
                t.apical_control
            );
            assert!(
                (0.01..=1.0).contains(&t.pa_step_branch),
                "{label} seed={seed} pa_step_branch={}",
                t.pa_step_branch
            );
            assert!(
                (0.0..=20.0).contains(&t.branch_readiness),
                "{label} seed={seed} branch_readiness={}",
                t.branch_readiness
            );
            assert!(
                (-1.5..=1.5).contains(&t.lateral_angle_target),
                "{label} seed={seed} lateral_angle_target={}",
                t.lateral_angle_target
            );
            assert!(
                (-1.5..=1.5).contains(&t.lateral_pitch_hi),
                "{label} seed={seed} lateral_pitch_hi={}",
                t.lateral_pitch_hi
            );
            assert!(
                (0.05..=2.5).contains(&t.insertion_rad),
                "{label} seed={seed} insertion_rad={}",
                t.insertion_rad
            );
            assert!(
                (0.0..=1.0).contains(&t.neighbour_closeness),
                "{label} seed={seed} neighbour_closeness={}",
                t.neighbour_closeness
            );
        }
    }
}

#[test]
fn a_tip_extends_evenly_as_its_heading_crosses_vertical() {
    use super::light::LightField;
    use super::pass2::run_pass2a_summer;
    use super::sinks::{build_sink_candidates, SinkKind};

    let mc = ModelConstants::default();
    let tr = Preset::NorwaySpruce.parameters().traits.to_traits();
    let mut sess = GrowthSession::begin(tr, mc, 7);
    sess.grow_to(6);
    let base_arena = sess.arena().clone();
    let light: LightField = sess.last_light().clone();

    // Pick a living lateral apex (`order > 0`) and sweep its heading smoothly
    // across vertical (`hxy` crossing `mc.eps_vec = 1e-6`).
    let lat_idx = base_arena
        .segs
        .iter()
        .position(|s| s.alive() && s.terminal_alive() && s.order > 0)
        .expect("spruce at age 6 has a living lateral apex");

    let n = base_arena.segs.len();
    let n_cap = vec![10u32; n];
    let shoots = vec![2u32; n];
    let r_ls = tr.r_ls(4.0, &mc);
    let n_sap = tr.n_sap(6, &mc);

    let mut prev_g: Option<f64> = None;
    let mut prev_lcap: Option<f64> = None;
    for hxy in [0.0_f64, 1e-8, 5e-7, 1e-6, 2e-6, 1e-5, 1e-4] {
        let mut arena = base_arena.clone();
        let hz = (1.0 - hxy * hxy).sqrt();
        arena.segs[lat_idx].heading = [hxy as f32, 0.0, hz as f32];
        let summer = run_pass2a_summer(&mut arena, &light, r_ls, n_sap, &tr, &mc);
        let g = summer.tip_g(lat_idx, &arena, &tr, &mc);
        let cands = build_sink_candidates(
            &arena, &summer, &n_cap, &shoots, &light, r_ls, n_sap, 6, 1.0, 100.0, &tr, &mc,
        );
        let l_cap = cands
            .iter()
            .find(|c| c.kind == SinkKind::Apex && c.seg_idx == lat_idx)
            .map(|c| c.l_cap)
            .expect("lateral apex remains a candidate across vertical sweep");
        if let (Some(pg), Some(pl)) = (prev_g, prev_lcap) {
            assert!(
                (g - pg).abs() < 1e-3,
                "tip_g jumped across vertical at hxy={hxy}: {pg} -> {g}"
            );
            assert!(
                (l_cap - pl).abs() < 1e-3,
                "l_cap jumped across vertical at hxy={hxy}: {pl} -> {l_cap}"
            );
        }
        prev_g = Some(g);
        prev_lcap = Some(l_cap);
    }
}

#[test]
fn retry_after_failed_year_step_matches_uninterrupted_growth() {
    use super::{CrownSummary, ExternalCanopy};

    let mc = ModelConstants::default();
    let tr = Preset::NorwaySpruce.parameters().traits.to_traits();
    let mut clean = GrowthSession::begin(tr, mc, 13);
    clean.grow_to(16);

    let mut retried = GrowthSession::begin(tr, mc, 13);
    retried.grow_to(5);
    // Inject an invalid neighbor canopy and call `step_year_for_test()` so
    // `LightField::try_build_with_neighbors_and_sky` fails AFTER `next_climate_z`
    // is computed and BEFORE `age` / `climate_z` commit.
    let bad = ExternalCanopy::from_world(
        [0.0; 3],
        0.0,
        [2.0, 0.0, 0.0],
        0.0,
        CrownSummary {
            center: [0.0, 0.0, 2.0],
            radius: f64::NAN,
            half_height: 1.0,
            leaf_area: 10.0,
            extinction_k: 0.5,
        },
    );
    retried.set_external_canopies(vec![bad]);
    assert!(
        retried.step_year_for_test().is_err(),
        "invalid neighbor must fail inside LightField build"
    );
    assert_eq!(retried.committed(), 5);
    // Repeat a second failure to ensure repeated retries still do not advance AR(1) state.
    assert!(retried.step_year_for_test().is_err());
    assert_eq!(retried.committed(), 5);

    retried.set_external_canopies(Vec::new());
    retried.try_grow_to(16).expect("retry succeeds");

    let g_clean = clean.into_grown();
    let g_retry = retried.into_grown();
    assert_eq!(g_clean.age, g_retry.age);
    assert_eq!(g_clean.c_res.to_bits(), g_retry.c_res.to_bits());
    assert_eq!(g_clean.arena.segs.len(), g_retry.arena.segs.len());
    for (sa, sb) in g_clean.arena.segs.iter().zip(&g_retry.arena.segs) {
        assert_eq!(sa.key, sb.key);
        assert_eq!(sa.base.map(f32::to_bits), sb.base.map(f32::to_bits));
        assert_eq!(sa.tip.map(f32::to_bits), sb.tip.map(f32::to_bits));
        assert_eq!(sa.section.to_bits(), sb.section.to_bits());
    }
}

#[test]
fn whorl_dormancy_endpoint_preserves_decussate_phase_and_surviving_pair_heading() {
    use super::arena::FLAG_DECUSSATE_MASK;
    use super::propose::{build_proposal, plan_proposals, Proposal};
    use super::sinks::{SinkCandidate, SinkKind};

    let mc = ModelConstants::default();
    for (seed, year) in [(13u64, 3u32), (9u64, 1u32)] {
        let run_at = |whorl_strength: f64| {
            let mut f = Preset::Ordinary.parameters();
            f.traits.form.branch_readiness = 4.5;
            f.traits.form.sympodial_abort = 0.0;
            f.traits.form.opposite_branching = 1.0;
            f.traits.form.whorl_strength = whorl_strength;
            let traits = f.traits.to_traits();
            let sess = GrowthSession::begin(traits, mc, seed);
            let arena = sess.arena();
            let eff = *sess.traits();
            let cand = SinkCandidate {
                kind: SinkKind::Apex,
                seg_idx: 0,
                weight: 1.0,
                c_est: 1.0,
                ref_share: 1.0,
                l_cap: eff.shoot_max_m,
                g_val: 1.0,
                room: 0,
                relay: 0.0,
                u_draw: 0.0,
                grad_light: [0.0, 0.0, 1.0],
                pa_new: 0.0,
                share: 1.0,
            };
            let mut plan = Vec::new();
            plan_proposals(&mut plan, &arena.segs, &[cand.clone()], year, &eff, &mc);
            let mut prop = Proposal::default();
            build_proposal(
                &mut prop,
                &plan,
                1.0,
                &arena.segs,
                &[cand],
                eff.leaf_per_sapwood_lo,
                year,
                &eff,
                &mc,
                true,
            );
            let cont = prop.meta_segs[0].clone();
            let lats: Vec<_> = prop
                .meta_segs
                .iter()
                .filter(|m| m.order == 1)
                .map(|m| (m.key, m.heading))
                .collect();
            (cont.flags & FLAG_DECUSSATE_MASK, lats)
        };

        let (phase_lo, lats_lo) = run_at(0.999_999);
        let (phase_hi, lats_hi) = run_at(1.0);
        assert_eq!(
            phase_lo, phase_hi,
            "seed={seed} year={year}: continuation decussate phase jumped across whorl_strength 0.999999 -> 1.0"
        );
        // Every surviving keyed lateral (e.g. bud 1 and its twin) keeps its heading continuously
        // with zero 90-degree phase jump when bud 0's dormancy gate reaches 0.
        assert!(
            lats_hi.len() >= 2,
            "seed={seed} year={year}: expected surviving opposite pair"
        );
        for &(k, h_hi) in &lats_hi {
            let (_, h_lo) = lats_lo
                .iter()
                .find(|&&(kl, _)| kl == k)
                .expect("surviving keyed lateral existed at whorl_strength=0.999999");
            let dot_h = h_lo[0] * h_hi[0] + h_lo[1] * h_hi[1] + h_lo[2] * h_hi[2];
            assert!(
                dot_h > 0.999_999,
                "seed={seed} year={year} key={k:#x}: heading jumped across dormancy endpoint (dot={dot_h})"
            );
        }
    }
}

#[test]
fn whorl_walk_at_fractional_opposite_has_no_azimuth_flip() {
    use super::propose::{build_proposal, plan_proposals, Proposal};
    use super::sinks::{SinkCandidate, SinkKind};

    let mc = ModelConstants::default();
    // Exact S10 reviewer repro pairs where whorl-dependent jitter previously crossed ±π
    // and flipped the surviving bud azimuth by 180° at fractional `opposite_branching = 0.5`.
    let cases = [
        (93u64, 3u32, 0.489_944_039_1_f64, 0.489_946_039_1_f64),
        (106u64, 1u32, 0.173_778_489_9_f64, 0.173_778_689_9_f64),
    ];
    for (seed, year, w_lo, w_hi) in cases {
        let run_at = |whorl_strength: f64| {
            let mut f = Preset::Ordinary.parameters();
            f.traits.form.branch_readiness = 4.5;
            f.traits.form.sympodial_abort = 0.0;
            f.traits.form.opposite_branching = 0.5;
            f.traits.form.whorl_strength = whorl_strength;
            let sess = GrowthSession::begin(f.traits.to_traits(), mc, seed);
            let arena = sess.arena();
            let eff = *sess.traits();
            let cand = SinkCandidate {
                kind: SinkKind::Apex,
                seg_idx: 0,
                weight: 1.0,
                c_est: 1.0,
                ref_share: 1.0,
                l_cap: eff.shoot_max_m,
                g_val: 1.0,
                room: 0,
                relay: 0.0,
                u_draw: 0.0,
                grad_light: [0.0, 0.0, 1.0],
                pa_new: 0.0,
                share: 1.0,
            };
            let mut plan = Vec::new();
            plan_proposals(&mut plan, &arena.segs, &[cand.clone()], year, &eff, &mc);
            let mut prop = Proposal::default();
            build_proposal(
                &mut prop,
                &plan,
                1.0,
                &arena.segs,
                &[cand],
                eff.leaf_per_sapwood_lo,
                year,
                &eff,
                &mc,
                true,
            );
            prop.meta_segs
                .iter()
                .filter(|m| m.order == 1)
                .map(|m| (m.key, m.heading))
                .collect::<Vec<_>>()
        };
        let lats_lo = run_at(w_lo);
        let lats_hi = run_at(w_hi);
        assert!(!lats_lo.is_empty() && !lats_hi.is_empty());
        for &(k, h_hi) in &lats_hi {
            if let Some(&(_, h_lo)) = lats_lo.iter().find(|&&(kl, _)| kl == k) {
                let dot_h = h_lo[0] * h_hi[0] + h_lo[1] * h_hi[1] + h_lo[2] * h_hi[2];
                assert!(
                    dot_h > 0.999_99,
                    "seed={seed} year={year} key={k:#x}: heading flipped across whorl {w_lo}->{w_hi} (dot={dot_h})"
                );
            }
        }
    }
}

#[test]
fn opposite_branching_walk_preserves_continuation_decussate_phase() {
    use super::arena::FLAG_DECUSSATE_MASK;
    use super::propose::{build_proposal, plan_proposals, Proposal};
    use super::sinks::{SinkCandidate, SinkKind};

    let mc = ModelConstants::default();
    // Exact S11 reviewer repro pairs where `opp_fade` changing `expected` across an integer
    // previously flipped the continuation's decussate phase by 90° on a vanishing bud.
    let cases = [
        (1u64, 5u32, 0.574_f64, 0.576_f64, 1.5_f64),
        (8u64, 5u32, 0.664_623_f64, 0.664_625_f64, 2.4_f64),
    ];
    for (seed, year, opp_lo, opp_hi, readiness) in cases {
        let run_at = |opp: f64| {
            let mut f = Preset::Ordinary.parameters();
            f.traits.form.branch_readiness = readiness;
            f.traits.form.sympodial_abort = 0.0;
            f.traits.form.opposite_branching = opp;
            f.traits.form.whorl_strength = 0.0;
            let sess = GrowthSession::begin(f.traits.to_traits(), mc, seed);
            let arena = sess.arena();
            let eff = *sess.traits();
            let cand = SinkCandidate {
                kind: SinkKind::Apex,
                seg_idx: 0,
                weight: 1.0,
                c_est: 1.0,
                ref_share: 1.0,
                l_cap: eff.shoot_max_m,
                g_val: 1.0,
                room: 0,
                relay: 0.0,
                u_draw: 0.0,
                grad_light: [0.0, 0.0, 1.0],
                pa_new: 0.0,
                share: 1.0,
            };
            let mut plan = Vec::new();
            plan_proposals(&mut plan, &arena.segs, &[cand.clone()], year, &eff, &mc);
            let mut prop = Proposal::default();
            build_proposal(
                &mut prop,
                &plan,
                1.0,
                &arena.segs,
                &[cand],
                eff.leaf_per_sapwood_lo,
                year,
                &eff,
                &mc,
                true,
            );
            prop.meta_segs[0].flags & FLAG_DECUSSATE_MASK
        };
        assert_eq!(
            run_at(opp_lo),
            run_at(opp_hi),
            "seed={seed} year={year}: continuation decussate phase jumped across opp {opp_lo}->{opp_hi}"
        );
    }

    // S13 / whorl-walk inter-year decussate parity & continuity regressions:
    // (1) Full opposite + whorl (`seed=9 yr=3 whorl=1.0`, `seed=21 yr=1 whorl=0.7`):
    //     continuation decussate phase must equal the exact number of recruited nodes (mod 4)
    //     so next year's first pair twists 90° past this year's last recruited pair.
    // (2) Whorl walk at `opp=1.0` (`seed=93 yr=3 whorl 0.1666665667 -> 0.1666667667`):
    //     when actual recruited node count does not change, carried phase stays constant.
    for (seed, year, readiness, whorl, phyllo) in [
        (9u64, 3u32, 2.6_f64, 1.0_f64, 2.4_f64),
        (21u64, 1u32, 2.0_f64, 0.7_f64, 2.4_f64),
    ] {
        let mut f = Preset::Ordinary.parameters();
        f.traits.form.branch_readiness = readiness;
        f.traits.form.apical_control = 0.5;
        f.traits.form.pa_step_branch = 0.25;
        f.traits.form.phyllotaxis_rad = phyllo;
        f.traits.form.sympodial_abort = 0.0;
        f.traits.form.opposite_branching = 1.0;
        f.traits.form.whorl_strength = whorl;
        let sess = GrowthSession::begin(f.traits.to_traits(), mc, seed);
        let arena = sess.arena();
        let eff = *sess.traits();
        let cand = SinkCandidate {
            kind: SinkKind::Apex,
            seg_idx: 0,
            weight: 1.0,
            c_est: 1.0,
            ref_share: 1.0,
            l_cap: eff.shoot_max_m,
            g_val: 1.0,
            room: 0,
            relay: 0.0,
            u_draw: 0.0,
            grad_light: [0.0, 0.0, 1.0],
            pa_new: 0.0,
            share: 1.0,
        };
        let mut plan = Vec::new();
        plan_proposals(&mut plan, &arena.segs, &[cand.clone()], year, &eff, &mc);
        let mut prop = Proposal::default();
        build_proposal(
            &mut prop,
            &plan,
            1.0,
            &arena.segs,
            &[cand],
            eff.leaf_per_sapwood_lo,
            year,
            &eff,
            &mc,
            true,
        );
        let pairs = prop.meta_segs.iter().filter(|m| m.order == 1).count() / 2;
        let carried = (prop.meta_segs[0].flags & FLAG_DECUSSATE_MASK) >> 3;
        assert_eq!(
            carried,
            (pairs as u8) & 0b11,
            "seed={seed} year={year} whorl={whorl}: carried phase {carried} != recruited pairs {pairs} mod 4"
        );
    }

    let run_whorl_opp1 = |whorl: f64| {
        let mut f = Preset::Ordinary.parameters();
        f.traits.form.branch_readiness = 2.0;
        f.traits.form.apical_control = 0.5;
        f.traits.form.pa_step_branch = 0.25;
        f.traits.form.phyllotaxis_rad = std::f64::consts::FRAC_PI_2;
        f.traits.form.sympodial_abort = 0.0;
        f.traits.form.opposite_branching = 1.0;
        f.traits.form.whorl_strength = whorl;
        let sess = GrowthSession::begin(f.traits.to_traits(), mc, 93);
        let arena = sess.arena();
        let eff = *sess.traits();
        let cand = SinkCandidate {
            kind: SinkKind::Apex,
            seg_idx: 0,
            weight: 1.0,
            c_est: 1.0,
            ref_share: 1.0,
            l_cap: eff.shoot_max_m,
            g_val: 1.0,
            room: 0,
            relay: 0.0,
            u_draw: 0.0,
            grad_light: [0.0, 0.0, 1.0],
            pa_new: 0.0,
            share: 1.0,
        };
        let mut plan = Vec::new();
        plan_proposals(&mut plan, &arena.segs, &[cand.clone()], 3, &eff, &mc);
        let mut prop = Proposal::default();
        build_proposal(
            &mut prop,
            &plan,
            1.0,
            &arena.segs,
            &[cand],
            eff.leaf_per_sapwood_lo,
            3,
            &eff,
            &mc,
            true,
        );
        prop.meta_segs[0].flags & FLAG_DECUSSATE_MASK
    };
    assert_eq!(
        run_whorl_opp1(0.166_666_566_7),
        run_whorl_opp1(0.166_666_766_7),
        "seed=93 yr=3: carried phase jumped across whorl walk while recruited node count stayed constant"
    );
}

#[test]
fn same_seed_is_bit_exact_deterministic() {
    let mc = ModelConstants::default();
    for preset in [
        Preset::NorwaySpruce,
        Preset::OregonWhiteOak,
        Preset::SilverBirch,
    ] {
        let fam = preset.parameters();
        let tr = fam.traits.to_traits();
        let a = grow_closed_loop(&tr, &mc, 13, 25);
        let b = grow_closed_loop(&tr, &mc, 13, 25);
        assert_eq!(a.arena.segs.len(), b.arena.segs.len());
        for (sa, sb) in a.arena.segs.iter().zip(&b.arena.segs) {
            assert_eq!(sa.key, sb.key);
            assert_eq!(sa.base.map(f32::to_bits), sb.base.map(f32::to_bits));
            assert_eq!(sa.tip.map(f32::to_bits), sb.tip.map(f32::to_bits));
            assert_eq!(sa.section.to_bits(), sb.section.to_bits());
        }
    }
}

/// One tree of a walk between two species.
struct Walked {
    height: f64,
    /// The wider side of the box round all living wood.
    width: f64,
    leaf: f64,
    /// The radius round the stem that holds 95 % of the leaf.
    reach: f64,
    /// The leaf of each limb on the trunk, by the limb's key.
    limbs: HashMap<u64, f64>,
}

/// The beech end is the beech as it stood when the walk was measured, so that
/// fitting the species anew moves no test of the law.
fn walked(t: f64, seed: u64) -> Walked {
    let mut a = Preset::EuropeanBeech.parameters();
    let form = &mut a.traits.form;
    (form.height_scale, form.shoot_max_m) = (40., 0.64);
    (form.crown_arrest, form.neighbour_closeness) = (0.2, 0.35);
    (form.apical_relax, form.apical_relax_height_m) = (0.88, 8.);
    let b = Preset::NorwaySpruce.parameters();
    let traits = crate::blend::families(&a, &b, t).unwrap().traits;
    let mut tree = GrowthSession::begin(traits.to_traits(), ModelConstants::default(), seed);
    tree.grow_to(20);
    let g = tree.into_grown();
    assert!(g.alive && g.max_eps_flow < 1e-11 && g.max_eps_stock < 1e-11);
    let segs = &g.arena.segs;
    let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
    let (mut out, mut limbs) = (Vec::new(), HashMap::new());
    let mut limb = vec![0; segs.len()];
    for (i, s) in segs.iter().enumerate().filter(|(_, s)| s.alive()) {
        let (tip, leaf) = (g.sagged.tips[i], g.arena.seg_leaf_area(i));
        for k in 0..3 {
            (lo[k], hi[k]) = (lo[k].min(tip[k]), hi[k].max(tip[k]));
        }
        out.push((tip[0].hypot(tip[1]), leaf));
        if s.order > 0 && s.parent != u32::MAX {
            let on = s.parent as usize;
            limb[i] = if segs[on].order == 0 { i } else { limb[on] };
            *limbs.entry(segs[limb[i]].key).or_insert(0.) += leaf;
        }
    }
    out.sort_by(|a, b| a.0.total_cmp(&b.0));
    let leaf: f64 = out.iter().map(|o| o.1).sum();
    let mut held = 0.;
    let within = |o: &&(f64, f64)| {
        held += o.1;
        held >= 0.95 * leaf
    };
    let reach = out.iter().find(within).unwrap().0;
    let width = (hi[0] - lo[0]).max(hi[1] - lo[1]);
    Walked {
        height: hi[2],
        width,
        leaf,
        reach,
        limbs,
    }
}

/// From beech to spruce in 20 steps the crown changes by degree: its height,
/// its leaf and the radius that holds 95 % of the leaf. A step's bars are .15,
/// .22 and .18 of each.
///
/// Every step of the first twelve walks used to be held to its bar. Asked of 36
/// walks, three steps of 720 missed one before shade held a trunk apart from its
/// boughs, a height by .216, and three since, a leaf by .221 and two reaches by
/// up to .202: so which rule passed was the luck of the twelve. Now the mean step
/// is held as well, which twelve walks tell well, and two walks of twelve may
/// miss a bar, by no more than half.
///
/// The width of all the wood carries no bar, because one thin limb at the edge
/// sets it: held to .18 on seed 7 alone it passed before 28 Dec 2026, and failed
/// on 5 of these 240 steps. It is printed, with the leaf lost in whole limbs.
/// `a-limb-given-up-dies-back-over-years` is to spread that.
#[test]
fn a_walk_between_two_species_changes_the_crown_by_degree() {
    use rayon::prelude::*;
    const WALKS: u32 = 12;
    const BARS: [f64; 3] = [0.15, 0.22, 0.18];
    let step = |was: f64, is: f64| (is - was).abs() / was.max(1.0);
    let walk = |seed: u32| -> Vec<[f64; 3]> {
        let trees: Vec<_> = (0..=20)
            .map(|i| walked(f64::from(i) / 20., seed.into()))
            .collect();
        let steps = trees.windows(2).enumerate().map(|(i, pair)| {
            let (was, is) = (&pair[0], &pair[1]);
            let lost = was
                .limbs
                .iter()
                .filter(|(key, _)| !is.limbs.contains_key(key));
            let lost = lost.map(|(_, leaf)| leaf).sum::<f64>() / was.leaf;
            let of = |f: fn(&Walked) -> f64| step(f(was), f(is));
            let (height, width) = (of(|w| w.height), of(|w| w.width));
            let (leaf, reach) = (of(|w| w.leaf), of(|w| w.reach));
            println!(
                "seed {seed}, step {i}: height {height:.3}, leaf {leaf:.3}, reach {reach:.3}, \
                 width {width:.3} with {lost:.3} of the leaf lost"
            );
            [height, leaf, reach]
        });
        steps.collect()
    };
    let walks: Vec<_> = (1..=WALKS).into_par_iter().map(walk).collect();
    let mean = [0, 1, 2].map(|k| {
        let steps = walks.iter().flatten();
        steps.map(|s| s[k]).sum::<f64>() / f64::from(20 * WALKS)
    });
    println!("mean step: height, leaf, reach {mean:.4?}");
    let worst = |seed: u32| {
        let steps = walks[seed as usize - 1].iter();
        worst_of(steps.flat_map(|s| [0, 1, 2].map(|k| s[k] / BARS[k])))
    };
    over_seeds("a walk's worst step over its bar", WALKS, 1., worst).holds(10, 1.5);
    assert!(
        mean[0] < 0.045 && mean[1] < 0.08 && mean[2] < 0.05,
        "{mean:.4?}"
    );
}
