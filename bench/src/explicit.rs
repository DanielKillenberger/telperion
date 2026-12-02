//! Stage 2 `ExplicitFine` control mode and 12-seed oak equivalence runner (`fn-379`).
//! Places every fine shoot at its deterministic keyed 3D sample point (`shoot_frac * fine_shoot_len_m`,
//! default `0.5` leaf-centroid midpoint matching `Carried`'s bearer midpoint convention, plus `1.0`
//! distal-tip sensitivity check) for light deposition, summer assimilation, and per-shoot break-even
//! turnover using the exact same `Traits`, `ModelConstants`, `LightField`, mechanics, and solver.

use crate::arena::{Arena, Segment};
use crate::grow::grow_with_mode;
use crate::light::LightField;
use crate::metrics::{measure, median, TreeMetrics, SEEDS_12};
use crate::read_peak_rss_mib;
use crate::rng::{add, any_perp, cross, key_mix, rodrigues, scale, unit_f64, unit_or, V3};
use crate::traits::{ModelConstants, Traits};

const TAG_FINE_SLOT: u64 = 0x4649_4E45;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FineMode {
    Carried,
    /// Per-shoot explicit spatial control at `0.5 * fine_shoot_len_m` (leaf-centroid midpoint).
    ExplicitFine,
    /// Sensitivity control at `1.0 * fine_shoot_len_m` (distal shoot tip).
    ExplicitFineTip,
}

impl FineMode {
    #[inline]
    pub fn shoot_frac(self) -> f64 {
        match self {
            FineMode::Carried => 0.0,
            FineMode::ExplicitFine => 0.5,
            FineMode::ExplicitFineTip => 1.0,
        }
    }
}

/// Deterministic 3D sample point and hydraulic path length for one explicit fine shoot.
pub fn fine_shoot_sample_point(
    s: &Segment,
    birth_year: u16,
    slot: u32,
    shoot_frac: f64,
    traits: &Traits,
    mc: &ModelConstants,
) -> (V3, f64) {
    let k = key_mix(
        s.key,
        u64::from(birth_year),
        TAG_FINE_SLOT ^ mc.fine_slot_salt,
        u64::from(slot),
    );
    let u_al = unit_f64(k);
    let base = s.base_v3();
    let tip = s.tip_v3();
    let attach = [
        base[0] + u_al * (tip[0] - base[0]),
        base[1] + u_al * (tip[1] - base[1]),
        base[2] + u_al * (tip[2] - base[2]),
    ];
    let h = s.heading_v3();
    let sd = s.side_v3();
    let bn = unit_or(cross(h, sd), any_perp(h));
    let phi = unit_f64(key_mix(k, 1, 2, 3)) * 2.0 * std::f64::consts::PI;
    let radial = add(scale(sd, phi.cos()), scale(bn, phi.sin()));
    let rot_ax = unit_or(cross(h, radial), bn);
    let dir = unit_or(rodrigues(h, rot_ax, traits.insertion_at(s.pa)), radial);
    let d_shoot = shoot_frac * traits.fine_shoot_len_m;
    let sample_pos = add(attach, scale(dir, d_shoot));
    let path_len = (s.path_len - s.length).max(0.0) + u_al * s.length + d_shoot;
    (sample_pos, path_len)
}

/// Pass 1 light deposit collection for `Carried` (bearer midpoint) or `ExplicitFine` (per-shoot point).
pub fn collect_light_deposits(
    arena: &Arena,
    traits: &Traits,
    mc: &ModelConstants,
    mode: FineMode,
    deposits: &mut Vec<(V3, f64)>,
) -> f64 {
    deposits.clear();
    let is_main = if traits.rosette_leaf_cap > 0.0 {
        crate::arena::mark_main_stem(&arena.segs)
    } else {
        Vec::new()
    };
    let mut h_tree = 0.0f64;
    for (i, s) in arena.segs.iter().enumerate() {
        if !s.alive() {
            continue;
        }
        h_tree = h_tree.max(f64::from(s.tip[2]).max(0.0));
        match mode {
            FineMode::Carried => {
                let a = arena.seg_leaf_area(i);
                if a > 0.0 {
                    let diam_m = 2.0 * (s.section / std::f64::consts::PI).sqrt();
                    let is_stem_apex = s.terminal_alive() && !is_main.is_empty() && is_main[i];
                    let mut ros_share = traits.rosette_share(s.length, diam_m, is_stem_apex, mc);
                    if traits.rosette_leaf_cap > 0.0 && ros_share <= 0.0 {
                        let caul_cap_a = traits.cauline_frac.clamp(0.0, 1.0)
                            * mc.spray_pack
                            * (s.length / traits.fine_shoot_len_m)
                            * (-diam_m / mc.d_bark_m).exp()
                            * traits.fine_shoot_leaf_m2;
                        let a_ex = (a - caul_cap_a).clamp(0.0, traits.rosette_leaf_cap);
                        if a_ex > 0.0 {
                            ros_share = (a_ex / a).clamp(0.0, 1.0);
                        }
                    }
                    if ros_share <= 0.0 {
                        deposits.push((s.midpoint_v3(), a));
                    } else {
                        let a_caul = a * (1.0 - ros_share);
                        if a_caul > 0.0 {
                            deposits.push((s.midpoint_v3(), a_caul));
                        }
                        let a_ros = a * ros_share;
                        let r_ros = (a_ros / (std::f64::consts::PI * 3.0)).sqrt().min(3.6);
                        let tip = s.tip_v3();
                        const N_ROS: usize = 24;
                        let da = a_ros / (N_ROS as f64);
                        for k in 0..N_ROS {
                            let f = (k as f64 + 0.5) / (N_ROS as f64);
                            let r = r_ros * (0.45 + 0.55 * f.sqrt());
                            let phi = (k as f64) * traits.phyllotaxis_rad;
                            let dz = r_ros * (0.55 * (1.0 - f) - 0.15 * f);
                            deposits.push(([tip[0] + r * phi.cos(), tip[1] + r * phi.sin(), tip[2] + dz], da));
                        }
                    }
                }
            }
            FineMode::ExplicitFine | FineMode::ExplicitFineTip => {
                let frac = mode.shoot_frac();
                for &c in arena.seg_cohorts(i) {
                    if c.leaf_area <= 0.0 || c.shoot_count == 0 {
                        continue;
                    }
                    let per_shoot = c.leaf_area / f64::from(c.shoot_count);
                    for slot in 0..c.shoot_count {
                        let (p_s, _) =
                            fine_shoot_sample_point(s, c.birth_year, slot, frac, traits, mc);
                        deposits.push((p_s, per_shoot));
                    }
                }
            }
        }
    }
    h_tree
}

/// Pass 2a explicit per-shoot summer gross assimilation for bearer `i`.
/// Returns `(seg_gross_c, effective_p_per_m2)` sampling light at each shoot's keyed point.
pub fn explicit_seg_gross(
    arena: &Arena,
    seg_idx: usize,
    light: &LightField,
    shoot_frac: f64,
    traits: &Traits,
    mc: &ModelConstants,
    fallback_p_mid: f64,
) -> (f64, f64) {
    let s = &arena.segs[seg_idx];
    let mut gross = 0.0f64;
    let mut area = 0.0f64;
    for &c in arena.seg_cohorts(seg_idx) {
        if c.leaf_area <= 0.0 || c.shoot_count == 0 {
            continue;
        }
        let per_shoot = c.leaf_area / f64::from(c.shoot_count);
        for slot in 0..c.shoot_count {
            let (p_s, path_s) =
                fine_shoot_sample_point(s, c.birth_year, slot, shoot_frac, traits, mc);
            let l_slot = light.sample(p_s);
            let p_slot = traits.gross_per_m2(l_slot, p_s[2], path_s, mc);
            gross += per_shoot * p_slot;
            area += per_shoot;
        }
    }
    if area > 0.0 {
        (gross, gross / area)
    } else {
        (0.0, fallback_p_mid)
    }
}

/// Pass 2b explicit per-shoot break-even replacement count for bearer `i`.
/// Evaluates each shedding shoot slot at its keyed 3D sample point against `c_be_mid`.
#[allow(clippy::too_many_arguments)]
pub fn explicit_seg_rep_want(
    arena: &Arena,
    seg_idx: usize,
    light: &LightField,
    c_be_mid: f64,
    year: u32,
    room_p2: u32,
    shoot_frac: f64,
    traits: &Traits,
    mc: &ModelConstants,
) -> u32 {
    if room_p2 == 0 {
        return 0;
    }
    let s = &arena.segs[seg_idx];
    let mut want_f = 0.0f64;
    for &c in arena.seg_cohorts(seg_idx) {
        if c.shoot_count == 0 || c.orig_leaf_area <= 0.0 {
            continue;
        }
        let age_c = f64::from(year.saturating_sub(u32::from(c.birth_year)));
        let surv = (traits.leaf_years - age_c).clamp(0.0, 1.0);
        let new_a = c.orig_leaf_area * surv;
        let da = (c.leaf_area - new_a).max(0.0);
        if da <= 0.0 {
            continue;
        }
        let shed_frac = (da / (f64::from(c.shoot_count) * traits.fine_shoot_leaf_m2)).min(1.0);
        let mut pos_slots = 0u32;
        for slot in 0..c.shoot_count {
            let (p_s, path_s) =
                fine_shoot_sample_point(s, c.birth_year, slot, shoot_frac, traits, mc);
            let l_slot = light.sample(p_s);
            let p_slot = traits.gross_per_m2(l_slot, p_s[2], path_s, mc);
            if p_slot > c_be_mid {
                pos_slots += 1;
            }
        }
        want_f += f64::from(pos_slots) * shed_frac;
    }
    crate::traits::round_half_up_u32(want_f).min(room_p2)
}

fn run_mode_suite(
    traits: &Traits,
    mc: &ModelConstants,
    age: u32,
    mode: FineMode,
) -> Vec<TreeMetrics> {
    SEEDS_12
        .iter()
        .map(|&seed| measure(&grow_with_mode(traits, mc, seed, age, mode), seed))
        .collect()
}

fn summarize_vec(label: &str, rows: &[TreeMetrics]) -> (f64, f64, f64, f64) {
    let mut ms: Vec<f64> = rows.iter().map(|r| r.total_ms).collect();
    let mut lgt: Vec<f64> = rows.iter().map(|r| r.light_ms).collect();
    let mut arn: Vec<f64> = rows.iter().map(|r| r.arena_ms).collect();
    let mut h: Vec<f64> = rows.iter().map(|r| r.height_m).collect();
    let mut sp: Vec<f64> = rows.iter().map(|r| r.spread_m).collect();
    let mut dbh: Vec<f64> = rows.iter().map(|r| r.dbh_cm).collect();
    let mut lf: Vec<f64> = rows.iter().map(|r| r.leaf_area_m2).collect();
    let mut lai: Vec<f64> = rows.iter().map(|r| r.crown_lai).collect();
    let mut segs: Vec<f64> = rows.iter().map(|r| r.seg_count as f64).collect();
    let max_eps = rows
        .iter()
        .map(|r| r.max_eps_flow.max(r.max_eps_stock))
        .fold(0.0f64, f64::max);
    let collapsed = rows.iter().filter(|r| r.collapsed).count();
    let (mh, mdbh, msp, mlf) = (
        median(&mut h),
        median(&mut dbh),
        median(&mut sp),
        median(&mut lf),
    );
    println!(
        "| {label:<18} | {:3} | {:7.1} | {:6.1} | {:7.1} | {:6.0} | {:5.2} | {:5.2} | {:6.2} | {:7.1} | {:4.2} | {collapsed}/12 | {:8.1e} |",
        rows[0].age,
        median(&mut ms),
        median(&mut lgt),
        median(&mut arn),
        median(&mut segs),
        mh,
        msp,
        mdbh,
        mlf,
        median(&mut lai),
        max_eps
    );
    (mh, mdbh, msp, mlf)
}

fn paired_diffs(a: &[TreeMetrics], b: &[TreeMetrics]) -> ([f64; 4], [f64; 4]) {
    let mut sh = Vec::new();
    let mut sd = Vec::new();
    let mut ss = Vec::new();
    let mut sl = Vec::new();
    for (x, y) in a.iter().zip(b.iter()) {
        sh.push((y.height_m - x.height_m) / x.height_m.max(1e-6) * 100.0);
        sd.push((y.dbh_cm - x.dbh_cm) / x.dbh_cm.max(1e-6) * 100.0);
        ss.push((y.spread_m - x.spread_m) / x.spread_m.max(1e-6) * 100.0);
        sl.push((y.leaf_area_m2 - x.leaf_area_m2) / x.leaf_area_m2.max(1e-6) * 100.0);
    }
    let mut ah: Vec<f64> = sh.iter().map(|v| v.abs()).collect();
    let mut ad: Vec<f64> = sd.iter().map(|v| v.abs()).collect();
    let mut as_: Vec<f64> = ss.iter().map(|v| v.abs()).collect();
    let mut al: Vec<f64> = sl.iter().map(|v| v.abs()).collect();
    (
        [median(&mut sh), median(&mut sd), median(&mut ss), median(&mut sl)],
        [median(&mut ah), median(&mut ad), median(&mut as_), median(&mut al)],
    )
}

/// Run the Stage 2 12-seed oak `Carried` vs `ExplicitFine` equivalence control at ages 40 and 120.
pub fn run_stage2_control(oak: &Traits, mc: &ModelConstants) {
    println!("=== Stage 2 Control: Carried vs ExplicitFine (12 oak seeds, ages 40 & 120) ===");
    println!("| Mode               | Age |  Tot ms | Lgt ms |  Arn ms |   Segs | H (m) |  Sprd | DBH cm | Leaf m2 |  LAI | Clps |   MaxEps |");
    println!("|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|");
    let mc_salt1 = ModelConstants {
        fine_slot_salt: 1,
        ..*mc
    };
    let mut abs40 = [0.0f64; 4];
    let mut abs120 = [0.0f64; 4];
    for age in [40u32, 120] {
        let c0 = run_mode_suite(oak, mc, age, FineMode::Carried);
        let c1 = run_mode_suite(oak, &mc_salt1, age, FineMode::Carried);
        let ex = run_mode_suite(oak, mc, age, FineMode::ExplicitFine);
        let ex_tip = run_mode_suite(oak, mc, age, FineMode::ExplicitFineTip);
        let m_c0 = summarize_vec("Carried (salt 0)", &c0);
        let _ = summarize_vec("Carried (salt 1)", &c1);
        let m_ex = summarize_vec("ExplicitFine (mid)", &ex);
        let m_tip = summarize_vec("ExplicitFine (tip)", &ex_tip);
        let (_, null_abs) = paired_diffs(&c0, &c1);
        let (ex_sgn, ex_abs) = paired_diffs(&c0, &ex);
        let (tip_sgn, tip_abs) = paired_diffs(&c0, &ex_tip);
        let med_shift = [
            (m_ex.0 - m_c0.0) / m_c0.0.max(1e-6) * 100.0,
            (m_ex.1 - m_c0.1) / m_c0.1.max(1e-6) * 100.0,
            (m_ex.2 - m_c0.2) / m_c0.2.max(1e-6) * 100.0,
            (m_ex.3 - m_c0.3) / m_c0.3.max(1e-6) * 100.0,
        ];
        let tip_med_shift = [
            (m_tip.0 - m_c0.0) / m_c0.0.max(1e-6) * 100.0,
            (m_tip.1 - m_c0.1) / m_c0.1.max(1e-6) * 100.0,
            (m_tip.2 - m_c0.2) / m_c0.2.max(1e-6) * 100.0,
            (m_tip.3 - m_c0.3) / m_c0.3.max(1e-6) * 100.0,
        ];
        println!(
            "Age {age} null_noise_abs:   H={:.2}%, DBH={:.2}%, Sprd={:.2}%, Leaf={:.2}%",
            null_abs[0], null_abs[1], null_abs[2], null_abs[3]
        );
        println!(
            "Age {age} med_shift (mid):  H={:+.2}%, DBH={:+.2}%, Sprd={:+.2}%, Leaf={:+.2}%",
            med_shift[0], med_shift[1], med_shift[2], med_shift[3]
        );
        println!(
            "Age {age} paired_sgn (mid): H={:+.2}%, DBH={:+.2}%, Sprd={:+.2}%, Leaf={:+.2}%",
            ex_sgn[0], ex_sgn[1], ex_sgn[2], ex_sgn[3]
        );
        println!(
            "Age {age} paired_abs (mid): H={:.2}%, DBH={:.2}%, Sprd={:.2}%, Leaf={:.2}%",
            ex_abs[0], ex_abs[1], ex_abs[2], ex_abs[3]
        );
        println!(
            "Age {age} med_shift (tip):  H={:+.2}%, DBH={:+.2}%, Sprd={:+.2}%, Leaf={:+.2}%",
            tip_med_shift[0], tip_med_shift[1], tip_med_shift[2], tip_med_shift[3]
        );
        println!(
            "Age {age} paired_sgn (tip): H={:+.2}%, DBH={:+.2}%, Sprd={:+.2}%, Leaf={:+.2}%",
            tip_sgn[0], tip_sgn[1], tip_sgn[2], tip_sgn[3]
        );
        println!(
            "Age {age} paired_abs (tip): H={:.2}%, DBH={:.2}%, Sprd={:.2}%, Leaf={:.2}%",
            tip_abs[0], tip_abs[1], tip_abs[2], tip_abs[3]
        );
        let bars = [
            5.0_f64.max(2.0 * null_abs[0]),
            5.0_f64.max(2.0 * null_abs[1]),
            5.0_f64.max(2.0 * null_abs[2]),
            5.0_f64.max(2.0 * null_abs[3]),
        ];
        println!(
            "Age {age} paired_bar:       H<={:.2}%, DBH<={:.2}%, Sprd<={:.2}%, Leaf<={:.2}%",
            bars[0], bars[1], bars[2], bars[3]
        );
        if age == 40 {
            abs40 = ex_abs;
        } else {
            abs120 = ex_abs;
        }
    }
    println!(
        "Drift ratio 120/40 (only checked where drift_120 > 5%): H={:.2}x, DBH={:.2}x, Sprd={:.2}x, Leaf={:.2}x",
        abs120[0] / abs40[0].max(1e-6),
        abs120[1] / abs40[1].max(1e-6),
        abs120[2] / abs40[2].max(1e-6),
        abs120[3] / abs40[3].max(1e-6),
    );
    println!("Stage 2 control peak RSS: {:.1} MiB", read_peak_rss_mib());
}
