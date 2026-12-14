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
/// fall's envelope take it.
pub(super) fn bole_radius(height: f64) -> f64 {
    (0.03 * height).clamp(0.25, 0.6)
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
    let radius = bole_radius(height);
    let bole = first_root(
        dir.x * dir.x + dir.z * dir.z,
        origin.x * dir.x + origin.z * dir.z,
        origin.x * origin.x + origin.z * origin.z - radius * radius,
    )
    .filter(|&t| (0.0..=height).contains(&(origin.y + t * dir.y)));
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
