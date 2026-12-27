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
    let aside = d.x * d.x + d.z * d.z;
    if d.y < 0.0 && aside == 0.0 {
        return [1.0, 0.0, 0.0, 0.0];
    }
    // `1 + y`, which near straight down leaves no digit of the lean.
    let w = if d.y < 0.0 {
        aside / (1.0 - d.y)
    } else {
        1.0 + d.y
    };
    let q = [d.z, 0.0, -d.x, w];
    let n = q.iter().map(|v| v * v).sum::<f64>().sqrt();
    q.map(|v| (v / n) as f32)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// However near straight up or down a piece stands, it is turned there
    /// and not to the vertical.
    #[test]
    fn a_piece_that_hangs_almost_straight_keeps_its_lean() {
        for lean in [0.0, 1e-9, 1e-6, 1e-5, 3e-5, 4.4e-5, 5e-5, 1e-3, 1.0f64] {
            for (x, z) in [(1.0, 0.0), (0.0, -1.0), (0.6, 0.8)] {
                for up in [1.0, -1.0] {
                    let asked = Vec3::new(lean.sin() * x, up * lean.cos(), lean.sin() * z);
                    let [x, y, z, w] = up_to(asked * 0.125).map(f64::from);
                    // +Y turned by the quaternion.
                    let got = Vec3::new(
                        2.0 * (x * y - w * z),
                        1.0 - 2.0 * (x * x + z * z),
                        2.0 * (y * z + w * x),
                    );
                    let off = (got - asked).length();
                    assert!(off < 2e-7, "{lean} from {up}: {off} off");
                }
            }
        }
    }
}
