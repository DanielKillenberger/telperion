use super::relief::surfaced;
use super::*;
use telperion_core::surface::Joints;

/// Raises `out`, how far the wood of a level twig stands out from its middle by
/// the millimetre along it, to what the vertices `at` say.
fn profile(out: &mut [f32], at: impl Iterator<Item = [f32; 3]>) {
    for [x, y, z] in at.filter(|p| (0.03..0.3).contains(&p[0])) {
        let own = &mut out[(x * 1000.).round() as usize];
        *own = own.max((y - 2.).hypot(z));
    }
}

/// A stem, and a level twig 30 cm long on it whose sides are turned by `roll`.
fn twig(roll: f64) -> Curve {
    let mut stem = synthetic_curve(2, 0.02, true);
    for p in &mut stem.points {
        (p.centre, p.normal, p.binormal) = (Vec3::Y * (1.9 + 0.04 * p.along), Vec3::Z, Vec3::X);
    }
    let (sin, cos) = roll.sin_cos();
    let rings = (0..7).map(|k| CurvePoint {
        centre: Vec3::new(0.05 * f64::from(k), 2., 0.),
        radius: 0.002,
        along: 2. + 0.05 * f64::from(k),
        normal: Vec3::Y * cos + Vec3::Z * sin,
        binormal: Vec3::Z * cos - Vec3::Y * sin,
        ..stem.points[0]
    });
    let own = CurveRun {
        first: 2,
        count: 7,
        trunk: false,
        parent: 0,
        largest_radius: 0.002,
        ..stem.runs[0]
    };
    let points = stem.points.iter().copied().chain(rings).collect();
    Curve::of_runs(points, vec![stem.runs[0], own])
}

/// The scars of a twig, and the group of rings between its two years, stand
/// where the reference has them.
#[test]
fn a_twigs_joints_stand_where_the_reference_has_them_in_a_forest() {
    let Ok(gpu) = pollster::block_on(Gpu::request(None)) else {
        return;
    };
    let camera = Camera {
        position: Vec3::new(0., 2., 0.6),
        target: Vec3::new(0., 2., 0.),
        field_of_view: FIELD_OF_VIEW,
        near: 0.1,
        far: 500.,
    };
    for paired in [0., 1.] {
        let mut wood = [[0.; 301]; 2];
        // Turned, so that some side of it stands where each scar is highest.
        for roll in 0..8 {
            let mut curve = twig(f64::from(roll) * std::f64::consts::TAU / 8.);
            curve.joints = Joints {
                apart: 0.025,
                year: 0.17,
                turn: 2.4,
                paired,
                high: 1.,
            };
            let bytes = surfaced(&gpu, &curve, true);
            let drawn = bytemuck::cast_slice::<_, f32>(&bytes);
            let drawn = drawn.chunks_exact(FOREST_WOOD_VERTEX_FLOATS as usize);
            profile(&mut wood[0], drawn.map(|v| [v[0], v[1], v[2]]));
            let viewer = crate::curve_viewer(&camera, (1920, 1080));
            let held = curve.tessellate(&viewer, 0.5, None).unwrap();
            let held = held.positions.chunks_exact(3);
            profile(&mut wood[1], held.map(|p| [p[0], p[1], p[2]]));
        }
        // The rings of a winter stand 1.6 mm apart, and nearly as high.
        let marks = |of: &[f32; 301]| -> Vec<usize> {
            let about = |k: usize| of[k - 4..of.len().min(k + 5)].iter().copied();
            let high = |k: &usize| of[*k] > 0.0022 && of[*k] > 0.97 * about(*k).fold(0., f32::max);
            (30..300).filter(high).collect()
        };
        let [is, was] = wood.each_ref().map(marks);
        println!("{paired}: {was:?} {is:?}");
        assert!(was.len() > 9);
        let beside = |k: &usize, all: &[usize]| all.iter().any(|at| at.abs_diff(*k) <= 1);
        assert!(was.iter().all(|k| beside(k, &is)) && is.iter().all(|k| beside(k, &was)));
    }
}
