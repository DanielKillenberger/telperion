//! The wood surfaced on the device against the CPU reference at the same
//! view and error (fn-208, host decision 5): the same clusters drawn, the
//! same counts, and every vertex where the reference puts it.
use telperion_core::{
    math::Vec3,
    mesh,
    presets::Preset,
    surface::{Curve, CurvePoint, CurveRun},
};
use telperion_render::{
    curve_viewer, hero_pose, render, Camera, Renderer, GROUND_REACH, STILL_FORMAT,
};

use crate::common;
use common::gpu;

const SIZE: (u32, u32) = (480, 360);

/// A preset's mesh, which carries its wood's curve; `ordinary` is the
/// ordinary dressing on a young engine beech (fn-198, `common::ordinary`),
/// and `ordinary-40` and `ordinary-60` that tree in its own years 40 and 60.
fn tree(id: &str) -> (telperion_core::mesh::TreeMesh, Curve) {
    let family = match id {
        "ordinary" => common::ordinary(),
        "ordinary-40" | "ordinary-60" => telperion_core::Family {
            age: id["ordinary-".len()..].parse().unwrap(),
            ..common::ordinary()
        },
        id => Preset::from_id(id).unwrap().parameters(),
    };
    let mesh = mesh::drawn(&family).unwrap();
    let curve = mesh.curve.clone();
    (mesh, curve)
}

/// How far the device's wood stands from the reference's: the counts, the
/// largest position gap in metres and the smallest normals' cosine, at the
/// error scale the device's budget chose.
fn compare(
    renderer: &Renderer,
    curve: &Curve,
    camera: &Camera,
    size: (u32, u32),
    scale: f64,
) -> String {
    let (vertices, tubes, ribbons) = renderer.curve_mesh().unwrap();
    let cpu = curve
        .tessellate(&curve_viewer(camera, size), 0.5 * scale, None)
        .unwrap();
    const STRIDE: usize = 10;
    let counts =
        |v: usize, t: usize, r: usize| format!("{v} vertices, {} + {} triangles", t / 3, r / 3);
    let gpu = counts(vertices.len() / STRIDE, tubes.len(), ribbons.len());
    let reference = counts(cpu.radii.len(), cpu.indices.len(), cpu.ribbons.len());
    // A stretch whose piece count sits on an integer boundary (its argument
    // within float32's reach of a square) may be cut once more on the device
    // than in float64: the exact-boundary class, deferred (host). Such a
    // view must still agree in count to a thousandth, and vertex for
    // vertex up to the first stretch that differs.
    let same = gpu == reference && tubes == cpu.indices && ribbons == cpu.ribbons;
    let (n, m) = (cpu.radii.len(), vertices.len() / STRIDE);
    let matches = |g: usize, c: usize| {
        (0..3).all(|k| (vertices[g * STRIDE + k] - cpu.positions[c * 3 + k]).abs() < 1e-3)
    };
    // Vertex for vertex from the front up to the stretch that differs, and
    // from the back after it.
    let front = (0..n.min(m)).find(|&i| !matches(i, i)).unwrap_or(n.min(m));
    let back = (0..n.min(m) - front)
        .find(|&i| !matches(m - 1 - i, n - 1 - i))
        .unwrap_or(n.min(m) - front);
    if !same {
        let off = |g: usize, c: usize| g.abs_diff(c) as f64 / c.max(1) as f64;
        assert!(
            off(m, n) <= 1e-3
                && off(tubes.len(), cpu.indices.len()) <= 1e-3
                && off(ribbons.len(), cpu.ribbons.len()) <= 1e-3,
            "the device drew other clusters or rings than the reference: {gpu} against {reference}"
        );
    }
    assert!(
        front + back + 64 >= n,
        "the device parted from the reference for {} vertices",
        n - front - back
    );
    let (mut gap, mut cosine) = (0.0f32, 1.0f32);
    let pairs = (0..front)
        .map(|i| (i, i))
        .chain((0..back).map(|i| (m - 1 - i, n - 1 - i)));
    for (g, c) in pairs {
        let v = &vertices[g * STRIDE..g * STRIDE + STRIDE];
        let p = &cpu.positions[c * 3..c * 3 + 3];
        let q = &cpu.normals[c * 3..c * 3 + 3];
        gap = gap.max((0..3).map(|k| (v[k] - p[k]).abs()).fold(0.0, f32::max));
        cosine = cosine.min(v[3] * q[0] + v[4] * q[1] + v[5] * q[2]);
        let limb_word = v[9].to_bits();
        let gpu_sky = (limb_word >> 24) as f32 / 255.0;
        let cpu_sky = f32::from(cpu.sky_visibility[c]) / 255.0;
        assert!(
            (gpu_sky - cpu_sky).abs() <= 0.02,
            "wood sky_visibility differs at vertex {g}: gpu={gpu_sky:.3}, cpu={cpu_sky:.3}"
        );
        if curve.runs[(limb_word & 0x00FF_FFFF) as usize].root {
            // Check the bark's cylinder coordinates in metres, including
            // the wrap triangle where the angles may differ by a turn.
            let (s, t) = cpu.coords[c * 2 + 1].sin_cos();
            // A fillet carries both bark charts in three packed words.
            // Decode its child coordinate as the wood vertex shader does.
            let [along, turn, radius] = if v[8] >= 8589934592.0 {
                let run = &curve.runs[(limb_word & 0x00FF_FFFF) as usize];
                assert!(run.aerial || curve.fillet(run.first).is_some());
                let bits = v[6].to_bits() - 0x00800000;
                let r = (v[8].to_bits() - 0x50000000) & 4095;
                [
                    f32::from_bits(0x3f800000 + ((bits >> 11) << 8)) - 1.,
                    (bits & 2047) as f32 * (std::f32::consts::TAU / 2048.),
                    0.3 * r as f32 / (4095 - r) as f32,
                ]
            } else {
                [v[6], v[7], v[8]]
            };
            let (u, w) = turn.sin_cos();
            let arc = (s * cpu.radii[c] - u * radius).hypot(t * cpu.radii[c] - w * radius);
            assert!(
                arc < 1e-3 && (along - cpu.coords[c * 2]).abs() < 1e-3,
                "root bark differs at vertex {g}, arc error {arc} m"
            );
        }
    }
    assert!(gap < 1e-3, "a vertex stands {gap} m from the reference's");
    assert!(
        cosine > 0.999,
        "a normal turns {cosine} from the reference's"
    );
    let boundary = if same {
        String::new()
    } else {
        format!(
            " (a boundary stretch: the reference drew {reference}; {} vertices apart)",
            n - front - back
        )
    };
    format!("{gpu}; gap {gap:.2e} m, cosine {cosine:.6}{boundary}")
}

/// The device's wood is the reference's at the hero view, close in, and from
/// inside the crown with wood behind the eye, for a preset of round wood and
/// the palm's shaped cells. A nearer view's first frame may pass the capacity
/// the hero sized and draw at the finest scale that fits; the next frame has
/// the room (`src/curve/feedback.rs`, fn-258).
#[test]
fn the_device_surfaces_the_wood_the_cpu_reference_does() {
    let Some(gpu) = gpu() else { return };
    let mut renderer = Renderer::new(gpu, STILL_FORMAT);
    for id in ["ordinary", "date-palm"] {
        let (mesh, curve) = tree(id);
        renderer.submit(&mesh).unwrap();
        let aspect = f64::from(SIZE.0) / f64::from(SIZE.1);
        let hero = hero_pose(mesh.bounds, aspect, GROUND_REACH);
        let nearer = |share: f64| Camera {
            position: hero.target + (hero.position - hero.target) * share,
            ..hero
        };
        render(&mut renderer, &hero, SIZE.0, SIZE.1).unwrap();
        let report = renderer.curve_report().unwrap();
        assert_eq!(report.overrun, 0, "{id} hero: over budget");
        let found = compare(&renderer, &curve, &hero, SIZE, report.scale);
        println!(
            "{id} hero: scale {}, demand {:?}: {found}",
            report.scale, report.demand
        );
        let wide = Camera {
            field_of_view: 90.0,
            ..nearer(0.05)
        };
        // Wide enough that its corner, not the half, sets the depth share.
        let wide_size = (SIZE.1 * 2, SIZE.1);
        for (view, camera, size) in [
            ("close", nearer(0.15), SIZE),
            ("inside", nearer(0.05), SIZE),
            ("inside, wide", wide, wide_size),
        ] {
            render(&mut renderer, &camera, size.0, size.1).unwrap();
            let first = renderer.curve_report().unwrap();
            assert!(
                [1.0, 2.0, 4.0, 8.0].contains(&first.scale),
                "{id} {view}: the first frame drew at no scale `choose` returns: {first:?}"
            );
            println!(
                "{id} {view}, first frame: scale {}, overrun {}, budget {:?}, demand {:?}",
                first.scale, first.overrun, first.budget, first.demand
            );
            render(&mut renderer, &camera, size.0, size.1).unwrap();
            let report = renderer.curve_report().unwrap();
            assert_eq!(report.overrun, 0, "{id} {view}, next frame: over budget");
            let found = compare(&renderer, &curve, &camera, size, report.scale);
            println!(
                "{id} {view}, next frame: scale {}, demand {:?}: {found}",
                report.scale, report.demand
            );
        }
    }
}

/// Wood in view is drawn for its own depth to the frame's very corner, at
/// the narrowest and the widest field a shot takes.
#[test]
fn wood_in_the_frames_corner_keeps_its_own_depth() {
    for (field_of_view, size) in [
        (10.0, (1920, 1080)),
        (38.0, (1920, 1080)),
        (90.0, (2400, 1000)),
    ] {
        let camera = Camera {
            position: Vec3::ZERO,
            target: Vec3::new(0.0, 0.0, -1.0),
            field_of_view,
            near: 0.02,
            far: 500.0,
        };
        let viewer = curve_viewer(&camera, size);
        let up = (field_of_view.to_radians() / 2.0).tan() * 0.999;
        let side = up * f64::from(size.0) / f64::from(size.1);
        let corner = Vec3::new(side, up, -1.0) * 3.0;
        let (asked, own) = (viewer.pixels_at(corner), viewer.pixels_per_metre / 3.0);
        assert!(
            (asked / own - 1.0).abs() < 1e-9,
            "{field_of_view}°: {asked}, not {own}"
        );
    }
}

/// A view small enough that its screen-sized budget is crossed halfway, so
/// every record, vertex and index past the first slice is written through
/// the second binding (host decision 21), and still the reference's. The
/// tree is the ordinary tree at 40, as it was before fn-354. That one asked for
/// so much wood that no view here drew it at the finest scale, and 30 stood in;
/// since its limbs that earn too little go (28 Dec 2026), 40 asks for 2,792 of
/// the 4,800 rings the smallest view has room for. At 30 the view this picks,
/// 44 pixels wide, holds one ring more on the device: 3,000 vertices for 2,997.
/// A stretch of one thin limb is cut in the root of its sag, 0.99999786 in
/// float64 and so 1 piece, 1.0000010 in float32 and so 2: the deferred boundary
/// `compare` names, on wood too far off to show a joint (30 Dec 2026). At 40 no
/// stretch stands there, so the two must agree to the last index.
#[test]
fn the_second_slices_hold_what_the_first_could_not() {
    let Some(gpu) = gpu() else { return };
    let mut renderer = Renderer::new(gpu, STILL_FORMAT);
    let (mesh, curve) = tree("ordinary-40");
    renderer.submit(&mesh).unwrap();
    // The smallest view whose finest scale still fits, and so fills its
    // budget furthest: the demand a pixel rises as the view shrinks.
    let mut crossed = None;
    for width in (40..=96).step_by(4) {
        let size = (width, width * 3 / 4);
        let aspect = f64::from(size.0) / f64::from(size.1);
        let hero = hero_pose(mesh.bounds, aspect, GROUND_REACH);
        let close = Camera {
            position: hero.target + (hero.position - hero.target) * 0.15,
            ..hero
        };
        render(&mut renderer, &close, size.0, size.1).unwrap();
        let report = renderer.curve_report().unwrap();
        let half = |k: usize| report.budget[k] / 2;
        if report.scale == 1.0 && report.demand[0] > half(0) && report.vertices > half(1) {
            assert_eq!(report.overrun, 0, "over budget: {report:?}");
            crossed = Some((size, close, report));
            break;
        }
    }
    let (size, close, report) = crossed.expect("no view reached the second slices at scale 1");
    let (vertices, tubes, ribbons) = renderer.curve_mesh().unwrap();
    let cpu = curve.tessellate(&curve_viewer(&close, size), 0.5, None);
    let cpu = cpu.unwrap();
    assert_eq!(vertices.len() / 10, cpu.radii.len());
    assert!(tubes == cpu.indices && ribbons == cpu.ribbons);
    println!("{}", compare(&renderer, &curve, &close, size, report.scale));
}

/// A view whose finest scale does not fit its budget measures the coarser
/// scales only then (fn-258), and draws the coarsest that fits as the
/// reference draws it at that scale. The smallest view here has room for 4,800
/// rings. At 40 the tree asks for 2,684 of them, since its limbs that earn too
/// little go (5,336 before, 28 Dec 2026), so an older one is asked.
#[test]
fn a_view_past_its_finest_scale_is_drawn_at_the_coarser_scale_that_fits() {
    let Some(gpu) = gpu() else { return };
    let mut renderer = Renderer::new(gpu, STILL_FORMAT);
    let (mesh, curve) = tree("ordinary-60");
    renderer.submit(&mesh).unwrap();
    let coarser = (40..=96).step_by(2).find_map(|width| {
        let size = (width, width * 3 / 4);
        let aspect = f64::from(size.0) / f64::from(size.1);
        let hero = hero_pose(mesh.bounds, aspect, GROUND_REACH);
        let close = Camera {
            position: hero.target + (hero.position - hero.target) * 0.15,
            ..hero
        };
        render(&mut renderer, &close, size.0, size.1).unwrap();
        let report = renderer.curve_report().unwrap();
        (report.scale > 1.0 && report.overrun == 0).then_some((size, close, report))
    });
    let (size, close, report) = coarser.expect("no view chose a coarser scale that fits");
    println!(
        "{size:?}: scale {}, {}",
        report.scale,
        compare(&renderer, &curve, &close, size, report.scale)
    );
}

/// fn-301 surface clearance on the device: the silver birch at 40, seed 1,
/// lays wood on the ground. The device surfaces it as the reference does,
/// which sets every vertex of wood but a trunk's onto the ground where it
/// would stand below it: the device leaves no more vertices below the
/// ground than the reference, none lower.
#[test]
fn wood_resting_on_the_ground_surfaces_off_it_on_the_device() {
    let Some(gpu) = gpu() else { return };
    let mut renderer = Renderer::new(gpu, STILL_FORMAT);
    let mut family = Preset::SilverBirch.parameters();
    family.skeleton.seed = 1;
    let mesh = mesh::drawn(&family).unwrap();
    renderer.submit(&mesh).unwrap();
    let aspect = f64::from(SIZE.0) / f64::from(SIZE.1);
    let hero = hero_pose(mesh.bounds, aspect, GROUND_REACH);
    render(&mut renderer, &hero, SIZE.0, SIZE.1).unwrap();
    let report = renderer.curve_report().unwrap();
    println!(
        "{}",
        compare(&renderer, &mesh.curve, &hero, SIZE, report.scale)
    );
    let (vertices, _, _) = renderer.curve_mesh().unwrap();
    let cpu = mesh
        .curve
        .tessellate(&curve_viewer(&hero, SIZE), 0.5 * report.scale, None)
        .unwrap();
    let below = |ys: &mut dyn Iterator<Item = f32>| {
        ys.filter(|&y| y < 0.0)
            .fold((0, 0.0f32), |(n, low), y| (n + 1, low.min(y)))
    };
    let device = below(&mut vertices.chunks_exact(10).map(|v| v[1]));
    let reference = below(&mut cpu.positions.chunks_exact(3).map(|p| p[1]));
    println!("below the ground: device {device:?}, reference {reference:?}");
    assert!(device.0 <= reference.0, "{device:?} against {reference:?}");
    assert!(
        device.1 >= reference.1 - 1e-6,
        "{device:?} against {reference:?}"
    );
}

#[test]
fn unused_lobe_depth_does_not_change_device_subdivision() {
    use telperion_core::{
        math::Vec3,
        surface::{CurvePoint, CurveRun},
    };
    let Some(gpu) = gpu() else { return };
    let mut renderer = Renderer::new(gpu, STILL_FORMAT);
    let (mut mesh, _) = tree("ordinary");
    let (s, c) = std::f64::consts::FRAC_PI_8.sin_cos();
    let points = [0.0, 1.0].map(|x| CurvePoint {
        centre: Vec3::new(x, 0.0, 0.0),
        radius: 0.25,
        along: x,
        normal: Vec3::new(-s, c, 0.0),
        binormal: Vec3::Z,
        sky_visibility: 1.0,
    });
    mesh.curve = Curve::of_runs(
        points.to_vec(),
        vec![CurveRun {
            first: 0,
            count: 2,
            trunk: true,
            aerial: false,
            cut: false,
            dead: false,
            fibre: false,
            root: false,
            parent: u32::MAX,
            section: None,
            largest_radius: 0.25,
        }],
    );
    mesh.curve.furrow_depth = 0.05;
    renderer.submit(&mesh).unwrap();
    let camera = Camera {
        position: Vec3::Z * (f64::from(SIZE.1) / 17.0),
        target: Vec3::default(),
        field_of_view: 90.0,
        near: 0.1,
        far: 100.0,
    };
    render(&mut renderer, &camera, SIZE.0, SIZE.1).unwrap();
    compare(&renderer, &mesh.curve, &camera, SIZE, 1.0);
}

/// At 1.85 pixels the circular bound needs six sides and the curvature
/// bound needs twelve. The two tilts straddle the CPU's rounding at one.
#[test]
fn nearly_vertical_rings_follow_the_cpu_oval_bound() {
    use telperion_core::{
        math::Vec3,
        surface::{CurvePoint, CurveRun},
    };
    let Some(gpu) = gpu() else { return };
    let mut renderer = Renderer::new(gpu, STILL_FORMAT);
    let (mut mesh, _) = tree("ordinary");
    let radius = 0.02;
    let camera = Camera {
        position: Vec3::Z * (f64::from(SIZE.1) * radius / (2.0 * 1.85)),
        target: Vec3::default(),
        field_of_view: 90.0,
        near: 0.1,
        far: 100.0,
    };
    for (tilt, sides) in [(f32::EPSILON, 6), (2.0 * f32::EPSILON, 12)] {
        let (s, c) = f64::from(tilt).sin_cos();
        let points = [0.0, 1.0].map(|along| CurvePoint {
            centre: Vec3::new(-s, c, 0.0) * along,
            radius,
            along,
            normal: Vec3::new(c, s, 0.0),
            binormal: -Vec3::Z,
            sky_visibility: 1.0,
        });
        mesh.curve = Curve::of_runs(
            points.to_vec(),
            vec![CurveRun {
                first: 0,
                count: 2,
                trunk: true,
                aerial: false,
                cut: false,
                dead: false,
                fibre: false,
                root: false,
                parent: u32::MAX,
                section: None,
                largest_radius: radius,
            }],
        );
        renderer.submit(&mesh).unwrap();
        render(&mut renderer, &camera, SIZE.0, SIZE.1).unwrap();
        compare(&renderer, &mesh.curve, &camera, SIZE, 1.0);
        // Two rings and their cap centres.
        assert_eq!(renderer.curve_report().unwrap().vertices, 2 * (sides + 1));
    }
}

/// CPU vs GPU vertex position, analytical normal, and bark parity on trees with
/// sculpted trunk-to-root buttresses, verified at close-up collar views covering
/// both ground buttress ribs/valleys and the unmodulated upper bole.
#[test]
fn trunk_buttress_rings_match_cpu_reference_on_device() {
    let Some(gpu) = gpu() else { return };
    let mut renderer = Renderer::new(gpu, STILL_FORMAT);
    for id in ["oregon-white-oak", "telperion"] {
        let mut family = Preset::from_id(id).unwrap().parameters();
        family.age = family.age.min(40.0);
        family.skeleton.seed = 1;
        let mesh = mesh::drawn(&family).unwrap();
        let curve = mesh.curve.clone();
        assert!(!curve.collars.is_empty(), "{id} must carry trunk collars");
        renderer.submit(&mesh).unwrap();
        let camera = Camera {
            position: telperion_core::math::Vec3::new(2.2, 1.1, 2.2),
            target: telperion_core::math::Vec3::new(0.0, 0.35, 0.0),
            field_of_view: 38.0,
            near: 0.05,
            far: 200.0,
        };
        // First frame sizes feedback; second frame verifies exact scale-1 parity.
        render(&mut renderer, &camera, SIZE.0, SIZE.1).unwrap();
        render(&mut renderer, &camera, SIZE.0, SIZE.1).unwrap();
        let report = renderer.curve_report().unwrap();
        assert_eq!(
            report.overrun, 0,
            "{id} collar view: over budget {report:?}"
        );
        let summary = compare(&renderer, &curve, &camera, SIZE, report.scale);
        println!("{id} buttress collar parity: {summary}");
    }
}

/// CPU vs GPU vertex position, analytical normal, and bark-coord parity under
/// active organic cambial fluting and helical spiral grain.
#[test]
fn organic_cambial_fluting_and_spiral_grain_match_cpu_reference() {
    let Some(gpu) = gpu() else { return };
    let mut renderer = Renderer::new(gpu, STILL_FORMAT);
    let mut family = Preset::Ordinary.parameters();
    family.age = 35.0;
    family.skeleton.seed = 42;
    family.surface.cambial_fluting = 0.75;
    family.surface.spiral_grain = -0.45;
    let mesh = mesh::drawn(&family).unwrap();
    let curve = mesh.curve.clone();
    assert!(curve.sites.iter().any(|site| site.strand()));
    assert!((curve.cambial_fluting - 0.75).abs() < 1e-12);
    assert!((curve.spiral_grain - (-0.45)).abs() < 1e-12);
    renderer.submit(&mesh).unwrap();
    let aspect = f64::from(SIZE.0) / f64::from(SIZE.1);
    let hero = hero_pose(mesh.bounds, aspect, GROUND_REACH);
    render(&mut renderer, &hero, SIZE.0, SIZE.1).unwrap();
    render(&mut renderer, &hero, SIZE.0, SIZE.1).unwrap();
    let report = renderer.curve_report().unwrap();
    assert_eq!(report.overrun, 0, "fluted hero view over budget");
    let summary = compare(&renderer, &curve, &hero, SIZE, report.scale);
    println!("organic cambial fluting + spiral grain parity: {summary}");
}

#[path = "curve/specialization.rs"]
mod specialization;

#[test]
fn aerial_round_wood_and_fillets_match_cpu() {
    let Some(gpu) = gpu() else { return };
    let mut f = Preset::DatePalm.parameters();
    f.age = 11.;
    f.traits.roots.adventitious_rooting = 1.;
    f.traits.roots.aerial_persistence = 0.5;
    let mesh = telperion_core::mesh::drawn(&f).unwrap();
    assert!(mesh
        .curve
        .runs
        .iter()
        .any(|r| r.aerial && mesh.curve.fillet(r.first).is_some()));
    let camera = hero_pose(mesh.bounds, SIZE.0 as f64 / SIZE.1 as f64, GROUND_REACH);
    let mut renderer = Renderer::new(gpu, STILL_FORMAT);
    renderer.submit(&mesh).unwrap();
    render(&mut renderer, &camera, SIZE.0, SIZE.1).unwrap();
    let report = renderer.curve_report().unwrap();
    assert_eq!(report.overrun, 0);
    println!(
        "{}",
        compare(&renderer, &mesh.curve, &camera, SIZE, report.scale)
    );
}

#[test]
fn spreading_stool_matches_cpu_on_device() {
    let Some(gpu) = gpu() else { return };
    let mut f = Preset::EuropeanBeech.parameters();
    f.skeleton.seed = 7;
    f.age = 9.;
    f.traits.form.basitony = 1.;
    f.traits.form.basal_stool_spread = 1.;
    let mut mesh = telperion_core::mesh::drawn(&f).unwrap();
    let built = telperion_core::pipeline::build_on_ground(
        &f,
        telperion_core::pipeline::Request::drawn(),
        &|x, z| 0.12 * (x - z),
    )
    .unwrap();
    mesh.curve = built.outputs.curve.unwrap();
    assert!(
        mesh.curve
            .runs
            .iter()
            .filter(|r| r.parent == u32::MAX)
            .count()
            > 2
    );
    let mut renderer = Renderer::new(gpu, STILL_FORMAT);
    renderer.submit(&mesh).unwrap();
    let camera = hero_pose(mesh.bounds, SIZE.0 as f64 / SIZE.1 as f64, GROUND_REACH);
    render(&mut renderer, &camera, SIZE.0, SIZE.1).unwrap();
    let report = renderer.curve_report().unwrap();
    assert_eq!(report.overrun, 0);
    // The ring a stem of its own starts with, down the slope. A vertex names its
    // limb and not its run, so it is known by its place.
    let vertices = renderer.curve_mesh().unwrap().0;
    let stems = mesh.curve.runs.iter().filter(|r| r.independent_stem());
    let mut feet = stems.map(|r| &mesh.curve.points[r.first as usize]);
    assert!(feet.any(|foot| {
        let below = vertices.chunks_exact(10).filter(|v| {
            let at = Vec3::new(v[0].into(), v[1].into(), v[2].into());
            at.y < -0.001 && at.distance(foot.centre) < 1.01 * foot.radius
        });
        below.count() >= 3
    }));
    println!(
        "{}",
        compare(&renderer, &mesh.curve, &camera, SIZE, report.scale)
    );
}

/// One twig at an arm's length, whose joints the device counts and raises as
/// the reference does: single leaves on a beech and a birch, pairs on a maple.
#[test]
fn a_twigs_joints_stand_where_the_reference_has_them_on_the_device() {
    let Some(gpu) = gpu() else { return };
    let mut renderer = Renderer::new(gpu, STILL_FORMAT);
    for id in ["european-beech", "silver-birch", "japanese-maple"] {
        let mut family = Preset::from_id(id).unwrap().parameters();
        family.age = 12.;
        let mut mesh = mesh::drawn(&family).unwrap();
        let grown = std::mem::take(&mut mesh.curve);
        mesh.foliage.instances = Default::default();
        assert!(grown.joints.high > 0.9);
        let thin = |r: &&CurveRun| {
            r.count > 6 && !r.root && !r.trunk && (0.002..0.004).contains(&r.largest_radius)
        };
        let twigs: Vec<_> = grown.runs.iter().filter(thin).collect();
        assert!(twigs.len() > 8);
        for twig in twigs.iter().step_by(twigs.len() / 4) {
            let points = grown.run_points(twig);
            // A stretch of wood across its foot stands for its bearer.
            let across = |far: f64| CurvePoint {
                centre: points[0].centre + points[0].normal * far,
                radius: 0.008,
                along: points[0].along + far,
                normal: (points[1].centre - points[0].centre).normalized(),
                ..points[0]
            };
            let bearer = [-0.1, 0.1].map(across).map(|mut p| {
                p.binormal = points[0].normal.cross(p.normal);
                p
            });
            let at = points[points.len() / 2].centre;
            let stem = CurveRun {
                first: 0,
                count: 2,
                parent: u32::MAX,
                largest_radius: 0.008,
                ..**twig
            };
            let alone = CurveRun {
                first: 2,
                parent: 0,
                ..**twig
            };
            let mut curve = Curve::of_runs([&bearer, points].concat(), vec![stem, alone]);
            curve.joints = grown.joints;
            let marked = curve.tessellate(&curve_viewer(&eye(at), NEAR), 0.5, None);
            let marked = marked.unwrap().radii.len();
            curve.joints.high = 0.;
            let bare = curve.tessellate(&curve_viewer(&eye(at), NEAR), 0.5, None);
            assert!(marked > bare.unwrap().radii.len(), "{id}: no joint shows");
            curve.joints.high = grown.joints.high;
            mesh.bounds = curve.bounds().unwrap();
            mesh.curve = curve;
            renderer.submit(&mesh).unwrap();
            // The second frame has the room the first one asked for.
            for _ in 0..2 {
                render(&mut renderer, &eye(at), NEAR.0, NEAR.1).unwrap();
            }
            let report = renderer.curve_report().unwrap();
            assert_eq!((report.overrun, report.scale), (0, 1.), "{id}");
            println!(
                "{id}: {}",
                compare(&renderer, &mesh.curve, &eye(at), NEAR, 1.)
            );
        }
    }
}

/// The rings the bud scales of a winter leave stand close, on a young shoot and
/// far out on a long one, and both sides draw as many of them.
#[test]
fn a_winters_rings_are_as_many_on_the_device() {
    let Some(gpu) = gpu() else { return };
    let mut renderer = Renderer::new(gpu, STILL_FORMAT);
    let mut mesh = mesh::drawn(&common::ordinary()).unwrap();
    let grown = std::mem::take(&mut mesh.curve);
    mesh.foliage.instances = Default::default();
    let tenths = |from: i32, to: i32| (from..=to).map(|i| 0.1 * f64::from(i));
    let long = tenths(10, 33).chain([3.39, 3.41, 3.5]).collect();
    for (own, winter) in [(tenths(10, 22).collect(), 1.6), (long, 3.4)] {
        let own: Vec<f64> = own;
        let points = tenths(0, 1).chain(own.iter().copied());
        let points = points.map(|along| CurvePoint {
            centre: Vec3::new(0.3, along, 0.),
            radius: 0.004,
            along,
            normal: Vec3::Z,
            binormal: Vec3::X,
            sky_visibility: 1.,
        });
        let stem = CurveRun {
            first: 0,
            count: 2,
            parent: u32::MAX,
            largest_radius: 0.004,
            ..grown.runs[0]
        };
        let alone = CurveRun {
            first: 2,
            count: own.len() as u32,
            parent: 0,
            trunk: false,
            ..stem
        };
        let mut curve = Curve::of_runs(points.collect(), vec![stem, alone]);
        curve.joints = grown.joints;
        (curve.joints.apart, curve.joints.year) = (0.02, 0.6);
        (curve.joints.paired, curve.joints.high) = (0., 1.);
        mesh.bounds = curve.bounds().unwrap();
        mesh.curve = curve;
        renderer.submit(&mesh).unwrap();
        let eye = eye(Vec3::new(0.3, winter, 0.));
        // The second frame has the room the first one asked for.
        for _ in 0..2 {
            render(&mut renderer, &eye, NEAR.0, NEAR.1).unwrap();
        }
        println!(
            "{winter} m: {}",
            compare(&renderer, &mesh.curve, &eye, NEAR, 1.)
        );
        let device = renderer.curve_mesh().unwrap().0.len() / 10;
        let cpu = mesh.curve.tessellate(&curve_viewer(&eye, NEAR), 0.5, None);
        assert_eq!(device, cpu.unwrap().radii.len(), "{winter}");
    }
}

const NEAR: (u32, u32) = (960, 720);

/// An eye 40 cm from `at`.
fn eye(at: Vec3) -> Camera {
    Camera {
        position: at + Vec3::new(at.x, 0., at.z).normalized() * 0.4,
        target: at,
        field_of_view: 38.,
        near: 0.05,
        far: 500.,
    }
}
