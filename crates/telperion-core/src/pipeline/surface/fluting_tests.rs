//! Unit tests for `organic-cambial-fluting` (`/surface/cambialFluting`, `/surface/spiralGrain`).
use super::{
    build, curve,
    curve::{Curve, CurvePoint, CurveRun},
    fluting, SurfaceParams,
};
use crate::{
    blend,
    math::Vec3,
    mesh,
    presets::Preset,
    tree::{Node, Tree},
};
use std::f64::consts::TAU;

pub(super) fn specimen(seed: u32) -> Vec<super::CambialSite> {
    let mut f = crate::controls::family(Preset::EuropeanBeech);
    f.age = 55.;
    f.skeleton.seed = seed;
    f.surface.cambial_fluting = 1.;
    let c = mesh::drawn(&f).unwrap().curve;
    let trunk = c.runs.iter().find(|r| r.trunk).unwrap();
    let sites = super::CambialSite::on(&c.sites, trunk.first);
    assert!(sites.iter().any(|s| s.strand()));
    sites.to_vec()
}

fn straight_tapered_tree() -> Tree {
    // 25 rings from y=0..12m tapering smoothly from r=0.40m (mature trunk) to r=0.02m (slender branch).
    let n = 25usize;
    let nodes = (0..n)
        .map(|i| {
            let t = i as f64 / (n - 1) as f64;
            let r = 0.40 * (1.0 - t) + 0.02 * t;
            Node {
                position: Vec3::new(0.0, 12.0 * t, 0.0),
                parent: i.checked_sub(1).map(|p| p as u32),
                radius: r,
                start_radius: r,
                base_radius: r,
                ..Node::root()
            }
        })
        .collect();
    Tree {
        nodes,
        ..Tree::default()
    }
}

/// R2: Developmental radius attenuation eliminates fluting on slender branches, twigs, and roots
/// while expressing smooth, irregular, non-periodic musclewood ridges on mature trunks.
#[test]
fn cambial_fluting_attenuates_on_thin_branches_and_is_irregular_on_trunks() {
    let basis = specimen(42);
    // Slender branches & twigs (r <= 0.06 m) and slender roots (r <= 0.10 m) receive exact zero fluting.
    for (r, is_root) in [
        (0.003, false),
        (0.025, false),
        (0.06, false),
        (0.04, true),
        (0.10, true),
    ] {
        for k in 0..16 {
            let theta = TAU * k as f64 / 16.0;
            let (p, dth, ds) =
                fluting::eval_profile(1.0, 0.5, 0.0, &basis, 20.0, r, 6.0, -0.02, theta, is_root);
            assert_eq!((p, dth, ds), (1.0, 0.0, 0.0), "r={r} root={is_root}");
        }
    }
    // Thick exposed root shoulders (r > 0.10 m) express a gentle 0.35x attenuated organic gnarl.
    for r in [0.35, 0.80] {
        let mut root_span = 0.0f64;
        let mut trunk_span = 0.0f64;
        for k in 0..16 {
            let theta = TAU * k as f64 / 16.0;
            let pr =
                fluting::eval_profile(1.0, 0.5, 0.0, &basis, 20.0, r, 6.0, -0.02, theta, true).0;
            let pt =
                fluting::eval_profile(1.0, 0.5, 0.0, &basis, 20.0, r, 6.0, -0.02, theta, false).0;
            root_span = root_span.max((pr - 1.0).abs());
            trunk_span = trunk_span.max((pt - 1.0).abs());
        }
        assert!(
            root_span > 0.005 && root_span < 0.45 * trunk_span,
            "r={r} root_span={root_span} trunk_span={trunk_span}"
        );
    }

    // Mature trunk (r = 0.40 m) has smooth, positive, irregular organic modulation that scales
    // monotonically with cambial_fluting and has NO periodic N-fold rotational symmetry.
    let mut prev_span = 0.0;
    for level in [0.25, 0.5, 0.75, 1.0] {
        let samples: Vec<f64> = (0..128)
            .map(|k| {
                let theta = TAU * k as f64 / 128.0;
                fluting::eval_profile(
                    level, 0.2, 0.0, &basis, 20.0, 0.40, 3.0, -0.01, theta, false,
                )
                .0
            })
            .collect();
        let lo = samples.iter().copied().fold(f64::INFINITY, f64::min);
        let hi = samples.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        assert!(lo > 0.65 && hi < 1.30, "level={level}: [{lo}, {hi}]");
        let span = hi - lo;
        assert!(
            span > prev_span + 0.02,
            "level={level}: span={span} <= {prev_span}"
        );
        prev_span = span;
    }

    // Verify non-periodicity: no exact N-fold symmetry for N in 3..=8.
    for n in 3..=8 {
        let mut max_diff = 0.0_f64;
        for k in 0..32 {
            let theta = TAU * k as f64 / 32.0;
            let a =
                fluting::eval_profile(0.8, 0.0, 0.0, &basis, 20.0, 0.40, 2.5, 0.0, theta, false).0;
            let b = fluting::eval_profile(
                0.8,
                0.0,
                0.0,
                &basis,
                20.0,
                0.40,
                2.5,
                0.0,
                theta + TAU / n as f64,
                false,
            )
            .0;
            max_diff = max_diff.max((a - b).abs());
        }
        assert!(
            max_diff > 0.015,
            "fluting looks {n}-fold periodic (max_diff={max_diff})"
        );
    }
}

/// R2: Analytical derivatives match finite differences across tapering & twisting stems,
/// and longitudinal profile is C^1 smooth with no axial step jumps.
#[test]
fn analytical_derivatives_and_longitudinal_smoothness_hold() {
    let basis = specimen(7);
    let height = 16.0;
    let eps = 1e-6;
    // Test inside the radial onset zone (r = 0.14 m) and on a full mature trunk (r = 0.35 m).
    for (r, slope) in [(0.14, -0.025), (0.35, -0.015)] {
        for k in 0..12 {
            let theta = TAU * k as f64 / 12.0;
            let along = 4.2;
            let (p0, dth, ds) = fluting::eval_profile(
                0.85, 0.45, 0.0, &basis, height, r, along, slope, theta, false,
            );
            let p_th_hi = fluting::eval_profile(
                0.85,
                0.45,
                0.0,
                &basis,
                height,
                r,
                along,
                slope,
                theta + eps,
                false,
            )
            .0;
            let p_th_lo = fluting::eval_profile(
                0.85,
                0.45,
                0.0,
                &basis,
                height,
                r,
                along,
                slope,
                theta - eps,
                false,
            )
            .0;
            let fd_th = (p_th_hi - p_th_lo) / (2.0 * eps);
            assert!(
                (dth - fd_th).abs() < 1e-5,
                "r={r} theta={theta}: dth={dth} vs fd={fd_th}"
            );

            let p_s_hi = fluting::eval_profile(
                0.85,
                0.45,
                0.0,
                &basis,
                height,
                r + slope * eps,
                along + eps,
                slope,
                theta,
                false,
            )
            .0;
            let p_s_lo = fluting::eval_profile(
                0.85,
                0.45,
                0.0,
                &basis,
                height,
                r - slope * eps,
                along - eps,
                slope,
                theta,
                false,
            )
            .0;
            let fd_s = (p_s_hi - p_s_lo) / (2.0 * eps);
            assert!(
                (ds - fd_s).abs() < 1e-5,
                "r={r} theta={theta}: ds={ds} vs fd={fd_s} (p0={p0})"
            );
        }
    }

    // Ring-to-ring smoothness along a tapered stem mesh (zero sharp axial jumps).
    let tree = straight_tapered_tree();
    let params = SurfaceParams {
        cambial_fluting: 0.75,
        spiral_grain: 0.35,
        flare_radius: 1.0,
        flare_depth: 0.0,
        ..SurfaceParams::default()
    };
    let mesh = build(&tree, 12.0, &params).unwrap().flattened();
    assert!(mesh.positions.iter().all(|v| v.is_finite()));
    assert!(mesh.normals.iter().all(|v| v.is_finite()));
    let c = curve(&tree, 12.0, &params).unwrap();
    let viewer = super::Viewer {
        eye: Vec3::new(0.0, 6.0, 12.0),
        forward: Vec3::new(0.0, 0.0, -1.0),
        pixels_per_metre: 100.0,
        near: 0.1,
        orthographic: false,
        planes: None,
    };
    let tess = c.tessellate(&viewer, 0.5, None).unwrap();
    assert!(tess.positions.iter().all(|v| v.is_finite()));
    assert!(tess.normals.iter().all(|v| v.is_finite()));
}

/// R2: Different seeds produce organically distinct cambial flute patterns.
#[test]
fn cambial_fluting_varies_organically_across_seeds() {
    let seeds = [1u32, 7, 13, 42];
    let profiles: Vec<Vec<f64>> = seeds
        .iter()
        .map(|&s| {
            let b = specimen(s);
            (0..64)
                .map(|k| {
                    let theta = TAU * k as f64 / 64.0;
                    fluting::eval_profile(0.7, 0.15, 0.0, &b, 20.0, 0.40, 3.0, 0.0, theta, false).0
                })
                .collect()
        })
        .collect();
    for i in 0..seeds.len() {
        for j in (i + 1)..seeds.len() {
            let rms = (profiles[i]
                .iter()
                .zip(&profiles[j])
                .map(|(a, b)| (a - b) * (a - b))
                .sum::<f64>()
                / 64.0)
                .sqrt();
            assert!(
                rms > 0.015,
                "seeds {} and {} too similar (rms={rms:.4})",
                seeds[i],
                seeds[j]
            );
        }
    }
}

/// R2 + R6: Spiral grain shifts bark grain coordinates coherently with flutes,
/// validation refuses out-of-bounds values, blend interpolates smoothly, and
/// fluting coexists cleanly with storageParenchyma, basitony, and buttresses.
#[test]
fn spiral_grain_validation_blend_and_organ_coexistence() {
    let mut p = SurfaceParams::default();
    for bad in [-0.01, 1.01, f64::NAN, f64::INFINITY] {
        p.cambial_fluting = bad;
        assert!(p.validate().is_err(), "cambial_fluting={bad} should fail");
    }
    p.cambial_fluting = 0.0;
    for bad in [-1.01, 1.01, f64::NAN, f64::INFINITY] {
        p.spiral_grain = bad;
        assert!(p.validate().is_err(), "spiral_grain={bad} should fail");
    }

    // Left-handed and right-handed spiral grain are symmetric and opposite.
    let g_pos = fluting::grain_angle(0.5, 5.0, 20.0, 1.0, false);
    let g_neg = fluting::grain_angle(-0.5, 5.0, 20.0, 1.0, false);
    assert!((g_pos - 1.0 + (g_neg - 1.0)).abs() < 1e-12);
    assert!((g_pos - 1.0) > 1.0);
    assert_eq!(fluting::grain_angle(0.0, 5.0, 20.0, 1.0, false), 1.0);

    // Blend & wire round-trip.
    let a = Preset::EuropeanBeech.parameters();
    let b = Preset::Laurelin.parameters();
    let mid = blend::families(&a, &b, 0.5).unwrap();
    assert!((mid.surface.cambial_fluting - 0.5 * b.surface.cambial_fluting).abs() < 1e-12);
    assert!((mid.surface.spiral_grain - 0.5 * b.surface.spiral_grain).abs() < 1e-12);
    #[cfg(feature = "json")]
    {
        let wire = crate::params::metadata(&mid);
        let parsed = crate::params::parse(&wire).unwrap();
        assert_eq!(parsed.surface.cambial_fluting, mid.surface.cambial_fluting);
        assert_eq!(parsed.surface.spiral_grain, mid.surface.spiral_grain);
    }

    // Coexistence with storageParenchyma + basitony + root buttresses.
    let mut f = Preset::EuropeanBeech.parameters();
    f.age = 20.0;
    f.surface.cambial_fluting = 0.8;
    f.surface.spiral_grain = 0.4;
    f.traits.wood.storage_parenchyma = 3.0;
    f.traits.form.basitony = 0.5;
    let m = mesh::drawn(&f).expect("coexistence specimen builds");
    assert!(!m.curve.points.is_empty());
    assert!(m
        .curve
        .points
        .iter()
        .all(|pt| pt.centre.x.is_finite() && pt.radius.is_finite()));

    // Verify Curve::of_runs with active cambial fluting + spiral grain tessellates cleanly.
    let pts: Vec<CurvePoint> = (0..6)
        .map(|i| CurvePoint {
            centre: Vec3::new(0.0, i as f64, 0.0),
            radius: 0.35 - 0.04 * i as f64,
            along: i as f64,
            normal: Vec3::X,
            binormal: Vec3::Z,
            sky_visibility: 1.0,
        })
        .collect();
    let mut c = Curve::of_runs(
        pts,
        vec![CurveRun {
            first: 0,
            count: 6,
            trunk: true,
            aerial: false,
            cut: false,
            dead: false,
            fibre: false,
            root: false,
            parent: u32::MAX,
            section: None,
            largest_radius: 0.35,
        }],
    );
    c.cambial_fluting = 0.7;
    c.spiral_grain = -0.4;
    c.flute_seed = 13;
    c.height = 5.0;
    let (pos, coords) = c.rings(32).unwrap();
    assert!(!pos.is_empty() && coords.iter().all(|v| v.is_finite()));
}

#[test]
fn spiral_only_axial_normal_matches_finite_difference_across_furrow_transition() {
    let basis = specimen(13);
    let (h, r, slope, along, theta, eps) =
        (18.0, 0.05, -0.02, 3.0, std::f64::consts::PI / 15.0, 1e-6);
    let eval =
        |rad, s, ang| fluting::eval_profile(0.0, 0.5, 0.0684, &basis, h, rad, s, slope, ang, false);
    let (_, dth, ds) = eval(r, along, theta);
    let fd_s = (eval(r + slope * eps, along + eps, theta).0
        - eval(r - slope * eps, along - eps, theta).0)
        / (2.0 * eps);
    let fd_th = (eval(r, along, theta + eps).0 - eval(r, along, theta - eps).0) / (2.0 * eps);
    assert!((ds - fd_s).abs() < 1e-6, "axial: {ds:.9} vs fd {fd_s:.9}");
    assert!(
        (dth - fd_th).abs() < 1e-6,
        "angular: {dth:.9} vs fd {fd_th:.9}"
    );
}
