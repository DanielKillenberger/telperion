//! Comprehensive invariant tests for `visible-roots-flare-and-buttress`:
//! schema/bounds/refusal, `plate = 0` dormancy & byte-identity, exact section-modulus
//! law `Σ a_k b_k² = plate · r0³`, biomass bound `<= coarseRootRatio · V_shoot`,
//! continuous parameter walks (< 0.2 mm integer crossing), multi-age monotonicity
//! (10 -> 40 -> 120), geometry hygiene, CPU/GPU ring parity, non-flat `ground_y(x, z)`,
//! and motion compliance `0`.

use super::*;
use crate::over_seeds::{over_seeds, worst_of};
use crate::{pipeline::grow::RootTraits, Error, Family};
#[cfg(feature = "geometry")]
use crate::{
    pipeline::{self, Request},
    presets::Preset,
};

#[test]
fn root_traits_schema_bounds_and_refusals() {
    let valid_min = RootTraits {
        plate: 0.0,
        count: 0.0,
        buttress: 0.0,
        exposure: 0.0,
        reach: 0.0,
        sinuosity: 0.0,
        forking: 0.0,
        ..RootTraits::default()
    };
    let valid_max = RootTraits {
        plate: 1.0,
        count: 16.0,
        buttress: 30.0,
        exposure: 1.0,
        reach: 40.0,
        sinuosity: 1.5,
        forking: 3.0,
        ..RootTraits::default()
    };
    for roots in [RootTraits::default(), valid_min, valid_max] {
        let mut f = Family::default();
        f.traits.roots = roots;
        assert!(f.validate().is_ok(), "valid roots refused: {roots:?}");
    }

    let cases: [(&str, fn(&mut RootTraits, f64), f64); 18] = [
        (
            "adventitiousRooting",
            |r, v| r.adventitious_rooting = v,
            -0.01,
        ),
        ("aerialPersistence", |r, v| r.aerial_persistence = v, 1.01),
        ("rootGravitropism", |r, v| r.root_gravitropism = v, f64::NAN),
        ("plate", |r, v| r.plate = v, -0.01),
        ("plate", |r, v| r.plate = v, 1.01),
        ("plate", |r, v| r.plate = v, f64::NAN),
        ("count", |r, v| r.count = v, -0.1),
        ("count", |r, v| r.count = v, 16.01),
        ("buttress", |r, v| r.buttress = v, -0.01),
        ("buttress", |r, v| r.buttress = v, 30.01),
        ("exposure", |r, v| r.exposure = v, -0.01),
        ("exposure", |r, v| r.exposure = v, 1.01),
        ("reach", |r, v| r.reach = v, -0.01),
        ("reach", |r, v| r.reach = v, 40.01),
        ("sinuosity", |r, v| r.sinuosity = v, -0.01),
        ("sinuosity", |r, v| r.sinuosity = v, 1.51),
        ("forking", |r, v| r.forking = v, -0.01),
        ("forking", |r, v| r.forking = v, 3.01),
    ];
    for (field, set, bad) in cases {
        let mut f = Family::default();
        set(&mut f.traits.roots, bad);
        assert_eq!(
            f.validate(),
            Err(Error::InvalidValue {
                field,
                value: bad.to_string(),
            }),
            "expected refusal for {field} = {bad}"
        );
    }
}

#[test]
fn exact_section_modulus_law_holds_to_1e_9() {
    let r0 = 0.42;
    for &plate in &[0.05, 0.35, 0.70, 0.85, 1.0] {
        for &count in &[1.0, 2.5, 6.5, 7.0, 8.0, 16.0] {
            for &buttress in &[0.0, 0.6, 1.2, 5.0, 30.0] {
                for seed in [1u32, 7, 42] {
                    let roots = RootTraits {
                        plate,
                        count,
                        buttress,
                        ..RootTraits::default()
                    };
                    let secs = collar_sections(r0, &roots, seed);
                    assert_eq!(secs.len(), count.ceil() as usize);
                    let sum: f64 = secs
                        .iter()
                        .map(|s| s.width_a * s.height_b * s.height_b)
                        .sum();
                    let expected = plate * r0 * r0 * r0;
                    let rel = (sum - expected).abs() / expected;
                    assert!(
                        rel < 1e-9,
                        "section modulus mismatch for plate={plate} count={count} buttress={buttress}: rel={rel:.3e}"
                    );
                    let alpha = 1.0 + buttress;
                    for s in &secs {
                        assert!(
                            ((s.height_b / s.width_a) - alpha).abs() < 1e-12,
                            "b/a ratio must equal 1 + buttress"
                        );
                    }
                }
            }
        }
    }
}

#[cfg(feature = "geometry")]
#[test]
fn plate_zero_and_count_zero_are_dormant_and_byte_identical() {
    let mut palm = Preset::DatePalm.parameters();
    palm.age = 20.0;
    assert_eq!(palm.traits.roots.plate, 0.0);
    let built_palm = pipeline::build(&palm, Request::mesh()).unwrap();
    assert!(
        built_palm.skeleton.tree.roots.is_empty(),
        "date-palm must emit zero root runs"
    );
    assert!(
        built_palm
            .outputs
            .curve
            .as_ref()
            .unwrap()
            .runs
            .iter()
            .all(|r| !r.root),
        "date-palm curve must have zero root-flagged runs"
    );

    let mut default_fam = Family::default();
    default_fam.age = 12.0;
    assert_eq!(default_fam.traits.roots.plate, 0.0);
    let built_def = pipeline::build(&default_fam, Request::mesh()).unwrap();
    assert!(built_def.skeleton.tree.roots.is_empty());

    let mut count_zero = default_fam.clone();
    count_zero.traits.roots.plate = 0.8;
    count_zero.traits.roots.count = 0.0;
    let built_c0 = pipeline::build(&count_zero, Request::mesh()).unwrap();
    assert!(built_c0.skeleton.tree.roots.is_empty());
    assert_eq!(
        built_def.outputs.curve.as_ref().unwrap().packed(),
        built_c0.outputs.curve.as_ref().unwrap().packed(),
        "plate=0 and count=0 must produce byte-identical curves"
    );
    assert_eq!(
        built_def.outputs.curve.as_ref().unwrap().packed_clusters(),
        built_c0.outputs.curve.as_ref().unwrap().packed_clusters(),
        "plate=0 and count=0 must produce byte-identical clusters"
    );
}

#[cfg(feature = "geometry")]
fn collar_sample<'a>(
    run: &'a RootRun,
    r0: f64,
    roots: &RootTraits,
    seed: u32,
    k: usize,
) -> &'a RootSample {
    let secs = collar_sections(r0, roots, seed);
    let ku = k as u64;
    let d_collar = 0.90 * r0;
    let phi1 = root_unit(seed, ku, 3) * std::f64::consts::TAU;
    let phi2 = root_unit(seed, ku, 4) * std::f64::consts::TAU;
    let phi3 = root_unit(seed, ku, 6) * std::f64::consts::TAU;
    let plan = PlanPath::build(
        0.0,
        0.0,
        secs[k].azimuth,
        roots.sinuosity,
        phi1,
        phi2,
        phi3,
        d_collar,
    )
    .unwrap();
    let (cx, cz, _) = plan.at(d_collar);
    run.samples
        .iter()
        .find(|s| (s.position.x - cx).hypot(s.position.z - cz) < 1e-6)
        .unwrap_or_else(|| panic!("missing collar sample on root {k} at d_collar={d_collar}"))
}

#[cfg(feature = "geometry")]
#[test]
fn biomass_stays_within_coarse_root_ratio_even_at_extremes() {
    for preset in [
        Preset::Ordinary,
        Preset::OregonWhiteOak,
        Preset::EuropeanBeech,
        Preset::SilverBirch,
        Preset::NorwaySpruce,
    ] {
        for age in [10.0, 40.0] {
            let mut f = preset.parameters();
            f.age = age;
            let built = pipeline::build(&f, Request::drawn()).unwrap();
            let tree = &built.skeleton.tree;
            assert!(
                !tree.roots.is_empty(),
                "{preset:?} age {age} should emit roots"
            );
            let v_shoot = shoot_volume(tree);
            let v_roots = roots_volume(&tree.roots, &|_, _| 0.0);
            let cap = f.traits.wood.coarse_root_ratio * v_shoot;
            assert!(
                v_roots <= cap + 1e-9,
                "{preset:?} age {age}: root vol {v_roots:.4} exceeds cap {cap:.4}"
            );
        }
    }

    // Extreme stress test: max plate/buttress/reach with feasible low coarseRootRatio (0.12)
    // must keep all 16 primary roots, stay <= cap, and preserve exact emitted collar modulus.
    let mut stress = Preset::OregonWhiteOak.parameters();
    stress.age = 20.0;
    stress.traits.wood.coarse_root_ratio = 0.12;
    stress.traits.roots.plate = 1.0;
    stress.traits.roots.buttress = 30.0;
    stress.traits.roots.reach = 40.0;
    stress.traits.roots.count = 16.0;
    stress.traits.roots.forking = 3.0;
    let built = pipeline::build(&stress, Request::drawn()).unwrap();
    let tree = &built.skeleton.tree;
    let prims: Vec<_> = tree.roots.iter().filter(|r| r.parent.is_none()).collect();
    assert_eq!(
        prims.len(),
        16,
        "coarseRootRatio=0.12 must keep all 16 primary roots"
    );
    let v_shoot = shoot_volume(tree);
    let v_roots = roots_volume(&tree.roots, &|_, _| 0.0);
    let cap = 0.12 * v_shoot;
    assert!(
        v_roots <= cap + 1e-9,
        "coarseRootRatio=0.12: extreme roots vol {v_roots:.6} exceeded cap {cap:.6}"
    );
    let r0 = tree.nodes[0].radius;
    let sum_emitted: f64 = prims
        .iter()
        .enumerate()
        .map(|(k, run)| {
            let collar = collar_sample(run, r0, &stress.traits.roots, stress.skeleton.seed, k);
            let load = crate::pipeline::surface::root_oval_load(collar.radius, collar.position.y);
            let a_emit = collar.radius / (1.0 + load).sqrt();
            a_emit * collar.radius * collar.radius
        })
        .sum();
    let target = stress.traits.roots.plate * r0.powi(3);
    let rel = (sum_emitted - target).abs() / target;
    assert!(
        rel < 1e-9,
        "coarseRootRatio=0.12: emitted collar modulus rel err {rel:.3e} >= 1e-9"
    );

    // Less wood than the smallest collar takes (`coarseRootRatio = 0.002`): all 16 roots
    // stay, and the plate is what the wood affords.
    let mut short = stress.clone();
    short.traits.wood.coarse_root_ratio = 0.002;
    let built = pipeline::build(&short, Request::drawn()).unwrap();
    let poor = &built.skeleton.tree;
    assert_eq!(poor.roots.iter().filter(|r| r.parent.is_none()).count(), 16);
    assert!(roots_volume(&poor.roots, &flat_ground) <= 0.002 * shoot_volume(poor));
    assert!(poor.root_plate() > 0.0 && poor.root_plate() < 1.0);

    // Explicit short-reach S2 check (`seed = 1, r0 = 0.2, count = 1, reach = 0.01`):
    // minimum-scale bisection must never silently drop the primary to return an empty layout,
    // also where the budget is below the smallest collar's volume.
    let mut t_short = tree.clone();
    t_short.nodes[0].radius = 0.20;
    t_short.nodes[0].start_radius = 0.20;
    let rt_short = RootTraits {
        plate: 1.0,
        count: 1.0,
        buttress: 10.0,
        exposure: 0.5,
        reach: 0.01,
        sinuosity: 0.0,
        forking: 0.0,
        ..RootTraits::default()
    };
    let short_thin = layout_roots(&t_short, &rt_short, 1e-5, &Collar::WOOD, 1).unwrap();
    assert_eq!(short_thin.len(), 1);
    assert!(roots_volume(&short_thin, &flat_ground) <= 1e-5 * shoot_volume(&t_short));
    let short_ok = layout_roots(&t_short, &rt_short, 0.50, &Collar::WOOD, 1).unwrap();
    assert_eq!(
        short_ok.len(),
        1,
        "feasible short-reach root must be emitted"
    );

    // Verify exact emitted collar section modulus AND exact prescribed aspect ratio `1 + buttress`
    // across all shipped buttressed presets and arbitrary `(buttress, exposure)` pairs including
    // low and zero exposure (`(1.0, 0.175)`, `(1.0, 0.0)`, `(5.0, 0.0)`, `(0.0, 0.0)`),
    // AND verify `exposure` smoothly controls outward lateral elevation outside the collar.
    let with_be = |buttress: f64, exposure: f64| {
        let mut f = Preset::OregonWhiteOak.parameters();
        f.traits.roots.buttress = buttress;
        f.traits.roots.exposure = exposure;
        f
    };
    for (label, mut fam) in [
        ("oak", Preset::OregonWhiteOak.parameters()),
        ("beech", Preset::EuropeanBeech.parameters()),
        ("birch", Preset::SilverBirch.parameters()),
        ("spruce", Preset::NorwaySpruce.parameters()),
        ("ordinary", Preset::Ordinary.parameters()),
        ("b1_e05", with_be(1.0, 0.5)),
        ("b1_e0175", with_be(1.0, 0.175)),
        ("b1_e0", with_be(1.0, 0.0)),
        ("b5_e0", with_be(5.0, 0.0)),
        ("b0_e05", with_be(0.0, 0.5)),
        ("b0_e0", with_be(0.0, 0.0)),
        ("b0_e1", with_be(0.0, 1.0)),
    ] {
        fam.age = 25.0;
        let built = pipeline::build(&fam, Request::drawn()).unwrap();
        let tree = &built.skeleton.tree;
        let r0 = tree.nodes[0].radius;
        let expected_alpha = 1.0 + fam.traits.roots.buttress;
        let prims: Vec<_> = tree.roots.iter().filter(|r| r.parent.is_none()).collect();
        let mut sum_emitted = 0.0_f64;
        for (k, run) in prims.iter().enumerate() {
            let collar = collar_sample(run, r0, &fam.traits.roots, fam.skeleton.seed, k);
            let load = crate::pipeline::surface::root_oval_load(collar.radius, collar.position.y);
            let aspect = (1.0 + load).sqrt();
            assert!(
                (aspect - expected_alpha).abs() < 1e-9,
                "{label} root {k}: emitted collar aspect {aspect:.9} != 1 + buttress ({expected_alpha:.9})"
            );
            let a_emit = collar.radius / aspect;
            sum_emitted += a_emit * collar.radius * collar.radius;
        }
        let target = fam.traits.roots.plate * r0.powi(3);
        let rel = (sum_emitted - target).abs() / target;
        assert!(
            rel < 1e-9,
            "{label}: emitted collar section modulus violated R2 (rel err {rel:.3e})"
        );
    }

    // Verify `exposure` controls lateral surface elevation outside the collar (`exposure=0`
    // buries mid-run below ground; `exposure=1` lifts mid-run above ground).
    let mut e0 = with_be(0.0, 0.0);
    e0.age = 25.0;
    let mut e1 = with_be(0.0, 1.0);
    e1.age = 25.0;
    let t_e0 = pipeline::build(&e0, Request::drawn())
        .unwrap()
        .skeleton
        .tree;
    let t_e1 = pipeline::build(&e1, Request::drawn())
        .unwrap()
        .skeleton
        .tree;
    let mid_y = |t: &Tree| {
        let s = &t.roots[0].samples;
        s[s.len() / 2].position.y
    };
    assert!(
        mid_y(&t_e0) < -0.01 && mid_y(&t_e1) > 0.01,
        "exposure must control outward lateral height (e=0: {:.4}, e=1: {:.4})",
        mid_y(&t_e0),
        mid_y(&t_e1)
    );
}

#[cfg(feature = "geometry")]
#[test]
fn continuous_parameter_walks_and_sub_0_2mm_integer_crossing() {
    let mut oak = Preset::OregonWhiteOak.parameters();
    oak.age = 25.0;
    let base_tree = pipeline::build(&oak, Request::default())
        .unwrap()
        .skeleton
        .tree;
    let r0 = base_tree.nodes[0].radius;

    // Crossing integer count 6.0 -> 6.0005 introduces the 7th root smoothly < 0.2 mm.
    let mut r6 = oak.traits.roots;
    r6.count = 6.0;
    let mut r6_eps = r6;
    r6_eps.count = 6.0005;
    let secs6 = collar_sections(r0, &r6, oak.skeleton.seed);
    let secs6_eps = collar_sections(r0, &r6_eps, oak.skeleton.seed);
    assert_eq!(secs6.len(), 6);
    assert_eq!(secs6_eps.len(), 7);
    assert!(
        secs6_eps[6].height_b < 2e-4 && secs6_eps[6].width_a < 2e-4,
        "newly entering root must start < 0.2 mm (got a={:.6} b={:.6})",
        secs6_eps[6].width_a,
        secs6_eps[6].height_b
    );
    // Existing 6 roots barely budge across the crossing.
    for k in 0..6 {
        assert!((secs6[k].width_a - secs6_eps[k].width_a).abs() < 1e-6);
        assert!((secs6[k].height_b - secs6_eps[k].height_b).abs() < 1e-6);
    }

    // Also verify count crossing 0.0 -> 0.0005 enters < 0.2 mm.
    let mut r0_eps = r6;
    r0_eps.count = 0.0005;
    let secs0_eps = collar_sections(r0, &r0_eps, oak.skeleton.seed);
    assert!(
        secs0_eps[0].height_b < 2e-4,
        "first root entering at count=0.0005 must start < 0.2 mm (got {:.6})",
        secs0_eps[0].height_b
    );

    // Walk every root parameter smoothly and verify volume changes continuously.
    // Note: volume scales as plate^(2/3), so plate=0 -> 0.001 is checked near zero
    // while [0.1, 1.0] is walked with 40 fine steps.
    let mut rt_tiny = oak.traits.roots;
    rt_tiny.plate = 0.001;
    let v_tiny = roots_volume(
        &layout_roots(
            &base_tree,
            &rt_tiny,
            oak.traits.wood.coarse_root_ratio,
            &Collar::WOOD,
            oak.skeleton.seed,
        )
        .unwrap(),
        &|_, _| 0.0,
    );
    assert!(
        v_tiny < 5e-4,
        "near-zero plate volume must be tiny, got {v_tiny}"
    );

    let walk_check = |name: &str, apply: fn(&mut RootTraits, f64), steps: &[f64]| {
        let mut prev_v: Option<f64> = None;
        for &val in steps {
            let mut rt = oak.traits.roots;
            apply(&mut rt, val);
            let runs = layout_roots(
                &base_tree,
                &rt,
                oak.traits.wood.coarse_root_ratio,
                &Collar::WOOD,
                oak.skeleton.seed,
            )
            .unwrap();
            let v = roots_volume(&runs, &|_, _| 0.0);
            assert!(v.is_finite(), "{name}={val} produced non-finite volume");
            if let Some(pv) = prev_v {
                let jump = (v - pv).abs();
                assert!(
                    jump < 0.16 * (pv.max(v).max(1e-3)) + 5e-4,
                    "discontinuity walking {name} to {val}: {pv:.6} -> {v:.6}"
                );
            }
            prev_v = Some(v);
        }
    };
    let grid = |lo: f64, hi: f64, n: usize| -> Vec<f64> {
        (0..=n)
            .map(|i| lo + (hi - lo) * (i as f64 / n as f64))
            .collect()
    };
    walk_check("plate", |r, v| r.plate = v, &grid(0.1, 1.0, 40));
    walk_check("count", |r, v| r.count = v, &grid(3.0, 9.0, 24));
    walk_check("buttress", |r, v| r.buttress = v, &grid(0.0, 4.0, 20));
    walk_check("exposure", |r, v| r.exposure = v, &grid(0.0, 1.0, 40));
    walk_check("reach", |r, v| r.reach = v, &grid(2.0, 14.0, 24));
    walk_check("sinuosity", |r, v| r.sinuosity = v, &grid(0.0, 1.2, 20));
    walk_check("forking", |r, v| r.forking = v, &grid(0.0, 2.0, 20));

    // Fine crossing of a fixed-grid station (`d = 0.25 m` at `r0 = 0.2, seed = 1, primary 0`,
    // around `reach = 0.278474`), where the tip advances past the merge tolerance.
    let mut tree_r02 = base_tree.clone();
    tree_r02.nodes[0].radius = 0.2;
    tree_r02.nodes[0].start_radius = 0.2;
    let mut rt_cross = oak.traits.roots;
    rt_cross.count = 1.0;
    rt_cross.forking = 0.0;
    let measure = |reach| {
        let rt = RootTraits { reach, ..rt_cross };
        let runs = layout_roots(&tree_r02, &rt, 0.50, &Collar::WOOD, 1).unwrap();
        (runs[0].samples.len(), roots_volume(&runs, &|_, _| 0.0))
    };
    // Resolve the steep but continuous dive on this 7 cm lateral. Keep
    // the entire original interval, including every previous sample.
    let mut prev = measure(0.2780);
    let mut crossings = 0;
    for i in 1..=200 {
        let reach = 0.2780 + 0.00001 * i as f64;
        let next = measure(reach);
        let rel = (next.1 - prev.1).abs() / prev.1;
        assert!(rel < 1e-3, "reach={reach}: {prev:?} -> {next:?}, {rel}");
        if next.0 != prev.0 {
            assert_eq!(next.0, prev.0 + 1);
            crossings += 1;
        }
        prev = next;
    }
    assert_eq!(crossings, 1, "the walk must exercise a station insertion");

    // Bracket the actual insertion, including its merge tolerance.
    let boundary = (0.25 + STATION_EPS_M - 0.9 * 0.2) / (0.2 * (0.72 + 0.56 * root_unit(1, 0, 7)));
    let before = measure(boundary - 1e-8);
    let after = measure(boundary + 1e-8);
    assert_eq!(after.0, before.0 + 1);
    let jump = (after.1 - before.1).abs() / before.1;
    assert!(jump < 1e-4, "station insertion at {boundary}: {jump:.9}");
}

fn dist_to_polyline_xz(p: (f64, f64), poly: &[(f64, f64)]) -> f64 {
    let mut best = f64::INFINITY;
    for seg in poly.windows(2) {
        let (ax, az) = seg[0];
        let (bx, bz) = seg[1];
        let (dx, dz) = (bx - ax, bz - az);
        let len_sq = dx * dx + dz * dz;
        let t = if len_sq > 1e-12 {
            (((p.0 - ax) * dx + (p.1 - az) * dz) / len_sq).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let cx = ax + t * dx;
        let cz = az + t * dz;
        best = best.min((p.0 - cx).hypot(p.1 - cz));
    }
    best
}

#[cfg(feature = "geometry")]
#[test]
fn multi_age_10_40_120_monotonic_and_space_locked() {
    let mut oak = Preset::OregonWhiteOak.parameters();
    let ages = [10.0, 40.0, 120.0];
    let mut r0s = Vec::new();
    let mut primaries: Vec<Vec<RootRun>> = Vec::new();
    for age in ages {
        oak.age = age;
        let tree = pipeline::build(&oak, Request::default())
            .unwrap()
            .skeleton
            .tree;
        r0s.push(tree.nodes[0].radius);
        let prim: Vec<RootRun> = tree
            .roots
            .iter()
            .filter(|r| r.parent.is_none())
            .cloned()
            .collect();
        assert_eq!(
            prim.len(),
            7,
            "oak must keep all 7 primary roots at age {age}"
        );
        // Across the visible turn a plan chord should span at most
        // one fifth of the stem radius inside `roots.rs`'s 0.15 m fine-step
        // zone, and stay within the 0.025 m outer step once `rad >= 0.15 m`.
        let r = tree.nodes[0].radius;
        for root in &prim {
            for pair in root.samples.windows(2) {
                let a = pair[0].position;
                let b = pair[1].position;
                let rad = a.x.hypot(a.z);
                if (r..2.2 * r).contains(&rad) {
                    let gap = (a.x - b.x).hypot(a.z - b.z);
                    let limit = if rad < 0.15 {
                        (0.2 * r).max(0.0101)
                    } else {
                        (0.2 * r).max(0.0251)
                    };
                    assert!(
                        gap <= limit,
                        "age {age}, collar interval {} R (rad={rad:.4} m)",
                        gap / r
                    );
                }
            }
        }
        primaries.push(prim);
    }
    assert!(
        r0s[0] < r0s[1] && r0s[1] < r0s[2],
        "r0 must grow across ages: {r0s:?}"
    );

    for k in 0..7 {
        // Non-decreasing collar width, ridge height, and reach.
        for pair in 0..2 {
            let young = &primaries[pair][k];
            let old = &primaries[pair + 1][k];
            let y_max_r = young.samples.iter().map(|s| s.radius).fold(0.0, f64::max);
            let o_max_r = old.samples.iter().map(|s| s.radius).fold(0.0, f64::max);
            assert!(
                o_max_r > y_max_r,
                "root {k} height must increase from age {} to {}: {y_max_r:.4} -> {o_max_r:.4}",
                ages[pair],
                ages[pair + 1]
            );
            let y_reach = young
                .samples
                .last()
                .unwrap()
                .position
                .x
                .hypot(young.samples.last().unwrap().position.z);
            let o_reach = old
                .samples
                .last()
                .unwrap()
                .position
                .x
                .hypot(old.samples.last().unwrap().position.z);
            assert!(
                o_reach > y_reach,
                "root {k} reach must increase from age {} to {}: {y_reach:.4} -> {o_reach:.4}",
                ages[pair],
                ages[pair + 1]
            );

            // Exact space-locked plan path prefix: EVERY shared sample of the young root
            // (including its terminal endpoint!) lies exactly on the older root's XZ polyline.
            let old_poly: Vec<(f64, f64)> = old
                .samples
                .iter()
                .map(|s| (s.position.x, s.position.z))
                .collect();
            let old_collar_d = old.samples[2].position.x.hypot(old.samples[2].position.z);
            for s in &young.samples {
                let d = s.position.x.hypot(s.position.z);
                if d > old_collar_d + 1e-3 {
                    let err = dist_to_polyline_xz((s.position.x, s.position.z), &old_poly);
                    assert!(
                        err < 1e-9,
                        "root {k} drifted {err:.9} m between ages {} and {} at d={d:.3}",
                        ages[pair],
                        ages[pair + 1]
                    );
                }
            }
        }
    }

    // Explicit step-transition prefix check (`sinuosity = 1.5, forking = 0`, young endpoint
    // at 1.05 m inside the 1.00..1.10 m 10 cm grid cell, extended past 1.10 m): zero chord drift.
    let base_tree = pipeline::build(&oak, Request::default())
        .unwrap()
        .skeleton
        .tree;
    let mut t_step = base_tree.clone();
    t_step.nodes[0].radius = 0.20;
    t_step.nodes[0].start_radius = 0.20;
    let reach_var_0 = 0.72 + 0.56 * root_unit(1, 0, 7);
    let mut rt_step = Preset::OregonWhiteOak.parameters().traits.roots;
    rt_step.count = 1.0;
    rt_step.sinuosity = 1.5;
    rt_step.forking = 0.0;
    // Choose reach so primary 0 ends at exactly d = 1.05 m (`d_collar = 0.18 m`, `reach_m = 0.87 m`).
    rt_step.reach = 0.87 / (0.20 * reach_var_0);
    let young_step = layout_roots(&t_step, &rt_step, 0.50, &Collar::WOOD, 1).unwrap();
    rt_step.reach = 1.40 / (0.20 * reach_var_0);
    let old_step = layout_roots(&t_step, &rt_step, 0.50, &Collar::WOOD, 1).unwrap();
    let old_step_poly: Vec<(f64, f64)> = old_step[0]
        .samples
        .iter()
        .map(|s| (s.position.x, s.position.z))
        .collect();
    for s in &young_step[0].samples[2..] {
        let err = dist_to_polyline_xz((s.position.x, s.position.z), &old_step_poly);
        assert!(
            err < 1e-9,
            "step-transition endpoint drifted {err:.9} m across 1.05 m -> 1.58 m extension"
        );
    }

    // Secondary forks persist as the collar widens (explicit reviewer case: seed=1,
    // forking=3, r0 growing 0.17 -> 0.18 -> 0.30 must never lose established fork sites).
    let mut rt_fork = Preset::OregonWhiteOak.parameters().traits.roots;
    rt_fork.forking = 3.0;
    rt_fork.reach = 10.0;
    let mut prev_forks: Vec<(u32, (f64, f64))> = Vec::new();
    for r0_test in [0.15_f64, 0.17, 0.18, 0.25, 0.35] {
        let mut t = base_tree.clone();
        t.nodes[0].radius = r0_test;
        t.nodes[0].start_radius = r0_test;
        let runs = layout_roots(&t, &rt_fork, 0.50, &Collar::WOOD, 1).unwrap();
        let cur_forks: Vec<(u32, (f64, f64))> = runs
            .iter()
            .filter_map(|r| {
                r.parent.map(|p| {
                    let s0 = r.samples[0].position;
                    (p, (s0.x, s0.z))
                })
            })
            .collect();
        for &(p, (ox, oz)) in &prev_forks {
            let found = cur_forks
                .iter()
                .any(|&(cp, (cx, cz))| cp == p && (cx - ox).hypot(cz - oz) < 1e-9);
            assert!(
                found,
                "established fork on primary {p} at ({ox:.4}, {oz:.4}) disappeared at r0={r0_test}"
            );
        }
        prev_forks = cur_forks;
    }
    assert!(!prev_forks.is_empty(), "expected secondary forks to form");
}

#[cfg(feature = "geometry")]
#[test]
fn geometry_hygiene_ring_parity_oval_shape_and_sloped_ground_callback() {
    let mut beech = Preset::EuropeanBeech.parameters();
    beech.age = 40.0;
    let built = pipeline::build(&beech, Request::mesh()).unwrap();
    let tree = &built.skeleton.tree;
    let curve = built.outputs.curve.as_ref().unwrap();
    let wood = built.outputs.wood.as_ref().unwrap();
    let r0 = tree.nodes[0].radius;

    let root_runs: Vec<_> = curve.runs.iter().filter(|r| r.root).collect();
    assert!(!root_runs.is_empty(), "beech must emit root runs");
    // Trunk stays run 0.
    assert!(curve.runs[0].trunk && !curve.runs[0].root);

    for (ri, run) in tree.roots.iter().enumerate() {
        let first = run.samples.first().unwrap();
        let last = run.samples.last().unwrap();
        if run.parent.is_none() {
            let radial_dist = first.position.x.hypot(first.position.z);
            assert!(
                radial_dist < r0,
                "primary root {ri} first ring at r={radial_dist:.4} must sit inside trunk r0={r0:.4}"
            );
        }
        // Last ring and its entire cross-section (including lobes) must sit wholly below y = 0.
        let top_y = last.position.y + last.radius * 1.15;
        assert!(
            top_y < 0.0,
            "root {ri} tip top_y={top_y:.4} must be strictly below y=0 (zero above-ground end cap)"
        );
    }

    // Curve::rings must match surface::build positions to the bit.
    let (ring_pos, _) = curve.rings(beech.surface.grown_segments()).unwrap();
    let mut wood_pos = Vec::new();
    for c in &wood.chunks {
        wood_pos.extend_from_slice(&c.positions);
    }
    assert_eq!(
        ring_pos.len(),
        wood_pos.len(),
        "Curve::rings and surface::build vertex counts must match"
    );
    assert_eq!(
        ring_pos, wood_pos,
        "Curve::rings and surface::build must match to the bit with roots enabled"
    );

    // CPU tessellate (mirroring curve_walk + curve_emit) must exempt root rings from y = 0 clamp
    // and produce a tall fluted buttress near the collar transitioning to round further out.
    let viewer = crate::surface::Viewer {
        eye: Vec3::new(0.0, 2.0, 6.0),
        forward: Vec3::new(0.0, -0.25, -1.0).normalized(),
        pixels_per_metre: 900.0,
        near: 0.1,
        orthographic: false,
        planes: None,
    };
    let tess = curve.tessellate(&viewer, 0.5, None).unwrap();
    let min_y = tess
        .positions
        .chunks_exact(3)
        .map(|p| p[1])
        .fold(f32::INFINITY, f32::min);
    assert!(
        min_y < -0.02,
        "tessellated root tips must stay buried below y=0 (got min_y={min_y})"
    );
    // Verify packed_clusters sets bit 4 (16) on root runs and leaves bit 4 clear on non-root runs.
    let packed_clusters = curve.packed_clusters();
    for (c, words) in curve.clusters.iter().zip(&packed_clusters) {
        let is_root = curve.runs[c.run as usize].root;
        assert_eq!((words[4] & 16) != 0, is_root);
    }

    // Verify collar buttress aspect ratio > 1.8 at collar vs ~1.0 near distal tip.
    let collar0 = collar_sample(
        &tree.roots[0],
        r0,
        &beech.traits.roots,
        beech.skeleton.seed,
        0,
    );
    let collar_load = crate::pipeline::surface::root_oval_load(collar0.radius, collar0.position.y);
    let collar_aspect = (1.0 + collar_load).sqrt();
    let distal_idx = tree.roots[0].samples.len() - 2;
    let distal_load = crate::pipeline::surface::root_oval_load(
        tree.roots[0].samples[distal_idx].radius,
        tree.roots[0].samples[distal_idx].position.y,
    );
    let distal_aspect = (1.0 + distal_load).sqrt();
    assert!(
        collar_aspect > 1.8 && (distal_aspect - 1.0).abs() < 0.05,
        "expected fluted collar (aspect={collar_aspect:.2}) tapering to round root (aspect={distal_aspect:.2})"
    );

    // Verify EXACT emitted fork area conservation `a_parent_emit² + a_child_emit² == a_before_emit²`
    // for EVERY fork (both engulfed `d_f <= d_collar` AND distal `d_f > d_collar`) alongside exact
    // collar section modulus `Σ a_emitted · b² == plate · r0³`:
    // - beech-40
    // - high-buttress undulation case (`seed = 1, r0 = 0.17, reach = 14, buttress = 10, forking = 3`)
    // - engulfed-fork collar case (`seed = 1, r0 = 0.35, forking = 3`, fork 0 at `0.30198 m < 0.315 m`)
    let check_exact_fork_conservation = |label: &str,
                                         test_tree: &Tree,
                                         rt: &RootTraits,
                                         seed: u32| {
        let runs = layout_roots(test_tree, rt, 0.80, &Collar::WOOD, seed).unwrap();
        let r0_t = test_tree.nodes[0].radius;
        let secs = collar_sections(r0_t, rt, seed);
        let zrt_scale = 2.5 * r0_t;
        let ridge_scale = zrt_scale * (0.20 + 0.80 * rt.exposure);
        let alpha_collar = 1.0 + rt.buttress;
        let d_collar = 0.90 * r0_t;
        let fork_blend = (0.45 * r0_t).max(0.06);
        let a_emit = |s: &RootSample| {
            let load = crate::pipeline::surface::root_oval_load(s.radius, s.position.y);
            s.radius / (1.0 + load).sqrt()
        };

        // Collar modulus must still hold to 1e-9 even with engulfed forks inside `d_collar`.
        let prims: Vec<_> = runs.iter().filter(|r| r.parent.is_none()).collect();
        let sum_emitted: f64 = prims
            .iter()
            .enumerate()
            .map(|(k, run)| {
                let c = collar_sample(run, r0_t, rt, seed, k);
                let a = a_emit(c);
                a * c.radius * c.radius
            })
            .sum();
        let target = rt.plate * r0_t.powi(3);
        let mod_rel = (sum_emitted - target).abs() / target;
        assert!(
            mod_rel < 1e-9,
            "{label}: collar section modulus violated with forks (rel={mod_rel:.3e})"
        );

        let mut forks_by_parent: Vec<Vec<&RootRun>> = vec![Vec::new(); secs.len()];
        for child in runs.iter().filter(|r| r.parent.is_some()) {
            forks_by_parent[child.parent.unwrap() as usize].push(child);
        }

        let mut checked = 0usize;
        let mut saw_engulfed = false;
        for (p_idx, p_forks) in forks_by_parent.iter().enumerate() {
            let parent = &runs[p_idx];
            let ku = p_idx as u64;
            let reach_var = 0.72 + 0.56 * root_unit(seed, ku, 7);
            let reach_m = rt.reach * r0_t * secs[p_idx].presence * reach_var;
            let d_end = d_collar + reach_m;
            let max_fork_d = d_collar + 0.65 * reach_m;
            let max_slots = ((d_end / FORK_SLOT_M).ceil() as u64).saturating_add(1);
            // Independently compute seeded `(d_f, rho_f)` for every fork slot on this primary.
            let mut seeded_slots: Vec<(f64, f64)> = Vec::new();
            for j in 0..max_slots {
                let jitter = (root_unit(seed, ku, 100 + j) * 2.0 - 1.0) * (0.20 * FORK_SLOT_M);
                let d_f = 0.30 + (j as f64) * FORK_SLOT_M + jitter;
                if d_f < MIN_FORK_D_M || d_f > max_fork_d {
                    continue;
                }
                let q = 3.0 * root_unit(seed, ku, 200 + j);
                if rt.forking <= q {
                    continue;
                }
                let p_fork = ((rt.forking - q) / 0.30).clamp(0.0, 1.0);
                let p_reach = ((max_fork_d - d_f) / 0.35).clamp(0.0, 1.0);
                let p_f = p_fork * p_reach;
                let s_f = 0.24 + 0.18 * root_unit(seed, ku, 300 + j);
                let rho_f = p_f * p_f * s_f;
                if rho_f > 1e-6 {
                    seeded_slots.push((d_f, rho_f));
                }
            }

            // Match each emitted fork to its independent seeded `rho_f` (never deriving `keep`
            // from emitted widths, which would mask parent/child base-width mismatches).
            let mut fork_data = Vec::with_capacity(p_forks.len());
            let mut prev_end = 0.0_f64;
            let mut keep_at_collar = 1.0_f64;
            for &child in p_forks {
                let c0 = &child.samples[0];
                let d_f = c0.along;
                if d_f <= d_collar {
                    saw_engulfed = true;
                }
                let &(_, rho_f) = seeded_slots
                    .iter()
                    .find(|&&(sd, _)| (sd - d_f).abs() < 1e-9)
                    .unwrap_or_else(|| {
                        panic!("{label}: emitted fork d_f={d_f} has no matching seeded slot")
                    });
                let p_at = parent
                    .samples
                    .iter()
                    .find(|s| {
                        (s.position.x - c0.position.x).hypot(s.position.z - c0.position.z) < 1e-6
                    })
                    .unwrap_or_else(|| panic!("{label}: missing parent station at fork d_f={d_f}"));
                let q_parent = p_at.position.y / p_at.radius;
                for sample in &child.samples {
                    assert!(
                        sample.position.y / sample.radius <= q_parent + 1e-9,
                        "{label}: fork emerges above the parent at {d_f}"
                    );
                }
                let a_child = a_emit(c0);
                let a_parent = a_emit(p_at);
                let keep_i = (1.0 - rho_f).sqrt();
                let blend_i = fork_blend.min((d_f - prev_end).max(STATION_EPS_M));
                let w_c = if d_collar >= d_f - 1e-9 {
                    1.0
                } else {
                    smoothstep(d_f - blend_i, d_f, d_collar)
                };
                keep_at_collar *= lerp(1.0, keep_i, w_c);
                prev_end = d_f;
                fork_data.push((
                    d_f,
                    a_parent,
                    a_child,
                    p_at.position.y / p_at.radius,
                    rho_f,
                    keep_i,
                ));
            }
            let a_base = secs[p_idx].width_a / keep_at_collar;
            let mut running_keep = 1.0_f64;
            for (d_f, a_parent, a_child, q_at, rho_f, keep_i) in fork_data {
                let s_f = (d_f - d_collar).max(0.0);
                let u_f = (s_f / reach_m).clamp(0.0, 1.0);
                let zrt_f = 0.3 + 0.7 * (-s_f / zrt_scale).exp_fixed();
                let alpha_f = 1.0 + (alpha_collar - 1.0) * (-s_f / ridge_scale).exp_fixed();
                let b_before = alpha_f * a_base * zrt_f * running_keep * tip_taper(u_f);
                let a_before = b_before / emitted_aspect(q_at);
                let sum_sq = a_parent * a_parent + a_child * a_child;
                let expected_sq = a_before * a_before;
                let rel = (sum_sq - expected_sq).abs() / expected_sq;
                assert!(
                    rel < 1e-9,
                    "{label} parent {p_idx} d_f={d_f:.4}: a_parent²+a_child² != a_before² (ratio={:.6}, rel={rel:.3e})",
                    sum_sq / expected_sq
                );
                let split_err = ((a_child * a_child) / sum_sq - rho_f).abs();
                assert!(
                    split_err < 1e-9,
                    "{label} parent {p_idx} d_f={d_f:.4}: emitted split {:.9} != seeded rho_f {rho_f:.9}",
                    (a_child * a_child) / sum_sq
                );
                running_keep *= keep_i;
                checked += 1;
            }
        }
        assert!(checked > 0, "{label}: expected emitted forks to verify");
        saw_engulfed
    };
    check_exact_fork_conservation("beech-40", tree, &beech.traits.roots, beech.skeleton.seed);
    let mut t_stress_fork = tree.clone();
    t_stress_fork.nodes[0].radius = 0.17;
    t_stress_fork.nodes[0].start_radius = 0.17;
    let rt_stress_fork = RootTraits {
        plate: 0.85,
        count: 6.0,
        buttress: 10.0,
        exposure: 0.5,
        reach: 14.0,
        sinuosity: 0.35,
        forking: 3.0,
        ..RootTraits::default()
    };
    check_exact_fork_conservation(
        "stress-buttress10-fork3",
        &t_stress_fork,
        &rt_stress_fork,
        1,
    );
    let mut t_engulfed = tree.clone();
    t_engulfed.nodes[0].radius = 0.35;
    t_engulfed.nodes[0].start_radius = 0.35;
    let mut rt_engulfed = Preset::OregonWhiteOak.parameters().traits.roots;
    rt_engulfed.forking = 3.0;
    rt_engulfed.reach = 10.0;
    let saw_engulfed =
        check_exact_fork_conservation("engulfed-collar-r035", &t_engulfed, &rt_engulfed, 1);
    assert!(
        saw_engulfed,
        "r0=0.35 forking=3 must exercise engulfed forks inside d_collar"
    );
    // Reviewer R4 oscillation counterexample (`seed = 1, r0 = 0.35, plate = 1, count = 1,
    // buttress = 0, reach = 1.1, forking = 3`): must conserve area and exact seeded split to 1e-9.
    let rt_osc = RootTraits {
        plate: 1.0,
        count: 1.0,
        buttress: 0.0,
        exposure: 0.5,
        reach: 1.1,
        sinuosity: 0.35,
        forking: 3.0,
        ..RootTraits::default()
    };
    let saw_osc = check_exact_fork_conservation("engulfed-r035-reach1_1", &t_engulfed, &rt_osc, 1);
    assert!(
        saw_osc,
        "r0=0.35 reach=1.1 must exercise engulfed fork conservation"
    );

    // Verify terminal cap vertices remain strictly < 0 even at max supported `cambialFluting = 1.0`
    // AND at tiny positive `reach = 0.0002` (sub-0.1 mm distal reach).
    let mut lobed = Preset::OregonWhiteOak.parameters();
    lobed.age = 25.0;
    lobed.surface.cambial_fluting = 1.0;
    let built_lobed = pipeline::build(&lobed, Request::mesh()).unwrap();
    let segs = lobed.surface.grown_segments();
    let (lobed_pos, _) = built_lobed
        .outputs
        .curve
        .as_ref()
        .unwrap()
        .rings(segs)
        .unwrap();
    let mut v_at = 0usize;
    for run in &built_lobed.outputs.curve.as_ref().unwrap().runs {
        let sides = run.sides(segs);
        let verts = run.count as usize * sides + 2;
        if run.root {
            // Check last ring + end cap vertex.
            let last_ring_start = v_at + (run.count as usize - 1) * sides;
            let end_cap_idx = v_at + verts - 1;
            for vi in (last_ring_start..last_ring_start + sides).chain(std::iter::once(end_cap_idx))
            {
                let y = lobed_pos[3 * vi + 1];
                assert!(
                    y < 0.0,
                    "lobed (0.9) root terminal vertex {vi} poked above ground: y={y}"
                );
            }
        }
        v_at += verts;
    }

    let mut tiny_reach = Preset::OregonWhiteOak.parameters();
    tiny_reach.age = 25.0;
    tiny_reach.traits.roots.reach = 0.0002;
    let built_tiny = pipeline::build(&tiny_reach, Request::mesh()).unwrap();
    for (ri, run) in built_tiny.skeleton.tree.roots.iter().enumerate() {
        let tip = run.samples.last().unwrap();
        assert!(
            tip.position.y + tip.radius * 1.9 < 0.0,
            "tiny-reach root {ri} lost buried terminal cap: y={}, r={}",
            tip.position.y,
            tip.radius
        );
    }

    // Non-flat sloped ground_y(x, z) callback test (20% grade in X, -10% in Z).
    let slope_fn = |x: f64, z: f64| 0.20 * x - 0.10 * z;
    let sloped = layout_roots_on_ground(
        tree,
        &beech.traits.roots,
        beech.traits.wood.coarse_root_ratio,
        &Collar::WOOD,
        beech.skeleton.seed,
        slope_fn,
    )
    .unwrap();
    assert!(!sloped.is_empty());
    assert_eq!(sloped.len(), tree.roots.len());
    let mut saw_uphill = false;
    let mut saw_downhill = false;
    for (ri, run) in sloped.iter().enumerate() {
        let last = run.samples.last().unwrap();
        let g_last = slope_fn(last.position.x, last.position.z);
        assert!(
            last.position.y + last.radius * 1.15 < g_last,
            "sloped root {ri} tip must bury below ground_y(x, z): y={:.4} r={:.4} g={:.4}",
            last.position.y,
            last.radius,
            g_last
        );
        saw_uphill |= g_last > 0.15;
        saw_downhill |= g_last < -0.15;
        // Compare the entire terrain offset, including sections already
        // buried on the flat. World y alone cannot measure conformance.
        let flat = &tree.roots[ri];
        assert_eq!(flat.samples.len(), run.samples.len());
        for (a, b) in flat.samples.iter().zip(&run.samples) {
            let offset = slope_fn(a.position.x, a.position.z);
            assert!(b.position.distance(a.position + Vec3::Y * offset) < 1e-9);
            assert_eq!(b.radius, a.radius);
        }
    }
    assert!(
        saw_uphill && saw_downhill,
        "sloped ground test must exercise both uphill and downhill roots"
    );
}

#[cfg(feature = "geometry")]
#[test]
fn root_limbs_have_zero_compliance_in_motion_hierarchy() {
    let mut oak = Preset::OregonWhiteOak.parameters();
    oak.age = 20.0;
    let built = pipeline::build(
        &oak,
        Request {
            motion: true,
            ..Request::drawn()
        },
    )
    .unwrap();
    let curve = built.outputs.curve.as_ref().unwrap();
    let hier = built.outputs.motion.as_ref().unwrap();
    assert_eq!(hier.limbs.len(), curve.runs.len());
    let leaves = &built.outputs.leaves.as_ref().unwrap().instances;
    assert!(!leaves.is_empty());
    assert_eq!(hier.foliage_limbs.len(), leaves.len());
    for &owner in &hier.foliage_limbs {
        assert!(!curve.runs[owner as usize].root, "leaf on root {owner}");
    }
    let mut root_count = 0usize;
    for (run, limb) in curve.runs.iter().zip(&hier.limbs) {
        if run.parent != u32::MAX && curve.runs[run.parent as usize].root {
            assert!(run.root, "shoot attached to root {}", run.parent);
        }
        if run.root {
            root_count += 1;
            assert_eq!(limb.compliance, 0.0, "root limb must have zero compliance");
            assert_ne!(
                limb.parent,
                u32::MAX,
                "root limb must attach to trunk or parent root"
            );
        }
    }
    assert!(
        root_count >= 7,
        "expected at least 7 root limbs, got {root_count}"
    );
}

#[cfg(feature = "geometry")]
#[test]
fn bark_distance_covers_the_exposed_root_crest() {
    let mut oak = Preset::OregonWhiteOak.parameters();
    oak.age = 120.0;
    let built = pipeline::build(&oak, Request::mesh()).unwrap();
    let curve = built.outputs.curve.as_ref().unwrap();
    let r = built.skeleton.tree.nodes[0].radius;
    let foot = &curve.run_points(&curve.runs[0])[0];
    assert_eq!(foot.normal, Vec3::X);
    assert_eq!(foot.binormal, -Vec3::Z);
    let mut worst = 0.0_f64;
    for run in curve.runs.iter().filter(|run| run.root) {
        for pair in curve.run_points(run).windows(2) {
            let (a, b) = (&pair[0], &pair[1]);
            let top_a = a.centre + a.normal * a.radius;
            let top_b = b.centre + b.normal * b.radius;
            if top_b.x.hypot(top_b.z) > r && top_b.y > 0.0 {
                worst = worst.max(top_b.distance(top_a) / (b.along - a.along));
            }
        }
    }
    assert!((0.99..=1.01).contains(&worst), "crest stretch {worst:.3}x");
}

#[test]
fn round_lateral_undulates_before_its_phase_dependent_dive() {
    // Far from the collar at half exposure, the axis averages grade.
    // At phase zero the dive spans u = 0.44..0.90, centred at 0.67.
    let roots = RootTraits {
        exposure: 0.5,
        sinuosity: 0.5,
        ..RootTraits::default()
    };
    let elevation = |angle: f64, u| {
        let d = angle / 3.60;
        root_q_rel(d, u, d, 0.01, 1.0, &roots, 0.0)
    };
    use std::f64::consts::PI;
    assert!((elevation(0.5 * PI, 0.25) - 0.32).abs() < 1e-9);
    assert!((elevation(1.5 * PI, 0.25) + 0.32).abs() < 1e-9);
    assert!((elevation(PI, 0.67) + 1.125).abs() < 1e-9);
}

#[cfg(feature = "geometry")]
#[test]
fn control_crests_and_forks_reach_beyond_the_flare_and_stay_grounded() {
    // The spread is measured in nominal flare radii: 2.5 for a crest, 0.4 of a
    // fork. Many a tree falls short: 14 of these 56 did before the crown stood
    // among neighbours, a rate that leaves fewer than 36 one time in twenty.
    // A tree none of whose roots shows is as short as can be.
    let presets = [
        Preset::Ordinary,
        Preset::OregonWhiteOak,
        Preset::EuropeanBeech,
        Preset::SilverBirch,
        Preset::NorwaySpruce,
        Preset::Telperion,
        Preset::Laurelin,
    ];
    let kinds = presets.len() as u32;
    let reach = |tree: u32| {
        let preset = presets[((tree - 1) % kinds) as usize];
        let mut family = crate::controls::family(preset);
        family.skeleton.seed = (tree - 1) / kinds + 1;
        let tree = pipeline::build(&family, Request::default())
            .unwrap()
            .skeleton
            .tree;
        let foot = tree.nodes[0].radius * family.surface.flare_radius;
        let mut primary = 0.0_f64;
        let mut fork_fraction = 0.0_f64;
        for run in &tree.roots {
            if run.parent.is_none() {
                let step = run.samples[1].position - run.samples[0].position;
                assert!(-step.y > 0.8 * step.length(), "{preset:?}: shallow entry");
            }
            let start = run.samples[0].along;
            let end = run.samples.last().unwrap();
            assert!(end.position.y + end.radius < 0.0, "{preset:?}: exposed tip");
            for s in &run.samples {
                // A raised crest may cross grade. Its underside must still touch soil.
                assert!(
                    s.position.y - s.radius < 0.0,
                    "{preset:?}: floating section"
                );
                let d = s.position.x.hypot(s.position.z) / foot;
                if d > 1.0 && s.position.y + s.radius > 0.0 {
                    if run.parent.is_some() {
                        fork_fraction = fork_fraction.max((s.along - start) / (end.along - start));
                    } else {
                        primary = primary.max(d);
                    }
                }
            }
        }
        worst_of([2.5 / primary, 0.4 / fork_fraction])
    };
    over_seeds("roots beyond the flare", 8 * kinds, 1., reach).holds(36, f64::INFINITY);
}

#[cfg(feature = "geometry")]
#[test]
fn trunk_buttress_scales_monotonically_from_sapling_to_mature_and_dormant_on_palm() {
    // 1) Dormant date-palm emits zero trunk collars.
    let mut palm = Preset::DatePalm.parameters();
    palm.age = 20.0;
    let built_palm = pipeline::build(&palm, Request::drawn()).unwrap();
    let palm_curve = built_palm.outputs.curve.as_ref().unwrap();
    assert!(
        palm_curve.collars.is_empty(),
        "date-palm must have zero trunk collars"
    );

    // 2) Sapling (10) -> mid-age (40) -> mature (120) monotonic buttress scaling,
    //    rib-vs-valley contrast at y = 0, exact dormancy above rise height, and
    //    strictly outward non-inverted normals on every trunk vertex.
    let mut prev_max_amp = 0.0_f32;
    let mut prev_max_rise = 0.0_f32;
    for age in [10.0, 40.0, 120.0] {
        let mut oak = Preset::OregonWhiteOak.parameters();
        oak.age = age;
        oak.skeleton.seed = 1;
        let built = pipeline::build(&oak, Request::drawn()).unwrap();
        let curve = built.outputs.curve.as_ref().unwrap();
        let r0 = built.skeleton.tree.nodes[0].radius;
        assert!(
            !curve.collars.is_empty(),
            "oak age {age} must populate trunk collars"
        );
        let max_amp = curve
            .collars
            .iter()
            .map(|c| c.amplitude)
            .fold(0.0_f32, f32::max);
        let max_rise = curve.collars.iter().map(|c| c.rise).fold(0.0_f32, f32::max);
        assert!(
            max_amp > prev_max_amp && max_rise > prev_max_rise,
            "oak age {age}: expected monotonic buttress growth (amp {max_amp} vs {prev_max_amp}, rise {max_rise} vs {prev_max_rise})"
        );
        prev_max_amp = max_amp;
        prev_max_rise = max_rise;

        // Sample trunk vertices via coarse_prefix (which tags each vertex's run index)
        // and verify on run 0 (the trunk):
        // - ground-level ribs strictly exceed valleys (no flat circular drum),
        // - no trunk vertex pinches below r0 at y = 0,
        // - no trunk vertex normal ever inverts inward.
        let coarse = curve
            .coarse_prefix(0.0, f64::max(0.005, 0.01 * r0))
            .unwrap();
        let mut ground_min = f64::INFINITY;
        let mut ground_max = 0.0_f64;
        for ((pos, nrm), &run_idx) in coarse
            .mesh
            .positions
            .chunks_exact(3)
            .zip(coarse.mesh.normals.chunks_exact(3))
            .zip(&coarse.vertex_runs)
        {
            if run_idx != 0 {
                continue;
            }
            let x = f64::from(pos[0]);
            let y = f64::from(pos[1]);
            let z = f64::from(pos[2]);
            let nx = f64::from(nrm[0]);
            let ny = f64::from(nrm[1]);
            let nz = f64::from(nrm[2]);
            let n_len = (nx * nx + ny * ny + nz * nz).sqrt();
            assert!(
                (n_len - 1.0).abs() < 1e-3,
                "oak age {age}: non-unit normal len {n_len}"
            );
            let r_xz = x.hypot(z);
            if y.abs() < 0.01 * max_rise as f64 && r_xz > 1e-4 {
                ground_min = ground_min.min(r_xz);
                ground_max = ground_max.max(r_xz);
                let out_dot = (x * nx + z * nz) / r_xz;
                assert!(
                    out_dot > 0.0,
                    "oak age {age}: inverted trunk normal at ground (out_dot={out_dot:.4})"
                );
            }
        }
        assert!(
            ground_min >= 0.98 * r0,
            "oak age {age}: valley radius {ground_min:.4} pinched below r0={r0:.4}"
        );
        assert!(
            ground_max > ground_min * 1.25,
            "oak age {age}: expected clear buttress rib vs valley relief (min={ground_min:.4}, max={ground_max:.4})"
        );
    }

    // 3) Every active woody preset builds non-empty collars with rib > valley contrast at y = 0.
    for preset in [
        Preset::Ordinary,
        Preset::OregonWhiteOak,
        Preset::EuropeanBeech,
        Preset::NorwaySpruce,
        Preset::SilverBirch,
        Preset::Telperion,
        Preset::Laurelin,
    ] {
        let mut fam = preset.parameters();
        fam.skeleton.seed = 1;
        fam.age = fam.age.min(40.0);
        let built = pipeline::build(&fam, Request::drawn()).unwrap();
        let curve = built.outputs.curve.as_ref().unwrap();
        assert!(
            !curve.collars.is_empty(),
            "{preset:?} must populate trunk collars"
        );
        let c0 = curve.collars[0];
        let peak = crate::pipeline::surface::buttress::eval(
            &curve.collars,
            0.0,
            Vec3::new(f64::from(c0.dir_x), 0.0, f64::from(c0.dir_z)),
            Vec3::new(-f64::from(c0.dir_z), 0.0, f64::from(c0.dir_x)),
        )
        .0;
        let min_around = (0..180)
            .map(|i| {
                let a = std::f64::consts::TAU * i as f64 / 180.0;
                let (s, c) = a.sin_cos();
                crate::pipeline::surface::buttress::eval(
                    &curve.collars,
                    0.0,
                    Vec3::new(c, 0.0, s),
                    Vec3::new(-s, 0.0, c),
                )
                .0
            })
            .fold(f64::INFINITY, f64::min);
        assert!(
            peak > min_around + 0.01,
            "{preset:?}: expected rib peak ({peak:.4}) well above recessed valley ({min_around:.4})"
        );
    }
}

#[cfg(feature = "geometry")]
#[test]
fn trunk_buttress_walks_continuously_with_plate_and_count() {
    let mut base = Preset::OregonWhiteOak.parameters();
    base.age = 20.0;
    base.skeleton.seed = 1;

    // Walking plate from 0 -> 0.02 -> 0.5 -> 1.0 transitions trunk ground radius smoothly.
    let ground_profile = |fam: &Family| -> Vec<f64> {
        let built = pipeline::build(fam, Request::drawn()).unwrap();
        let curve = built.outputs.curve.as_ref().unwrap();
        let trunk = &curve.runs[0];
        let p0 = curve
            .run_points(trunk)
            .iter()
            .find(|p| p.centre.y >= -1e-6)
            .unwrap();
        (0..64)
            .map(|k| {
                let a = std::f64::consts::TAU * k as f64 / 64.0;
                let (s, c) = a.sin_cos();
                let rad = Vec3::new(c, 0.0, s);
                let ar = Vec3::new(-s, 0.0, c);
                p0.radius
                    + crate::pipeline::surface::buttress::eval(&curve.collars, p0.centre.y, rad, ar)
                        .0
            })
            .collect()
    };

    let mut f0 = base.clone();
    f0.traits.roots.plate = 0.0;
    let mut f_eps = base.clone();
    f_eps.traits.roots.plate = 0.002;
    let p0 = ground_profile(&f0);
    let p_eps = ground_profile(&f_eps);
    let max_plate_jump = p0
        .iter()
        .zip(&p_eps)
        .map(|(a, b)| (a - b).abs())
        .fold(0.0_f64, f64::max);
    assert!(
        max_plate_jump < 0.005,
        "plate 0 -> 0.002 jumped trunk ground profile by {max_plate_jump:.5} m"
    );

    // Crossing an integer root count (5.999 -> 6.001) introduces the new rib continuously.
    let mut c_lo = base.clone();
    c_lo.traits.roots.count = 5.999;
    let mut c_hi = base.clone();
    c_hi.traits.roots.count = 6.001;
    let g_lo = ground_profile(&c_lo);
    let g_hi = ground_profile(&c_hi);
    let max_count_jump = g_lo
        .iter()
        .zip(&g_hi)
        .map(|(a, b)| (a - b).abs())
        .fold(0.0_f64, f64::max);
    assert!(
        max_count_jump < 0.001,
        "count 5.999 -> 6.001 jumped trunk ground profile by {max_count_jump:.5} m"
    );

    // Walking root reach across 0 -> 0.0002 -> 0.005 transitions trunk ribs and valley
    // flare continuously with zero jump at the zero-reach boundary.
    let mut r_zero = base.clone();
    r_zero.traits.roots.reach = 0.0;
    let mut r_tiny = base.clone();
    r_tiny.traits.roots.reach = 0.0002;
    let mut r_small = base.clone();
    r_small.traits.roots.reach = 0.005;
    let g_r0 = ground_profile(&r_zero);
    let g_rt = ground_profile(&r_tiny);
    let g_rs = ground_profile(&r_small);
    let max_reach_zero_jump = g_r0
        .iter()
        .zip(&g_rt)
        .map(|(a, b)| (a - b).abs())
        .fold(0.0_f64, f64::max);
    assert!(
        max_reach_zero_jump < 1e-4,
        "reach 0 -> 0.0002 jumped trunk ground profile by {max_reach_zero_jump:.6} m"
    );
    let max_reach_step_jump = g_rt
        .iter()
        .zip(&g_rs)
        .map(|(a, b)| (a - b).abs())
        .fold(0.0_f64, f64::max);
    assert!(
        max_reach_step_jump < 5e-4,
        "reach 0.0002 -> 0.005 jumped trunk ground profile by {max_reach_step_jump:.6} m"
    );

    // With active roots and `flare_radius == 1.0`, `flare_falloff` remains strictly dormant
    // (docs/parameters.md) and leaves collars and trunk vertices bit-identical.
    let mut f_short = base.clone();
    f_short.surface.flare_radius = 1.0;
    f_short.surface.flare_falloff = 0.04;
    let mut f_tall = f_short.clone();
    f_tall.surface.flare_falloff = 0.25;
    let b_short = pipeline::build(&f_short, Request::drawn()).unwrap();
    let b_tall = pipeline::build(&f_tall, Request::drawn()).unwrap();
    let c_short = b_short.outputs.curve.as_ref().unwrap();
    let c_tall = b_tall.outputs.curve.as_ref().unwrap();
    assert!(!c_short.collars.is_empty());
    assert_eq!(
        c_short.collars, c_tall.collars,
        "flare_falloff must be dormant when flare_radius == 1.0"
    );
    assert_eq!(
        ground_profile(&f_short),
        ground_profile(&f_tall),
        "trunk ground profile must not change with flare_falloff when flare_radius == 1.0"
    );
}
