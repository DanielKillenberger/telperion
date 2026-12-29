use super::Camera;
use telperion_core::{
    math::Vec3,
    mesh::{self, TreeMesh},
    presets::Preset,
    surface::{Curve, CurvePoint, CurveRun},
    Family,
};
pub(super) fn camera(distance: f64) -> Camera {
    Camera {
        position: Vec3::new(0.0, 5.0, distance),
        target: Vec3::new(0.0, 5.0, 0.0),
        field_of_view: 2.0 * (1.6 / distance).atan().to_degrees(),
        near: 0.05,
        far: 100.0,
    }
}

pub(super) fn shoot(tip_radius: f64) -> (Family, TreeMesh) {
    let mut family = Preset::SilverBirch.parameters();
    family.age = 5.0;
    let mut mesh = mesh::drawn(&family).unwrap();
    mesh.foliage.instances = Default::default();
    mesh.organ = None;
    let angle = 0.12_f64.atan();
    let tip = |t: f64| CurvePoint {
        centre: Vec3::new(0.12 * t, 5.0 + t, 0.0),
        radius: 0.0015 + t * (tip_radius - 0.0015),
        along: 5.0 + t,
        normal: Vec3::new(angle.cos(), -angle.sin(), 0.0),
        binormal: -Vec3::Z,
        sky_visibility: 1.0,
    };
    let mut base = tip(0.0);
    base.radius = 0.04;
    let run = CurveRun {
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
        largest_radius: base.radius,
    };
    mesh.curve = Curve::of_runs(
        vec![
            CurvePoint {
                centre: Vec3::ZERO,
                along: 0.0,
                ..base
            },
            base,
            tip(0.0),
            tip(0.5),
            tip(1.0),
        ],
        vec![
            run,
            CurveRun {
                first: 2,
                count: 3,
                trunk: false,
                aerial: false,
                cut: false,
                dead: false,
                fibre: false,
                root: false,
                parent: 0,
                largest_radius: 0.0015,
                section: None,
            },
        ],
    );
    mesh.bounds = mesh.curve.bounds().unwrap();
    (family, mesh)
}
