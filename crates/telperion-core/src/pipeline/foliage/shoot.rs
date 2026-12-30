//! Free leafy ends, shared by wood, station placement and carried sprays.
use crate::math::smoothstep;
#[cfg(feature = "geometry")]
use crate::{
    pipeline::{drawn, stage, PlanInput, Request},
    tree::Tree,
    Result,
};

#[cfg(feature = "geometry")]
pub(crate) fn taper(tree: &mut Tree, input: &PlanInput) -> Result<()> {
    let p = &input.canopy;
    if !tree.leafy_ends.is_empty() || p.apical_tuft == 0. || p.cauline == 0. || p.size == 0. {
        return Ok(());
    }
    let mut bearing = vec![false; tree.nodes.len()];
    if tree.carried.is_some() {
        for i in tree.bearing_edges() {
            bearing[i] = true;
        }
    } else {
        let twig = input.twig.clone()?;
        if let Some(runs) = super::plan::runs(tree, input.envelope, *p, Some(twig))? {
            for run in runs {
                let last = run.along.len() - 1;
                let end = run.along[last];
                let near = end - 0.1 * (end - run.along[last - 1]);
                let first = run.stations_before(near, twig, p.opposite_leaves);
                if run.kept_between(tree, twig, p.opposite_leaves, (first, run.count)) > 0 {
                    bearing[run.nodes[last]] = true;
                }
            }
        }
    }
    // Count clothing too. An attached frond axis is a continuation.
    let mut free = vec![true; tree.nodes.len()];
    for node in tree.living() {
        if let Some(parent) = node.parent {
            free[parent as usize] = false;
        }
    }
    let mut ends = vec![false; tree.nodes.len()];
    for (i, &tip) in free.iter().enumerate() {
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
        ends[i] = true;
    }
    // These are candidate spans for tucking. Keep the same mask during
    // coverage and final placement so both test the same fitted seats.
    tree.leafy_ends = ends;
    let mut reach = Vec::new();
    if let Some(carried) = tree.carried.as_ref() {
        reach.resize(tree.nodes.len(), 0f32);
        let prepared = stage::prepare(tree, input, Request::drawn(), false)?;
        drawn::carried_sprays(
            tree,
            carried,
            input,
            &prepared,
            1.,
            None,
            Some(&mut reach),
            None,
            None,
            None,
        )?;
    }
    for (i, tip) in free.into_iter().enumerate() {
        if !tip || !tree.leafy_ends[i] {
            continue;
        }
        let cover = if reach.is_empty() {
            1.
        } else {
            // On a bent shoot even a spray filling its entire bearing
            // span can stop well short of the end of the next chord.
            let seat = if bearing[i] {
                i
            } else {
                tree.nodes[i].parent.unwrap() as usize
            };
            if reach[seat] == 0. {
                continue;
            }
            let peg = &tree.nodes[seat];
            let base = &tree.nodes[peg.parent.unwrap() as usize];
            let length = base.position.distance(peg.position);
            let past = peg.position.distance(tree.nodes[i].position);
            smoothstep(
                0.8 * length,
                0.9 * length,
                f64::from(reach[seat]) * length - past,
            )
        };
        tree.nodes[i].radius *= 1. - 0.92 * p.apical_tuft * cover;
    }
    Ok(())
}

#[cfg(feature = "geometry")]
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
