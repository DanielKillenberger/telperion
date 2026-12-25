//! Compact tree-local ownership shared by Mid curves, static shadow wood
//! and Morton-ordered leaves. Curve runs are radius-ordered, so a child's
//! source run can precede its parent.
use telperion_core::{
    motion::{hierarchy_from_curve, MotionLimb, MotionRig},
    surface::Curve,
};

use crate::device::{RenderError, Result};

/// `owners` without the runs thinner than `thin`: each goes to the owner of
/// the first run below it that is not. A root keeps itself.
fn borne(curve: &Curve, owners: Vec<u32>, thin: f64) -> Vec<u32> {
    let bearer = |at: u32| {
        let run = &curve.runs[at as usize];
        let borne = run.largest_radius < thin && run.parent != u32::MAX;
        borne.then(|| owners[run.parent as usize])
    };
    // No path is longer than there are runs, unless it is a circle.
    let last = |&owner: &u32| {
        let path = std::iter::successors(Some(owner), |&at| bearer(at));
        path.take(owners.len()).last().unwrap_or(owner)
    };
    owners.iter().map(last).collect()
}

/// The limbs a far tree sways by, and each run's among them. A run thinner
/// than `thin` metres is not drawn far off, so it moves with what bears it.
pub(super) fn mid_ownership(
    curve: &Curve,
    rig: MotionRig,
    thin: f64,
) -> Result<(Vec<MotionLimb>, Vec<u32>)> {
    // Mesh wire runs are consumed here before the curve GPU packer.
    for run in &curve.runs {
        if run.count == 0
            || run
                .first
                .checked_add(run.count)
                .is_none_or(|end| end as usize > curve.points.len())
            || (run.parent != u32::MAX && run.parent as usize >= curve.runs.len())
        {
            return Err(RenderError::InvalidInput("invalid motion run".into()));
        }
    }
    // TreeMesh carries the rig only. Invert MotionRig::compute's bounded
    // branch frequency to recover its effective modulus.
    let moe = (f64::from(rig.branch_freq) / 1.10).powi(2);
    let hierarchy = hierarchy_from_curve(curve, None, &[], rig, moe)?;
    let mut owners = borne(curve, hierarchy.mapping_for_error(0.005 * rig.height), thin);

    // Wood vertex word 10 and cluster limb_geom each dedicate 16 bits to
    // the local owner. Merge further by the same schedule if necessary.
    const ADDRESSES: usize = u16::MAX as usize + 1;
    if owners.len() > ADDRESSES {
        let survivors = owners
            .iter()
            .enumerate()
            .filter(|(i, id)| *i == **id as usize)
            .count();
        if survivors > ADDRESSES {
            owners = borne(curve, hierarchy.mapping_for_count(ADDRESSES), thin);
        }
    }

    // Walk each surviving path once, then emit it root-first so the pose
    // evaluator can read the parent's transform in a single forward pass.
    let mut compact = Vec::new();
    let mut index = vec![u32::MAX; owners.len()];
    let mut path = Vec::new();
    for &owner in &owners {
        let mut run = owner;
        while run != u32::MAX && index[run as usize] == u32::MAX {
            if path.len() == owners.len() {
                return Err(RenderError::InvalidInput("cyclic motion runs".into()));
            }
            path.push(run);
            let parent = hierarchy.limbs[run as usize].parent;
            run = if parent == u32::MAX {
                parent
            } else {
                owners[parent as usize]
            };
        }
        let mut parent = if run == u32::MAX {
            run
        } else {
            index[run as usize]
        };
        while let Some(run) = path.pop() {
            let mut limb = hierarchy.limbs[run as usize];
            limb.parent = parent;
            parent = compact.len() as u32;
            index[run as usize] = parent;
            compact.push(limb);
        }
    }
    if compact.len() > ADDRESSES {
        return Err(RenderError::InvalidInput(format!(
            "{} independent motion roots need more than 16-bit local IDs",
            compact.len()
        )));
    }
    for owner in &mut owners {
        *owner = index[*owner as usize];
    }
    Ok((compact, owners))
}
