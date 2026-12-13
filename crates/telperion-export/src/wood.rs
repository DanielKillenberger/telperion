//! The wood's CPU surface as one mesh, a primitive a chunk: the chunk's
//! positions, its folded normals read back to unit vectors, and its
//! sixteen-bit indices (thirty-two where a full chunk uses vertex 65,535,
//! which glTF reserves for primitive restart), with each vertex's joint
//! where the wood is skinned.
use crate::{
    doc::{
        Doc, Layout, ARRAY_BUFFER, ELEMENT_ARRAY_BUFFER, UNSIGNED_BYTE, UNSIGNED_INT,
        UNSIGNED_SHORT, VEC3,
    },
    rig::Joints,
    BARK,
};
use serde_json::json;
use telperion_core::{
    surface::{unnormal, SurfaceChunk, SurfaceMesh},
    Error, Result,
};

pub(crate) fn wood(doc: &mut Doc, wood: &SurfaceMesh, joints: Option<&Joints>) -> Result<usize> {
    if joints.is_some()
        && wood
            .run_table
            .iter()
            .any(|p| p.chunk as usize >= wood.chunks.len())
    {
        return Err(Error::InvalidInput(
            "wood run table outside its chunk or curve",
        ));
    }
    let mut primitives = Vec::new();
    for (index, chunk) in wood.chunks.iter().enumerate() {
        let vertices = chunk.positions.len() / 3;
        let fits = chunk.positions.len() % 3 == 0
            && chunk.indices.len() % 3 == 0
            && chunk.normals.len() == vertices * 2
            && chunk.indices.iter().all(|&i| usize::from(i) < vertices);
        if !fits {
            return Err(Error::InvalidInput("wood chunk buffers disagree"));
        }
        if chunk.indices.is_empty() {
            continue;
        }
        let normals: Vec<f32> = chunk
            .normals
            .chunks_exact(2)
            .flat_map(|n| {
                let n = unnormal([n[0], n[1]]);
                [n.x as f32, n.y as f32, n.z as f32]
            })
            .collect();
        let mut attributes = json!({
            "POSITION": doc.positions(&chunk.positions),
            "NORMAL": doc.floats(&normals, VEC3, Some(ARRAY_BUFFER)),
        });
        if let Some(joints) = joints {
            let [bound, weights] = skin(doc, wood, index, chunk, joints)?;
            attributes["JOINTS_0"] = json!(bound);
            attributes["WEIGHTS_0"] = json!(weights);
        }
        let wide = chunk.indices.contains(&u16::MAX);
        let bytes: Vec<u8> = match wide {
            true => chunk
                .indices
                .iter()
                .flat_map(|&i| u32::from(i).to_le_bytes())
                .collect(),
            false => chunk.indices.iter().flat_map(|i| i.to_le_bytes()).collect(),
        };
        let scalar = Layout {
            component: if wide { UNSIGNED_INT } else { UNSIGNED_SHORT },
            kind: "SCALAR",
            normalized: false,
        };
        let count = chunk.indices.len();
        let indices = doc.accessor(&bytes, count, scalar, Some(ELEMENT_ARRAY_BUFFER));
        primitives.push(json!({
            "attributes": attributes,
            "indices": indices,
            "material": BARK,
        }));
    }
    if primitives.is_empty() {
        return Err(Error::InvalidInput("glb export: the wood has no triangles"));
    }
    doc.meshes
        .push(json!({ "name": "wood", "primitives": primitives }));
    Ok(doc.meshes.len() - 1)
}

/// One joint a vertex at full weight: the joint of the run whose piece
/// draws it. Every vertex a chunk holds is drawn by one piece.
fn skin(
    doc: &mut Doc,
    wood: &SurfaceMesh,
    index: usize,
    chunk: &SurfaceChunk,
    joints: &Joints,
) -> Result<[usize; 2]> {
    let vertices = chunk.positions.len() / 3;
    let mut of_vertex = vec![0u16; vertices];
    let broken = || Error::InvalidInput("wood run table outside its chunk or curve");
    for piece in wood.run_table.iter().filter(|p| p.chunk as usize == index) {
        let joint = *joints.of_run.get(piece.run as usize).ok_or_else(broken)?;
        let (first, count) = (
            piece.span.first_index as usize,
            piece.span.index_count as usize,
        );
        let span = chunk
            .indices
            .get(first..)
            .and_then(|rest| rest.get(..count))
            .ok_or_else(broken)?;
        for &v in span {
            of_vertex[usize::from(v)] = joint;
        }
    }
    let bound: Vec<u8> = of_vertex
        .iter()
        .flat_map(|&j| [j, 0, 0, 0])
        .flat_map(u16::to_le_bytes)
        .collect();
    let shorts = Layout {
        component: UNSIGNED_SHORT,
        kind: "VEC4",
        normalized: false,
    };
    let bytes = [255u8, 0, 0, 0].repeat(vertices);
    let weights = Layout {
        component: UNSIGNED_BYTE,
        kind: "VEC4",
        normalized: true,
    };
    Ok([
        doc.accessor(&bound, vertices, shorts, Some(ARRAY_BUFFER)),
        doc.accessor(&bytes, vertices, weights, Some(ARRAY_BUFFER)),
    ])
}
