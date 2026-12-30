//! The prickles on the bark: one mesh drawn by instancing nodes, one a joint
//! where the wood is skinned, coloured by vertex from the bark's own colour at
//! the foot to cork above it.
use crate::{
    doc::{Doc, ARRAY_BUFFER, VEC3},
    foliage::{element, instance, place},
    rig::Joints,
};
use serde_json::json;
use telperion_core::{
    material::MaterialParams,
    mesh::{Thorns, TreeMesh},
    Error, Result,
};

/// How far up a prickle its cork has all of its own colour.
const CORKED: f32 = 0.35;

pub(crate) fn prickles(
    doc: &mut Doc,
    root: usize,
    mesh: &TreeMesh,
    material: &MaterialParams,
    joints: Option<&Joints>,
) -> Result<()> {
    let Some(thorns) = &mesh.thorns else {
        return Ok(());
    };
    let stood = &thorns.foliage.instances;
    let owners: Vec<u16> = match joints {
        Some(j) => {
            let joint = |&run: &u32| j.of_run.get(run as usize).copied();
            let owners: Option<Vec<u16>> = thorns.runs.iter().map(joint).collect();
            let unborne = Error::InvalidInput("a prickle stands on no limb");
            owners.filter(|o| o.len() == stood.len()).ok_or(unborne)?
        }
        None => Vec::new(),
    };
    let own = doc.materials.len();
    let bark = &doc.materials[crate::BARK]["pbrMetallicRoughness"];
    let roughness = bark["roughnessFactor"].clone();
    doc.materials.push(json!({
        "name": "prickle",
        "pbrMetallicRoughness": { "metallicFactor": 0.0, "roughnessFactor": roughness },
    }));
    let e = &thorns.foliage.element;
    let meshes = element(doc, &e.positions, &e.indices, None, "prickle", &[own])?;
    let accessor = doc.floats(&colours(&e.coords, material), VEC3, Some(ARRAY_BUFFER))?;
    doc.meshes[meshes[0]]["primitives"][0]["attributes"]["COLOR_0"] = json!(accessor);
    let of = |i: usize| Some((0, owners.get(i).copied()));
    let widths: Vec<f32> = thorns.widths().collect();
    let at = |i: usize| {
        let (at, turned, [x, y, z]) = instance(stood, i, 1.);
        (at, turned, [x * widths[i], y, z])
    };
    place(doc, root, stood.len(), &meshes, of, at, joints)
}

fn colours(coords: &[f32], m: &MaterialParams) -> Vec<f32> {
    let bark = [m.bark_red, m.bark_green, m.bark_blue].map(|c| c as f32);
    let of = |up: f32| {
        let t = (up / CORKED).clamp(0.0, 1.0);
        let t = t * t * (3.0 - 2.0 * t);
        [0, 1, 2].map(|c| bark[c] + t * (Thorns::CORK[c] - bark[c]))
    };
    coords.chunks_exact(2).flat_map(|c| of(c[0])).collect()
}
