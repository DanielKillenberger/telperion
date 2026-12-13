use super::*;
use crate::pipeline::surface::curve::CurveRun;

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
            }
        })
        .collect();
    let run = CurveRun {
        first: 0,
        count: count as u32,
        trunk: false,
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
    use crate::pipeline::{clothe, scaffold, Inputs};
    use crate::presets::{Preset, CATALOGUE, IN_WORK};
    for &(_, id, _, _) in CATALOGUE.iter().chain(IN_WORK) {
        let family = Preset::from_id(id).unwrap().parameters();
        let mut tree = scaffold(&family).unwrap();
        let inputs = Inputs::of(&family, family.skeleton.envelope);
        clothe(&mut tree, &inputs).unwrap();
        let s = inputs.surface;
        let curve = crate::pipeline::surface::curve(&tree, s.height, &s.params).unwrap();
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
    };
    let axes = |p: &CurvePoint| {
        [0.0, std::f64::consts::FRAC_PI_2].map(|a| curve.vertex(p, a, 0.0, false).0.length())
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
fn root_normal_follows_the_flare_only_at_the_junction() {
    let (mut curve, _) = twig();
    curve.runs[0].trunk = true;
    curve.points[0].centre = Vec3::new(0.0, -0.1, 0.0);
    curve.points[0].radius = 1.0;
    curve.points[1].centre = Vec3::ZERO;
    curve.points[1].radius = 1.0;
    curve.points[2].centre = Vec3::new(0.0, 0.4, 0.0);
    curve.points[2].radius = 0.8;
    let sample = |x| curve.collar_normal(Vec3::new(x, 0.2, 0.0), Vec3::Y, 0.2);
    let wall = Vec3::new(1.0, 0.5, 0.0).normalized();
    assert!(sample(0.9).distance(wall) < 1e-9);
    assert!(sample(1.0).distance((wall + Vec3::Y).normalized()) < 1e-9);
    assert_eq!(sample(1.2), Vec3::Y);
    assert_eq!(sample(0.5), Vec3::Y);
    // Below the foot the junction must not widen along the extended cone.
    let downhill = Vec3::new(1.25, -0.3, 0.0);
    assert_eq!(curve.collar_normal(downhill, Vec3::Y, 0.2), Vec3::Y);
}

#[test]
fn bark_matches_the_stem_at_a_root_contact_at_every_scale() {
    for scale in [0.06, 0.24, 0.66] {
        let (mut curve, _) = twig();
        curve.runs[0].trunk = true;
        curve.points[0].centre = Vec3::ZERO;
        curve.points[0].radius = scale;
        curve.points[0].normal = Vec3::X;
        curve.points[0].binormal = -Vec3::Z;
        curve.points[1].centre = Vec3::Y * (0.4 * scale);
        curve.points[1].radius = 0.8 * scale;
        // The crest lies exactly on the stem at height 0.2, radius 0.9,
        // a quarter turn round the foot. Its local root angle is zero.
        let ring = Ring {
            point: CurvePoint {
                centre: Vec3::new(0.0, 0.1, -0.9) * scale,
                radius: 0.1 * scale,
                along: 2.0 * scale,
                normal: Vec3::Y,
                binormal: Vec3::X,
            },
            sides: 16,
            slope: 0.0,
            shape: None,
            tube: true,
        };
        let mut mesh = Tessellation::default();
        curve.polygon(&ring, true, &mut mesh);
        let [along, angle, radius] = [mesh.coords[0], mesh.coords[1], mesh.radii[0]];
        assert!(
            (along - 0.2 * scale as f32).abs() < 1e-6
                && (angle - std::f32::consts::FRAC_PI_2).abs() < 1e-6
                && (radius - 0.9 * scale as f32).abs() < 1e-6,
            "scale {scale}: bark at contact was {along}, {angle}, {radius}"
        );
    }
}

#[test]
fn beyond_the_collar_root_sides_keep_both_bark_axes() {
    let (mut curve, _) = twig();
    curve.runs[0].trunk = true;
    curve.points[0].centre = Vec3::ZERO;
    curve.points[0].radius = 0.4;
    curve.points[1].centre = Vec3::Y;
    curve.points[1].radius = 0.25;
    let mut mesh = Tessellation::default();
    for x in [0.7, 0.75] {
        let ring = Ring {
            point: CurvePoint {
                centre: Vec3::X * x,
                radius: 0.05,
                along: x + 0.2,
                normal: Vec3::Y,
                binormal: Vec3::Z,
            },
            sides: 16,
            slope: 0.0,
            shape: None,
            tube: true,
        };
        curve.polygon(&ring, true, &mut mesh);
    }
    // Opposite sides of the same flank (angles 3π/8 and 5π/8)
    // have the same XZ. Only a local cross-section distinguishes them.
    assert_eq!(mesh.radii[3], 0.05);
    let turn = mesh.coords[2 * 5 + 1] - mesh.coords[2 * 3 + 1];
    assert!((turn.cos() - std::f32::consts::FRAC_1_SQRT_2).abs() < 1e-5);
    let advance = mesh.coords[2 * 19] - mesh.coords[2 * 3];
    assert!((advance.abs() - 0.05).abs() < 1e-5);
}
