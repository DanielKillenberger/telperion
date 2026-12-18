//! Free leafy ends, shared by wood, station placement and carried sprays.
use super::{plan, CanopyParams};
use crate::{math::smoothstep, tree::Tree};

pub(crate) fn taper(tree: &mut Tree, p: &CanopyParams) {
    if p.apical_tuft == 0. || p.cauline == 0. || p.size == 0. {
        return;
    }
    let mut ends = vec![false; tree.nodes.len()];
    if tree.carried.is_some() {
        for i in tree.bearing_edges() {
            ends[i] = true;
        }
    } else {
        for run in plan::bearing_runs(tree, *p) {
            ends[*run.last().unwrap()] = true;
        }
    }
    for node in &tree.nodes {
        if let Some(parent) = node.parent {
            ends[parent as usize] = false;
        }
    }
    for (i, tip) in ends.iter_mut().enumerate() {
        if *tip {
            *tip = tree.nodes[i].radius <= 0.025 && tree.section(i).is_none();
            if *tip {
                tree.nodes[i].radius *= 1. - 0.92 * p.apical_tuft;
            }
        }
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
