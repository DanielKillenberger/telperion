use super::*;
use crate::{
    pipeline::{self, Request},
    presets::Preset,
    surface::CurveRun,
};

fn point(x: f64, y: f64, radius: f64) -> CurvePoint {
    CurvePoint {
        centre: Vec3::new(x, y, 0.0),
        radius,
        along: y,
        normal: Vec3::new(1.0, 0.0, 0.0),
        binormal: Vec3::new(0.0, 0.0, 1.0),
        sky_visibility: 1.0,
    }
}

fn run(first: u32, count: u32, parent: u32, largest_radius: f64) -> CurveRun {
    CurveRun {
        first,
        count,
        trunk: parent == u32::MAX,
        aerial: false,
        cut: false,
        dead: false,
        fibre: false,
        root: false,
        parent,
        section: None,
        largest_radius,
    }
}

/// A straight trunk of even girth, a limb from its middle that tapers past
/// the fit's radius, and a twig on the limb.
fn forked() -> Curve {
    let mut points: Vec<_> = (0..=10).map(|i| point(0.0, f64::from(i), 0.2)).collect();
    points.extend(
        (0..=4).map(|i| point(f64::from(i), 5.0 + f64::from(i), 0.1 - 0.02 * f64::from(i))),
    );
    points.extend((0..=2).map(|i| point(2.0, 7.0 + f64::from(i), 0.04)));
    Curve {
        points,
        runs: vec![
            run(0, 11, u32::MAX, 0.2),
            run(11, 5, 0, 0.1),
            run(16, 3, 1, 0.04),
        ],
        ..Curve::default()
    }
}

fn oak() -> Curve {
    let mut family = Preset::OregonWhiteOak.parameters();
    family.age = 15.0;
    let request = Request {
        curve: true,
        ..Request::default()
    };
    let outputs = pipeline::build(&family, request).unwrap().outputs;
    outputs.curve.expect("a curve request returns the curve")
}

#[test]
fn a_straight_trunk_is_one_capsule_and_a_limb_hangs_from_it() {
    let fit = Fit {
        min_radius: 0.05,
        max_order: 1,
        segment_error: 0.01,
    };
    let capsules = super::fit(&forked(), fit).unwrap();
    let trunk: Vec<_> = capsules.iter().filter(|c| c.run == 0).collect();
    assert_eq!(trunk.len(), 1, "an even straight trunk needs one capsule");
    assert_eq!(trunk[0].a, Vec3::new(0.0, 0.0, 0.0));
    assert_eq!(trunk[0].b, Vec3::new(0.0, 10.0, 0.0));
    assert!((trunk[0].radius - 0.2).abs() < 1e-12);
    assert_eq!((trunk[0].parent, trunk[0].order), (u32::MAX, 0));
    let limb: Vec<_> = capsules.iter().filter(|c| c.run == 1).collect();
    // Rings of 0.10, 0.08 and 0.06 reach the radius; 0.04 and 0.02 do not.
    assert_eq!(limb.last().unwrap().b, Vec3::new(2.0, 7.0, 0.0));
    assert_eq!(
        limb[0].parent, 0,
        "the limb's first capsule hangs from the trunk's"
    );
    assert!(limb.iter().all(|c| c.order == 1));
    assert!(
        capsules.iter().all(|c| c.run != 2),
        "the twig is past the order"
    );
}

#[test]
fn every_capsule_holds_its_rings_and_fits_them_within_the_error() {
    let curve = oak();
    let fit = Fit::default();
    let capsules = super::fit(&curve, fit).unwrap();
    assert!(
        capsules.iter().any(|c| c.run == 0),
        "the trunk carries capsules"
    );
    assert!(
        capsules.iter().any(|c| c.order == 1),
        "a scaffold carries capsules"
    );
    for (i, c) in capsules.iter().enumerate() {
        let run = &curve.runs[c.run as usize];
        let rings = curve.run_points(run);
        let from = rings.iter().position(|p| p.centre == c.a).unwrap();
        let to = from + rings[from..].iter().position(|p| p.centre == c.b).unwrap();
        let covered = &rings[from..=to];
        for p in covered {
            let reach = off_segment(p.centre, c.a, c.b) + p.radius;
            assert!(reach <= c.radius + 1e-12, "capsule {i} leaves a ring out");
        }
        let thinnest = covered.iter().map(|p| p.radius).fold(f64::MAX, f64::min);
        let single = to == from + 1;
        assert!(single || c.radius - thinnest <= fit.segment_error + 1e-12);
        let parent_ok = c.parent == u32::MAX || (c.parent as usize) < capsules.len();
        assert!(parent_ok && c.parent != i as u32);
    }
    let rooted = capsules.iter().filter(|c| c.parent == u32::MAX).count();
    let roots = curve.runs.iter().filter(|r| r.parent == u32::MAX).count();
    assert!(
        rooted <= roots,
        "only a root run's first capsule has no parent"
    );
}

#[test]
fn a_fit_repeats_and_its_controls_change_it_by_degree() {
    let curve = oak();
    let fit = Fit::default();
    assert_eq!(
        super::fit(&curve, fit).unwrap(),
        super::fit(&curve, fit).unwrap()
    );
    let coarse = super::fit(
        &curve,
        Fit {
            segment_error: 0.08,
            ..fit
        },
    )
    .unwrap();
    let fine = super::fit(
        &curve,
        Fit {
            segment_error: 0.005,
            ..fit
        },
    )
    .unwrap();
    assert!(
        coarse.len() < fine.len(),
        "a looser fit needs fewer capsules"
    );
    let deep = super::fit(
        &curve,
        Fit {
            max_order: 4,
            min_radius: 0.01,
            ..fit
        },
    )
    .unwrap();
    assert!(deep.len() > fine.len().min(coarse.len()));
    let trunk_only = super::fit(
        &curve,
        Fit {
            min_radius: 1e3,
            ..fit
        },
    )
    .unwrap();
    assert!(!trunk_only.is_empty() && trunk_only.iter().all(|c| c.run == 0));
}

#[test]
fn a_control_the_fit_cannot_read_is_refused_by_name() {
    let curve = forked();
    let refused = |fit: Fit| match super::fit(&curve, fit).unwrap_err() {
        Error::InvalidValue { field, .. } => field,
        other => panic!("{other:?}"),
    };
    let fit = Fit::default();
    assert_eq!(
        refused(Fit {
            min_radius: -1.0,
            ..fit
        }),
        "fit.min_radius"
    );
    assert_eq!(
        refused(Fit {
            min_radius: f64::NAN,
            ..fit
        }),
        "fit.min_radius"
    );
    assert_eq!(
        refused(Fit {
            segment_error: 0.0,
            ..fit
        }),
        "fit.segment_error"
    );
    assert_eq!(
        refused(Fit {
            segment_error: f64::INFINITY,
            ..fit
        }),
        "fit.segment_error"
    );
    let mut looped = forked();
    looped.runs[0].parent = 2;
    assert_eq!(
        super::fit(&looped, fit).unwrap_err(),
        Error::InvalidInput("curve run parents")
    );
}

#[test]
fn orders_count_parent_hops_whatever_the_run_order() {
    let mut curve = forked();
    assert_eq!(orders(&curve).unwrap(), [0, 1, 2]);
    // The twig listed before its limb still counts two hops.
    curve.runs.swap(1, 2);
    curve.runs[1].parent = 2;
    assert_eq!(orders(&curve).unwrap(), [0, 2, 1]);
}

#[test]
fn a_kept_limb_always_carries_its_rings_that_reach_the_radius() {
    let fit = Fit {
        min_radius: 0.03,
        max_order: 2,
        segment_error: 0.01,
    };
    // One ring reaches the radius: the limb carries it as a sphere.
    let mut curve = forked();
    curve.points[16].radius = 0.04;
    curve.points[17].radius = 0.02;
    curve.points[18].radius = 0.01;
    let twig: Vec<_> = super::fit(&curve, fit)
        .unwrap()
        .into_iter()
        .filter(|c| c.run == 2)
        .collect();
    assert_eq!(twig.len(), 1);
    assert_eq!(
        (twig[0].a, twig[0].b),
        (curve.points[16].centre, curve.points[16].centre)
    );
    assert!((twig[0].radius - 0.04).abs() < 1e-12);
    // A narrow socket before the rings that reach it: they start after it.
    curve.points[16].radius = 0.02;
    curve.points[17].radius = 0.04;
    curve.points[18].radius = 0.04;
    let twig: Vec<_> = super::fit(&curve, fit)
        .unwrap()
        .into_iter()
        .filter(|c| c.run == 2)
        .collect();
    assert_eq!(twig.len(), 1);
    assert_eq!(
        (twig[0].a, twig[0].b),
        (curve.points[17].centre, curve.points[18].centre)
    );
}

#[test]
fn a_run_whose_points_lie_past_the_curve_is_refused_by_name() {
    let mut curve = forked();
    curve.runs[2].count = 4;
    let refused = Error::InvalidInput("curve run points");
    assert_eq!(super::fit(&curve, Fit::default()).unwrap_err(), refused);
    assert_eq!(scaffold(&curve, Fit::default()).unwrap_err(), refused);
    curve.runs[2] = run(u32::MAX, 2, 1, 0.04);
    assert_eq!(super::fit(&curve, Fit::default()).unwrap_err(), refused);
}

#[test]
fn fit_diagnosed_reports_measured_excess_including_two_ring_spans_and_spheres() {
    // Empty curve: zero capsules, no error value.
    let empty = super::fit_diagnosed(&Curve::default(), Fit::default()).unwrap();
    assert!(empty.capsules.is_empty());
    assert_eq!(empty.max_fit_error, None);

    // Single-ring sphere: zero excess.
    let sphere_curve = Curve {
        points: vec![point(0.0, 0.0, 0.12)],
        runs: vec![run(0, 1, u32::MAX, 0.12)],
        ..Curve::default()
    };
    let sphere = super::fit_diagnosed(&sphere_curve, Fit::default()).unwrap();
    assert_eq!(sphere.capsules.len(), 1);
    assert_eq!(sphere.capsules[0].a, sphere.capsules[0].b);
    assert_eq!(sphere.max_fit_error, Some(0.0));

    // Steeply tapered two-ring span whose actual excess (0.14 m) exceeds the 0.02 m target.
    let tapered_curve = Curve {
        points: vec![point(0.0, 0.0, 0.24), point(0.0, 1.0, 0.10)],
        runs: vec![run(0, 2, u32::MAX, 0.24)],
        ..Curve::default()
    };
    let fit = Fit::default();
    let tapered = super::fit_diagnosed(&tapered_curve, fit).unwrap();
    assert_eq!(tapered.capsules.len(), 1);
    let err = tapered.max_fit_error.expect("measured error");
    assert!(
        (err - 0.14).abs() < 1e-12,
        "expected 0.14 m actual excess, got {err}"
    );
    assert!(
        err > fit.segment_error,
        "must report actual excess, not target"
    );

    // Full oak curve: independently recompute max radial excess from covered rings
    // and verify ordinary `fit()` matches `fit_diagnosed().capsules`.
    let curve = oak();
    let diagnosed = super::fit_diagnosed(&curve, fit).unwrap();
    assert_eq!(diagnosed.capsules, super::fit(&curve, fit).unwrap());
    let mut expected_max = 0.0_f64;
    for c in &diagnosed.capsules {
        let rings = curve.run_points(&curve.runs[c.run as usize]);
        let from = rings.iter().position(|p| p.centre == c.a).unwrap();
        let to = from + rings[from..].iter().position(|p| p.centre == c.b).unwrap();
        let thinnest = rings[from..=to]
            .iter()
            .map(|p| p.radius)
            .fold(f64::MAX, f64::min);
        expected_max = expected_max.max((c.radius - thinnest).max(0.0));
    }
    let measured = diagnosed.max_fit_error.expect("non-empty oak fit");
    assert!(
        (measured - expected_max).abs() < 1e-12,
        "measured {measured} vs recomputed {expected_max}"
    );
}
