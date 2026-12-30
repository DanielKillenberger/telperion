use super::*;
use crate::pipeline::surface::curve::CurveRun;
use crate::pipeline::surface::twig_joint::{Joints, Shoot};

/// Pixels a metre spans at one metre for the stills: 720 rows under 38°.
const PIXELS: f64 = 360.0 / 0.344_327_613_289_665_3;

/// The reference segment: a twig bent through 60° on an arc of 0.2 m, a node
/// every centimetre, tapering from 2 mm to 1 mm, its frame transported
/// exactly (the arc is planar, so its normal holds).
fn twig() -> (Curve, impl Fn(Vec3) -> Option<f64>) {
    const R: f64 = 0.2;
    const SWEEP: f64 = std::f64::consts::FRAC_PI_3;
    let sweep = SWEEP;
    let count = 22;
    let radius = |phi: f64| 0.002 - 0.001 * phi / SWEEP;
    let points: Vec<CurvePoint> = (0..count)
        .map(|i| {
            let phi = sweep * i as f64 / (count - 1) as f64;
            let (sin, cos) = phi.sin_cos();
            let tangent = Vec3::new(-sin, cos, 0.0);
            let normal = Vec3::new(0.0, 0.0, 1.0);
            CurvePoint {
                centre: Vec3::new(R * cos, R * sin, 0.0),
                radius: radius(phi),
                along: R * phi,
                normal,
                binormal: tangent.cross(normal),
                sky_visibility: 1.0,
            }
        })
        .collect();
    let run = CurveRun {
        first: 0,
        count: count as u32,
        trunk: false,
        aerial: false,
        cut: false,
        dead: false,
        fibre: false,
        root: false,
        parent: u32::MAX,
        section: None,
        largest_radius: 0.002,
    };
    let mut curve = Curve {
        points,
        runs: vec![run],
        height: 10.0,
        ..Curve::default()
    };
    let mut clusters = Vec::new();
    super::super::clusters(&curve, 0, &run, &mut clusters);
    curve.clusters = clusters;
    // How far a point stands off the exact tube: from the arc's axis, at the
    // nearest point of the arc, against the radius there.
    let off = move |p: Vec3| {
        let phi = p.y.atan2(p.x);
        if !(0.0..=SWEEP).contains(&phi) {
            return None;
        }
        let axis = Vec3::new(R * phi.cos(), R * phi.sin(), 0.0);
        Some(((p - axis).length() - radius(phi)).abs())
    };
    (curve, off)
}

/// A viewer `distance` from the twig's middle, looking straight at it.
fn viewer(distance: f64) -> Viewer {
    let (sin, cos) = std::f64::consts::FRAC_PI_6.sin_cos();
    let middle = Vec3::new(0.2 * cos, 0.2 * sin, 0.0);
    Viewer {
        eye: middle + Vec3::new(0.0, 0.0, distance),
        forward: Vec3::new(0.0, 0.0, -1.0),
        pixels_per_metre: PIXELS,
        near: 0.005,
        orthographic: false,
        planes: None,
    }
}

/// The most, in pixels at its own depth, that the surface stands off the
/// exact tube: sampled across every triangle that is not a cap.
fn worst(t: &Tessellation, viewer: &Viewer, off: &impl Fn(Vec3) -> Option<f64>) -> f64 {
    let at = |i: u32| {
        let p = &t.positions[i as usize * 3..i as usize * 3 + 3];
        Vec3::new(f64::from(p[0]), f64::from(p[1]), f64::from(p[2]))
    };
    let mut worst = 0.0f64;
    for tri in t.indices.chunks(3) {
        let [a, b, c] = [at(tri[0]), at(tri[1]), at(tri[2])];
        if [a, b, c].iter().any(|&v| off(v).is_none_or(|d| d > 1e-5)) {
            continue; // a cap, or past the arc's ends
        }
        for i in 0..=6 {
            for j in 0..=6 - i {
                let (u, v) = (i as f64 / 6.0, j as f64 / 6.0);
                let p = a * (1.0 - u - v) + b * u + c * v;
                if (p - viewer.eye).dot(viewer.forward) < viewer.near {
                    continue;
                }
                if let Some(d) = off(p) {
                    worst = worst.max(d * viewer.pixels_at(p));
                }
            }
        }
    }
    worst
}

/// The most, in pixels, a ribbon's edge stands off the exact tube's
/// silhouette: its half-width against the radius.
fn ribbon_worst(t: &Tessellation, viewer: &Viewer, off: &impl Fn(Vec3) -> Option<f64>) -> f64 {
    let mut worst = 0.0f64;
    for i in 0..t.radii.len() {
        if !t.ribbons.contains(&(i as u32)) {
            continue;
        }
        let p = Vec3::new(
            t.positions[3 * i].into(),
            t.positions[3 * i + 1].into(),
            t.positions[3 * i + 2].into(),
        );
        // A ribbon's middle vertex stands on the axis: only its edges trace
        // the silhouette.
        let axis = Vec3::new(p.x, p.y, 0.0).length() - 0.2;
        if axis.hypot(p.z) < 0.5 * f64::from(t.radii[i]) {
            continue;
        }
        if let Some(d) = off(p) {
            worst = worst.max(d * viewer.pixels_at(p));
        }
    }
    worst
}

/// R2: the twig's surface stands within half a pixel of the exact tube at
/// 5 cm, 50 cm, 5 m and 50 m, and its rings and sides grow as the eye nears.
#[test]
fn a_twig_stands_within_half_a_pixel_and_gains_detail_as_the_eye_nears() {
    let (curve, off) = twig();
    let mut last = (0usize, 0usize);
    for distance in [50.0, 5.0, 0.5, 0.05] {
        let viewer = viewer(distance);
        let t = curve.tessellate(&viewer, 0.5, None).unwrap();
        let error = worst(&t, &viewer, &off).max(ribbon_worst(&t, &viewer, &off));
        assert!(
            error <= 0.5,
            "at {distance} m the surface is {error:.2} px off"
        );
        let now = (t.rings, t.positions.len() / 3);
        assert!(
            now.0 >= last.0 && now.1 >= last.1,
            "detail fell nearer: {last:?} to {now:?}"
        );
        last = now;
    }
}

/// A budget the view would overrun is met by a coarser error, which the
/// tessellation names; one no scale meets is refused, never truncated.
#[test]
fn a_budget_coarsens_the_error_and_names_it_or_refuses() {
    let (curve, _) = twig();
    let near = viewer(0.05);
    let full = curve.tessellate(&near, 0.5, None).unwrap();
    assert_eq!(full.scale, 1.0);
    let budget = |tube| Budget {
        vertices: usize::MAX,
        tube_indices: tube,
        ribbon_indices: usize::MAX,
    };
    let tight = curve
        .tessellate(&near, 0.5, Some(budget(full.indices.len() - 1)))
        .unwrap();
    assert!(tight.scale > 1.0 && tight.indices.len() < full.indices.len());
    assert!(matches!(
        curve.tessellate(&near, 0.5, Some(budget(1))),
        Err(Error::ResourceLimit(_))
    ));
}

/// Every values preset's wood surfaces whole at its hero distance, every
/// index in range and every vertex finite, its shaped cells included.
#[test]
fn every_presets_wood_surfaces_at_a_hero_view() {
    use crate::pipeline::{executor, grown_envelope, Inputs};
    use crate::presets::{Preset, CATALOGUE, IN_WORK};
    for &(_, id, _, _) in CATALOGUE.iter().chain(IN_WORK) {
        let mut family = Preset::from_id(id).unwrap().parameters();
        family.age = family.age.min(20.0);
        let x = executor::grow(&family).unwrap().expansion().unwrap();
        let tree = x.tree();
        let inputs = Inputs::of(&family, grown_envelope(tree));
        let s = inputs.surface;
        let curve = crate::pipeline::surface::curve(tree, s.height, &s.params).unwrap();
        let top = curve.points.iter().map(|p| p.centre.y).fold(0.0, f64::max);
        let middle = Vec3::new(0.0, 0.5 * top, 0.0);
        // The whole height in 720 rows with the stills' margin of 1.15.
        let away = 1.15 * top * PIXELS / 720.0;
        let viewer = Viewer {
            eye: middle + Vec3::new(away * 0.906, 0.0, away * -0.423),
            forward: Vec3::new(-0.906, 0.0, 0.423),
            pixels_per_metre: PIXELS,
            near: 0.1,
            orthographic: false,
            planes: None,
        };
        // No view asks more than the tree's demand at its nearest pixels a
        // metre (host decision 23), at the hero distance and close in. Each
        // view's surface is checked and dropped before the next, and the
        // close view culls to its frustum as every real view does, so the
        // test holds one view's wood at a time (CI's runner memory).
        let demand = curve.demand();
        let asked = |t: &super::Tessellation| {
            [
                t.rings as u64,
                (t.positions.len() / 3) as u64,
                t.indices.len() as u64,
                t.ribbons.len() as u64,
            ]
        };
        let t = curve.tessellate(&viewer, 0.5, None).unwrap();
        let most = demand.at(viewer.pixels_per_metre / viewer.near, 0.5);
        assert!(
            asked(&t).iter().zip(most).all(|(&a, m)| a <= m),
            "{id}: {:?} past {most:?} at the hero distance",
            asked(&t)
        );
        let vertices = (t.positions.len() / 3) as u32;
        assert!(
            t.indices.iter().all(|&i| i < vertices),
            "{id}: an index past the vertices"
        );
        assert!(
            t.positions.iter().chain(&t.normals).all(|v| v.is_finite()),
            "{id}"
        );
        eprintln!(
            "{id}: {} tube and {} ribbon triangles, {} rings at the hero distance",
            t.indices.len() / 3,
            t.ribbons.len() / 3,
            t.rings
        );
        drop(t);
        let eye = middle + (viewer.eye - middle) * 0.1;
        let close = Viewer {
            eye,
            planes: Some(frustum(
                eye,
                viewer.forward,
                25f64.to_radians(),
                viewer.near,
            )),
            ..viewer
        };
        let t = curve.tessellate(&close, 0.5, None).unwrap();
        let most = demand.at(close.pixels_per_metre / close.near, 0.5);
        assert!(
            asked(&t).iter().zip(most).all(|(&a, m)| a <= m),
            "{id}: {:?} past {most:?} close in",
            asked(&t)
        );
        assert!(t.rings > 0, "{id}: the close view sees no wood");
    }
}

/// The planes of a square frustum from `eye` along `forward`, `half` its
/// half-angle, inward-facing as `Viewer::planes` reads them.
fn frustum(eye: Vec3, forward: Vec3, half: f64, near: f64) -> [[f64; 4]; 6] {
    let right = forward.cross(Vec3::new(0.0, 1.0, 0.0)).normalized();
    let up = right.cross(forward);
    let (sin, cos) = half.sin_cos();
    let plane = |n: Vec3, d: f64| [n.x, n.y, n.z, d];
    let side = |n: Vec3| plane(n, -n.dot(eye));
    [
        side(right * cos + forward * sin),
        side(right * -cos + forward * sin),
        side(up * cos + forward * sin),
        side(up * -cos + forward * sin),
        plane(forward, -forward.dot(eye) - near),
        plane(forward * -1.0, forward.dot(eye) + 1e4),
    ]
}

/// fn-301 surface clearance: the silver birch at 40, seed 1, lays wood on
/// the ground. Every vertex of its wood but a trunk's stands at or above
/// the ground, some set onto it, and the trunk's buried foot stays below.
#[test]
fn wood_other_than_a_trunks_is_surfaced_off_the_ground() {
    let mut family = crate::presets::Preset::SilverBirch.parameters();
    family.skeleton.seed = 1;
    let mut tree = crate::pipeline::executor::grow(&family)
        .unwrap()
        .expansion()
        .unwrap()
        .tree()
        .clone();
    // Append a low resting non-stem branch so ground-clearance clamping is exercised.
    let base_idx = tree.nodes.len() as u32;
    for (p, at) in [
        (1u32, Vec3::new(0.8, 0.005, 0.0)),
        (base_idx, Vec3::new(1.5, 0.005, 0.0)),
    ] {
        let mut n = crate::tree::Node::root();
        n.position = at;
        n.parent = Some(p);
        n.radius = 0.03;
        n.start_radius = 0.03;
        n.base_radius = 0.03;
        n.branch = base_idx;
        n.kind = crate::tree::NodeKind::Branch;
        tree.nodes.push(n);
        tree.frames.push([1.0, 0.0, 0.0, 0.0, 1.0, 0.0]);
        tree.keys.push(base_idx.wrapping_add(p));
        tree.grown.push(0.7);
    }
    let curve = crate::pipeline::executor::expand(tree, &family)
        .unwrap()
        .curve()
        .unwrap();
    let viewer = Viewer {
        eye: Vec3::new(30.0, 5.0, 0.0),
        forward: Vec3::new(-1.0, 0.0, 0.0),
        pixels_per_metre: PIXELS,
        near: 0.1,
        orthographic: false,
        planes: None,
    };
    let (mut on, mut foot, mut trunk) = (0, f32::INFINITY, false);
    for c in 0..curve.clusters.len() {
        let Some(plan) = curve.plan(c, &viewer, 0.5) else {
            continue;
        };
        let mut out = Tessellation::default();
        curve.emit(&plan, &viewer, &mut out);
        let ys = out.positions.chunks_exact(3).map(|p| p[1]);
        if plan.trunk {
            trunk = true;
            foot = ys.fold(foot, f32::min);
            continue;
        }
        if plan.root {
            continue;
        }
        for y in ys {
            assert!(y >= 0.0, "cluster {c}: a vertex {y} m below the ground");
            on += usize::from(y == 0.0);
        }
    }
    assert!(on > 0, "no wood was set onto the ground");
    assert!(trunk && foot < 0.0, "the trunk's buried foot: {foot}");
}

#[test]
fn the_loaded_section_is_taller_only_on_inclined_heavy_wood() {
    let curve = Curve {
        height: 1.0,
        ..Curve::default()
    };
    let mut point = CurvePoint {
        centre: Vec3::ZERO,
        radius: 0.10,
        along: 0.0,
        normal: Vec3::Y,
        binormal: Vec3::Z,
        sky_visibility: 1.0,
    };
    let axes = |p: &CurvePoint| {
        [0.0, std::f64::consts::FRAC_PI_2].map(|a| curve.vertex(p, a, 0.0, false, false).0.length())
    };
    let [up, across] = axes(&point);
    assert!(up > across * 1.09 && up < across * 1.10);
    point.radius = 0.004;
    assert_eq!(axes(&point), [0.004; 2]);
    point.radius = 0.10;
    point.normal = Vec3::X;
    assert_eq!(axes(&point), [0.10; 2]);
}

#[test]
fn trunk_buttress_swells_at_root_azimuth_recesses_in_valleys_and_has_exact_normals() {
    use crate::pipeline::surface::TrunkCollar;
    let mut curve = Curve {
        height: 12.0,
        collars: vec![
            TrunkCollar {
                dir_x: 1.0,
                dir_z: 0.0,
                sharpness: 24.0,
                amplitude: 0.25,
                rise: 1.0,
            },
            TrunkCollar {
                dir_x: -1.0,
                dir_z: 0.0,
                sharpness: 24.0,
                amplitude: 0.25,
                rise: 1.0,
            },
        ],
        ..Curve::default()
    };
    let make_pt = |y: f64| CurvePoint {
        centre: Vec3::new(0.0, y, 0.0),
        radius: 0.30,
        along: y,
        normal: Vec3::X,
        binormal: -Vec3::Z,
        sky_visibility: 1.0,
    };

    // At ground level (y = 0): peak along +X (angle 0), recessed valley along -Z (angle pi/2).
    let p0 = make_pt(0.0);
    let (pos_peak, nrm_peak) = curve.vertex(&p0, 0.0, -0.05, true, false);
    let (pos_valley, nrm_valley) =
        curve.vertex(&p0, std::f64::consts::FRAC_PI_2, -0.05, true, false);
    assert!(
        (pos_peak.x - 0.55).abs() < 1e-6,
        "peak at +X should reach r + amp = 0.55, got {}",
        pos_peak.x
    );
    assert!(
        pos_valley.z.abs() < 0.31,
        "valley at -Z should remain recessed near base r = 0.30, got {}",
        pos_valley.z.abs()
    );
    // Peak normal tilts upward along the descending buttress crest.
    assert!(
        nrm_peak.y > 0.40 && nrm_peak.x > 0.0,
        "buttress crest normal should face out and up, got {nrm_peak:?}"
    );
    assert!(nrm_valley.z < 0.0 && nrm_valley.y >= 0.0);

    // Above rise height (y >= 1.0): buttress modulation is identically zero.
    let p_hi = make_pt(1.2);
    let (pos_hi_x, nrm_hi_x) = curve.vertex(&p_hi, 0.0, 0.0, true, false);
    let (pos_hi_z, _) = curve.vertex(&p_hi, std::f64::consts::FRAC_PI_2, 0.0, true, false);
    assert!((pos_hi_x.x - 0.30).abs() < 1e-12);
    assert!((pos_hi_z.z.abs() - 0.30).abs() < 1e-12);
    assert!((nrm_hi_x - Vec3::X).length() < 1e-12);

    // Exact analytical normal check against finite differences above and below grade.
    let theta = 0.22;
    let eps = 1e-6;
    for y in [0.25, -0.01, -0.05] {
        let p_mid = make_pt(y);
        let (_, n_analytic) = curve.vertex(&p_mid, theta, 0.0, true, false);
        let d_theta = (curve.vertex(&p_mid, theta + eps, 0.0, true, false).0
            - curve.vertex(&p_mid, theta - eps, 0.0, true, false).0)
            * (0.5 / eps);
        let d_y = (curve.vertex(&make_pt(y + eps), theta, 0.0, true, false).0
            - curve.vertex(&make_pt(y - eps), theta, 0.0, true, false).0)
            * (0.5 / eps);
        let n_fd = d_theta.cross(d_y).normalized();
        assert!(
            n_analytic.dot(n_fd) > 0.999999,
            "y={y}: analytical buttress normal {n_analytic:?} disagreed with finite-difference {n_fd:?}"
        );
        if y < 0.0 {
            assert!(
                n_analytic.y.abs() < 1e-12,
                "y={y}: below-grade constant buttress must have zero vertical normal slope, got {n_analytic:?}"
            );
        }
    }

    // Active twisting flutes + trunk buttress: analytical normal matches finite difference
    // across crest and flank because d(width)/ds includes the axial twist derivative of profile.
    curve.height = 12.0;
    curve.cambial_fluting = 0.7;
    curve.spiral_grain = 0.6;
    curve.sites.push(crate::surface::CambialSite {
        first: 0,
        direction: [0., 0.4, -0.15],
        along: 2.,
        span: 0.75,
        amplitude: 2.,
        sharpness: -22.,
        fold: 2.,
    });
    for theta_t in [0.0, 0.22] {
        let y = 0.25;
        let p_mid = make_pt(y);
        let (_, n_analytic) = curve.vertex(&p_mid, theta_t, 0.0, true, false);
        let d_theta = (curve.vertex(&p_mid, theta_t + eps, 0.0, true, false).0
            - curve.vertex(&p_mid, theta_t - eps, 0.0, true, false).0)
            * (0.5 / eps);
        let d_y = (curve.vertex(&make_pt(y + eps), theta_t, 0.0, true, false).0
            - curve.vertex(&make_pt(y - eps), theta_t, 0.0, true, false).0)
            * (0.5 / eps);
        let n_fd = d_theta.cross(d_y).normalized();
        assert!(
            n_analytic.dot(n_fd) > 0.999999,
            "twisted fluted buttress at theta={theta_t}: analytical {n_analytic:?} disagreed with fd {n_fd:?} (cos={:.6})",
            n_analytic.dot(n_fd)
        );
    }
    curve.cambial_fluting = 0.0;
    curve.spiral_grain = 0.0;

    // Non-trunk runs (branches and roots) never receive trunk buttress modulation.
    let (pos_branch, _) = curve.vertex(&p0, 0.0, 0.0, false, false);
    assert!((pos_branch.x - 0.30).abs() < 1e-12);

    // Empty collars (dormancy): identically round at y = 0.
    curve.collars.clear();
    let (pos_dormant, _) = curve.vertex(&p0, 0.0, 0.0, true, false);
    assert!((pos_dormant.x - 0.30).abs() < 1e-12);
}

#[test]
fn root_rings_preserve_local_bark_coordinates_without_collar_warping() {
    let (mut curve, _) = twig();
    curve.runs[0].trunk = true;
    let ring = Ring {
        pole: 0.,
        form: [0.; 2],
        lean: [0.; 2],
        socket: None,
        point: CurvePoint {
            centre: Vec3::new(0.7, 0.02, 0.0),
            radius: 0.05,
            along: 0.9,
            normal: Vec3::Y,
            binormal: Vec3::Z,
            sky_visibility: 1.0,
        },
        sides: 16,
        slope: 0.0,
        shape: None,
        tube: true,
    };
    let mut mesh = Tessellation::default();
    curve.polygon(&ring, false, true, false, 0, false, &mut mesh);
    assert_eq!(mesh.radii.len(), 16);
    for k in 0..16 {
        let expected_angle = (std::f64::consts::TAU * k as f64 / 16.0) as f32;
        assert!((mesh.coords[2 * k] - 0.9).abs() < 1e-6);
        assert!((mesh.coords[2 * k + 1] - expected_angle).abs() < 1e-6);
        assert!((mesh.radii[k] - 0.05).abs() < 1e-6);
    }

    // Elliptical surface root (`y = 0.04, r = 0.05` -> 3:1 vertical aspect) re-parameterizes
    // azimuth by ellipse arc length and adjusts perimeter radius so flanks never stretch 2.6x.
    let mut ell_ring = ring;
    ell_ring.point.centre.y = 0.04;
    let mut ell = Tessellation::default();
    curve.polygon(&ell_ring, false, true, false, 0, false, &mut ell);
    let ang_q = ell.coords[2 * 2 + 1]; // k = 2 (pi/4)
    assert!(
        ang_q > (std::f64::consts::FRAC_PI_4 as f32) + 0.15,
        "elliptical root arc-length angle at pi/4 must advance toward flank, got {ang_q}"
    );
    assert!(ell.radii[0] < 0.05 && ell.radii[0] > 0.025);
}

/// The 4x pattern every WebGPU device samples.
const SAMPLES: [(f64, f64); 4] = [
    (0.375, 0.125),
    (0.875, 0.375),
    (0.125, 0.625),
    (0.625, 0.875),
];

/// The most of a pixel's four samples a stroke of `half` pixels fills in
/// any one pixel across it, at its worst along lines of every slope and
/// offset.
fn least_core(half: f64) -> usize {
    let mut least = 4;
    for slope in -90..=90 {
        let (sin, cos) = (f64::from(slope) * 0.5).to_radians().sin_cos();
        for offset in 0..32 {
            let offset = f64::from(offset) / 32.0 + 0.013;
            for x in 0..64 {
                let centre = (offset + sin / cos * (f64::from(x) + 0.5)).floor() as i32;
                let core = (centre - 2..=centre + 2)
                    .map(|y| {
                        let inside = |&&(sx, sy): &&(f64, f64)| {
                            let (px, py) = (f64::from(x) + sx, f64::from(y) + sy - offset);
                            (py * cos - px * sin).abs() <= half
                        };
                        SAMPLES.iter().filter(inside).count()
                    })
                    .max()
                    .unwrap();
                least = least.min(core);
            }
        }
    }
    least
}

/// The most pixels of one row a stroke of `half` pixels touches a sample
/// in, up a shoot as steep as twig_coverage.rs draws, at every offset.
fn most_across(half: f64) -> usize {
    let lean = 0.12;
    let mut most = 0;
    for offset in 0..200 {
        let offset = 3.0 + f64::from(offset) / 200.0;
        for row in 0..40 {
            let touched = |&x: &i32| {
                SAMPLES.iter().any(|&(sx, sy)| {
                    let (px, py) = (f64::from(x) + sx, f64::from(row) + sy);
                    (px - lean * py - offset).abs() / lean.hypot(1.0) <= half
                })
            };
            most = most.max((-3..12).filter(touched).count());
        }
    }
    most
}

/// A near view's stroke keeps a core along a line of any slope, where the
/// thin stroke left pixels with one sample in four, the beads of a shoot
/// against the sky; and it is still two pixels wide at most, which the
/// renderer's twig_coverage.rs holds on the GPU.
#[test]
fn a_near_stroke_fills_two_samples_of_a_pixel_all_along() {
    let [thin, wide, ..] = super::STROKE;
    assert_eq!(least_core(thin), 1);
    assert_eq!(least_core(wide), 2);
    assert_eq!(most_across(thin), 2);
    assert_eq!(most_across(wide), 2);
    assert_eq!(most_across(wide + 0.1), 3);
}

/// The stroke widens only as the view nears. Wood of any radius keeps the
/// width it had while a whole tree is in the frame, and no stroke stands
/// for more wood, in metres, for being nearer.
#[test]
fn the_wider_stroke_leaves_far_wood_as_it_was() {
    let [thin, wide, from, at] = super::STROKE;
    let mut last = (0.0, f64::INFINITY);
    for step in 1..=400 {
        let pixels = f64::from(step);
        let half = super::stroke(pixels);
        if pixels <= from {
            assert_eq!(half, thin);
        }
        if pixels >= at {
            assert_eq!(half, wide);
        }
        assert!(half >= last.0 && half / pixels < last.1, "at {pixels} px/m");
        last = (half, half / pixels);
    }
}

/// A ribbon's edges stand the stroke's half-width off its axis in a
/// perspective view, and its radius in an orthographic one.
#[test]
fn a_ribbons_edges_stand_at_the_stroke() {
    let point = |x: f64| CurvePoint {
        centre: Vec3::new(x, 0.0, 0.0),
        radius: 0.0004,
        along: x,
        normal: Vec3::Y,
        binormal: Vec3::Z,
        sky_visibility: 1.0,
    };
    let run = CurveRun {
        first: 0,
        count: 2,
        trunk: false,
        aerial: false,
        cut: false,
        dead: false,
        fibre: false,
        root: false,
        parent: u32::MAX,
        section: None,
        largest_radius: 0.0004,
    };
    let curve = Curve::of_runs(vec![point(-0.05), point(0.05)], vec![run]);
    for (distance, orthographic) in [(0.5, false), (1.0, false), (8.0, false), (1.0, true)] {
        let viewer = Viewer {
            eye: Vec3::new(0.0, 0.0, distance),
            forward: Vec3::new(0.0, 0.0, -1.0),
            pixels_per_metre: PIXELS,
            near: 0.005,
            orthographic,
            planes: None,
        };
        let t = curve.tessellate(&viewer, 0.5, None).unwrap();
        assert!(!t.ribbons.is_empty());
        let pixels = viewer.pixels_at(Vec3::ZERO);
        let seen = 0.0004 * pixels;
        let expected = if orthographic {
            0.0004
        } else {
            super::stroke(pixels).max(seen) / pixels
        };
        let widest = (t.positions.chunks(3))
            .map(|p| f64::from(p[1]).abs())
            .fold(0.0, f64::max);
        // A point off the axis of the view is a little further than its depth.
        assert!(
            (widest / expected - 1.0).abs() < 0.02,
            "{distance} m: {widest} m for {expected} m"
        );
    }
}

#[test]
fn structural_exit_meets_parent_with_its_normal() {
    let point = |centre, radius, along, normal, binormal| CurvePoint {
        centre,
        radius,
        along,
        normal,
        binormal,
        sky_visibility: 1.,
    };
    let run = |first, count, trunk, largest_radius| CurveRun {
        first,
        count,
        trunk,
        largest_radius,
        parent: if trunk { u32::MAX } else { 0 },
        section: None,
        aerial: false,
        cut: false,
        dead: false,
        fibre: false,
        root: false,
    };
    let mut points = vec![
        point(Vec3::ZERO, 0.5, 0., Vec3::Z, Vec3::X),
        point(Vec3::Y * 4., 0.5, 4., Vec3::Z, Vec3::X),
    ];
    for i in 0..=100 {
        let x = i as f64 / 100.;
        points.push(point(Vec3::new(x, 2., 0.), 0.12, 2. + x, Vec3::Y, Vec3::Z));
    }
    let curve = Curve::of_runs(points, vec![run(0, 2, true, 0.5), run(2, 101, false, 0.12)]);
    let mut t = Tessellation::default();
    curve.polygon(
        &Ring {
            pole: 0.,
            form: [0.; 2],
            lean: [0.; 2],
            socket: None,
            point: curve.points[52],
            slope: 0.,
            sides: 32,
            shape: None,
            tube: true,
        },
        false,
        false,
        false,
        2,
        false,
        &mut t,
    );
    assert!((t.positions[0] - 0.5).abs() < 0.00012);
    assert!(t.normals[0] > 0.999, "parent dot {}", t.normals[0]);
    assert!(t.positions[1] > 2.14);
}

/// A living lateral, resolved close enough to see the turn of the end
/// normal and the return into its bearer. No catalogue or growth involved.
#[test]
fn resolved_shoot_returns_to_its_bearer_and_closes_on_axis() {
    let point = |centre, radius, along, normal, binormal| CurvePoint {
        centre,
        radius,
        along,
        normal,
        binormal,
        sky_visibility: 1.,
    };
    let run = |first, trunk, largest_radius| CurveRun {
        first,
        count: 2,
        trunk,
        largest_radius,
        parent: if trunk { u32::MAX } else { 0 },
        section: None,
        root: false,
        aerial: false,
        cut: false,
        dead: false,
        fibre: false,
    };
    let curve = Curve::of_runs(
        vec![
            point(Vec3::ZERO, 0.01, 0., Vec3::Z, Vec3::X),
            point(Vec3::Y * 0.2, 0.01, 0.2, Vec3::Z, Vec3::X),
            point(Vec3::new(-0.002, 0.1, 0.), 0.003, 0.1, Vec3::Y, Vec3::Z),
            point(Vec3::new(0.08, 0.1, 0.), 0.003, 0.18, Vec3::Y, Vec3::Z),
        ],
        vec![run(0, true, 0.01), run(2, false, 0.003)],
    );
    let view = Viewer {
        pixels_per_metre: 12000.,
        orthographic: true,
        ..viewer(0.1)
    };
    let t = curve.tessellate(&view, 0.5, None).unwrap();
    let rings = curve.plan(1, &view, 0.5).unwrap().rings;
    assert!(
        rings.iter().any(|r| r.point.centre.x > 0.02
            && r.point.centre.x < 0.06
            && (r.point.centre.y - 0.1).hypot(r.point.centre.z) > 0.0003),
        "straight shaft"
    );
    assert!(
        rings
            .iter()
            .any(|r| r.point.centre.x > 0.07 && r.point.radius > 0.00312 && r.slope > 0.),
        "missing bud shoulder"
    );
    let vertices = t.positions.chunks_exact(3).zip(t.normals.chunks_exact(3));
    assert!(
        vertices.clone().any(|(p, n)| p[0] > 0.077
            && p[0] < 0.08
            && p[1] > 0.1005
            && n[0] > 0.3
            && n[1] > 0.3),
        "missing rounded tip"
    );
    assert!(
        vertices.clone().any(|(p, n)| (p[0] - 0.01).abs() < 0.0005
            && p[1] > 0.1039
            && p[2].abs() < 1e-6
            && n[0] > 0.85),
        "missing socket"
    );
    // The constriction precedes the bud shoulder. The rounded pole
    // narrows in the final half radius, past the ovoid's full width.
    assert!(rings
        .iter()
        .any(|r| (r.point.centre.x - 0.0692).abs() < 0.0002
            && (r.point.radius - 0.00222).abs() < 0.0001));
    assert!(vertices
        .clone()
        .any(|(p, _)| p[0] > 0.0785 && p[0] < 0.0799 && (p[1] - 0.1).hypot(p[2]) < 0.002));
    for (p, n) in vertices {
        assert!(p.iter().chain(n).all(|v| v.is_finite()));
        assert!(p[0] <= 0.080001);
    }
}

#[test]
fn resolved_shoot_is_monotone_at_nodes_and_a_continuation_has_no_bud() {
    let (mut tree, _) = twig();
    let a = tree.points[0];
    let b = tree.points[1];
    for (start, end) in [(0., 0.), (0.7, -2.), (-2., 0.4), (-0.01, -0.2)] {
        let mut last = a.radius;
        for k in 0..=100 {
            let (p, slope) = shoot::taper(&a, &b, start, end, k as f64 / 100.);
            assert!(p.radius <= last + 1e-12 && p.radius >= b.radius - 1e-12);
            assert!(slope <= 1e-10);
            last = p.radius;
        }
    }
    let mut runs = vec![tree.runs[0]];
    for parent in 0..2 {
        let first = tree.points.len() as u32;
        let mut p = *tree.points.last().unwrap();
        tree.points.push(p);
        p.along += 0.03;
        p.normal = Vec3::Y;
        p.binormal = Vec3::new(-0.6, 0., 0.8);
        p.centre += tangent(&p) * 0.03;
        tree.points.push(p);
        runs.push(CurveRun {
            first,
            count: 2,
            parent,
            largest_radius: p.radius,
            root: false,
            aerial: false,
            cut: false,
            dead: false,
            fibre: false,
            trunk: false,
            section: None,
        });
    }
    let curve = Curve::of_runs(tree.points, runs);
    let links = curve.shoot_links();
    assert_eq!(links[1], 0, "no phantom wall beyond the last ring");
    assert_eq!(links[1] & shoot::TIP, 0);
    assert_ne!(links[2] & shoot::TIP, 0);
    let view = Viewer {
        pixels_per_metre: 12000.,
        orthographic: true,
        ..viewer(0.1)
    };
    let i = curve.clusters.iter().position(|c| c.run == 1).unwrap();
    let rings = curve.plan(i, &view, 0.5).unwrap().rings;
    let last = rings.last().unwrap();
    assert!(last.pole > 0., "flat continuation cap");
    let seat = curve.points[curve.runs[2].first as usize];
    assert!((last.point.centre + tangent(&last.point) * last.pole).distance(seat.centre) < 1e-9);
    // A continuation of 70% girth is seated half its own radius back.
    // The shoulder must already be tangent there, before closing inside.
    let shoulder = rings
        .iter()
        .find(|r| (r.point.radius / seat.radius - 0.70).abs() < 1e-7)
        .unwrap();
    assert!(shoulder.slope.abs() < 1e-7);
    assert!(shoulder.point.centre.distance(seat.centre) < 0.35 * seat.radius);

    // A backtracking child starts on the far side of the parent end.
    // Leaving the pole at the seat exposes the child's cut base.
    let mut curve = curve;
    let child = curve.runs[2].first as usize;
    let axis = tangent(&seat);
    let base = seat.centre + axis * (0.5 * seat.radius);
    curve.points[child].centre = seat.centre + axis * (0.145 * seat.radius);
    assert_eq!(
        curve.shoot_links()[1],
        0,
        "shallow crossing must stay flush"
    );
    curve.points[child].centre = base;
    curve.points[child].binormal = -seat.binormal;
    curve.points[child + 1].centre = base - axis * 0.03;
    curve.points[child + 1].binormal = -seat.binormal;
    assert_eq!(curve.shoot_links()[1], shoot::REVERSE);
    assert_eq!(curve.packed_clusters()[i][10], shoot::REVERSE);
    let rings = curve.plan(i, &view, 0.5).unwrap().rings;
    let last = rings.last().unwrap();
    let pole = last.point.centre + axis * last.pole;
    assert!((pole - base).dot(axis) > 0.);
    assert!(rings
        .iter()
        .any(|r| r.point.centre == seat.centre && r.point.radius == seat.radius));
}

#[test]
fn resolved_shoot_matches_a_profiled_bearer_and_conditions_grazing_exits() {
    let curve = Curve {
        height: 6.,
        spiral_grain: 0.65,
        furrow_depth: 0.04,
        ..Curve::default()
    };
    let parent = CurvePoint {
        centre: Vec3::Y,
        normal: Vec3::X,
        binormal: Vec3::Y,
        radius: 0.055,
        along: 1.,
        sky_visibility: 1.,
    };
    let lo = CurvePoint {
        centre: parent.centre - Vec3::Z,
        along: 0.,
        ..parent
    };
    let start = CurvePoint {
        normal: Vec3::Y,
        binormal: Vec3::Z,
        radius: 0.003,
        ..parent
    };
    let end = CurvePoint {
        centre: parent.centre + Vec3::X * 0.16,
        along: 1.16,
        ..start
    };
    let socket = shoot::Socket::new(&start, &end, &lo, &parent, 40.);
    assert_eq!(socket.weight, 1.);
    for k in 0..24 {
        let angle = std::f64::consts::TAU * k as f64 / 24.;
        let (wall, n) = curve.vertex(&parent, angle, 0., false, false);
        let (p, welded) = socket.weld(&start, wall, Vec3::Z, &curve);
        assert!(n.dot(welded) > 0.999999);
        assert!((p - wall).dot(n).abs() < 1e-8);
    }
    let grazing = CurvePoint {
        binormal: -Vec3::X,
        ..start
    };
    let short = CurvePoint {
        centre: parent.centre + Vec3::X * 0.01,
        ..end
    };
    for (a, b) in [(grazing, end), (start, short)] {
        let socket = shoot::Socket::new(&a, &b, &lo, &parent, 40.);
        assert_eq!(socket.weight, 0.);
        assert!(socket.at.is_finite() && socket.step.is_finite());
    }
}

#[test]
fn resolved_shoot_at_the_end_of_a_thick_leader_needs_no_bearer_link() {
    let mut points = vec![];
    for i in 0..48 {
        let along = i as f64 * 0.015;
        points.push(CurvePoint {
            centre: Vec3::Y * along,
            radius: 0.003 + 0.04 * (1. - i as f64 / 47.),
            along,
            normal: Vec3::Z,
            binormal: Vec3::X,
            sky_visibility: 1.,
        });
    }
    let tree = Curve::of_runs(
        points,
        vec![CurveRun {
            first: 0,
            count: 48,
            trunk: true,
            root: false,
            aerial: false,
            cut: false,
            dead: false,
            fibre: false,
            section: None,
            largest_radius: 0.043,
            parent: u32::MAX,
        }],
    );
    assert_eq!(tree.shoot_links(), [shoot::TIP]);
    assert!(tree.clusters.len() > 1);
    let view = Viewer {
        orthographic: true,
        pixels_per_metre: 6000.,
        ..viewer(0.1)
    };
    for (i, _) in tree.clusters.iter().enumerate() {
        let plan = tree.plan(i, &view, 0.5).unwrap();
        assert_eq!(
            plan.rings.last().unwrap().pole > 0.,
            i + 1 == tree.clusters.len()
        );
        assert!(plan.rings.iter().all(|v| v.socket.is_none()));
    }
}

#[test]
fn resolved_shoot_joints_and_lobes_have_tangent_normals_and_vanish_at_contacts() {
    let a = CurvePoint {
        centre: Vec3::ZERO,
        radius: 0.003,
        along: 0.,
        normal: Vec3::Y,
        binormal: Vec3::Z,
        sky_visibility: 1.,
    };
    let b = CurvePoint {
        centre: Vec3::X * 0.12,
        along: 0.12,
        ..a
    };
    let amp = shoot::strength(&a, &b, 32.);
    let joints = shoot::Marked {
        law: Joints {
            apart: 0.032,
            year: 1.,
            turn: 2.4,
            paired: 1.,
            high: 1.,
        },
        shoot: Shoot {
            foot: 0.,
            end: b.along,
            whole: true,
        },
        from: 0.1 * b.along,
        to: b.along,
    };
    let shaped = |t, joints: Option<shoot::Marked>| {
        let mut ring = Ring {
            point: plan::hermite(&a, &b, t),
            slope: 0.,
            sides: 48,
            shape: None,
            tube: true,
            socket: None,
            pole: 0.,
            form: [0.; 2],
            lean: [0.; 2],
        };
        shoot::shape(&a, &b, t, 0.1, 1., amp, &mut ring);
        if let Some(joints) = joints {
            joints.raise(&mut ring, 32.);
        }
        ring
    };
    let sample = |t| shaped(t, Some(joints));
    assert_eq!(shoot::strength(&a, &b, 2.), 0.);
    assert_eq!(
        shoot::strength(&a, &CurvePoint { radius: 0.018, ..b }, 32.),
        0.
    );
    for t in [0., 0.05, 0.1, 1.] {
        let r = sample(t);
        assert_eq!(r.point.centre, plan::hermite(&a, &b, t).centre);
        assert_eq!(r.form, [0.; 2]);
    }
    // The near mesh has a ring on each joint, and one at each foot of it.
    let marks: Vec<f64> = joints
        .marks(&a, &b, 32.)
        .into_iter()
        .filter(|t| *t > 0.1 && *t < 1.)
        .collect();
    let stands = |t: &f64| sample(*t).point.radius / a.radius;
    let peaks = marks
        .iter()
        .filter(|t| (stands(t) - 1.25).abs() < 1e-9)
        .count();
    assert_eq!((marks.len(), peaks), (36, 4));
    let r = sample(0.55);
    let drift = r.point.centre.distance(plan::hermite(&a, &b, 0.55).centre);
    assert!((0.15..0.28).contains(&(drift / a.radius)));
    // Bound the midpoint chord error of the displaced surface in pixels.
    let ppm = 32. / a.radius;
    let pieces = (shoot::sag(&a, &b, 32.) * ppm / (8. * 0.25)).sqrt().ceil();
    let mut drawn: Vec<f64> = (0..=pieces as usize).map(|i| i as f64 / pieces).collect();
    drawn.extend(&marks);
    drawn.sort_by(f64::total_cmp);
    let mut one = joints;
    one.law.paired = 0.;
    for marked in [joints, one] {
        for ring in drawn.windows(2) {
            let [from, to] = [ring[0], ring[1]];
            let round = |t| {
                let r = shaped(t, Some(marked));
                let turn = std::f64::consts::TAU / 48.;
                std::array::from_fn::<_, 49, _>(|k| shoot::vertex(&r, k as f64 * turn, 0.))
            };
            let [a, mid, b] = [from, 0.5 * (from + to), to].map(round);
            for k in 0..48 {
                let off = ((a[k].0 + b[k].0) * 0.5).distance(mid[k].0) * ppm;
                assert!(off <= 0.25, "{off} pixels at {ring:?}, side {k}");
                // The strip's triangles face out, as `zipper` turns them.
                for [p, q, r] in [[a[k], a[k + 1], b[k]], [a[k + 1], b[k + 1], b[k]]] {
                    let faces = (q.0 - p.0).cross(r.0 - p.0).normalized();
                    let least = [p, q, r]
                        .map(|v| faces.dot(v.1))
                        .into_iter()
                        .fold(1., f64::min);
                    assert!(least > 0., "{least} at {ring:?}, side {k}");
                }
            }
        }
    }
    let radius = |theta| shoot::vertex(&r, theta, 0.).0.distance(r.point.centre);
    assert!((radius(0.) - radius(1.57)).abs() > 0.01 * a.radius);
    let h = 1e-5;
    for t in [0.22, 0.47, 0.55, 0.79, marks[1], marks[14]] {
        let r = sample(t);
        let slope = (sample(t + h).point.radius - sample(t - h).point.radius) / (2. * h * b.along);
        assert!((slope - r.slope).abs() < 1e-6);
        let at = |theta| shoot::vertex(&r, theta, 0.);
        let direction = (at(1. + h).0 - at(1. - h).0).normalized();
        assert!(direction.dot(at(1.).1).abs() < 1e-6);
    }
    // One leaf's scar stands on its own side, and its bark still faces out.
    let peak = *marks
        .iter()
        .find(|t| (stands(t) - 1.25).abs() < 1e-9)
        .unwrap();
    let scar = |t| shaped(t, Some(one));
    let across = |t| scar(t).point.centre - shaped(t, None).point.centre;
    assert!((across(peak).length() - 0.125 * a.radius).abs() < 1e-9);
    for theta in [0., 1., 2.5, 4.] {
        for t in [peak - 0.008, peak, peak + 0.005] {
            let at = |t| shoot::vertex(&scar(t), theta, 0.);
            let along = (at(t + h).0 - at(t - h).0).normalized();
            assert!(along.dot(at(t).1).abs() < 5e-3);
        }
    }
}

/// A year's last scars reach over the rings of the winter after it, and every
/// ring of the mesh stands past the one before, on a long shoot too.
#[test]
fn the_rings_of_marks_that_overlap_stand_in_their_order() {
    let tenths = |from: i32, to: i32| (from..=to).map(|i| 0.1 * f64::from(i));
    let long = tenths(10, 33).chain([3.39, 3.41, 3.5]).collect();
    for own in [tenths(10, 22).collect(), tenths(30, 42).collect(), long] {
        let own: Vec<f64> = own;
        let points = tenths(0, 1).chain(own.iter().copied());
        let points = points.map(|along| CurvePoint {
            centre: Vec3::Y * along,
            radius: 0.004,
            along,
            normal: Vec3::Z,
            binormal: Vec3::X,
            sky_visibility: 1.,
        });
        let stem = CurveRun {
            count: 2,
            trunk: true,
            largest_radius: 0.004,
            ..twig().0.runs[0]
        };
        let own = CurveRun {
            first: 2,
            count: own.len() as u32,
            trunk: false,
            ..stem
        };
        let mut curve = Curve::of_runs(points.collect(), vec![stem, own]);
        curve.joints = Joints {
            apart: 0.02,
            year: 0.6,
            turn: 2.4,
            paired: 0.,
            high: 1.,
        };
        let view = Viewer {
            pixels_per_metre: 8000.,
            orthographic: true,
            ..viewer(0.1)
        };
        let mut rings = 0;
        for i in 0..curve.clusters.len() {
            let plan = curve.plan(i, &view, 0.5).unwrap();
            rings += plan.rings.len();
            for pair in plan.rings.windows(2) {
                let [a, b] = [pair[0].point.along, pair[1].point.along];
                assert!(b > a + 1e-7, "{b} after {a}");
            }
        }
        assert!(rings > 400, "{rings}");
    }
}

#[test]
fn resolved_shoot_secondary_bud_keeps_its_aspect_across_detail_levels() {
    let (tree, _) = twig();
    let mut a = tree.points[0];
    let mut b = tree.points[1];
    a.radius = 0.001355;
    b.radius = a.radius;
    b.centre = a.centre + tangent(&a) * 0.02083;
    b.normal = a.normal;
    b.binormal = a.binormal;
    b.along = a.along + 0.02083;
    let curve = Curve::of_runs(
        vec![a, b],
        vec![CurveRun {
            count: 2,
            largest_radius: b.radius,
            trunk: true,
            ..tree.runs[0]
        }],
    );
    let view = Viewer {
        pixels_per_metre: 5.2 / b.radius,
        orthographic: true,
        ..viewer(0.1)
    };
    for error in [0.5, 1.] {
        let rings = curve.plan(0, &view, error).unwrap().rings;
        for (back, factor) in [(6., 1.), (3.6, 0.74), (1.8, 1.08)] {
            assert!(rings
                .iter()
                .any(|r| (r.point.along - b.along + back * b.radius).abs() < 1e-8
                    && (r.point.radius - factor * b.radius).abs() < 1e-8
                    && r.slope.abs() < 1e-8));
        }
    }
}

#[test]
fn a_cut_end_is_a_flat_face_as_wide_as_the_shoot() {
    let point = |along: f64| CurvePoint {
        centre: Vec3::Y * along,
        radius: 0.003,
        along,
        normal: Vec3::Z,
        binormal: Vec3::X,
        sky_visibility: 1.,
    };
    // The stem, and with it a shoot that stands on its last station.
    let end = |cut: bool, borne: bool| {
        let stem = CurveRun {
            first: 0,
            count: 2,
            trunk: true,
            root: false,
            aerial: false,
            cut,
            dead: false,
            fibre: false,
            section: None,
            largest_radius: 0.003,
            parent: u32::MAX,
        };
        let mut points = vec![point(0.), point(0.1)];
        let mut runs = vec![stem];
        if borne {
            points.extend([0.1, 0.2].map(|along| CurvePoint {
                centre: Vec3::Y * 0.1 + Vec3::X * (along - 0.1),
                normal: Vec3::Y,
                binormal: Vec3::Z,
                ..point(along)
            }));
            runs.push(CurveRun {
                first: 2,
                trunk: false,
                cut: false,
                dead: false,
                fibre: false,
                parent: 0,
                ..stem
            });
        }
        let tree = Curve::of_runs(points, runs);
        let view = Viewer {
            orthographic: true,
            pixels_per_metre: 6000.,
            ..viewer(0.1)
        };
        let plan = tree.plan(0, &view, 0.5).unwrap();
        let last = plan.rings.last().unwrap();
        (last.point.centre.y, last.point.radius, last.pole)
    };
    assert_eq!(end(true, false), (0.1, 0.003, 0.));
    assert_eq!(end(true, true), (0.1, 0.003, 0.));
    for borne in [false, true] {
        assert!(end(false, borne).2 != 0. && end(false, borne).1 < 0.003);
    }
}
