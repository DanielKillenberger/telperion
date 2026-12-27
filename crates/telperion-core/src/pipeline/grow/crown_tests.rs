//! Crown maturation and height-relative self-pruning, in grower metres (+Z up).
use super::arena::mark_main_stem;
use super::{GrowthSession, ModelConstants, Traits};
use crate::over_seeds::{over_seeds, worst_of};
use crate::presets::Preset;

fn traits(p: Preset) -> Traits {
    p.parameters().traits.to_traits()
}

fn grown(t: Traits, age: u32) -> GrowthSession {
    grown_seed(t, age, 42)
}

fn grown_seed(t: Traits, age: u32, seed: u64) -> GrowthSession {
    let mut g = GrowthSession::begin(t, ModelConstants::default(), seed);
    g.grow_to(age);
    g
}

fn height(g: &GrowthSession) -> f64 {
    let live = g.arena().segs.iter().filter(|s| s.alive());
    live.fold(0., |h, s| h.max(f64::from(s.tip[2])))
}

/// The height under which 3 % of the leaves hang, the crown's width and its runs.
pub(super) fn crown_stats(g: &GrowthSession) -> (f64, f64, usize) {
    let a = g.arena();
    let mut leaves = Vec::new();
    let (mut x_lo, mut x_hi, mut y_lo, mut y_hi) = (
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::INFINITY,
        f64::NEG_INFINITY,
    );
    let mut runs = 0usize;
    for (i, s) in a.segs.iter().enumerate() {
        if !s.alive() {
            continue;
        }
        if s.parent != u32::MAX {
            let p = &a.segs[s.parent as usize];
            if s.order != p.order {
                runs += 1;
            }
        }
        if a.seg_leaf_area(i) > 0.0 {
            let [x, y, z] = s.midpoint_v3();
            leaves.push((z, a.seg_leaf_area(i)));
            x_lo = x_lo.min(x);
            x_hi = x_hi.max(x);
            y_lo = y_lo.min(y);
            y_hi = y_hi.max(y);
        }
    }
    let span = (x_hi - x_lo).max(y_hi - y_lo).max(0.0);
    leaves.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut left = 0.03 * leaves.iter().map(|l| l.1).sum::<f64>();
    let bare = leaves.iter().find(|l| {
        left -= l.1;
        left <= 0.
    });
    (bare.map_or(f64::INFINITY, |l| l.0), span, runs)
}

/// Horizontal crown span (max of X/Y extent) of live leafy segments within `[lo, hi]`.
fn slice_span(g: &GrowthSession, lo: f64, hi: f64) -> f64 {
    let a = g.arena();
    let (mut x_lo, mut x_hi, mut y_lo, mut y_hi) = (
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::INFINITY,
        f64::NEG_INFINITY,
    );
    for (i, s) in a.segs.iter().enumerate() {
        if !s.alive() || a.seg_leaf_area(i) <= 0.0 {
            continue;
        }
        let [x, y, z] = s.midpoint_v3();
        if z >= lo && z <= hi {
            x_lo = x_lo.min(x);
            x_hi = x_hi.max(x);
            y_lo = y_lo.min(y);
            y_hi = y_hi.max(y);
        }
    }
    if !x_lo.is_finite() {
        0.0
    } else {
        (x_hi - x_lo).max(y_hi - y_lo).max(0.0)
    }
}

/// Leaf area the lateral wood carries between two heights, and its
/// leaf-weighted mean distance from the stem's axis.
fn foliage(g: &GrowthSession, lo: f64, hi: f64) -> (f64, f64) {
    let a = g.arena();
    let main = mark_main_stem(&a.segs);
    let (mut area, mut moment) = (0., 0.);
    for (i, s) in a.segs.iter().enumerate() {
        let [x, y, z] = s.midpoint_v3();
        if s.alive() && !main[i] && z > lo && z < hi {
            area += a.seg_leaf_area(i);
            moment += a.seg_leaf_area(i) * x.hypot(y);
        }
    }
    (area, moment / area)
}

/// FNV-1a over every segment's place, wood, age and foliage.
fn digest(g: &GrowthSession) -> u64 {
    let a = g.arena();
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

/// Isolate the dormant relaxation response on the retuned families, in the open.
#[test]
fn no_relaxation_grows_the_tree_it_grew_before() {
    crate::pins::hold(PINS.map(|(preset, age, was)| {
        let mut t = traits(preset);
        let expected = match preset {
            Preset::EuropeanBeech => 0.88,
            Preset::SilverBirch => 0.4,
            Preset::Telperion => 0.72,
            Preset::NorwaySpruce => 0.0845,
            _ => 0.,
        };
        assert_eq!(t.apical_relax, expected, "{preset:?}");
        t.apical_relax = 0.;
        t.crown_arrest = 0.;
        t.neighbour_closeness = 0.;
        let g = grown(t, age);
        let h = height(&g);
        assert_eq!(t.matured(h, &ModelConstants::default()), t);
        (format!("{preset:?} at {age}"), was, digest(&g))
    }));
}

// Structural pins since limbs hang by their load, every tree starts as a
// seedling, neighbours clear its trunk and the species were set anew for that.
const PINS: [(Preset, u32, u64); 7] = [
    (Preset::Ordinary, 80, 0x1582_7fb4_d204_b085),
    (Preset::NorwaySpruce, 80, 0x21d3_be46_7175_009d),
    (Preset::EuropeanBeech, 60, 0x1094_a37e_2f07_d648),
    (Preset::SilverBirch, 40, 0x1018_f9bf_e340_e4b2),
    (Preset::DatePalm, 80, 0xe22d_8b16_2888_6c8b),
    (Preset::Telperion, 80, 0x345e_eee3_4dbd_2df6),
    (Preset::Laurelin, 80, 0xd881_17be_ea61_acd3),
];

/// The upper third of a mature crown widens against its height with every
/// step of `apicalRelax`, and the ten-year-old leader stands as tall as ever.
#[test]
fn relaxation_broadens_the_mature_crown_and_spares_the_young_leader() {
    for preset in [Preset::NorwaySpruce, Preset::SilverBirch] {
        let (mut young, mut spread) = (0., 0.);
        for relax in [0., 0.5, 1.] {
            let mut t = traits(preset);
            // Isolate the relaxation response from the new pendulous habit.
            if preset == Preset::SilverBirch {
                t.height_scale = 30.;
                t.pa_aging_rate = 0.006;
                t.apical_control = 0.69;
                t.branch_readiness = 4.8;
            }
            t.twig_droop_lo = 0.;
            t.twig_droop_hi = 0.;
            // Shade at the side strengthens the leader too, so none here.
            t.neighbour_closeness = 0.;
            t.apical_relax = relax;
            t.apical_relax_height_m = 0.;
            let mut g = grown(t, 10);
            let sapling = height(&g);
            if relax == 0. {
                young = sapling;
            }
            assert!(
                (sapling / young - 1.).abs() < 0.04,
                "{preset:?} {relax}: {sapling}"
            );
            g.grow_to(80);
            let h = height(&g);
            let wide = foliage(&g, h * 2. / 3., h).1 / h;
            eprintln!("{preset:?} {relax}: {sapling:.3} m at 10, {h:.3} m at 80, spread {wide:.4}");
            assert!(
                h > 12. && wide > 1.05 * spread,
                "{preset:?} {relax}: {wide}"
            );
            spread = wide;
        }
    }
}

/// Neighbours clear a trunk: with every step towards a dense wood fewer leaves
/// hang on the tree's lowest quarter, and few are left there at the end. The
/// oak's crown starts higher in the open, and shade makes it taller before it
/// makes it bare, so only its ends are compared.
#[test]
fn the_closer_the_wood_the_barer_the_trunk() {
    for preset in [
        Preset::ScotsPine,
        Preset::EuropeanBeech,
        Preset::OregonWhiteOak,
        Preset::NorwaySpruce,
    ] {
        let low = |seed: u64, closeness: f64| {
            let mut t = traits(preset);
            t.neighbour_closeness = closeness;
            let g = grown_seed(t, 60, seed);
            let h = height(&g);
            foliage(&g, 0., h / 4.).0 / foliage(&g, 0., h).0
        };
        let mean = [0., 0.3, 0.6, 1.].map(|closeness| {
            let seeds = 1..=6;
            seeds.map(|seed| low(seed, closeness)).sum::<f64>() / 6.
        });
        eprintln!("{preset:?}: share of the leaves on the lowest quarter {mean:.4?}");
        let oak = preset == Preset::OregonWhiteOak;
        let falls = mean.is_sorted_by(|a, b| a >= b);
        assert!(falls || oak, "{preset:?}: {mean:?}");
        let few = if oak { 0.6 } else { 0.3 };
        assert!(mean[3] < few * mean[0], "{preset:?}: {mean:?}");
    }
}

/// Side shade makes the leader stronger and keeps the wind off, by as much as
/// it takes of the sky and by nothing in the open.
#[test]
fn a_leader_answers_the_shade_at_its_side_and_not_the_open() {
    let mc = ModelConstants::default();
    let t = traits(Preset::ScotsPine);
    assert_eq!(t.shaded(0., &mc), t);
    assert_eq!(mc.sheltered(0.).wind_drag_pa, mc.wind_drag_pa);
    let half = t.shaded(0.5, &mc).apical_control;
    assert!((half - 0.5 * (t.apical_control + mc.lam_clamp_hi)).abs() < 1e-12);
    assert_eq!(mc.sheltered(0.5).wind_drag_pa, 0.5 * mc.wind_drag_pa);
    let taken = |closeness| {
        let mut t = t;
        t.neighbour_closeness = closeness;
        let tree = grown(t, 20);
        tree.last_light().taken_from_stem(height(&tree))
    };
    let shade = [0., 0.35, 1.].map(taken);
    println!("taken from the stem {shade:.3?}");
    assert!(shade[0] == 0. && shade[1] > 0.05 && shade[2] > shade[1]);
}

const DORMANT_PRESETS: [Preset; 11] = [
    Preset::Ordinary,
    Preset::NorwaySpruce,
    Preset::ScotsPine,
    Preset::JapaneseMaple,
    Preset::EuropeanBeech,
    Preset::SilverBirch,
    Preset::WeepingWillow,
    Preset::DatePalm,
    Preset::YoshinoCherry,
    Preset::Telperion,
    Preset::Laurelin,
];

/// Pin adoption of the decurrent rows, then check the legacy formulas
/// bit-for-bit with those rows dormant.
#[test]
fn decurrent_rows_match_catalogue_and_are_neutral_at_zero() {
    let mc = ModelConstants::default();
    let oak = traits(Preset::OregonWhiteOak);
    assert!(oak.apical_relax > 0.0 && oak.apical_relax_height_m > 0.0);
    assert!(oak.sympodial_order_decay > 0.0);
    for preset in DORMANT_PRESETS {
        let mut t = traits(preset);
        let expected = match preset {
            Preset::YoshinoCherry => (6.5, 0.53),
            Preset::EuropeanBeech => (8., 0.9),
            Preset::SilverBirch => (18., 0.),
            Preset::JapaneseMaple => (5.7, 0.),
            Preset::NorwaySpruce => (16., 0.),
            Preset::ScotsPine => (14., 0.36),
            _ => (0., 0.),
        };
        assert_eq!(
            (t.apical_relax_height_m, t.sympodial_order_decay),
            expected,
            "{preset:?}"
        );
        t.apical_relax_height_m = 0.;
        t.sympodial_order_decay = 0.;
        t.crown_arrest = 0.;
        // Bit-identical `matured` against height_scale even when apical_relax > 0.
        for h in [3.0, 12.0, 28.0] {
            let m = t.matured(h, &mc);
            let legacy_relax =
                t.apical_relax * super::trait_curves::smoothstep(0.0, t.height_scale, h);
            let legacy_lam = t.apical_control - legacy_relax * (t.apical_control - mc.lam_clamp_lo);
            assert_eq!(
                m.apical_control.to_bits(),
                legacy_lam.to_bits(),
                "{preset:?} at h={h}"
            );
        }
    }
    // Pin the four post-fn-384 presets alongside the seven in `PINS`, at their shipped settings.
    crate::pins::hold(NEWER_PINS.map(|(preset, age, was)| {
        let g = grown(traits(preset), age);
        (format!("{preset:?} at {age}"), was, digest(&g))
    }));
}

// Structural pins since the same changes as `PINS`.
const NEWER_PINS: [(Preset, u32, u64); 4] = [
    (Preset::ScotsPine, 60, 0x0d52_d35e_f0a3_4be4),
    (Preset::JapaneseMaple, 40, 0xc2f1_b382_d479_d1ab),
    (Preset::WeepingWillow, 40, 0x0c83_5350_3cca_c934),
    (Preset::YoshinoCherry, 40, 0x0a94_8b31_f402_62ce),
];

/// R1–R3 follow their continuous curves at fine resolution and act monotonically
/// on grown trees without staircase jumps or mixed-endpoint blend discontinuities.
#[test]
fn decurrent_parameters_act_monotonically_and_smoothly() {
    let mc = ModelConstants::default();

    // 1a. R1 analytic smoothness across densely spaced positive heights + separate zero fallback.
    let mut r1_curve = traits(Preset::OregonWhiteOak);
    r1_curve.height_scale = 80.0;
    r1_curve.apical_relax = 1.0;
    r1_curve.apical_relax_height_m = 0.0;
    let fallback_lam = r1_curve.matured(12.0, &mc).apical_control;
    let expected_fallback = r1_curve.apical_control
        - super::trait_curves::smoothstep(0.0, 80.0, 12.0)
            * (r1_curve.apical_control - mc.lam_clamp_lo);
    assert_eq!(fallback_lam.to_bits(), expected_fallback.to_bits());

    let mut prev_lam = None;
    for step in 0..=40 {
        let h_relax = 12.5 + f64::from(step) * 0.5;
        let mut t = r1_curve;
        t.apical_relax_height_m = h_relax;
        let lam = t.matured(12.0, &mc).apical_control;
        let expected = t.apical_control
            - super::trait_curves::smoothstep(0.0, h_relax, 12.0)
                * (t.apical_control - mc.lam_clamp_lo);
        assert!((lam - expected).abs() < 1e-12, "h_relax={h_relax}");
        if let Some(prev) = prev_lam {
            let delta = lam - prev;
            assert!(
                delta > 0.0 && delta < 0.05,
                "h_relax={h_relax}: delta={delta}"
            );
        }
        prev_lam = Some(lam);
    }

    // 1b. R1 grown upper-crown spread increases as apicalRelaxHeightM lowers.
    let mut base_r1 = traits(Preset::OregonWhiteOak);
    base_r1.height_scale = 80.0;
    base_r1.shoot_max_m = 0.85;
    base_r1.apical_relax = 1.0;
    base_r1.sympodial_abort = 0.55;
    base_r1.sympodial_order_decay = 0.90;
    let mut prev_spread = 0.0;
    for h_relax in [0.0, 22.0, 12.0] {
        let mut t = base_r1;
        t.apical_relax_height_m = h_relax;
        let g = grown(t, 80);
        let h = height(&g);
        let spread = foliage(&g, h * 2.0 / 3.0, h).1 / h;
        eprintln!("R1 h_relax={h_relax}: h={h:.2}m spread={spread:.4}");
        assert!(
            spread > prev_spread,
            "h_relax={h_relax}: {spread} <= {prev_spread}"
        );
        prev_spread = spread;
    }

    // 1c. R1 coupled blending across mixed endpoints (0 -> positive) avoids jumping near zero.
    let mut dormant = Preset::EuropeanBeech.parameters();
    assert_eq!(dormant.traits.form.apical_relax_height_m, 8.0);
    dormant.traits.form.apical_relax_height_m = 0.;
    let mut relaxed = dormant.clone();
    relaxed.traits.form.apical_relax = 1.0;
    relaxed.traits.form.apical_relax_height_m = 9.5;
    let mut prev_h_relax = dormant.traits.form.height_scale;
    for t_blend in [0.001, 0.01, 0.25, 0.5, 0.75, 1.0] {
        let mid = crate::blend::families(&dormant, &relaxed, t_blend).unwrap();
        assert!(mid.validate().is_ok(), "blend t={t_blend} must validate");
        let got = mid.traits.form.apical_relax_height_m;
        let expected = dormant.traits.form.height_scale * (1.0 - t_blend) + 9.5 * t_blend;
        assert!(
            (got - expected).abs() < 1e-12 && got < prev_h_relax,
            "t={t_blend}: got={got}, expected={expected}, prev={prev_h_relax}"
        );
        prev_h_relax = got;
    }
    // Tall family (heightScale > 60 m) stays valid and bounded away from zero at tiny t.
    let mut tall_a = synthetic_decurrent_oak_family();
    tall_a.traits.form.apical_relax_height_m = 0.0;
    let tall_b = synthetic_decurrent_oak_family();
    let tiny = crate::blend::families(&tall_a, &tall_b, 0.001).unwrap();
    assert!(tiny.validate().is_ok());
    assert!(
        tiny.traits.form.apical_relax_height_m > 55.0,
        "tiny blend jumped down to {}",
        tiny.traits.form.apical_relax_height_m
    );

    // 2a. R2 analytic curve: order 0 untouched across [0, 1], orders > 0 decay smoothly to 0 at 1.
    let mut r2_curve = traits(Preset::OregonWhiteOak);
    r2_curve.sympodial_abort = 0.8;
    let base_p = r2_curve.relay_prob(0.9, 0.2, 0, &mc);
    assert!(base_p > 0.0);
    for order in [0u8, 1, 2, 3] {
        let mut prev_p = None;
        for step in 0..=50 {
            let decay = f64::from(step) * 0.02;
            let mut t = r2_curve;
            t.sympodial_order_decay = decay;
            let p = t.relay_prob(0.9, 0.2, order, &mc);
            if order == 0 || decay == 0.0 {
                assert_eq!(p.to_bits(), base_p.to_bits(), "order={order} decay={decay}");
            } else {
                let o = i32::from(order);
                let expected = base_p * (1.0 - decay).powi(o * o);
                assert!((p - expected).abs() < 1e-12, "order={order} decay={decay}");
                if let Some(prev) = prev_p {
                    let delta = prev - p;
                    assert!(
                        delta >= 0.0 && delta < 0.15,
                        "order={order} decay={decay}: delta={delta}"
                    );
                }
            }
            if order > 0 && step == 50 {
                assert_eq!(p, 0.0, "order={order} must fully attenuate at decay=1.0");
            }
            prev_p = Some(p);
        }
    }

    // 2b. R2 grown height recovers monotonically as sympodialOrderDecay increases.
    let mut base_r2 = traits(Preset::OregonWhiteOak);
    base_r2.height_scale = 95.0;
    base_r2.shoot_max_m = 1.0;
    base_r2.apical_relax = 1.0;
    base_r2.apical_relax_height_m = 12.0;
    base_r2.sympodial_abort = 0.75;
    base_r2.apical_control = 0.35;
    base_r2.branch_readiness = 1.72;
    base_r2.pa_step_branch = 0.25;
    base_r2.pa_aging_rate = 0.004;
    base_r2.twig_droop_lo = 0.08;
    base_r2.twig_droop_hi = 0.28;
    let mut prev_h = 0.0;
    for decay in [0.0, 0.45, 0.75, 0.95] {
        let mut t = base_r2;
        t.sympodial_order_decay = decay;
        let g = grown(t, 80);
        let h = height(&g);
        let (_, _, runs) = crown_stats(&g);
        eprintln!("R2 decay={decay}: h={h:.2}m runs={runs}");
        assert!(h > prev_h, "decay={decay}: {h} <= {prev_h}");
        prev_h = h;
    }
}

fn synthetic_decurrent_oak_family() -> crate::Family {
    let mut fam = Preset::OregonWhiteOak.parameters();
    let f = &mut fam.traits.form;
    f.height_scale = 200.0;
    // Isolate decurrent development from the now structural twig load.
    f.twig_droop_lo = 0.;
    f.twig_droop_hi = 0.;
    f.shoot_max_m = 1.5;
    f.apical_control = 0.38;
    f.branch_readiness = 1.65;
    f.pa_step_branch = 0.25;
    f.pa_aging_rate = 0.0047;
    f.insertion_rad = 0.86;
    f.insertion_pa_slope = 0.45;
    f.lateral_angle_target = 0.68;
    f.lateral_pitch_hi = -0.05;
    f.tropism = 0.15;
    f.tropism_hi = 0.06;
    f.phototropism = 0.26;
    f.wander_rad_per_m = 0.85;
    f.wander_hi = 1.35;
    f.sympodial_abort = 0.9;
    f.acrotony_start = 0.52;
    f.twig_radial_scale = 0.0;
    f.neighbour_closeness = 0.2;
    f.bud_stock_per_m = 60.0;
    f.bud_decay_rate = 0.025;
    f.fine_shoot_leaf_m2 = 0.045;
    f.fine_shoot_len_m = 0.08;
    f.bough_upturn = 0.0;
    f.apical_relax = 1.0;
    f.apical_relax_height_m = 10.0;
    f.sympodial_order_decay = 0.8;
    fam
}

/// How far the worst measure of the decurrent oak `seed` grows to is off, 1 at its bar.
fn decurrent_miss(t: &super::Traits, seed: u32) -> f64 {
    let g = grown_seed(*t, 80, seed.into());
    let h = height(&g);
    let (cb, span, runs) = crown_stats(&g);
    let slice = |lo: f64, hi: f64| slice_span(&g, lo * h, hi * h) / h;
    let (belly, mid) = (slice(0.45, 0.65), slice(0.65, 0.80));
    let (top, cap) = (slice(0.80, 0.95), slice(0.90, 1.0));
    // How far off each is, 1 at the bar.
    let within = |low: f64, high: f64, v: f64| (2.0 * v - low - high).abs() / (high - low);
    let off = [
        ("height", within(14.175, 17.325, h)),
        ("clear bole", within(0.20, 0.35, cb / h)),
        ("width", h / span),
        // Rounded broad-domed crown (not a conical spire and not an upward-opening
        // V-fan): wide belly + full shoulder + gently rounding upper dome and cap.
        ("belly", 0.98 / belly),
        ("shoulder", 0.95 / mid),
        ("dome", 0.60 / top),
        ("cap", 0.25 / cap),
        ("fan", mid / belly),
        ("spread", 0.20 / (foliage(&g, h * 2.0 / 3.0, h).1 / h)),
        ("runs", within(450.0, 1_499.0, runs as f64)),
    ];
    eprintln!("decurrent oak {seed}: {h:.2} m, {off:.2?}");
    worst_of(off.map(|o| o.1))
}

/// R4: an in-memory clone of OregonWhiteOak (untouched `/traits/wood/*`) using R1–R3
/// achieves a broad-domed multi-scaffold decurrent crown, full Age-80 stature inside
/// 15.75 ± 10%, and a clean 20–35% clear bole without run explosion: 8 of 24 seeds meet all of it.
/// A trunk that rights itself keeps its leader, so the leader aborts more often than it had to
/// when the trunk leant (0.9, from 0.5) for the same broad crown.
/// The belly is at least as wide as the mid-crown on 47 of seeds 1 to 60, not on all.
#[test]
fn synthetic_tall_decurrent_oak_hits_stature_dome_and_clear_bole() {
    let base_fam = Preset::OregonWhiteOak.parameters();
    let fam = synthetic_decurrent_oak_family();
    assert_eq!(
        fam.traits.wood, base_fam.traits.wood,
        "wood physiology must stay untouched"
    );
    assert!(fam.validate().is_ok(), "synthetic oak family must validate");

    let t = fam.traits.to_traits();
    let oaks = |name, t| over_seeds(name, 24, 1.0, |seed| decurrent_miss(&t, seed));
    oaks("a decurrent oak", t).holds(5, 4.4);

    // Each parameter is needed.
    // A leader that aborts as often as this one no longer overshoots without
    // R1, but the crown narrows, by a tenth at the mean, and its shoulder goes:
    // 21 of 60 keep the crown with it and 10 without.
    let mut no_r1 = t;
    no_r1.apical_relax_height_m = 0.0;
    let kept = |t| (1..=60).filter(|&s| decurrent_miss(t, s) <= 1.0).count();
    let (with, without) = (kept(&t), kept(&no_r1));
    assert!(
        without * 3 < with * 2,
        "without R1, {without} of 60 keep the crown, from {with}"
    );

    let mut no_r2 = t;
    no_r2.sympodial_order_decay = 0.0;
    let h_r2 = height(&grown_seed(no_r2, 80, 1));
    assert!(
        h_r2 < 10.0,
        "without R2, height should collapse (<10 m), got {h_r2:.2} m"
    );

    // In the open the same oak is a tenth wider for its height at least, at the mean of eight.
    let wide = |t: super::Traits| {
        let shape = |seed| {
            let g = grown_seed(t, 80, seed);
            crown_stats(&g).1 / height(&g)
        };
        (1..=8).map(shape).sum::<f64>() / 8.
    };
    let mut open = t;
    open.neighbour_closeness = 0.0;
    let (wood, open) = (wide(t), wide(open));
    eprintln!("neighbours: {wood:.3} wide, {open:.3} in the open");
    assert!(open > wood + 0.1, "a wide crown");
}
