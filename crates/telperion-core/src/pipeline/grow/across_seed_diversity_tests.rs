//! Across-seed botanical diversity, fixed-seed walk continuity, determinism,
//! and mechanical sanity tests (`across-seed-botanical-diversity`).

use super::engine::{grow_closed_loop, GrowthSession};
use super::rng::{key_mix, unit_f64};
use super::traits::ModelConstants;
use crate::presets::Preset;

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
    stem_lean_pct_h: f64,
    first_fork_m: Option<f64>,
    max_eps_flow: f64,
    max_eps_stock: f64,
}

fn measure_seed(preset: Preset, seed: u64) -> SeedSample {
    let fam = preset.parameters();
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
        if s.order == 0 {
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
    SeedSample {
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
            "seed {:2}: drive={:+.3} z_vigor={:+.3} z_apical={:+.3} z_habit={:+.3} z_clear={:+.3}",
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

#[test]
fn across_seed_diversity_breaks_1d_collapse_with_mechanical_sanity() {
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
            let s = measure_seed(preset, seed);
            assert!(
                s.max_eps_flow < 1e-11 && s.max_eps_stock < 1e-11,
                "{preset:?} seed={seed} carbon conservation drifted: flow={} stock={}",
                s.max_eps_flow,
                s.max_eps_stock
            );
            assert!(
                s.stem_lean_pct_h < 18.0,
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
        // caps single-seed Beech CoM near ~4.5% of W, so allow mean >= 2.2% on wide crowns
        // (nearly 2x the 1.2% baseline) while bounding max asymmetry cleanly below 15%.
        assert!(
            com_mean >= 2.2 && com_mean <= 15.0,
            "{preset:?}: mean CoM offset {com_mean:.1}% of W outside botanical range"
        );
    }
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

#[test]
fn fixed_seed_trait_walk_stays_continuous_without_pops() {
    let a = Preset::EuropeanBeech.parameters();
    let b = Preset::NorwaySpruce.parameters();
    let mc = ModelConstants::default();
    let mut prev_h: Option<f64> = None;
    let mut prev_w: Option<f64> = None;
    for step in 0..=20 {
        let t = f64::from(step) / 20.0;
        let fam = crate::blend::families(&a, &b, t).unwrap();
        let mut sess = GrowthSession::begin(fam.traits.to_traits(), mc, 7);
        sess.grow_to(20);
        let g = sess.into_grown();
        assert!(g.alive && g.max_eps_flow < 1e-11 && g.max_eps_stock < 1e-11);
        let h = g
            .sagged
            .tips
            .iter()
            .enumerate()
            .filter(|(i, _)| g.arena.segs[*i].alive())
            .map(|(_, p)| p[2])
            .fold(0.0_f64, f64::max);
        let (mut x0, mut x1, mut y0, mut y1) = (
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::INFINITY,
            f64::NEG_INFINITY,
        );
        for (i, p) in g.sagged.tips.iter().enumerate() {
            if g.arena.segs[i].alive() {
                x0 = x0.min(p[0]);
                x1 = x1.max(p[0]);
                y0 = y0.min(p[1]);
                y1 = y1.max(p[1]);
            }
        }
        let w = (x1 - x0).max(y1 - y0);
        if let (Some(ph), Some(pw)) = (prev_h, prev_w) {
            let dh = (h - ph).abs() / ph.max(1.0);
            let dw = (w - pw).abs() / pw.max(1.0);
            assert!(
                dh < 0.15 && dw < 0.18,
                "walk step {step} (t={t:.2}) popped: H {ph:.2}->{h:.2} ({dh:.2}), W {pw:.2}->{w:.2} ({dw:.2})"
            );
        }
        prev_h = Some(h);
        prev_w = Some(w);
    }
}
