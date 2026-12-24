//! Leaves and flowers: each element once as a mesh, drawn by instancing
//! nodes (`EXT_mesh_gpu_instancing`), one a joint and kind where the wood is
//! skinned so a limb's leaves move with it, else one a kind under the root.
use crate::{
    doc::{
        checked_bytes, reserve_additional, Doc, Layout, ARRAY_BUFFER, ELEMENT_ARRAY_BUFFER,
        INSTANCING, UNSIGNED_INT, VEC2, VEC3, VEC4,
    },
    rig::Joints,
    BLOOM, DEAD, LEAF,
};
use serde_json::json;
use std::collections::BTreeMap;
use telperion_core::{
    colliders::off_segment,
    foliage::{withered, Element, Instances},
    math::Vec3,
    mesh::{Foliage, TreeMesh},
    motion::MotionHierarchy,
    Error, Result,
};
use telperion_materials::outline::{leaf_mask, MASK_EDGE};

pub(crate) fn foliage(
    doc: &mut Doc,
    root: usize,
    mesh: &TreeMesh,
    rig: Option<&MotionHierarchy>,
    joints: Option<&Joints>,
    mask: Option<&[u8]>,
) -> Result<()> {
    let leaves = &mesh.foliage;
    let owners = match (rig, joints) {
        (Some(rig), Some(j)) if !leaves.instances.is_empty() => {
            if rig.foliage_limbs.len() != leaves.instances.len() {
                return Err(Error::InvalidInput(
                    "motion hierarchy does not match the leaves",
                ));
            }
            // `rig::joints` holds each limb to the run of its own index.
            let mut mapped = Vec::new();
            reserve_additional(&mut mapped, rig.foliage_limbs.len(), "glb foliage owners")?;
            for &limb in &rig.foliage_limbs {
                let joint = j
                    .of_run
                    .get(limb as usize)
                    .copied()
                    .ok_or(Error::InvalidInput(
                        "leaf limb outside the motion hierarchy",
                    ))?;
                mapped.push(joint);
            }
            mapped
        }
        _ => Vec::new(),
    };
    if let Some(png) = mask {
        doc.texture(png)?;
        for material in [LEAF, DEAD] {
            let material = &mut doc.materials[material];
            material["alphaMode"] = json!("MASK");
            material["pbrMetallicRoughness"]["baseColorTexture"] = json!({ "index": 0 });
        }
    }
    if let Some(meshes) = element(doc, &leaves.element, "leaf", &[LEAF, DEAD], mask.is_some())? {
        let kind = |i: usize| Some(usize::from(withered(leaves.instances.leaves[i])));
        place(doc, root, leaves, &meshes, kind, &owners, joints)?;
    }
    if let Some(organ) = &mesh.organ {
        if let Some(meshes) = element(doc, &organ.element, "flower", &[BLOOM], false)? {
            let nearest = match (rig, joints) {
                (Some(rig), Some(j)) => nearest_joints(organ, rig, j)?,
                _ => Vec::new(),
            };
            // A flagged organ instance is a rachis, which the renderer draws as a
            // stalk alone (`foliage.wgsl`); stalks are not exported.
            let floret = |i| flower(&organ.instances, i).then_some(0);
            place(doc, root, organ, &meshes, floret, &nearest, joints)?;
        }
    }
    Ok(())
}

/// The leaf's outline as a white PNG whose alpha cuts it (`leaf_mask`); none
/// for a leaf nothing cuts, or an element built by hand without coordinates.
pub(crate) fn mask(e: &Element) -> Result<Option<Vec<u8>>> {
    let outline = e.anatomy.as_ref().filter(|_| !e.coords.is_empty());
    let Some(alpha) = outline.and_then(|a| leaf_mask(&a.outline, e.section_roundness as f32))
    else {
        return Ok(None);
    };
    let rgba: Vec<u8> = alpha.iter().flat_map(|&a| [255, 255, 255, a]).collect();
    if e.coords.len() != 2 * e.positions.len() {
        return Err(Error::InvalidInput(
            "leaf coordinates are not one pair a vertex",
        ));
    }
    let mut png = Vec::new();
    let mut encoder = png::Encoder::new(&mut png, MASK_EDGE as u32, MASK_EDGE as u32);
    encoder.set_color(png::ColorType::Rgba);
    encoder
        .write_header()
        .and_then(|mut w| w.write_image_data(&rgba))
        .map_err(|_| Error::InvalidInput("leaf outline texture"))?;
    Ok(Some(png))
}

/// The element's mesh once per material, sharing its accessors, with its
/// texture coordinates where `textured`; none for an element with no
/// triangles.
fn element(
    doc: &mut Doc,
    e: &Element,
    name: &str,
    materials: &[usize],
    textured: bool,
) -> Result<Option<Vec<usize>>> {
    if e.indices.is_empty() {
        return Ok(None);
    }
    let mut xyz = Vec::new();
    reserve_additional(
        &mut xyz,
        checked_bytes(e.positions.len(), 3)?,
        "glb foliage element",
    )?;
    for p in &e.positions {
        xyz.extend_from_slice(&[p.x as f32, p.y as f32, p.z as f32]);
    }
    let mut attributes = json!({ "POSITION": doc.positions(&xyz)? });
    if textured {
        // Along the blade, and across it from the left margin.
        let uv: Vec<f32> = (e.coords.chunks_exact(2))
            .flat_map(|c| [c[0], 0.5 + 0.5 * c[1]])
            .collect();
        attributes["TEXCOORD_0"] = json!(doc.floats(&uv, VEC2, Some(ARRAY_BUFFER))?);
    }
    let idx_bytes = checked_bytes(e.indices.len(), 4)?;
    let scalar = Layout {
        component: UNSIGNED_INT,
        kind: "SCALAR",
        normalized: false,
    };
    let indices = doc.accessor_with(
        idx_bytes,
        e.indices.len(),
        scalar,
        Some(ELEMENT_ARRAY_BUFFER),
        "glb foliage indices",
        |bin| {
            for &i in &e.indices {
                bin.extend_from_slice(&i.to_le_bytes());
            }
        },
    )?;
    let meshes = materials.iter().map(|&material| {
        doc.meshes.push(json!({
            "name": format!("{name}.{}", doc.materials[material]["name"].as_str().unwrap_or("")),
            "primitives": [{ "attributes": attributes, "indices": indices, "material": material }],
        }));
        doc.meshes.len() - 1
    });
    Ok(Some(meshes.collect()))
}

/// One instancing node a (joint, kind) group, an instance `kind` names no
/// mesh for left out, under the joint's node where
/// `owners` names one for each instance, else under the root.
fn place(
    doc: &mut Doc,
    root: usize,
    foliage: &Foliage,
    meshes: &[usize],
    kind: impl Fn(usize) -> Option<usize>,
    owners: &[u16],
    joints: Option<&Joints>,
) -> Result<()> {
    let mut groups: BTreeMap<(Option<u16>, usize), Vec<usize>> = BTreeMap::new();
    for i in 0..foliage.instances.len() {
        let joint = owners.get(i).copied().filter(|_| joints.is_some());
        if let Some(kind) = kind(i) {
            groups.entry((joint, kind)).or_default().push(i);
        }
    }
    for ((joint, kind), members) in groups {
        let n = members.len();
        let mut t = Vec::new();
        let mut r = Vec::new();
        let mut s = Vec::new();
        reserve_additional(&mut t, checked_bytes(n, 3)?, "glb foliage translations")?;
        reserve_additional(&mut r, checked_bytes(n, 4)?, "glb foliage rotations")?;
        reserve_additional(&mut s, checked_bytes(n, 3)?, "glb foliage scales")?;
        for &i in &members {
            let m = foliage.instances.matrix(i);
            let at = [m[12], m[13], m[14]];
            let at = match (joint, joints) {
                (Some(j), Some(joints)) => joints.local(j, at),
                _ => at,
            };
            let (rotation, scale) = decompose(&m);
            let scale = scale * grown(&foliage.instances, i);
            t.extend_from_slice(&at);
            r.extend_from_slice(&rotation);
            s.extend_from_slice(&[scale; 3]);
        }
        let attributes = json!({
            "TRANSLATION": doc.floats(&t, VEC3, None)?,
            "ROTATION": doc.floats(&r, VEC4, None)?,
            "SCALE": doc.floats(&s, VEC3, None)?,
        });
        let mesh = meshes[kind];
        let name = doc.meshes[mesh]["name"].clone();
        let node = doc.node(json!({
            "name": name,
            "mesh": mesh,
            "extensions": { INSTANCING: { "attributes": attributes } },
        }));
        let parent = match (joint, joints) {
            (Some(j), Some(joints)) => joints.nodes[usize::from(j)],
            _ => root,
        };
        doc.adopt(parent, node);
        doc.instanced = true;
    }
    Ok(())
}

/// Whether organ `i` is a flower or fruit: not a rachis, nor a stalk that
/// bears others while its own flower is shut.
pub(crate) fn flower(organs: &Instances, i: usize) -> bool {
    !withered(organs.leaves[i]) && grown(organs, i) > 0.
}

/// How large placement `i` stands of the size it is placed at: a flower
/// placed at the size of the largest one its stalk bears can be smaller.
fn grown(placed: &Instances, i: usize) -> f32 {
    let state = placed.development.get(i);
    state.map_or(1., |d| f32::from(d[0].max(d[1])) / 255.)
}

/// The unit quaternion (x, y, z, w) and uniform scale of a stored leaf's
/// column-major transform, a rotation times a scale.
fn decompose(m: &[f32; 16]) -> ([f32; 4], f32) {
    let col = |c: usize| Vec3::new(m[c * 4] as f64, m[c * 4 + 1] as f64, m[c * 4 + 2] as f64);
    let scale = col(0).length();
    if !(scale > 0.0 && scale.is_finite()) {
        return ([0.0, 0.0, 0.0, 1.0], 0.0);
    }
    let [x, y, z] = [col(0) / scale, col(1) / scale, col(2) / scale];
    let (m00, m11, m22) = (x.x, y.y, z.z);
    let trace = m00 + m11 + m22;
    let q = if trace > 0.0 {
        let s = (trace + 1.0).sqrt() * 2.0;
        [(y.z - z.y) / s, (z.x - x.z) / s, (x.y - y.x) / s, 0.25 * s]
    } else if m00 > m11 && m00 > m22 {
        let s = (1.0 + m00 - m11 - m22).sqrt() * 2.0;
        [0.25 * s, (y.x + x.y) / s, (z.x + x.z) / s, (y.z - z.y) / s]
    } else if m11 > m22 {
        let s = (1.0 + m11 - m00 - m22).sqrt() * 2.0;
        [(y.x + x.y) / s, 0.25 * s, (z.y + y.z) / s, (z.x - x.z) / s]
    } else {
        let s = (1.0 + m22 - m00 - m11).sqrt() * 2.0;
        [(z.x + x.z) / s, (z.y + y.z) / s, 0.25 * s, (x.y - y.x) / s]
    };
    let n = q.iter().map(|v| v * v).sum::<f64>().sqrt();
    (q.map(|v| (v / n) as f32), scale as f32)
}

/// Each flower's joint: the kept limb whose pivot-to-tip segment stands
/// nearest it. Flowers keep no limb of their own (`foliage_limbs` is the
/// leaves'), so the nearest scaffold carries them.
fn nearest_joints(organ: &Foliage, rig: &MotionHierarchy, joints: &Joints) -> Result<Vec<u16>> {
    let v = |p: [f32; 3]| Vec3::new(p[0] as f64, p[1] as f64, p[2] as f64);
    let mut limbs = Vec::new();
    reserve_additional(&mut limbs, joints.runs.len(), "glb flower joints")?;
    for (j, &run) in joints.runs.iter().enumerate() {
        let limb = &rig.limbs[run as usize];
        limbs.push((j as u16, v(limb.pivot), v(limb.tip)));
    }
    let mut out = Vec::new();
    reserve_additional(&mut out, organ.instances.len(), "glb flower owners")?;
    for i in 0..organ.instances.len() {
        let p = organ.instances.position(i);
        let d = |&(_, a, b): &(u16, Vec3, Vec3)| off_segment(p, a, b);
        let nearest = limbs
            .iter()
            .min_by(|x, y| d(x).total_cmp(&d(y)))
            .map_or(0, |l| l.0);
        out.push(nearest);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_leaf_of_no_size_turns_nowhere() {
        let ([x, y, z, w], scale) = super::decompose(&[0.0; 16]);
        assert_eq!(([x, y, z, w], scale), ([0.0, 0.0, 0.0, 1.0], 0.0));
        let mut m = [0.0f32; 16];
        (m[0], m[5], m[10], m[15]) = (2.0, 2.0, 2.0, 1.0);
        assert_eq!(super::decompose(&m), ([0.0, 0.0, 0.0, 1.0], 2.0));
    }
}
