//! What a fall reads of a forest tree, and the box the felled tree fills
//! (`forest-physical-felling`).
use telperion_core::{math::Vec3, surface::Bounds};

use super::{Fall, FellShape, FellState};
use crate::forest::{renderer::union_bounds, tree::ForestTree};

/// The widest a box reaches from the trunk's axis.
fn radius_about_axis(b: Bounds) -> f64 {
    b.min
        .x
        .abs()
        .max(b.max.x.abs())
        .max(b.min.z.abs())
        .max(b.max.z.abs())
}

pub(super) fn crown_radius(tree: &ForestTree) -> f64 {
    radius_about_axis(tree.crown.unwrap_or(tree.local_bounds))
}

pub(super) fn shape_of(tree: &ForestTree) -> FellShape {
    let height = tree.local_bounds.max.y.max(0.5);
    FellShape {
        base: tree.placement.position,
        height,
        crown_base: tree
            .crown
            .map_or(0.5 * height, |c| c.min.y.clamp(0.0, height)),
        crown_radius: crown_radius(tree),
        trunk_top: tree.trunk_top.map(|span| span.map(f64::from)),
    }
}

impl FellShape {
    /// Where a saw asked for at `cut` goes through the trunk: there, or at
    /// the top of the trunk's last span when it would land inside it. The
    /// tessellator draws the wood between a cut and the top of the span it
    /// crosses from the trunk's next span, and the last has none, so the
    /// whole trunk stays as the stump and the crown turns from its top.
    pub(super) fn sawn_at(&self, cut: f64) -> f64 {
        match self.trunk_top {
            Some([low, high]) if low < cut && cut < high => high,
            _ => cut,
        }
    }
}

/// A point of the standing tree above a cut at `cut`, turned `tilt` radians
/// about the horizontal unit `axis` through the pivot, as `forest_fell.wgsl`
/// turns it.
pub(super) fn hinged(p: Vec3, cut: f64, axis: [f64; 2], tilt: f64) -> Vec3 {
    let pivot = Vec3::new(0.0, cut, 0.0);
    let axis = Vec3::new(axis[0], 0.0, axis[1]);
    let v = p - pivot;
    let (sin, cos) = tilt.sin_cos();
    pivot + v * cos + axis.cross(v) * sin + axis * (axis.dot(v) * (1.0 - cos))
}

/// The box a felled tree fills in its own frame: its stump, its log where
/// it lies or turns, and while it falls the air it is still leaving.
pub(super) fn felled_bounds(local: Bounds, cut: f64, axis: [f64; 2], fall: &Fall) -> Bounds {
    let stump = Bounds {
        min: local.min,
        max: Vec3::new(local.max.x, cut.min(local.max.y), local.max.z),
    };
    if fall.state() == FellState::StumpOnly {
        return stump;
    }
    let (a, b) = (Vec3::new(local.min.x, cut, local.min.z), local.max);
    let mut out = match fall.state() {
        FellState::Falling => local,
        _ => stump,
    };
    for corner in 0..8 {
        let pick =
            |bit: usize, low: f64, high: f64| if corner >> bit & 1 == 0 { low } else { high };
        let p = hinged(
            Vec3::new(pick(0, a.x, b.x), pick(1, a.y, b.y), pick(2, a.z, b.z)),
            cut,
            axis,
            fall.tilt(),
        );
        out = union_bounds(out, Bounds { min: p, max: p });
    }
    out
}
