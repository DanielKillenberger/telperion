//! Picking a standing tree with a ray (`forest-physical-felling`): against
//! its bole, a cylinder about the trunk's axis, and its crown, the ellipsoid
//! its leaves' box holds.
use telperion_core::{math::Vec3, surface::Bounds};

/// The tree a ray meets first, how far along the ray and where.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TreePick {
    pub index: usize,
    pub distance: f64,
    pub point: Vec3,
}

/// The bole's radius for a tree `height` metres tall, as picking and a
/// fall's envelope take it: 3 % of the height, between 0.25 and 0.6 m, and
/// never over a tenth of the height, so a sapling's is as slight as it is.
pub(super) fn bole_radius(height: f64) -> f64 {
    (0.03 * height).clamp(0.25, 0.6).min(0.1 * height)
}

/// Distance along the ray to the bole: the upright cylinder of `radius`
/// about the trunk's axis from the ground to `height`, its two ends
/// included. The ray's stretch between the ends' planes is cut to its
/// stretch inside the wall.
fn ray_bole(origin: Vec3, dir: Vec3, radius: f64, height: f64) -> Option<f64> {
    let (mut near, mut far) = (0.0_f64, f64::INFINITY);
    if dir.y.abs() > 1e-12 {
        let (low, top) = (-origin.y / dir.y, (height - origin.y) / dir.y);
        near = near.max(low.min(top));
        far = far.min(low.max(top));
    } else if !(0.0..=height).contains(&origin.y) {
        return None;
    }
    let a = dir.x * dir.x + dir.z * dir.z;
    let b = origin.x * dir.x + origin.z * dir.z;
    let c = origin.x * origin.x + origin.z * origin.z - radius * radius;
    let disc = b * b - a * c;
    if a > 1e-12 && disc >= 0.0 {
        near = near.max((-b - disc.sqrt()) / a);
        far = far.min((-b + disc.sqrt()) / a);
    } else if a > 1e-12 || c > 0.0 {
        return None;
    }
    (near <= far).then_some(near)
}

/// The nearest root of `a t^2 + 2 b t + c = 0` at or past zero.
fn first_root(a: f64, b: f64, c: f64) -> Option<f64> {
    let disc = b * b - a * c;
    if a <= 1e-12 || disc < 0.0 {
        return None;
    }
    let root = disc.sqrt();
    [(-b - root) / a, (-b + root) / a]
        .into_iter()
        .find(|&t| t >= 0.0)
}

/// Distance along the tree-local ray from `origin` in unit `dir` to the
/// tree whose wood stands in `bounds` under the leaf box `crown`.
pub(super) fn ray_tree(
    origin: Vec3,
    dir: Vec3,
    bounds: Bounds,
    crown: Option<Bounds>,
) -> Option<f64> {
    let height = bounds.max.y;
    let bole = ray_bole(origin, dir, bole_radius(height), height);
    let leaves = crown.and_then(|c| {
        let half = (c.max - c.min) * 0.5;
        if half.x <= 1e-6 || half.y <= 1e-6 || half.z <= 1e-6 {
            return None;
        }
        let centre = (c.min + c.max) * 0.5;
        let squash = |v: Vec3| Vec3::new(v.x / half.x, v.y / half.y, v.z / half.z);
        let (o, d) = (squash(origin - centre), squash(dir));
        first_root(d.dot(d), o.dot(d), o.dot(o) - 1.0)
    });
    match (bole, leaves) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (a, b) => a.or(b),
    }
}
