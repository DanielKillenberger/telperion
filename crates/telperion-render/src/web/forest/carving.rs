//! Trunk carvings on placed trees and the valley's gift clearings, from the
//! page (`crate::carving`, `forest::landscape::gift`).
use super::*;
use crate::forest::landscape::gift_clearings;

#[wasm_bindgen]
impl WebForestRenderer {
    /// Carves `rgba` (512×512 RGBA8: relief, burn, oval mask) into the
    /// trunk of tree `index` (as `addTree` and its kin returned it). At most
    /// sixteen trees carry one; an unknown tree, a seventeenth, a map of
    /// another size or a window out of bounds is refused by name.
    #[allow(clippy::too_many_arguments)]
    #[wasm_bindgen(js_name = setTreeTrunkCarving)]
    pub fn set_tree_trunk_carving(
        &self,
        index: u32,
        rgba: &[u8],
        y_min: f32,
        y_max: f32,
        yaw_center: f32,
        half_angle: f32,
        relief_strength: f32,
        burn_strength: f32,
    ) -> std::result::Result<(), JsValue> {
        let carving = super::super::carving::window(
            y_min,
            y_max,
            yaw_center,
            half_angle,
            relief_strength,
            burn_strength,
        );
        let mut live = self.borrow()?;
        live.forest
            .set_tree_trunk_carving(index as usize, rgba, carving)
            .map_err(js_val)
    }

    /// Lets tree `index`'s carving go.
    #[wasm_bindgen(js_name = clearTreeTrunkCarving)]
    pub fn clear_tree_trunk_carving(&self, index: u32) -> std::result::Result<(), JsValue> {
        self.borrow()?
            .forest
            .clear_tree_trunk_carving(index as usize);
        Ok(())
    }

    /// The valley's sixteen reserved gift clearings as JSON:
    /// `[{"x","y","z","facing"}]`, `facing` the world angle `atan2(z, x)`
    /// from the clearing toward the flight beside it.
    #[wasm_bindgen(js_name = landscapeGiftClearingsJson)]
    pub fn landscape_gift_clearings_json() -> String {
        let clearings: Vec<_> = gift_clearings()
            .iter()
            .map(|g| json!({ "x": g.position.x, "y": g.position.y, "z": g.position.z, "facing": g.facing }))
            .collect();
        serde_json::Value::Array(clearings).to_string()
    }
}
