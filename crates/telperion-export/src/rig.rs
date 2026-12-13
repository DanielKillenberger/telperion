//! The skin: one joint a scaffold limb of the motion hierarchy, as nodes
//! that follow the limbs' parent links, each run of the wood bound to its
//! nearest kept ancestor's joint.
use crate::doc::{checked_bytes, reserve_additional, Doc, MAT4};
use serde_json::json;
use telperion_core::{
    colliders::{kept_ancestor, orders, scaffold, Fit},
    mesh::TreeMesh,
    motion::MotionHierarchy,
    Error, Result,
};

/// The most joints `JOINTS_0` can index: it holds unsigned shorts.
const MOST: usize = 1 << 16;

pub(crate) struct Joints {
    pub(crate) skin: usize,
    /// For every curve run, the joint its wood follows.
    pub(crate) of_run: Vec<u16>,
    /// Each joint's run, its node and its pivot in tree-local metres.
    pub(crate) runs: Vec<u32>,
    pub(crate) nodes: Vec<usize>,
    pub(crate) pivots: Vec<[f32; 3]>,
}

impl Joints {
    /// A point's place relative to joint `j`'s node.
    pub(crate) fn local(&self, j: u16, p: [f32; 3]) -> [f32; 3] {
        let o = self.pivots[usize::from(j)];
        [p[0] - o[0], p[1] - o[1], p[2] - o[2]]
    }
}

/// Validates a motion hierarchy against the mesh curve and counts the scaffold joints,
/// enforcing the 65,536 glTF `UNSIGNED_SHORT` joint index limit.
pub(crate) fn count_joints(mesh: &TreeMesh, rig: &MotionHierarchy, fit: Fit) -> Result<usize> {
    let curve = &mesh.curve;
    let limb_per_run = rig
        .limbs
        .iter()
        .enumerate()
        .all(|(i, l)| l.run as usize == i);
    if rig.limbs.len() != curve.runs.len() || !limb_per_run {
        return Err(Error::InvalidInput(
            "motion hierarchy does not match the curve",
        ));
    }
    let kept = scaffold(curve, fit)?;
    let count = kept.iter().filter(|&&k| k).count();
    if count > MOST {
        return Err(Error::ResourceLimit("glTF skin joints past 65,536"));
    }
    Ok(count)
}

pub(crate) fn joints(
    doc: &mut Doc,
    root: usize,
    mesh: &TreeMesh,
    rig: &MotionHierarchy,
    fit: Fit,
) -> Result<Joints> {
    let count = count_joints(mesh, rig, fit)?;
    let curve = &mesh.curve;
    let kept = scaffold(curve, fit)?;
    let mut joint_of = Vec::new();
    reserve_additional(&mut joint_of, curve.runs.len(), "glb joint map")?;
    joint_of.resize(curve.runs.len(), u16::MAX);

    let mut out = Joints {
        skin: 0,
        of_run: Vec::new(),
        runs: Vec::new(),
        nodes: Vec::new(),
        pivots: Vec::new(),
    };
    reserve_additional(&mut out.of_run, curve.runs.len(), "glb joint runs")?;
    reserve_additional(&mut out.runs, count, "glb joints")?;
    reserve_additional(&mut out.nodes, count, "glb joints")?;
    reserve_additional(&mut out.pivots, count, "glb joints")?;
    let mut inverse = Vec::new();
    reserve_additional(&mut inverse, checked_bytes(count, 16)?, "glb inverse bind")?;

    // Parents before children, whatever the runs' ranking.
    let order = orders(curve)?;
    let mut sequence: Vec<usize> = (0..kept.len()).filter(|&r| kept[r]).collect();
    sequence.sort_by_key(|&r| (order[r], r));
    for run in sequence {
        let limb = &rig.limbs[run];
        let j = out.nodes.len() as u16;
        joint_of[run] = j;
        let up = kept_ancestor(curve, &kept, curve.runs[run].parent);
        let parent = (up != u32::MAX).then(|| joint_of[up as usize]);
        let origin = parent.map_or([0.0; 3], |p| out.pivots[usize::from(p)]);
        let p = limb.pivot;
        let node = doc.node(json!({
            "name": format!("joint.{run}"),
            "translation": [p[0] - origin[0], p[1] - origin[1], p[2] - origin[2]],
            "extras": { "telperion": { "limb": {
                "run": run,
                "radius": limb.radius,
                "compliance": limb.compliance,
                "frequency": limb.frequency,
                "phase": limb.phase,
                "tip": limb.tip,
            } } },
        }));
        match parent {
            Some(p) => doc.adopt(out.nodes[usize::from(p)], node),
            None => doc.adopt(root, node),
        }
        out.runs.push(run as u32);
        out.nodes.push(node);
        out.pivots.push(p);
        let mut m = [0.0f32; 16];
        (m[0], m[5], m[10], m[15]) = (1.0, 1.0, 1.0, 1.0);
        (m[12], m[13], m[14]) = (-p[0], -p[1], -p[2]);
        inverse.extend_from_slice(&m);
    }
    for run in 0..curve.runs.len() as u32 {
        let up = kept_ancestor(curve, &kept, run);
        out.of_run.push(if up == u32::MAX {
            0
        } else {
            joint_of[up as usize]
        });
    }
    let matrices = doc.floats(&inverse, MAT4, None)?;
    doc.skins.push(json!({
        "joints": out.nodes,
        "inverseBindMatrices": matrices,
        "skeleton": root,
    }));
    out.skin = doc.skins.len() - 1;
    Ok(out)
}
