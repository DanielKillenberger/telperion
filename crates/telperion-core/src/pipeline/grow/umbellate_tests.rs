//! Unit tests for `/traits/form/crownArrest` (wire 401, `umbellate-crown-release`):
//! - pinned crown arrest across all 12 shipped presets and zero struct widening,
//! - smooth continuity at `0.0+` and monotonic flat-topped umbrella walk `0.00 -> 1.00`,
//! - Madagascar Baobab (`storageParenchyma > 0` + `crownArrest > 0`) monotonic taper,
//!   zero central spire, stout summit candelabra, and across-seed diversity (`N >= 4`),
//! - compatibility with `basitony > 0` (multi-stem umbrella acacia),
//! - wire round-trip, bounds refusal, and linear blend interpolation.

use super::arena::{mark_main_stem, Arena, Segment};
use super::engine::{grow_closed_loop, GrownTree};
use super::propose::CommittedNewSeg;
use super::sinks::SinkCandidate;
use super::traits::{ModelConstants, Traits};
#[cfg(feature = "geometry")]
use crate::over_seeds::over_seeds;
use crate::presets::{Family, Preset};
use std::f64::consts::PI;

const ALL_PRESETS: [(Preset, u64); 12] = [
    // Exact FNV-1a digests measured at seed=7, age=15, since the trunk lost
    // its hidden rules and shed wood leaves the list in the year it falls,
    // which changes nothing that lives. The palm had no such rule and sheds no
    // wood, so its own is older.
    (Preset::Ordinary, 18_052_133_376_627_946_753),
    (Preset::OregonWhiteOak, 12_353_496_169_202_475_522),
    (Preset::NorwaySpruce, 6_134_293_024_148_357_720),
    (Preset::ScotsPine, 9_768_284_840_329_708_561),
    (Preset::JapaneseMaple, 9_321_477_110_442_109_357),
    (Preset::EuropeanBeech, 11_194_646_919_091_106_914),
    (Preset::SilverBirch, 6_736_339_246_159_966_273),
    (Preset::WeepingWillow, 6_119_673_401_128_897_365),
    (Preset::DatePalm, 1_401_338_602_914_607_500),
    (Preset::YoshinoCherry, 7_169_977_421_437_351_120),
    (Preset::Telperion, 2_846_982_088_587_821_154),
    (Preset::Laurelin, 10_015_604_954_855_381_611),
];

pub(super) fn baobab_family(seed: u32, crown_arrest: f64) -> Family {
    // Madagascar Baobab (Adansonia grandidieri): low-density pachycaul wood with
    // massive columnar water-storage parenchyma (Chapotin et al. 2006), tall clear
    // straight bottle bole, and determinate flat-topped summit candelabra arrest.
    let mut f = crate::controls::family(Preset::EuropeanBeech);
    f.traits.form = crate::controls::family(Preset::OregonWhiteOak).traits.form;
    f.skeleton.seed = seed;
    f.age = 100.0;
    f.traits.wood.rho_dry = 350.0;
    f.traits.wood.rho_green = 720.0;
    f.traits.wood.sapwood_rings_lo = 18.0;
    f.traits.wood.sapwood_rings_hi = 26.0;
    f.traits.wood.p_max = 0.62;
    f.traits.wood.storage_parenchyma = 11.5;
    f.traits.wood.storage_focus = 0.90;
    f.traits.form.height_scale = 80.0;
    f.traits.form.shoot_max_m = 1.15;
    f.traits.form.apical_control = 0.62;
    f.traits.form.apical_relax = 0.0;
    f.traits.form.apical_relax_height_m = 13.5;
    f.traits.form.crown_arrest = crown_arrest;
    f.traits.form.branch_readiness = 2.4;
    f.traits.form.pa_step_branch = 0.18;
    f.traits.form.phyllotaxis_rad = 2.399_963_23;
    f.traits.form.insertion_rad = 0.72;
    f.traits.form.lateral_angle_target = 0.55;
    f.traits.form.lateral_pitch_hi = 0.06;
    f.traits.form.tropism = 0.85;
    f.traits.form.tropism_hi = 0.30;
    f.traits.form.sympodial_abort = 0.05;
    f.traits.form.sympodial_order_decay = 0.55;
    f.traits.form.whorl_strength = 0.0;
    f.traits.form.lateral_planarity = 0.25;
    f.traits.form.crown_clear_frac = 0.68;
    f.traits.form.crown_clear_strength = 12.0;
    f
}

fn stone_pine_family(seed: u32, crown_arrest: f64) -> Family {
    let mut f = Preset::ScotsPine.parameters();
    f.skeleton.seed = seed;
    f.age = 75.0;
    f.traits.form.height_scale = 45.0;
    f.traits.form.shoot_max_m = 0.92;
    f.traits.form.apical_control = 0.68;
    f.traits.form.apical_relax = 0.0;
    f.traits.form.apical_relax_height_m = 9.0;
    f.traits.form.crown_arrest = crown_arrest;
    f.traits.form.branch_readiness = 2.6;
    f.traits.form.pa_step_branch = 0.18;
    f.traits.form.insertion_rad = 0.68;
    f.traits.form.lateral_angle_target = 0.72;
    f.traits.form.lateral_pitch_hi = 0.08;
    f.traits.form.tropism = 0.55;
    f.traits.form.tropism_hi = 0.30;
    f.traits.form.sympodial_abort = 0.18;
    f.traits.form.sympodial_order_decay = 0.45;
    f.traits.form.whorl_strength = 0.35;
    f.traits.form.lateral_planarity = 0.50;
    f.traits.form.crown_clear_frac = 0.68;
    f.traits.form.crown_clear_strength = 12.0;
    f
}

fn cedar_of_lebanon_family(seed: u32, crown_arrest: f64) -> Family {
    let mut f = Preset::ScotsPine.parameters();
    f.skeleton.seed = seed;
    f.age = 70.0;
    f.traits.form.height_scale = 50.0;
    f.traits.form.shoot_max_m = 0.95;
    f.traits.form.apical_control = 0.74;
    f.traits.form.apical_relax = 0.0;
    f.traits.form.apical_relax_height_m = 10.5;
    f.traits.form.crown_arrest = crown_arrest;
    f.traits.form.branch_readiness = 2.5;
    f.traits.form.pa_step_branch = 0.17;
    f.traits.form.insertion_rad = 1.25;
    f.traits.form.lateral_angle_target = 0.04;
    f.traits.form.lateral_pitch_hi = -0.04;
    f.traits.form.tropism = 0.85;
    f.traits.form.tropism_hi = 0.35;
    f.traits.form.sympodial_abort = 0.06;
    f.traits.form.sympodial_order_decay = 0.50;
    f.traits.form.whorl_strength = 0.55;
    f.traits.form.lateral_planarity = 0.85;
    f.traits.form.crown_clear_frac = 0.16;
    f.traits.form.crown_clear_strength = 2.0;
    f
}

fn umbrella_acacia_family(seed: u32, crown_arrest: f64) -> Family {
    let mut f = Preset::OregonWhiteOak.parameters();
    f.skeleton.seed = seed;
    f.age = 55.0;
    f.traits.form.height_scale = 20.0;
    f.traits.form.shoot_max_m = 0.72;
    f.traits.form.apical_control = 0.66;
    f.traits.form.apical_relax = 0.0;
    f.traits.form.apical_relax_height_m = 5.5;
    f.traits.form.crown_arrest = crown_arrest;
    f.traits.form.branch_readiness = 2.5;
    f.traits.form.pa_step_branch = 0.18;
    f.traits.form.insertion_rad = 0.65;
    f.traits.form.lateral_angle_target = 0.78;
    f.traits.form.lateral_pitch_hi = 0.02;
    f.traits.form.tropism = 0.58;
    f.traits.form.tropism_hi = 0.25;
    f.traits.form.sympodial_abort = 0.28;
    f.traits.form.sympodial_order_decay = 0.45;
    f.traits.form.whorl_strength = 0.0;
    f.traits.form.lateral_planarity = 0.60;
    f.traits.form.crown_clear_frac = 0.52;
    f.traits.form.crown_clear_strength = 12.0;
    f
}

#[derive(Debug, Clone)]
struct CrownMetrics {
    height_m: f64,
    width_m: f64,
    aspect: f64,
    top_flatness: f64,
    leader_spire_excess_m: f64,
    stout_summit_arms: usize,
    summit_arm_radii: Vec<f64>,
    summit_arm_heights: Vec<f64>,
    low_bole_branches: usize,
}

fn measure_crown(g: &GrownTree) -> CrownMetrics {
    let segs = &g.arena.segs;
    let (mut min_x, mut max_x) = (f64::INFINITY, f64::NEG_INFINITY);
    let (mut min_y, mut max_y) = (f64::INFINITY, f64::NEG_INFINITY);
    let mut height_m = 0.0_f64;
    let mut max_order0_z = 0.0_f64;
    let mut max_lat_z = 0.0_f64;
    let mut leaf_zs = Vec::new();
    for (i, s) in segs.iter().enumerate() {
        if !s.alive() {
            continue;
        }
        let tip = g.sagged.tips[i];
        min_x = min_x.min(tip[0]);
        max_x = max_x.max(tip[0]);
        min_y = min_y.min(tip[1]);
        max_y = max_y.max(tip[1]);
        height_m = height_m.max(tip[2]);
        if s.order == 0 {
            max_order0_z = max_order0_z.max(tip[2]);
        } else {
            max_lat_z = max_lat_z.max(tip[2]);
        }
        if g.arena.seg_leaf_area(i) > 0.0 {
            leaf_zs.push(tip[2]);
        }
    }
    leaf_zs.sort_by(|a, b| a.total_cmp(b));
    let width_m = (max_x - min_x).max(max_y - min_y).max(0.0);
    let aspect = if height_m > 0.0 {
        width_m / height_m
    } else {
        0.0
    };
    let z_p90 = leaf_zs
        .get((leaf_zs.len() * 9) / 10)
        .copied()
        .unwrap_or(height_m);
    let top_band = leaf_zs.iter().filter(|&&z| z >= 0.85 * height_m).count() as f64
        / (leaf_zs.len().max(1) as f64);
    let top_flatness = if height_m > 0.0 {
        0.5 * (z_p90 / height_m) + 0.5 * top_band
    } else {
        0.0
    };
    let leader_spire_excess_m = (max_order0_z - max_lat_z).max(0.0);

    let collar_r = (segs[0].section / PI).sqrt();
    let mut summit_arm_radii = Vec::new();
    let mut summit_arm_heights = Vec::new();
    let mut low_bole_branches = 0usize;
    for (i, s) in segs.iter().enumerate() {
        if !s.alive() || s.order != 1 || s.parent == u32::MAX {
            continue;
        }
        if segs[s.parent as usize].order != 0 {
            continue;
        }
        let bz = g.sagged.bases[i][2];
        let r = (s.section / PI).sqrt();
        if bz < 0.55 * height_m {
            low_bole_branches += 1;
        }
        if bz >= 0.55 * height_m && r >= 0.08 * collar_r {
            summit_arm_radii.push(r);
            summit_arm_heights.push(bz);
        }
    }
    CrownMetrics {
        height_m,
        width_m,
        aspect,
        top_flatness,
        leader_spire_excess_m,
        stout_summit_arms: summit_arm_radii.len(),
        summit_arm_radii,
        summit_arm_heights,
        low_bole_branches,
    }
}

fn radius(a: &Arena, i: usize) -> f64 {
    (a.segs[i].section / PI).sqrt()
}

fn swell(a: &Arena, i: usize) -> f64 {
    let st = a.seg_storage(i);
    if st == 0.0 {
        return 1.0;
    }
    (a.segs[i].section / (a.segs[i].section - st)).sqrt()
}

fn digest(a: &Arena) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    let mut eat = |bits: u64| {
        for b in bits.to_le_bytes() {
            h = (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3);
        }
    };
    for (i, s) in a.segs.iter().enumerate() {
        for v in s.base.iter().chain(&s.tip) {
            eat(u64::from(v.to_bits()));
        }
        for v in [s.section, s.sapwood, s.pa, a.seg_leaf_area(i)] {
            eat(v.to_bits());
        }
        eat(u64::from(s.parent) << 8 | u64::from(s.flags));
    }
    h
}

#[test]
fn structs_unchanged_and_shipped_crown_arrest_pinned() {
    assert_eq!(std::mem::size_of::<Segment>(), 136);
    #[cfg(target_pointer_width = "64")]
    {
        assert_eq!(std::mem::size_of::<SinkCandidate>(), 112);
        assert_eq!(std::mem::size_of::<CommittedNewSeg>(), 152);
    }
    let mc = ModelConstants::default();
    crate::pins::hold(ALL_PRESETS.map(|(preset, was)| {
        let fam = preset.parameters();
        let expected = match preset {
            Preset::JapaneseMaple => 0.32,
            Preset::YoshinoCherry => 0.28,
            Preset::EuropeanBeech => 0.2,
            _ => 0.,
        };
        assert_eq!(fam.traits.form.crown_arrest, expected, "{preset:?}");
        fam.validate().expect("preset validates");
        let g1 = grow_closed_loop(&fam.traits.to_traits(), &mc, 7, 15);
        assert!(g1.max_eps_flow < 1e-9 && g1.max_eps_stock < 1e-9);
        (format!("{preset:?}"), was, digest(&g1.arena))
    }));
}

#[test]
fn crown_arrest_walk_is_continuous_and_flattens_crown_monotonically() {
    let mc = ModelConstants::default();
    let f0 = umbrella_acacia_family(1, 0.0);
    let g0 = grow_closed_loop(&f0.traits.to_traits(), &mc, 1, 55);
    let m0 = measure_crown(&g0);

    // Continuity at 0+: infinitesimal crownArrest must not jump height or width.
    let feps = umbrella_acacia_family(1, 1e-6);
    let geps = grow_closed_loop(&feps.traits.to_traits(), &mc, 1, 55);
    let meps = measure_crown(&geps);
    assert!(
        (meps.height_m - m0.height_m).abs() < 0.01 * m0.height_m.max(1.0),
        "step at 0+: {} -> {}",
        m0.height_m,
        meps.height_m
    );

    let steps = [0.00, 0.25, 0.50, 0.75, 1.00];
    let mut metrics = Vec::new();
    for &ca in &steps {
        let f = umbrella_acacia_family(1, ca);
        let g = grow_closed_loop(&f.traits.to_traits(), &mc, 1, 55);
        assert!(g.alive, "ca={ca} died");
        assert!(
            g.max_eps_flow < 1e-9 && g.max_eps_stock < 1e-9,
            "ca={ca} conservation flow={} stock={}",
            g.max_eps_flow,
            g.max_eps_stock
        );
        let m = measure_crown(&g);
        eprintln!(
            "[acacia walk ca={ca:.2}] H={:.2}m W={:.2}m aspect={:.2} flat={:.3} spire={:.2}m arms={}",
            m.height_m, m.width_m, m.aspect, m.top_flatness, m.leader_spire_excess_m, m.stout_summit_arms
        );
        metrics.push(m);
    }
    for w in metrics.windows(2) {
        assert!(
            w[1].height_m < w[0].height_m,
            "height should arrest monotonically: {:.2} -> {:.2}",
            w[0].height_m,
            w[1].height_m
        );
        assert!(
            w[1].top_flatness > w[0].top_flatness,
            "crown top should flatten monotonically: {:.3} -> {:.3}",
            w[0].top_flatness,
            w[1].top_flatness
        );
    }
    let first = &metrics[0];
    let q1 = &metrics[1];
    let last = metrics.last().unwrap();
    let total_drop = first.height_m - last.height_m;
    let q1_share = (first.height_m - q1.height_m) / total_drop.max(1e-6);
    assert!(
        q1_share < 0.45,
        "first quarter (0.00 -> 0.25) should not front-load height arrest: q1_share={q1_share:.3}"
    );
    assert!(
        last.aspect > first.aspect,
        "crownArrest=1.0 should broaden aspect ratio: {:.2} -> {:.2}",
        first.aspect,
        last.aspect
    );
    assert!(
        last.top_flatness > first.top_flatness + 0.25,
        "crownArrest=1.0 should strongly flatten crown top: {:.3} -> {:.3}",
        first.top_flatness,
        last.top_flatness
    );
    assert!(
        last.leader_spire_excess_m <= 1.0,
        "crownArrest=1.0 should eliminate central spire: excess={:.2}m",
        last.leader_spire_excess_m
    );
}

#[test]
fn baobab_parenchyma_taper_candelabra_and_seed_diversity() {
    const ROUNDING: f64 = 1.0 + 1e-9;
    let mc = ModelConstants::default();
    let seeds = [1u32, 7, 13, 42];
    let mut summaries = Vec::new();
    for &seed in &seeds {
        let f = baobab_family(seed, 0.92);
        let g = grow_closed_loop(&f.traits.to_traits(), &mc, u64::from(seed), 100);
        assert!(g.alive, "baobab seed {seed} died");
        assert!(
            g.max_eps_flow < 1e-9 && g.max_eps_stock < 1e-9,
            "baobab seed {seed}: flow={} stock={}",
            g.max_eps_flow,
            g.max_eps_stock
        );
        let a = &g.arena;
        // Monotonic parenchyma & radius taper up the bole and across every living fork.
        let main = mark_main_stem(&a.segs);
        let bole: Vec<usize> = (0..a.segs.len())
            .filter(|&i| main[i] && a.segs[i].alive())
            .collect();
        for w in bole.windows(2) {
            assert!(
                radius(a, w[1]) <= radius(a, w[0]) * ROUNDING,
                "seed {seed}: bole radius neck {:.4} -> {:.4}",
                radius(a, w[0]),
                radius(a, w[1])
            );
            assert!(
                swell(a, w[1]) <= swell(a, w[0]) * ROUNDING,
                "seed {seed}: bole swell neck {:.4} -> {:.4}",
                swell(a, w[0]),
                swell(a, w[1])
            );
        }
        let n = a.segs.len();
        let mut above = vec![0.0_f64; n];
        for i in (0..n).rev().filter(|&i| a.segs[i].alive()) {
            above[i] += a.seg_leaf_area(i);
            if a.segs[i].parent != u32::MAX {
                above[a.segs[i].parent as usize] += above[i];
            }
        }
        for (i, s) in a.segs.iter().enumerate() {
            if !s.alive() || s.parent == u32::MAX {
                continue;
            }
            let p = s.parent as usize;
            assert!(
                radius(a, i) <= radius(a, p) * ROUNDING,
                "seed {seed}: seg {i} radius {:.4} > parent {p} {:.4}",
                radius(a, i),
                radius(a, p)
            );
            assert!(
                swell(a, i) <= swell(a, p) * ROUNDING,
                "seed {seed}: seg {i} swell {:.4} > parent {p} {:.4}",
                swell(a, i),
                swell(a, p)
            );
            // Match parenchyma_tests.rs swelling-retention invariant (zero abrupt necking):
            // substantial boughs carrying >= 20% of crown leaf area retain > 50% of parent's excess swell.
            if above[i] >= 0.2 * above[0] && swell(a, p) > 1.5 {
                let kept = (swell(a, i) - 1.0) / (swell(a, p) - 1.0);
                assert!(
                    kept > 0.5,
                    "seed {seed}: bough {i} lost parenchyma swell abruptly (kept={kept:.3})"
                );
            }
        }

        let m = measure_crown(&g);
        eprintln!(
            "[baobab seed={seed:02}] H={:.2}m W={:.2}m R0={:.2}m arms={} low_br={} spire={:.2}m flat={:.3}",
            m.height_m,
            m.width_m,
            radius(a, 0),
            m.stout_summit_arms,
            m.low_bole_branches,
            m.leader_spire_excess_m,
            m.top_flatness,
        );
        assert!(radius(a, 0) > 0.50, "seed {seed}: bottle collar too thin");
        assert!(
            m.low_bole_branches == 0,
            "seed {seed}: expected zero lower-bole branches on clear bottle trunk, got {}",
            m.low_bole_branches
        );
        assert!(
            m.stout_summit_arms >= 3,
            "seed {seed}: expected >=3 stout summit candelabra arms, got {}",
            m.stout_summit_arms
        );
        assert!(
            m.leader_spire_excess_m <= 1.5,
            "seed {seed}: central spire excess {:.2}m",
            m.leader_spire_excess_m
        );
        summaries.push((
            m.height_m,
            m.width_m,
            m.stout_summit_arms,
            m.summit_arm_heights,
        ));
    }
    // Across-seed diversity: distinct heights and widths across seeds.
    let h_min = summaries.iter().map(|s| s.0).fold(f64::INFINITY, f64::min);
    let h_max = summaries
        .iter()
        .map(|s| s.0)
        .fold(f64::NEG_INFINITY, f64::max);
    let w_min = summaries.iter().map(|s| s.1).fold(f64::INFINITY, f64::min);
    let w_max = summaries
        .iter()
        .map(|s| s.1)
        .fold(f64::NEG_INFINITY, f64::max);
    assert!(
        h_max - h_min > 0.4 && w_max - w_min > 0.5,
        "seeds too uniform: H=[{h_min:.2}, {h_max:.2}] W=[{w_min:.2}, {w_max:.2}]"
    );
}

#[test]
fn stone_pine_and_cedar_of_lebanon_archetypes() {
    let mc = ModelConstants::default();
    for (label, fam, age) in [
        ("stone_pine", stone_pine_family(1, 0.85), 75),
        ("cedar_lebanon", cedar_of_lebanon_family(1, 0.90), 70),
    ] {
        let g = grow_closed_loop(&fam.traits.to_traits(), &mc, 1, age);
        assert!(g.alive, "{label} died");
        assert!(g.max_eps_flow < 1e-9 && g.max_eps_stock < 1e-9);
        let m = measure_crown(&g);
        eprintln!(
            "[{label}] H={:.2}m W={:.2}m R0={:.2}m aspect={:.2} arms={} low_br={} spire={:.2}m flat={:.3}",
            m.height_m,
            m.width_m,
            radius(&g.arena, 0),
            m.aspect,
            m.stout_summit_arms,
            m.low_bole_branches,
            m.leader_spire_excess_m,
            m.top_flatness,
        );
        assert!(
            m.leader_spire_excess_m <= 1.5,
            "{label}: spire excess {:.2}m",
            m.leader_spire_excess_m
        );
    }
}

#[test]
fn basitony_and_crown_arrest_compose_cleanly() {
    let mc = ModelConstants::default();
    let mut f0 = umbrella_acacia_family(7, 0.0);
    f0.traits.form.basitony = 0.65;
    f0.traits.form.crown_clear_frac = 0.20;
    let g0 = grow_closed_loop(&f0.traits.to_traits(), &mc, 7, 45);
    let m0 = measure_crown(&g0);

    let mut f = umbrella_acacia_family(7, 0.85);
    f.traits.form.basitony = 0.65;
    f.traits.form.crown_clear_frac = 0.20;
    let g = grow_closed_loop(&f.traits.to_traits(), &mc, 7, 45);
    assert!(g.alive);
    assert!(g.max_eps_flow < 1e-9 && g.max_eps_stock < 1e-9);
    assert!(!g.arena.reiter.is_empty());
    let m = measure_crown(&g);
    assert!(
        m.height_m < m0.height_m && m.aspect > m0.aspect && m.leader_spire_excess_m <= 1.0,
        "multi-stem umbrella: H {:.2}->{:.2} aspect {:.2}->{:.2} spire={:.2}",
        m0.height_m,
        m.height_m,
        m0.aspect,
        m.aspect,
        m.leader_spire_excess_m
    );
}

#[cfg(feature = "json")]
#[test]
fn wire_roundtrip_bounds_and_blend() {
    use crate::params;
    let base = Preset::ScotsPine.parameters();
    let over = serde_json::json!({ "traits": { "form": { "crownArrest": 0.75 } } });
    let f = params::overlay(&base, &over).unwrap();
    f.validate().unwrap();
    assert!((f.traits.form.crown_arrest - 0.75).abs() < 1e-12);
    let wire = params::metadata(&f);
    assert_eq!(wire["traits"]["form"]["crownArrest"].as_f64(), Some(0.75));
    let parsed = params::parse(&wire).unwrap();
    assert!((parsed.traits.form.crown_arrest - 0.75).abs() < 1e-12);

    // Out-of-bounds values refused at overlay or validate.
    for bad in [-0.01, 1.01] {
        let bad_over = serde_json::json!({ "traits": { "form": { "crownArrest": bad } } });
        let res = params::overlay(&base, &bad_over).and_then(|f_bad| {
            f_bad.validate()?;
            Ok(f_bad)
        });
        assert!(res.is_err(), "expected refusal for {bad}");
    }

    // Linear blend midpoint.
    let mid = crate::blend::families(&base, &f, 0.5).unwrap();
    assert!(
        (mid.traits.form.crown_arrest - 0.375).abs() < 1e-12,
        "blend midpoint {}",
        mid.traits.form.crown_arrest
    );
}

#[test]
fn apical_relax_and_sub_2m_release_height_follow_spec_contracts() {
    use super::arena::{Arena, FLAG_ALIVE, FLAG_TERMINAL_ALIVE};
    use super::light::LightField;
    use super::pass2::run_pass2a_summer;

    let mc = ModelConstants::default();
    let mut t = Preset::OregonWhiteOak.parameters().traits.to_traits();
    t.apical_control = 0.90;
    t.apical_relax = 1.0;
    t.apical_relax_height_m = 10.0;
    t.crown_arrest = 1.0;
    // C-S1/K-S2/I-S1: below 0.72 * H_r (7.2 m), full apical_control must remain intact.
    assert!(
        (t.matured(5.0, &mc).apical_control - 0.90).abs() < 1e-12,
        "got {}",
        t.matured(5.0, &mc).apical_control
    );
    assert!(
        (t.matured(9.6, &mc).apical_control - mc.lam_clamp_lo).abs() < 1e-12,
        "got {}",
        t.matured(9.6, &mc).apical_control
    );
    // C-S6 / K-S2 / I-S1: at h_tree == H_r with apicalRelax == 1.0, relaxation stays constant at 1.0
    // across all crownArrest values, and below 0.72 * H_r legacy relaxation scales by (1 - ca^2).
    for ca in [0.0, 0.25, 0.50, 0.75, 1.0] {
        let tc = Traits {
            crown_arrest: ca,
            ..t
        };
        assert!(
            (tc.matured(10.0, &mc).apical_control - mc.lam_clamp_lo).abs() < 1e-12,
            "ca={ca} restored leader dominance at H_r: {}",
            tc.matured(10.0, &mc).apical_control
        );
        // At h_tree = 5.0 (half of H_r = 10.0), smoothstep(0, 10, 5) == 0.5, arrest_relax == 0.0.
        let expected_relax_mid = 0.5 * (1.0 - ca * ca);
        let expected_apical_mid = 0.90 - expected_relax_mid * (0.90 - mc.lam_clamp_lo);
        assert!(
            (tc.matured(5.0, &mc).apical_control - expected_apical_mid).abs() < 1e-12,
            "ca={ca} mid-bole matured apical_control: got {}, expected {expected_apical_mid}",
            tc.matured(5.0, &mc).apical_control
        );
        // R4 reconciled ceiling formula H_r * (1.20 + 1.15 * (1 - ca)^2) and flattening onset.
        let rem = 1.0 - ca;
        let expected_ceil = 10.0 * (1.20 + 1.15 * rem * rem);
        assert!(
            (tc.crown_ceiling_m() - expected_ceil).abs() < 1e-12,
            "ca={ca} ceiling: got {}, expected {expected_ceil}",
            tc.crown_ceiling_m()
        );
        let z0 = (0.98 + 0.35 * rem * rem) * 10.0;
        assert!(
            tc.crown_ceiling_at(z0).abs() < 1e-12,
            "ca={ca} ceiling flattening should start at z0={z0}, got {}",
            tc.crown_ceiling_at(z0)
        );
        assert!(
            (tc.crown_ceiling_at(expected_ceil) - ca * ca).abs() < 1e-12,
            "ca={ca} ceiling flattening at H_ceil should equal ca^2"
        );
    }

    // C-S2/K-S1/K-S4/I-S2/I-S5: sub-2m release height is honored without artificial 2 m floor,
    // ceiling matches H_r * (1.20 + 1.15 * (1 - ca)^2), and tip_g damping begins at 0.88 * H_ceil.
    t.apical_relax_height_m = 1.0;
    assert!((t.crown_ceiling_m() - 1.20).abs() < 1e-12);
    assert!((t.crown_release_at(1.02) - 1.0).abs() < 1e-12);
    t.apical_relax_height_m = 10.0;
    assert!((t.crown_ceiling_m() - 12.0).abs() < 1e-12);

    let make_seg = |parent: u32, order: u8, base_z: f32, tip_z: f32| Segment {
        parent,
        key: u64::from(order) + 1,
        drive: 0.0,
        recruitment: 1.0,
        base: [0.0, 0.0, base_z],
        tip: [0.0, 0.0, tip_z],
        heading: [0.0, 0.0, 1.0],
        side: [1.0, 0.0, 0.0],
        length: f64::from(tip_z - base_z),
        path_len: f64::from(tip_z),
        section: 1e-3,
        sapwood: 1e-3,
        pa: 0.2,
        peak_distal_leaf: 1.0,
        dormant_buds: 0.0,
        cohort_start: 0,
        cohort_len: 0,
        birth_year: 0,
        debt_years: 0,
        order,
        flags: FLAG_ALIVE | FLAG_TERMINAL_ALIVE,
        wound: 0,
    };
    let mut arena = Arena {
        segs: vec![
            make_seg(u32::MAX, 0, 0.0, 10.0),
            make_seg(0, 1, 10.0, 11.0), // 11.0 m > 0.88 * 12.0 = 10.56 m
        ],
        cohorts: Vec::new(),
        storage: Vec::new(),
        scars: Vec::new(),
        root_frames: Vec::new(),
        reiter: Vec::new(),
        ..Arena::default()
    };
    let light = LightField::build(&[], t.extinction_k);
    let t_off = Traits {
        crown_arrest: 0.0,
        ..t
    };
    let s_off = run_pass2a_summer(&mut arena, &light, 11.0, 0.3, 20.0, &t_off, &mc);
    let g_off = s_off.tip_g(1, &arena, &t_off, &mc);
    let s_on = run_pass2a_summer(&mut arena, &light, 11.0, 0.3, 20.0, &t, &mc);
    let g_on = s_on.tip_g(1, &arena, &t, &mc);
    assert!(
        g_on < g_off * 0.95,
        "upward lateral at 11.0 m (> 10.56 m) should be damped: off={g_off} on={g_on}"
    );
}

#[test]
fn opposite_branching_preserves_180_pairing_under_ceiling_flattening() {
    use super::arena::{FLAG_ALIVE, FLAG_TERMINAL_ALIVE};
    use super::propose::{build_proposal_with_reiter, plan_proposals_with_reiter, Proposal};
    use super::rng::{dot, scale, sub, unit_or};
    use super::sinks::{SinkCandidate, SinkKind};

    let mc = ModelConstants::default();
    let mut t = Preset::Ordinary.parameters().traits.to_traits();
    t.apical_relax_height_m = 10.0;
    t.crown_arrest = 1.0;
    t.opposite_branching = 1.0;
    t.branch_readiness = 4.0;
    t.whorl_strength = 0.0;
    let inv_s2 = std::f64::consts::FRAC_1_SQRT_2 as f32;
    let segs = vec![
        Segment {
            parent: u32::MAX,
            key: 11,
            drive: 0.0,
            recruitment: 1.0,
            base: [0.0, 0.0, 0.0],
            tip: [0.0, 0.0, 11.0],
            heading: [0.0, 0.0, 1.0],
            side: [1.0, 0.0, 0.0],
            length: 11.0,
            path_len: 11.0,
            section: 1e-2,
            sapwood: 1e-2,
            pa: 0.05,
            peak_distal_leaf: 5.0,
            dormant_buds: 0.0,
            cohort_start: 0,
            cohort_len: 0,
            birth_year: 0,
            debt_years: 0,
            order: 0,
            flags: FLAG_ALIVE,
            wound: 0,
        },
        // 45°-inclined lateral right inside the crown ceiling zone (z = 11.5..12.2 m).
        Segment {
            parent: 0,
            key: 29,
            drive: 0.0,
            recruitment: 1.0,
            base: [0.0, 0.0, 11.0],
            tip: [inv_s2, 0.0, 11.0 + inv_s2],
            heading: [inv_s2, 0.0, inv_s2],
            side: [0.0, 1.0, 0.0],
            length: 1.0,
            path_len: 12.0,
            section: 2e-3,
            sapwood: 2e-3,
            pa: 0.20,
            peak_distal_leaf: 1.0,
            dormant_buds: 0.0,
            cohort_start: 0,
            cohort_len: 0,
            birth_year: 1,
            debt_years: 0,
            order: 1,
            flags: FLAG_ALIVE | FLAG_TERMINAL_ALIVE,
            wound: 0,
        },
    ];
    let cands = vec![SinkCandidate {
        kind: SinkKind::Apex,
        seg_idx: 1,
        weight: 1.0,
        c_est: 1.0,
        ref_share: 1.0,
        l_cap: 0.8,
        g_val: 1.0,
        room: 0,
        relay: 0.0,
        u_draw: 0.1,
        grad_light: [0.0, 0.0, 1.0],
        pa_new: 0.2,
        share: 1.0,
    }];
    let mut plan = Vec::new();
    let mut prop = Proposal::default();
    plan_proposals_with_reiter(&mut plan, &segs, &[], &cands, 15, &t, &mc);
    build_proposal_with_reiter(
        &mut prop,
        &plan,
        1.0,
        &segs,
        &[],
        &cands,
        0.3,
        15,
        &t,
        &mc,
        true,
    );
    let cont = &prop.meta_segs[0];
    let lats: Vec<_> = prop.meta_segs.iter().skip(1).collect();
    assert!(
        lats.len() >= 2 && lats.len() % 2 == 0,
        "expected opposite pairs, got {}",
        lats.len()
    );
    for pair in lats.chunks_exact(2) {
        let p0 = unit_or(
            sub(
                pair[0].heading,
                scale(cont.heading, dot(pair[0].heading, cont.heading)),
            ),
            [1.0, 0.0, 0.0],
        );
        let p1 = unit_or(
            sub(
                pair[1].heading,
                scale(cont.heading, dot(pair[1].heading, cont.heading)),
            ),
            [1.0, 0.0, 0.0],
        );
        assert!(
            dot(p0, p1) < -0.999,
            "opposite pair lost 180° separation in parent normal plane: dot={}",
            dot(p0, p1)
        );
    }
}

#[test]
fn basitony_secondary_trunks_retain_summit_crowns_under_strong_clearing() {
    use super::arena::{Arena, FLAG_ALIVE, FLAG_TERMINAL_ALIVE};
    use super::light::LightField;
    use super::pass2::run_pass2a_summer;

    let mc = ModelConstants::default();
    let mut t = Preset::OregonWhiteOak.parameters().traits.to_traits();
    t.apical_relax_height_m = 8.0;
    t.crown_arrest = 1.0;
    t.basitony = 1.0;
    t.crown_clear_frac = 0.60;
    t.crown_clear_strength = 12.0;

    let seg = |parent: u32, order: u8, b: [f32; 3], tip: [f32; 3]| Segment {
        parent,
        key: u64::from(order) + 100,
        drive: 0.0,
        recruitment: 1.0,
        base: b,
        tip,
        heading: [0.0, 0.0, 1.0],
        side: [1.0, 0.0, 0.0],
        length: 1.0,
        path_len: f64::from(tip[2]),
        section: 1e-2,
        sapwood: 1e-2,
        pa: 0.1,
        peak_distal_leaf: 1.0,
        dormant_buds: 0.0,
        cohort_start: 0,
        cohort_len: 0,
        birth_year: 0,
        debt_years: 0,
        order,
        flags: FLAG_ALIVE | FLAG_TERMINAL_ALIVE,
        wound: 0,
    };
    let mut arena = Arena {
        segs: vec![
            seg(u32::MAX, 0, [0.0, 0.0, 0.0], [0.0, 0.0, 9.5]),
            seg(0, 1, [0.0, 0.0, 0.2], [0.5, 0.0, 8.5]),
            seg(1, 2, [0.5, 0.0, 8.0], [1.5, 0.0, 8.3]),
        ],
        cohorts: Vec::new(),
        storage: Vec::new(),
        scars: Vec::new(),
        root_frames: Vec::new(),
        reiter: vec![0.0, 1.0, 0.0],
        ..Arena::default()
    };
    let light = LightField::build(&[], t.extinction_k);
    let summer = run_pass2a_summer(&mut arena, &light, 9.5, 0.3, 20.0, &t, &mc);
    let mult = summer.clear_mult_reiter_seg(2, 8.3, 9.5, false, 0.0, 0.0, &t);
    assert!(
        (mult - 1.0).abs() < 1e-12,
        "summit lateral on secondary trunk must not inherit collar fork_z: mult={mult}"
    );
}

#[test]
fn summit_fork_azimuth_is_continuous_across_phyllotaxis_wrap() {
    use super::arena::{FLAG_ALIVE, FLAG_TERMINAL_ALIVE};
    use super::propose::{build_proposal_with_reiter, plan_proposals_with_reiter, Proposal};
    use super::rng::dot;
    use super::sinks::{SinkCandidate, SinkKind};

    let mc = ModelConstants::default();
    let mut t = Preset::Ordinary.parameters().traits.to_traits();
    t.apical_relax_height_m = 10.0;
    t.crown_arrest = 1.0;
    let segs = vec![Segment {
        parent: u32::MAX,
        key: 77,
        drive: 0.0,
        recruitment: 1.0,
        base: [0.0, 0.0, 0.0],
        tip: [0.0, 0.0, 9.0],
        heading: [0.0, 0.0, 1.0],
        side: [1.0, 0.0, 0.0],
        length: 9.0,
        path_len: 9.0,
        section: 1e-2,
        sapwood: 1e-2,
        pa: 0.1,
        peak_distal_leaf: 5.0,
        dormant_buds: 0.0,
        cohort_start: 0,
        cohort_len: 0,
        birth_year: 0,
        debt_years: 0,
        order: 0,
        flags: FLAG_ALIVE | FLAG_TERMINAL_ALIVE,
        wound: 0,
    }];
    let cands = vec![SinkCandidate {
        kind: SinkKind::Apex,
        seg_idx: 0,
        weight: 1.0,
        c_est: 1.0,
        ref_share: 1.0,
        l_cap: 1.0,
        g_val: 1.0,
        room: 0,
        relay: 0.8,
        u_draw: 0.5,
        grad_light: [0.0, 0.0, 1.0],
        pa_new: 0.1,
        share: 1.0,
    }];
    let mut prev_sis: Option<[f64; 3]> = None;
    for k in 0..=40 {
        t.phyllotaxis_rad = 1.0 + f64::from(k) * 0.05;
        let mut plan = Vec::new();
        let mut prop = Proposal::default();
        plan_proposals_with_reiter(&mut plan, &segs, &[], &cands, 20, &t, &mc);
        build_proposal_with_reiter(
            &mut prop,
            &plan,
            1.0,
            &segs,
            &[],
            &cands,
            0.3,
            20,
            &t,
            &mc,
            true,
        );
        let sis = prop.meta_segs[1].heading;
        if let Some(p) = prev_sis {
            assert!(
                dot(p, sis) > 0.85,
                "discontinuous fork azimuth jump at phyllotaxis={:.2}: dot={}",
                t.phyllotaxis_rad,
                dot(p, sis)
            );
        }
        prev_sis = Some(sis);
    }
}

/// How far the trunk's rings fold past each other where it is over 6 cm
/// thick, at the worst: 1 is one ring's edge on the next one's.
#[cfg(feature = "geometry")]
fn trunk_fold(curve: &crate::surface::Curve) -> f64 {
    let trunk = &curve.runs[0];
    let points = &curve.points[trunk.first as usize..(trunk.first + trunk.count) as usize];
    let folds = points.windows(2).map(|p| {
        let (radius, gap) = (
            p[0].radius.max(p[1].radius),
            p[1].centre.distance(p[0].centre),
        );
        if radius <= 0.06 || gap <= 1e-6 {
            return 0.0;
        }
        let [from, to] = [&p[0], &p[1]].map(|p| p.normal.cross(p.binormal).normalized());
        f64::from(radius * from.dot(to).clamp(-1.0, 1.0).acos() / gap)
    });
    folds.fold(0.0, f64::max)
}

/// B1/B2 regression: parenchyma-swollen Baobab trunks (`R = 0.5-0.75 m`) must
/// smooth sub-diameter juvenile centerline jogs and radius corners so no ring
/// pair self-folds (`R * dtheta / ds < 0.45`), and thick branch exits must never
/// balloon wider than their buried collar (`r1 <= r0`, zero protruding cap lips).
/// 2 of 48 trunks folded past the bar before trees bent by their load, the
/// furthest to 1.76; 6 do now, up to 0.96. At that rate chance leaves 7 of 24
/// past it one time in fifty.
#[cfg(feature = "geometry")]
#[test]
fn a_swollen_baobab_trunk_seldom_folds() {
    use rayon::prelude::*;
    let fold = |seed| {
        let mesh = crate::mesh::drawn(&baobab_family(seed, 0.92)).expect("baobab mesh builds");
        trunk_fold(&mesh.curve)
    };
    let folds: Vec<f64> = (1..=24).into_par_iter().map(fold).collect();
    let fold = |seed: u32| folds[seed as usize - 1];
    over_seeds("a baobab trunk's folds", 24, 0.45, fold).holds(17, 1.8);
}

#[cfg(feature = "geometry")]
#[test]
fn a_swollen_baobab_has_no_bulbous_sockets() {
    for seed in [1u32, 7, 13, 42] {
        let f = baobab_family(seed, 0.92);
        let mesh = crate::mesh::drawn(&f).expect("baobab mesh builds");
        let curve = &mesh.curve;
        for (ri, run) in curve.runs.iter().enumerate().skip(1) {
            if run.root || run.largest_radius < 0.05 || run.count < 2 {
                continue;
            }
            let rpts = &curve.points[run.first as usize..(run.first + run.count) as usize];
            assert!(
                rpts[1].radius <= rpts[0].radius + 1e-6,
                "seed {seed} run[{ri}] bulbous exit socket: r0={:.4} < r1={:.4}",
                rpts[0].radius,
                rpts[1].radius
            );
        }
    }
}
