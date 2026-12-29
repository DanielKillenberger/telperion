//! What a sheet of trees chooses by, read from a tree as it is drawn. A few
//! thousand leaves stand for all, so it costs little beside the growing. Each
//! number bears the name `measure` gives it.
use super::{body, crown, distribution, leaves, missing, scalar, stems_at_breast};
use serde_json::{json, Value};
use telperion_core::{foliage::Instances, math::Vec3, mesh::TreeMesh, tree::Tree};

/// So many leaves tell the size of all.
const LEAVES: usize = 4_000;

/// The share of a square picture `side` metres high that leaves cover, the mean
/// of two views at a right angle. Leaves lie at random within a cell, so they
/// hide one another there.
fn fills(kept: &Instances, foot: Vec3, side: f64, area: f64) -> f64 {
    const CELLS: usize = 24;
    let every = kept.len().div_ceil(LEAVES).max(1);
    let one = area / kept.len().div_ceil(every) as f64;
    let cell = side / CELLS as f64;
    let mut held = [[0.; CELLS * CELLS]; 2];
    let place = |v: f64| ((v / cell).max(0.) as usize).min(CELLS - 1);
    for i in (0..kept.len()).step_by(every) {
        let p = kept.position(i) - foot;
        for (view, across) in held.iter_mut().zip([p.x, p.z]) {
            view[place(p.y) * CELLS + place(across + side / 2.)] += one;
        }
    }
    // A leaf hung at random shows half its face.
    let covered = |a: &f64| 1. - (-0.5 * a / (cell * cell)).exp();
    held.iter().flatten().map(covered).sum::<f64>() / (2 * CELLS * CELLS) as f64
}

pub fn read(tree: &Tree, mesh: &TreeMesh) -> Result<Value, String> {
    let (element, kept) = (&mesh.foliage.element, &mesh.foliage.instances);
    let ground = tree.nodes.first().map_or(0., |n| n.position.y);
    let crown = kept
        .bounds(element)
        .map_err(|e| format!("invalid: {e:?}"))?;
    // Wood and leaves alone: flowers above them make a tree no taller.
    let wood = mesh.curve.clusters.iter().map(|c| c.bounds.max.y);
    let top = wood.chain(crown.map(|b| b.max.y)).fold(ground, f64::max);
    let height = top - ground;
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
        "crown_span_m": missing("no retained foliage"),
        "crown_base_m": missing("no retained foliage"),
        "crown_fills": scalar(0., "sampled"),
    });
    if let Some(b) = crown {
        let span = (b.max.x - b.min.x).max(b.max.z - b.min.z);
        m["crown_span_m"] = scalar(span, "measured");
        // Leaves flat on the ground stand no height to read a body in.
        if height > 0. {
            let bands = body::widths(kept, element, ground, height);
            let width = bands.into_iter().fold(0., f64::max);
            if width > 0. {
                m["crown_width_m"] = scalar(width, "measured");
            }
        }
        m["crown_base_m"] = scalar(b.min.y - ground, "measured");
        let middle = (b.min + b.max) * 0.5;
        let foot = Vec3::new(middle.x, ground, middle.z);
        m["crown_fills"] = scalar(fills(kept, foot, height.max(span), area), "sampled");
    }
    if height > 0. && tree.nodes.len() > 3 && !kept.is_empty() {
        m["structure"] = crown::read(tree, kept, height, area);
    }
    Ok(m)
}
