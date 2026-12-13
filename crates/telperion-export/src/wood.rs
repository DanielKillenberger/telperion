//! The wood's CPU surface as one mesh, a primitive a chunk: the chunk's
//! positions, its folded normals read back to unit vectors, and its
//! sixteen-bit indices (thirty-two where a full chunk uses vertex 65,535,
//! which glTF reserves for primitive restart), with each vertex's joint
//! where the wood is skinned.
use crate::{
    doc::{
        checked_bytes, reserve_additional, Doc, Layout, ARRAY_BUFFER, ELEMENT_ARRAY_BUFFER,
        UNSIGNED_BYTE, UNSIGNED_INT, UNSIGNED_SHORT, VEC3,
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
        let pos_accessor = doc.positions(&chunk.positions)?;
        let normal_bytes = checked_bytes(vertices, 12)?;
        let nrm_accessor = doc.accessor_with(
            normal_bytes,
            vertices,
            VEC3,
            Some(ARRAY_BUFFER),
            "glb wood normals",
            |bin| {
                for n in chunk.normals.chunks_exact(2) {
                    let v = unnormal([n[0], n[1]]);
                    bin.extend_from_slice(&(v.x as f32).to_le_bytes());
                    bin.extend_from_slice(&(v.y as f32).to_le_bytes());
                    bin.extend_from_slice(&(v.z as f32).to_le_bytes());
                }
            },
        )?;
        let mut attributes = json!({
            "POSITION": pos_accessor,
            "NORMAL": nrm_accessor,
        });
        if let Some(joints) = joints {
            let [bound, weights] = skin(doc, wood, index, chunk, joints)?;
            attributes["JOINTS_0"] = json!(bound);
            attributes["WEIGHTS_0"] = json!(weights);
        }
        let wide = chunk.indices.contains(&u16::MAX);
        let scalar = Layout {
            component: if wide { UNSIGNED_INT } else { UNSIGNED_SHORT },
            kind: "SCALAR",
            normalized: false,
        };
        let count = chunk.indices.len();
        let idx_bytes = checked_bytes(count, if wide { 4 } else { 2 })?;
        let indices = doc.accessor_with(
            idx_bytes,
            count,
            scalar,
            Some(ELEMENT_ARRAY_BUFFER),
            "glb wood indices",
            |bin| {
                if wide {
                    for &i in &chunk.indices {
                        bin.extend_from_slice(&u32::from(i).to_le_bytes());
                    }
                } else {
                    for &i in &chunk.indices {
                        bin.extend_from_slice(&i.to_le_bytes());
                    }
                }
            },
        )?;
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
    let mut of_vertex = Vec::new();
    reserve_additional(&mut of_vertex, vertices, "glb skin vertices")?;
    of_vertex.resize(vertices, 0u16);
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
    let shorts = Layout {
        component: UNSIGNED_SHORT,
        kind: "VEC4",
        normalized: false,
    };
    let bound_bytes = checked_bytes(vertices, 8)?;
    let bound = doc.accessor_with(
        bound_bytes,
        vertices,
        shorts,
        Some(ARRAY_BUFFER),
        "glb skin joints",
        |bin| {
            for &j in &of_vertex {
                bin.extend_from_slice(&j.to_le_bytes());
                bin.extend_from_slice(&[0u8; 6]);
            }
        },
    )?;
    let weights_layout = Layout {
        component: UNSIGNED_BYTE,
        kind: "VEC4",
        normalized: true,
    };
    let weight_bytes = checked_bytes(vertices, 4)?;
    let weights = doc.accessor_with(
        weight_bytes,
        vertices,
        weights_layout,
        Some(ARRAY_BUFFER),
        "glb skin weights",
        |bin| {
            for _ in 0..vertices {
                bin.extend_from_slice(&[255u8, 0, 0, 0]);
            }
        },
    )?;
    Ok([bound, weights])
}
