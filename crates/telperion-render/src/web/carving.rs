//! A trunk carving from the page (`crate::carving`): the map the page made
//! from a photo and the window on the trunk it is cut into.
use super::*;
use crate::carving::TrunkCarving;

/// The window as the page states it, checked when it is set.
pub(super) fn window(
    y_min: f32,
    y_max: f32,
    yaw_center: f32,
    half_angle: f32,
    relief_strength: f32,
    burn_strength: f32,
) -> TrunkCarving {
    TrunkCarving {
        y_min,
        y_max,
        yaw_center,
        half_angle,
        relief_strength,
        burn_strength,
    }
}

#[wasm_bindgen]
impl WebRenderer {
    /// Carves `rgba` (512×512 RGBA8: relief, burn, oval mask) into the
    /// trunk of the tree on the canvas and of every tree drawn after it,
    /// until cleared. A map of another size or a window out of bounds is
    /// refused by name and the bark stays as it was.
    #[allow(clippy::too_many_arguments)]
    #[wasm_bindgen(js_name = setTrunkCarving)]
    pub fn set_trunk_carving(
        &self,
        rgba: &[u8],
        y_min: f32,
        y_max: f32,
        yaw_center: f32,
        half_angle: f32,
        relief_strength: f32,
        burn_strength: f32,
    ) -> std::result::Result<(), JsError> {
        let carving = window(
            y_min,
            y_max,
            yaw_center,
            half_angle,
            relief_strength,
            burn_strength,
        );
        let mut live = self.borrow()?;
        live.renderer
            .set_trunk_carving(rgba, carving)
            .map_err(js_error)?;
        live.redraw.ask();
        Ok(())
    }

    /// Lets the carving go: the bark draws as it did before.
    #[wasm_bindgen(js_name = clearTrunkCarving)]
    pub fn clear_trunk_carving(&self) -> std::result::Result<(), JsError> {
        let mut live = self.borrow()?;
        live.renderer.clear_trunk_carving();
        live.redraw.ask();
        Ok(())
    }
}
