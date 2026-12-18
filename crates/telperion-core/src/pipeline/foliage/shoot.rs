//! Free leafy ends, shared by wood, station placement and carried sprays.
use super::{plan, CanopyParams};
use crate::{math::smoothstep, tree::Tree};

pub(crate) fn taper(tree: &mut Tree, p: &CanopyParams) {
    if !tree.leafy_ends.is_empty() || p.apical_tuft == 0. || p.cauline == 0. || p.size == 0. {
        return;
    }
    let mut bearing = vec![false; tree.nodes.len()];
    if tree.carried.is_some() {
        for i in tree.bearing_edges() {
            bearing[i] = true;
        }
    } else {
        for run in plan::bearing_runs(tree, *p) {
            bearing[*run.last().unwrap()] = true;
        }
    }
    // Count clothing too. An attached frond axis is a continuation.
    let mut free = vec![true; tree.nodes.len()];
    for node in &tree.nodes {
        if let Some(parent) = node.parent {
            free[parent as usize] = false;
        }
    }
    let mut ends = vec![false; tree.nodes.len()];
    for (i, tip) in free.into_iter().enumerate() {
        let node = &tree.nodes[i];
        if !tip || node.radius > 0.025 || tree.section(i).is_some() {
            continue;
        }
        if !bearing[i] {
            // On a one-internode shoot bud_bend puts the end on its own
            // chord. Its leaves sit on the preceding chord of that shoot.
            let Some(parent) = node.parent.map(|n| n as usize) else {
                continue;
            };
            if tree.carried.is_none()
                || !bearing[parent]
                || node.branch != tree.nodes[parent].branch
            {
                continue;
            }
            ends[parent] = true;
        }
        tree.nodes[i].radius *= 1. - 0.92 * p.apical_tuft;
        ends[i] = true;
    }
    tree.leafy_ends = ends;
}

pub(crate) fn tuft(tree: &Tree, node: usize, share: f64, fraction: f64) -> f64 {
    if share > 0. && tree.leafy_ends.get(node) == Some(&true) {
        share * smoothstep(0.45, 1., fraction)
    } else {
        0.
    }
}

/// A separate draw per original station, independent of retention and LOD.
/// Surviving leaves are smaller near the lower edge of the renewal zone.
pub(crate) fn basal(zone: f64, y: f64, key: u32, ordinal: u32) -> f64 {
    if zone <= 0. || y >= zone {
        return 1.;
    }
    let keep = smoothstep(0.2 * zone, zone, y);
    let hash = crate::tree::mix32(key ^ ordinal.wrapping_mul(0x9e3779b9) ^ 0xc3985467);
    if f64::from(hash) < keep * 4294967296. {
        0.35 + 0.65 * keep
    } else {
        0.
    }
}
