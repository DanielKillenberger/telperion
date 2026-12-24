//! Each capsule as a node whose local +Y runs from its `a` to its `b`, the
//! axis engines' capsules stand on, with its shape in `extras`: under its
//! run's joint where the wood is skinned, so it moves with the limb, else
//! under one `colliders` node.
use crate::{doc::Doc, rig::Joints};
use serde_json::{json, Value};
use telperion_core::{colliders::Capsule, math::Vec3};

pub(crate) fn capsules(doc: &mut Doc, root: usize, capsules: &[Capsule], joints: Option<&Joints>) {
    if capsules.is_empty() {
        return;
    }
    let group = match joints {
        Some(_) => None,
        None => {
            let node = doc.node(json!({ "name": "colliders" }));
            doc.adopt(root, node);
            Some(node)
        }
    };
    let f = |v: Vec3| [v.x as f32, v.y as f32, v.z as f32];
    for (i, c) in capsules.iter().enumerate() {
        let axis = c.b - c.a;
        let centre = f((c.a + c.b) * 0.5);
        let (parent, at) = match joints {
            Some(j) => {
                let joint = j.of_run[c.run as usize];
                (j.nodes[usize::from(joint)], j.local(joint, centre))
            }
            None => (group.unwrap_or(root), centre),
        };
        let parent_capsule = match c.parent {
            u32::MAX => Value::Null,
            p => json!(p),
        };
        let node = doc.node(json!({
            "name": format!("collider.{i}"),
            "translation": at,
            "rotation": up_to(axis),
            "extras": { "telperion": { "collider": {
                "shape": "capsule",
                "radius": c.radius,
                "height": axis.length(),
                "a": [c.a.x, c.a.y, c.a.z],
                "b": [c.b.x, c.b.y, c.b.z],
                "run": c.run,
                "parent": parent_capsule,
                "order": c.order,
            } } },
        }));
        doc.adopt(parent, node);
    }
}

/// The unit quaternion (x, y, z, w) turning +Y onto `axis`; none turns a
/// sphere's zero axis.
pub(crate) fn up_to(axis: Vec3) -> [f32; 4] {
    let length = axis.length();
    if length == 0.0 {
        return [0.0, 0.0, 0.0, 1.0];
    }
    let d = axis / length;
    let w = 1.0 + d.y;
    if w < 1e-9 {
        return [1.0, 0.0, 0.0, 0.0];
    }
    let q = [d.z, 0.0, -d.x, w];
    let n = q.iter().map(|v| v * v).sum::<f64>().sqrt();
    q.map(|v| (v / n) as f32)
}
