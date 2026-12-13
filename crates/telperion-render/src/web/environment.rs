//! Studio's scene as the page states it (studio-environment-and-pruning):
//! obstacles and cuts go to the growth the page holds, the editor's preview
//! to the canvas, and the pointer's ray comes back from the live camera.
//! Shapes cross as small JSON; the tree, its wood and every intersection
//! stay in this module's memory.
use super::growing::{core_error, WebGrowth};
use super::*;
use crate::environment::{
    self,
    preview::{Part, Preview},
};

#[wasm_bindgen]
impl WebGrowth {
    /// Replaces the obstacles standing in the tree's light from the next
    /// year on, each opaque to the sky. A shape refused by name leaves the
    /// ones held; one around the tree's base fails the next growth.
    #[wasm_bindgen(js_name = setObstacles)]
    pub fn set_obstacles(&mut self, obstacles: &str) -> std::result::Result<(), JsError> {
        let obstacles = environment::obstacles(obstacles).map_err(js_error)?;
        self.session
            .set_occluders(environment::occluders(&obstacles));
        Ok(())
    }

    /// Removes the wood inside `region` from the committed year's summer
    /// tree and returns what went. A region that meets no living wood
    /// returns zeros and changes nothing.
    pub fn cut(&mut self, region: &str) -> std::result::Result<String, JsError> {
        let region = environment::region(region).map_err(js_error)?;
        let out = self.session.cut(&region.solid()).map_err(core_error)?;
        Ok(json!({
            "severed": out.severed,
            "removedSegments": out.removed_segments,
            "removedCarbon": out.removed_carbon,
            "removedReserve": out.removed_reserve,
        })
        .to_string())
    }

    /// The living summer wood the ray meets first, or `null`: where it is
    /// drawn, and where the grower holds it, which is where a cut goes.
    /// `tolerance` widens the ray by that many metres a metre.
    #[wasm_bindgen(js_name = pickWood)]
    #[allow(clippy::too_many_arguments)]
    pub fn pick_wood(
        &mut self,
        x: f64,
        y: f64,
        z: f64,
        ray_x: f64,
        ray_y: f64,
        ray_z: f64,
        tolerance: f64,
    ) -> std::result::Result<String, JsError> {
        let hit = self
            .session
            .pick_wood([x, y, z], [ray_x, ray_y, ray_z], tolerance)
            .map_err(core_error)?;
        Ok(match hit {
            None => "null".into(),
            Some(hit) => json!({
                "segment": hit.segment,
                "fraction": hit.fraction,
                "drawn": hit.drawn,
                "structural": hit.structural,
                "axis": hit.axis,
                "radius": hit.radius,
                "distance": hit.distance,
            })
            .to_string(),
        })
    }
}

#[wasm_bindgen]
impl WebRenderer {
    /// Shows the editor's obstacles and cuts over the tree, or nothing for
    /// no text. A preview refused by name leaves the one on the canvas.
    #[wasm_bindgen(js_name = setEnvironmentPreview)]
    pub fn set_environment_preview(
        &self,
        preview: Option<String>,
    ) -> std::result::Result<(), JsError> {
        let preview = match preview {
            Some(text) => Preview::parse(&text).map_err(js_error)?,
            None => Preview::default(),
        };
        let mut live = self.borrow()?;
        live.renderer.set_guides(&preview.vertices());
        live.preview = preview;
        live.redraw.ask();
        Ok(())
    }

    /// The ray from the eye through a point of the canvas, `x` and `y` from
    /// -1 to 1 with +Y up, as `{ origin, direction }` in world metres.
    #[wasm_bindgen(js_name = worldRay)]
    pub fn world_ray(&self, x: f64, y: f64) -> std::result::Result<String, JsError> {
        let live = self.borrow()?;
        let (origin, direction) =
            environment::world_ray(&live.camera, aspect(&live.config), [x, y]);
        Ok(json!({ "origin": origin, "direction": direction }).to_string())
    }

    /// The previewed obstacle the ray through that point of the canvas
    /// meets first, as `{ id, part, point }`, or `null`.
    #[wasm_bindgen(js_name = pickEnvironment)]
    pub fn pick_environment(&self, x: f64, y: f64) -> std::result::Result<String, JsError> {
        let live = self.borrow()?;
        let (origin, ray) = environment::world_ray(&live.camera, aspect(&live.config), [x, y]);
        Ok(match live.preview.pick(origin, ray) {
            None => "null".into(),
            Some(pick) => {
                let part = match pick.part {
                    Part::Body => "body",
                    Part::Height => "height",
                };
                json!({ "id": pick.id, "part": part, "point": pick.point }).to_string()
            }
        })
    }
}
