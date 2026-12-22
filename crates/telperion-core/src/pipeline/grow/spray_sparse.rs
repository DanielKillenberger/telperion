//! The sparse level of a conifer shoot: a few of its needles as closed
//! spikes, for the distances where its needle clusters are finer than a
//! pixel and its six-triangle card is still too plain.

use super::spray_lod::{clamp_into, projected_axis_silhouette, slice_area, ShootNeedle};
use crate::math::Vec3;
use crate::pipeline::foliage::Element;

/// The level's most needles, then its most vertices and indices: each needle
/// is its tip over a three-cornered foot, closed by the foot's own face.
const SPIKES: usize = 16;
pub(super) const SPARSE: (usize, usize) = (4 * SPIKES, 12 * SPIKES);

/// Whether a leaf's blades leave its peg, as a needle's and a fascicle's do,
/// so that one spike can stand for it. A compound leaf's first leaflet stands
/// out on its rachis, past the peg's end (`element::connector`'s last vertex).
pub(super) fn leaves_its_peg(leaf: &Element) -> bool {
    leaf.anatomy.as_ref().is_none_or(|a| {
        let end = leaf.positions[a.vertices.end + 9];
        leaf.positions[a.vertices.start].distance(end) <= end.length()
    })
}

/// Up to sixteen of `needles`, spread evenly along the shoot, each from a
/// foot `radius` wide about its axis to its own tip.
fn spikes(needles: &[ShootNeedle], length: f64, radius: f64, aabb: (Vec3, Vec3)) -> Vec<Vec3> {
    let count = needles.len().min(SPIKES);
    let sin60 = 0.75_f64.sqrt();
    let mut points = Vec::with_capacity(4 * count);
    for i in 0..count {
        let needle = &needles[(2 * i + 1) * needles.len() / (2 * count)];
        let along = needle.dir.normalized();
        let across = along.cross(needle.roll_up);
        let across = if across.length_squared() > 1e-12 {
            across.normalized()
        } else {
            along.perpendicular()
        };
        let up = across.cross(along);
        let r = radius * needle.rad_scale;
        points.extend([
            needle.origin + across * (0.5 * r) + up * (sin60 * r),
            needle.origin - across * r,
            needle.origin + across * (0.5 * r) - up * (sin60 * r),
            needle.origin + along * (length * needle.scale),
        ]);
    }
    for p in &mut points {
        clamp_into(p, aabb);
    }
    points
}

/// The spikes and their triangles, at the one width whose surface and
/// side-and-top silhouette miss the fine shoot's by the same factor, one over
/// and one under. A closed spike shows a quarter of its surface on average,
/// as a round needle does, so both stay close; a flat blade as wide as the
/// silhouette asks carries half the surface. None where that factor passes a
/// third, as it does for scales pressed to the twig: they are no spikes, and
/// such a shoot steps from its clusters to its card.
pub(super) fn sparse_shoot(
    needles: &[ShootNeedle],
    length: f64,
    (area, silhouette): (f64, f64),
    aabb: (Vec3, Vec3),
) -> Option<(Vec<Vec3>, Vec<u32>)> {
    let count = needles.len().min(SPIKES) as u32;
    let triangles: Vec<u32> = (0..count)
        .flat_map(|i| [1, 0, 3, 2, 1, 3, 0, 2, 3, 0, 1, 2].map(|k| 4 * i + k))
        .collect();
    let (mut low, mut high) = (0.0, (aabb.1 - aabb.0).length());
    for _ in 0..20 {
        let radius = 0.5 * (low + high);
        let points = spikes(needles, length, radius, aabb);
        let [side, top] = [false, true]
            .map(|z| projected_axis_silhouette(&points, &triangles, aabb.0, aabb.1, z));
        if slice_area(&points, &triangles) * (side + top) < area * silhouette {
            low = radius;
        } else {
            high = radius;
        }
    }
    let points = spikes(needles, length, low, aabb);
    let kept = slice_area(&points, &triangles) / area;
    (0.75..=4.0 / 3.0)
        .contains(&kept)
        .then_some((points, triangles))
}
