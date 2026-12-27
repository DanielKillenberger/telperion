//! A point between species, for the page: the core's own blend over families
//! that cross as numbers, so no value is rounded on its way through text.
use super::*;
use telperion_core::{blend::centroid, catalogue::entries, Family};

/// The rows of the family at `weights` between the families in `rows`. A
/// family is one number a catalogue row, in the catalogue's order, which is
/// `PARAMETERS`' in the page: a switch 0 or 1, an unset row not a number.
/// Fails with the core's own words for weights it refuses.
#[wasm_bindgen(js_name = blendRows)]
pub fn blend_rows(rows: &[f64], weights: &[f64]) -> std::result::Result<Vec<f64>, JsError> {
    let width = entries().count();
    if rows.len() != width * weights.len() {
        return Err(JsError::new("a blend takes every row of every family"));
    }
    let unset = params::preset(0).map_err(growing::core_error)?;
    let families: Vec<Family> = rows
        .chunks_exact(width)
        .map(|row| {
            let mut family = unset.clone();
            for (entry, &value) in entries().zip(row).filter(|(_, v)| !v.is_nan()) {
                entry.set(&mut family).put(value);
            }
            family
        })
        .collect();
    let points: Vec<_> = families.iter().zip(weights.iter().copied()).collect();
    let mixed = centroid(&points).map_err(growing::core_error)?;
    let row = entries().map(|entry| entry.get(&mixed).number().unwrap_or(f64::NAN));
    Ok(row.collect())
}
