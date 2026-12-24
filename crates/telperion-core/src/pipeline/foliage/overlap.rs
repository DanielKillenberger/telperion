//! How much a crown's leaves lie over one another, which says how large a
//! share of them has to be drawn to cover what all of them do. Leaves that
//! hide each other cover less than their area, and fewer, larger ones hide
//! each other less; so where a share `k` is kept, the kept ones together need
//! `k^overlap` of the crown's leaf area.
use super::{Element, Instances};

/// The edge of the cell leaves are counted in, in radii of a disc as large
/// as the mean leaf looks from any side.
const CELL: f64 = 4.0;

/// The overlap per e-fold of leaves sharing a cell. Fitted, with `CELL`, to
/// the cover the card draws of 36 crowns, the presets at 15, 35 and 60
/// years, at a quarter, 6 % and 1.5 % of their leaves.
const PER_CROWDING: f64 = 0.10;

/// Bits an axis of the Morton codes holds.
const BITS: u32 = 10;

/// How many times its size a leaf is drawn at where a `share` of the full
/// crown stands for all of it, so the crown keeps its cover. `leaf_enlarged`
/// in the renderer's `leaf.wgsl` is the same rule.
pub fn enlarged(share: f32, overlap: f32) -> f32 {
    share.powf(0.5 * overlap - 0.5)
}

/// The overlap of `instances`, whose Morton `codes` are sorted.
pub(super) fn overlap(
    instances: &Instances,
    element: &Element,
    codes: impl Iterator<Item = u64> + Clone,
) -> f32 {
    let extent = instances.reference.extent;
    let box_edge = (extent.x * extent.y * extent.z).cbrt();
    let cell = CELL * (seen(instances, element) / std::f64::consts::PI).sqrt();
    if !(box_edge > 0.0 && cell > 0.0) {
        return 0.0;
    }
    // Cells halve an axis at a time, so the size asked for lies between two,
    // or past the narrowest the codes can tell, where the trend goes on.
    let depth = (box_edge / cell).log2().max(0.0);
    let from = depth.min(f64::from(BITS - 1)).floor();
    let [wide, narrow] = [0, 1].map(|k| sharing(codes.clone(), from as u32 + k).ln());
    let crowding = (wide + (narrow - wide) * (depth - from)).exp().max(1.0);
    // A share of a crown shows that share of each leaf's neighbours.
    let whole = 1.0 + (crowding - 1.0) / f64::from(instances.source_prefix);
    (PER_CROWDING * whole.ln()).clamp(0.0, 1.0) as f32
}

/// The area the mean leaf shows, over all the sides it is seen from: half a
/// blade's, a quarter of a closed surface's.
fn seen(instances: &Instances, element: &Element) -> f64 {
    let area: f64 = (element.indices.as_chunks::<3>().0.iter())
        .map(|t| {
            let [a, b, c] = t.map(|i| element.positions[i as usize]);
            0.5 * (b - a).cross(c - a).length()
        })
        .sum();
    let squares = |leaf| instances.reference.scale(leaf).powi(2);
    let size: f64 = instances.leaves.iter().map(|&l| squares(l)).sum();
    let sides = 2.0 + 2.0 * element.section_roundness.clamp(0.0, 1.0);
    area * size / instances.len().max(1) as f64 / sides
}

/// How many leaves the mean leaf finds in its own cell, itself among them,
/// where each axis is cut into `2^depth`.
fn sharing(codes: impl Iterator<Item = u64>, depth: u32) -> f64 {
    let (mut last, mut run, mut squares, mut all) = (u64::MAX, 0_u64, 0_u64, 0_u64);
    for code in codes {
        let cell = code >> (3 * (BITS - depth));
        run = if cell == last { run + 1 } else { 1 };
        // The sum of the odd numbers up to a run is its square.
        squares += 2 * run - 1;
        (last, all) = (cell, all + 1);
    }
    squares as f64 / all.max(1) as f64
}

#[cfg(test)]
#[path = "overlap_tests.rs"]
mod tests;
