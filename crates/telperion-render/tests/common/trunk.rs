//! Cameras on a tree's trunk, stated by where they stand to its bark.
use telperion_core::{math::Vec3, surface::Curve};
use telperion_render::Camera;

/// The trunk's centre and radius at height `y`.
pub fn trunk_at(curve: &Curve, y: f64) -> (Vec3, f64) {
    let trunk = curve.runs.iter().find(|r| r.trunk).expect("a trunk");
    let points = curve.run_points(trunk);
    let pair = points
        .windows(2)
        .find(|p| p[1].centre.y >= y)
        .expect("a height on the trunk");
    let t = ((y - pair[0].centre.y) / (pair[1].centre.y - pair[0].centre.y)).clamp(0.0, 1.0);
    (
        pair[0].centre + (pair[1].centre - pair[0].centre) * t,
        pair[0].radius + (pair[1].radius - pair[0].radius) * t,
    )
}

/// The lowest limb over a third of the trunk's radius where it leaves it:
/// its height and its azimuth, where the tree has one.
pub fn fork(curve: &Curve) -> Option<(f64, f64)> {
    let index = curve.runs.iter().position(|r| r.trunk).unwrap() as u32;
    let limbs = curve.runs.iter().filter(|r| !r.root && r.parent == index);
    let mut large: Vec<_> = limbs
        .map(|r| curve.run_points(r))
        .filter(|p| p.len() > 2 && p[0].radius > 0.33 * trunk_at(curve, p[0].centre.y).1)
        .collect();
    large.sort_by(|a, b| a[0].centre.y.total_cmp(&b[0].centre.y));
    let limb = large.first()?;
    let run = limb[2].centre - limb[0].centre;
    Some((limb[0].centre.y, run.x.atan2(run.z).to_degrees()))
}

/// Looks at the bark at `height`, seen from `azimuth` and `elevation` degrees
/// (negative looks up) at `distance` metres.
pub fn look(curve: &Curve, height: f64, azimuth: f64, elevation: f64, distance: f64) -> Camera {
    let (sin, cos) = azimuth.to_radians().sin_cos();
    let (rise, level) = elevation.to_radians().sin_cos();
    let (centre, radius) = trunk_at(curve, height);
    let target = centre + Vec3::new(sin, 0.0, cos) * radius;
    Camera {
        position: target + Vec3::new(sin * level, rise, cos * level) * distance,
        target,
        field_of_view: 38.0,
        near: 0.01,
        far: 500.0,
    }
}
