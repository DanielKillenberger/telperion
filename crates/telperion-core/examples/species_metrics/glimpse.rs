//! What a sheet of trees chooses by, read from a tree as it is drawn. A few
//! thousand leaves stand for all, so it costs little beside the growing. Each
//! number bears the name `measure` gives it.
use super::{crown, distribution, leaves, missing, scalar, stems_at_breast};
use serde_json::{json, Value};
use telperion_core::{mesh::TreeMesh, tree::Tree};

/// So many leaves tell the size of all.
const LEAVES: usize = 4_000;

pub fn read(tree: &Tree, mesh: &TreeMesh) -> Result<Value, String> {
    let (element, kept) = (&mesh.foliage.element, &mesh.foliage.instances);
    let ground = tree.nodes.first().map_or(0., |n| n.position.y);
    let height = (mesh.bounds.max.y - ground).max(0.);
    let every = kept.len().div_ceil(LEAVES).max(1);
    let sizes = leaves::sizes(element, kept, every)?;
    let area = sizes.area * kept.len() as f64 / kept.len().div_ceil(every).max(1) as f64;
    let mut m = json!({
        "height_m": scalar(height, "measured"),
        "leaf_area_m2": scalar(area, "sampled"),
        "retained_instances": scalar(kept.len(), "measured"),
        "foliage_length_m": distribution(sizes.lengths, "sampled"),
        "foliage_width_m": distribution(sizes.widths, "sampled"),
        "leaf_hang_deg": match distribution(sizes.hangs, "sampled")["median"].as_f64() {
            Some(middle) => scalar(middle, "sampled"),
            None => missing("no retained foliage"),
        },
        "dbh_m": match stems_at_breast(tree).into_iter().reduce(f64::max) {
            Some(widest) => scalar(widest, "measured_proxy"),
            None => missing("no structural edge crosses breast height"),
        },
        "crown_width_m": missing("no retained foliage"),
        "crown_base_m": missing("no retained foliage"),
    });
    let crown = kept
        .bounds(element)
        .map_err(|e| format!("invalid: {e:?}"))?;
    if let Some(b) = crown {
        let width = (b.max.x - b.min.x).max(b.max.z - b.min.z);
        m["crown_width_m"] = scalar(width, "measured");
        m["crown_base_m"] = scalar(b.min.y - ground, "measured");
    }
    if height > 0. && tree.nodes.len() > 3 && !kept.is_empty() {
        m["structure"] = crown::read(tree, kept, height, area);
    }
    Ok(m)
}
