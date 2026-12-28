//! The plan's error bounds where the outline is not a plain circle or the
//! stretch not a plain arc (fn-208 review: lobes, twist, parallel tangents).
use super::*;
use crate::pipeline::surface::curve::{CurveRun, CLUSTER};

/// The most a polygon of `n` sides through the lobed outline
/// `ρ(1 + d·cos(kθ))` stands off it, in the outline's own units: each
/// outline point's distance from the chord of its side.
fn polygon_error(rho: f64, cambial_fluting: f64, seed: u32, n: u32) -> f64 {
    let basis = crate::pipeline::surface::fluting_tests::specimen(seed);
    let at = |t: f64| {
        let p = crate::pipeline::surface::fluting::eval_profile(
            cambial_fluting,
            0.0,
            0.0,
            &basis,
            10.0,
            0.40,
            2.0,
            0.0,
            t,
            false,
        )
        .0;
        let r = rho * p;
        Vec3::new(r * t.cos(), r * t.sin(), 0.0)
    };
    let step = std::f64::consts::TAU / f64::from(n);
    let mut worst = 0.0f64;
    for side in 0..n {
        let (t0, t1) = (step * f64::from(side), step * f64::from(side + 1));
        let (a, b) = (at(t0), at(t1));
        let along = (b - a).normalized();
        for k in 1..64 {
            let p = at(t0 + (t1 - t0) * f64::from(k) / 64.0) - a;
            worst = worst.max((p - along * p.dot(along)).length());
        }
    }
    worst
}

#[test]
fn a_lobed_ring_takes_the_sides_its_outline_needs() {
    for (rho, fluting) in [(2.0, 1.0), (40.0, 0.5), (300.0, 0.85)] {
        let (depth, bend) =
            crate::pipeline::surface::fluting::ring_depth_and_bend(fluting, 0.0, 0.40, false);
        let n = sides(rho * (1.0 + depth), 0.25, bend);
        let off = polygon_error(rho, fluting, 42, n);
        assert!(
            off <= 0.25,
            "fluting {fluting} at {rho} px: {n} sides stand {off} px off"
        );
    }
}

fn straight(count: usize, length: f64) -> Vec<CurvePoint> {
    (0..count)
        .map(|i| {
            let along = length * i as f64 / (count - 1) as f64;
            CurvePoint {
                centre: Vec3::new(0.0, along, 0.0),
                radius: 0.1,
                along,
                normal: Vec3::new(1.0, 0.0, 0.0),
                binormal: Vec3::new(0.0, 0.0, -1.0),
                sky_visibility: 1.0,
            }
        })
        .collect()
}

#[test]
fn twisting_lobes_keep_the_rings_that_hold_their_turn() {
    let mut points = straight(CLUSTER, 1.0);
    for p in &mut points {
        p.radius = 0.25;
    }
    let run = CurveRun {
        first: 0,
        count: CLUSTER as u32,
        trunk: true,
        aerial: false,
        cut: false,
        dead: false,
        fibre: false,
        root: false,
        parent: u32::MAX,
        section: None,
        largest_radius: 0.25,
    };
    let mut curve = Curve::of_runs(points, vec![run]);
    let round = curve.clusters[0].errors;
    assert!(
        round.iter().all(|&e| e < 1e-9),
        "a straight round run has no error: {round:?}"
    );
    (curve.cambial_fluting, curve.spiral_grain) = (0.85, 0.5);
    let mut made = Vec::new();
    super::super::super::clusters(&curve, 0, &run, &mut made);
    let twisted = made[0].errors;
    // Skipping half the turn's rings on a mature trunk (`r = 0.25 m`, full weight)
    // leaves the flutes' depth in doubt: 0.25 m × 0.24 × 0.85 × 1.16 × 2 ≈ 0.118 m.
    assert!(
        twisted[LEVELS - 1] > 0.04,
        "the twist was not measured: {twisted:?}"
    );
    assert!(twisted[1] > 0.0 && twisted[1] < twisted[LEVELS - 1]);
    // Slender branches below CAMBIAL_R_LO stay strictly unfluted (zero twist error).
    let mut slender_points = straight(CLUSTER, 1.0);
    for p in &mut slender_points {
        p.radius = 0.04;
    }
    let slender_run = CurveRun {
        largest_radius: 0.04,
        ..run
    };
    let mut slender = Curve::of_runs(slender_points, vec![slender_run]);
    (slender.cambial_fluting, slender.spiral_grain) = (0.85, 0.5);
    let mut slender_made = Vec::new();
    super::super::super::clusters(&slender, 0, &slender_run, &mut slender_made);
    assert!(
        slender_made[0].errors.iter().all(|&e| e < 1e-9),
        "slender branch below CAMBIAL_R_LO must have zero twist error: {:?}",
        slender_made[0].errors
    );
}

#[test]
fn parallel_tangents_on_a_bent_stretch_are_still_cut() {
    // The middle stretch of (-1,-1), (0,0), (1,0), (2,1): both ends' tangents
    // point along (cos π/8, sin π/8), but the Hermite curve between them
    // bends off the chord by 36 mm.
    let tangent = Vec3::new(
        (std::f64::consts::PI / 8.0).cos(),
        (std::f64::consts::PI / 8.0).sin(),
        0.0,
    );
    let normal = Vec3::new(0.0, 0.0, 1.0).cross(tangent);
    let point = |x: f64, y: f64| CurvePoint {
        centre: Vec3::new(x, y, 0.0),
        radius: 0.01,
        along: x,
        normal,
        binormal: tangent.cross(normal),
        sky_visibility: 1.0,
    };
    let (a, b) = (point(0.0, 0.0), point(1.0, 0.0));
    assert!(super::tangent(&a).distance(tangent) < 1e-12);
    let viewer = Viewer {
        eye: Vec3::new(0.5, 0.0, 10.0),
        forward: Vec3::new(0.0, 0.0, -1.0),
        pixels_per_metre: 1000.0,
        near: 0.01,
        orthographic: true,
        planes: None,
    };
    let m = pieces(&a, &b, &viewer, 0.25, 0.0);
    let worst = (0..=200)
        .map(|k| {
            let t = f64::from(k) / 200.0;
            let p = hermite(&a, &b, t).centre;
            // The piece's chord this point falls on.
            let j = ((t * m as f64).floor() as usize).min(m - 1);
            let (c0, c1) = (
                hermite(&a, &b, j as f64 / m as f64).centre,
                hermite(&a, &b, (j + 1) as f64 / m as f64).centre,
            );
            let along = (c1 - c0).normalized();
            let q = p - c0;
            (q - along * q.dot(along)).length()
        })
        .fold(0.0, f64::max);
    assert!(
        worst * 1000.0 <= 0.25,
        "{m} pieces stand {} px off",
        worst * 1000.0
    );
}

#[test]
fn tighter_piece_count_holds_the_chord_error_at_fluted_elbows() {
    let mut pair = straight(2, 1.0);
    let mut saved = false;
    for (start, end) in [(0.4, 0.4), (0.25, -0.5), (0.0, 0.2), (-0.6, 0.9)] {
        for (point, angle) in pair.iter_mut().zip([start, end]) {
            let (s, c) = f64::sin_cos(angle);
            point.normal = Vec3::new(c, -s, 0.0);
        }
        let (a, b) = (&pair[0], &pair[1]);
        for pixels in [2.0, 8.5, 20.0, 50.0, 500.0, 2000.0] {
            let viewer = Viewer {
                eye: Vec3::Z,
                forward: Vec3::Z * -1.0,
                pixels_per_metre: pixels,
                near: 0.01,
                orthographic: true,
                planes: None,
            };
            let old = pieces(a, b, &viewer, 0.25, 0.0);
            for depth in [0.005, 0.015, 0.05] {
                let m = exact_pieces(a, b, &viewer, 0.25, 0.0, depth) as usize;
                assert!(m <= old);
                saved |= m < old;
                let at = |j: f64| hermite(a, b, j / m as f64).centre;
                for j in 0..m {
                    let (lo, hi) = (at(j as f64), at((j + 1) as f64));
                    for k in 1..32 {
                        let t = k as f64 / 32.0;
                        assert!(lo.lerp(hi, t).distance(at(j as f64 + t)) * pixels <= 0.25);
                    }
                }
            }
        }
    }
    assert!(saved);
}

#[test]
fn tapering_flutes_resolve_the_changing_crest() {
    let mut points = straight(3, 1.0);
    for (p, radius) in points.iter_mut().zip([0.115, 0.0715, 0.028]) {
        p.radius = radius;
    }
    let curve = Curve {
        points,
        height: 1.0,
        furrow_depth: 0.05,
        ..Default::default()
    };
    let errors = super::super::super::ladder(&curve.points, &curve, false, false, false);
    assert!(errors[1] >= 0.0010874, "missing crest deviation {errors:?}");
    let viewer = Viewer {
        eye: Vec3::new(0.0, 0.0, 10.0),
        forward: Vec3::new(0.0, 0.0, -1.0),
        pixels_per_metre: 1000.0,
        near: 0.01,
        orthographic: true,
        planes: None,
    };
    let count = exact_pieces(
        &curve.points[0],
        &curve.points[2],
        &viewer,
        0.25,
        curve.outline(&curve.points[0], &curve.points[2], false, false),
        curve.furrow_depth,
    );
    let crest = |t: f64| {
        let radius = 0.115 - 0.087 * t;
        radius * (1.0 + 0.05 * crate::pipeline::surface::fluting::furrow_weight(radius))
    };
    for i in 0..1000 {
        let t = i as f64 / 1000.0;
        let s = (count * t).floor();
        let a = crest(s / count);
        let b = crest((s + 1.0) / count);
        assert!((crest(t) - (a + (b - a) * (count * t - s))).abs() <= 0.00025);
    }
}

#[test]
fn horizontal_taper_resolves_the_narrow_axis() {
    let mut points = straight(3, 1.0);
    for (p, r) in points.iter_mut().zip([0.029, 0.0195, 0.01]) {
        p.centre = Vec3::Z * p.along;
        p.binormal = Vec3::new(0.0, 1.0, 0.0);
        p.radius = r;
    }
    let curve = Curve {
        points,
        height: 1.0,
        furrow_depth: 0.05,
        ..Default::default()
    };
    let errors = super::super::super::ladder(&curve.points, &curve, false, false, false);
    let axis = |t: f64| {
        let mut p = curve.points[0];
        p.radius = 0.029 - 0.019 * t;
        curve.vertex(&p, 0.0, 0.0, false, false).0.x
    };
    let off = (axis(0.5) - 0.5 * (axis(0.0) + axis(1.0))).abs();
    assert!(errors[1] as f64 >= off - 1e-9, "{errors:?} for {off} m");
    let viewer = Viewer {
        eye: Vec3::Z,
        forward: Vec3::Z * -1.0,
        pixels_per_metre: 1000.0,
        near: 0.01,
        orthographic: true,
        planes: None,
    };
    let count = exact_pieces(
        &curve.points[0],
        &curve.points[2],
        &viewer,
        0.25,
        curve.outline(&curve.points[0], &curve.points[2], false, false),
        curve.furrow_depth,
    );
    for i in 0..1000 {
        let t = f64::from(i) / 1000.0;
        let s = (count * t).floor();
        let a = axis(s / count);
        let b = axis((s + 1.0) / count);
        assert!((axis(t) - (a + (b - a) * (count * t - s))).abs() <= 0.00025);
    }
}

fn taper_fixture(points: Vec<CurvePoint>, pixels: f64) -> (Curve, Viewer) {
    let run = CurveRun {
        first: 0,
        count: points.len() as u32,
        trunk: true,
        aerial: false,
        cut: false,
        dead: false,
        fibre: false,
        root: false,
        parent: u32::MAX,
        section: None,
        largest_radius: points[0].radius,
    };
    let viewer = Viewer {
        eye: Vec3::Z,
        forward: Vec3::Z * -1.0,
        pixels_per_metre: pixels,
        near: 0.01,
        orthographic: true,
        planes: None,
    };
    (Curve::of_runs(points, vec![run]), viewer)
}

#[test]
fn taper_demand_covers_a_reduced_stretch_crossing_the_ellipse_transition() {
    let mut points = straight(3, 0.46);
    points[1].along = 0.44;
    points[1].centre.y = 0.44;
    for (p, r) in points.iter_mut().zip([0.30, 0.08, 0.07]) {
        p.radius = r;
    }
    let (curve, viewer) = taper_fixture(points, 1000.0);
    for error in [0.5, 1.0, 2.0, 4.0] {
        let actual = curve.plan(0, &viewer, error).unwrap().rings.len() as u64;
        let reserved = curve.demand().at(viewer.pixels_per_metre, error)[0];
        assert!(reserved >= actual, "{reserved} rings reserved for {actual}");
    }
}

#[test]
fn taper_ellipse_stays_within_the_angular_error() {
    let mut points = straight(2, 1.0);
    let (s, c) = (std::f64::consts::PI / 24.0).sin_cos();
    for p in &mut points {
        p.centre = Vec3::Z * p.along;
        p.normal = Vec3::new(s, c, 0.0);
        p.binormal = Vec3::new(-c, s, 0.0);
        p.radius = 0.04;
    }
    let (mut curve, viewer) = taper_fixture(points, 600.0);
    curve.furrow_depth = 0.05;
    let n = curve.plan(0, &viewer, 0.5).unwrap().rings[0].sides;
    let step = std::f64::consts::TAU / f64::from(n);
    let at = |t| curve.vertex(&curve.points[0], t, 0.0, false, false).0;
    for i in 0..n {
        let a = f64::from(i) * step;
        let off =
            at(a + 0.5 * step).distance(at(a).lerp(at(a + step), 0.5)) * viewer.pixels_per_metre;
        assert!(off <= 0.25, "{n} sides stand {off} px off");
    }
}

#[test]
fn a_shaped_cell_has_no_gravity_ellipse() {
    let mut points = straight(2, 1.0);
    for p in &mut points {
        p.centre = Vec3::Z * p.along;
        p.binormal = Vec3::new(0.0, 1.0, 0.0);
    }
    let (mut curve, viewer) = taper_fixture(points, 260.0);
    curve.runs[0].section = Some(0);
    let plan = curve.plan(0, &viewer, 0.5).unwrap();
    assert_eq!(plan.rings[0].sides, 24);
    let world = Viewer {
        pixels_per_metre: 1.0,
        ..viewer
    };
    let coarse = curve.plan_coarse(0, &world, 0.000007).unwrap().unwrap();
    assert_eq!(coarse.rings[0].sides, 384);
}

#[test]
fn buttress_vertical_subdivision_holds_error_on_stretch_past_rise() {
    use crate::pipeline::surface::buttress::TrunkCollar;

    let cases = [
        // Straight 1 m stretch extending 4x above a 0.25 m buttress rib.
        (1.0, 0.25_f32, 0.125_f32, 1000.0, 15.625, 0.015625),
        // Straight 1 m stretch with 40 mm rib at 1000 px/m and 0.5 px error.
        (1.0, 0.25_f32, 0.04_f32, 1000.0, 0.5, 0.0005),
    ];
    for (len, rise, amp, ppm, px_err, max_m_err) in cases {
        let mut points = straight(2, len);
        for p in &mut points {
            p.radius = 0.25;
        }
        let (mut curve, viewer) = taper_fixture(points, ppm);
        curve.collars.push(TrunkCollar {
            dir_x: 1.0,
            dir_z: 0.0,
            sharpness: 16.0,
            amplitude: amp,
            rise,
        });
        let plan = curve.plan(0, &viewer, px_err).unwrap();
        let pieces = (plan.rings.len() - 1) as f64;
        let crest = |y: f64| -> f64 {
            let t = (y / f64::from(rise)).clamp(0.0, 1.0);
            let om = 1.0 - t;
            0.25 + f64::from(amp) * om * om
        };
        for s in 0..(plan.rings.len() - 1) {
            let y0 = len * (s as f64) / pieces;
            let y1 = len * ((s + 1) as f64) / pieces;
            let ym = 0.5 * (y0 + y1);
            let chord = 0.5 * (crest(y0) + crest(y1));
            let err = (crest(ym) - chord).abs();
            assert!(
                err <= max_m_err + 1e-9,
                "len={len} rise={rise} amp={amp} pieces={pieces}: piece {s} midpoint error {err:.6} m exceeded {max_m_err:.6} m"
            );
        }
    }
}

#[test]
fn buttress_vertical_subdivision_holds_error_for_overlapping_ribs() {
    use crate::pipeline::surface::buttress::TrunkCollar;

    let ppm = 1024.0;
    let px_err = 0.5;
    let max_vertical_m = 0.25 / ppm; // documented half-error vertical allowance (0.25 px)

    // Case 1: two overlapping equal-rise ribs at ±0.15 rad on a 0.5 m stretch.
    let configs: &[(&str, f64, Vec<TrunkCollar>)] = &[
        (
            "equal-rise overlap",
            0.5,
            vec![
                TrunkCollar {
                    dir_x: 0.15_f32.cos(),
                    dir_z: 0.15_f32.sin(),
                    sharpness: 6.25,
                    amplitude: 0.0625,
                    rise: 1.0,
                },
                TrunkCollar {
                    dir_x: (-0.15_f32).cos(),
                    dir_z: (-0.15_f32).sin(),
                    sharpness: 6.25,
                    amplitude: 0.0625,
                    rise: 1.0,
                },
            ],
        ),
        (
            "mixed-rise overlap",
            0.5,
            vec![
                TrunkCollar {
                    dir_x: 1.0,
                    dir_z: 0.0,
                    sharpness: 6.25,
                    amplitude: 0.10,
                    rise: 0.25,
                },
                TrunkCollar {
                    dir_x: 1.0,
                    dir_z: 0.0,
                    sharpness: 6.25,
                    amplitude: 0.10,
                    rise: 4.0,
                },
            ],
        ),
    ];

    for (label, len, collars) in configs {
        let mut points = straight(2, *len);
        for p in &mut points {
            p.radius = 0.25;
        }
        let (mut curve, viewer) = taper_fixture(points, ppm);
        curve.collars = collars.clone();
        let plan = curve.plan(0, &viewer, px_err).unwrap();
        let pieces = (plan.rings.len() - 1) as f64;
        let eval_m = |y: f64| -> f64 {
            let (m, _, _) =
                crate::pipeline::surface::buttress::eval(&curve.collars, y, Vec3::X, Vec3::Z);
            0.25 + m
        };
        for s in 0..(plan.rings.len() - 1) {
            let y0 = *len * (s as f64) / pieces;
            let y1 = *len * ((s + 1) as f64) / pieces;
            let ym = 0.5 * (y0 + y1);
            let err = (eval_m(ym) - 0.5 * (eval_m(y0) + eval_m(y1))).abs();
            assert!(
                err <= max_vertical_m + 1e-9,
                "{label}: pieces={pieces}, piece {s} midpoint sag {:.4} px exceeded 0.25 px",
                err * ppm
            );
        }
    }
}

/// A cluster the frustum touches is built whole, so its wood behind the eye
/// counts. It is built for how far away it is: turning the eye's back on a
/// limb five metres off asks no more than facing it at half that.
#[test]
fn wood_behind_the_eye_is_built_for_its_distance() {
    let mut points = straight(CLUSTER, 6.0);
    for p in &mut points {
        p.centre.x = 0.2 * (p.along - 3.0).powi(2) / 9.0;
    }
    let run = CurveRun {
        first: 0,
        count: CLUSTER as u32,
        trunk: false,
        aerial: false,
        cut: false,
        dead: false,
        fibre: false,
        root: false,
        parent: u32::MAX,
        section: None,
        largest_radius: 0.1,
    };
    let curve = Curve::of_runs(points, vec![run]);
    let asked = |z: f64, facing: f64| {
        let view = Viewer {
            eye: Vec3::new(0.0, 3.0, z),
            forward: Vec3::new(0.0, 0.0, facing),
            pixels_per_metre: 1000.0,
            near: 0.02,
            orthographic: false,
            planes: None,
        };
        curve.tessellate(&view, 0.5, None).unwrap().radii.len()
    };
    let (behind, half) = (asked(5.0, 1.0), asked(2.5, -1.0));
    assert!(
        behind <= half,
        "{behind} vertices behind the eye, {half} facing it at half the distance"
    );
}

/// A stretch is cut for wherever along it the most pixels fall: where it
/// passes the eye, or between there and an end that stands farther ahead.
#[test]
fn a_stretch_is_cut_for_its_nearest_point() {
    let view = Viewer {
        eye: Vec3::ZERO,
        forward: Vec3::new(0.0, 0.0, 1.0),
        pixels_per_metre: 1000.0,
        near: 0.02,
        orthographic: false,
        planes: None,
    };
    for (a, b) in [
        (Vec3::new(0.1, 0.0, -1.0), Vec3::new(0.1, 0.0, 1.0)),
        (Vec3::new(0.2, 0.0, 0.0), Vec3::new(0.0, 0.0, 0.2)),
        (Vec3::new(0.0, 0.0, 1.0), Vec3::new(2.0, 0.0, 0.0)),
        (Vec3::new(3.0, 1.0, -2.0), Vec3::new(-1.0, 0.5, 4.0)),
    ] {
        let most = (0..=1000)
            .map(|k| view.pixels_at(a.lerp(b, f64::from(k) / 1000.0)))
            .fold(0.0, f64::max);
        let asked = view.pixels_along(a, b);
        assert!(asked >= most, "{asked} pixels a metre, {most} at most");
    }
    // One wholly ahead is cut for its nearer end, as its depth says.
    let (a, b) = (Vec3::new(0.1, 0.0, 1.0), Vec3::new(0.1, 0.0, 3.0));
    assert_eq!(view.pixels_along(a, b), 1000.0);
}
