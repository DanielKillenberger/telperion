//! Felling for the page (`forest-physical-felling`): pick a tree with a
//! ray, cut it, step its fall with the frame, and clear its log to a stump.
use serde_json::{json, Value};
use telperion_core::math::Vec3;
use wasm_bindgen::prelude::*;

use super::{js_val, WebForestRenderer};
use crate::forest::{FellCut, FellSphere, FellingSummary, TreeFell, DEFAULT_CUT_HEIGHT_M};

fn spheres(spheres: &[FellSphere]) -> Value {
    let sphere = |s: &FellSphere| {
        json!({
            "tree": s.tree,
            "centre": s.centre,
            "radius": s.radius,
            "velocity": s.velocity,
        })
    };
    spheres.iter().map(sphere).collect()
}

fn summary(summary: FellingSummary, contacts: &[FellSphere]) -> String {
    json!({
        "falling": summary.falling,
        "resting": summary.resting,
        "stumps": summary.stumps,
        "contacts": spheres(contacts),
    })
    .to_string()
}

#[wasm_bindgen]
impl WebForestRenderer {
    /// The standing tree the ray from `(ox, oy, oz)` along `(dx, dy, dz)`
    /// meets first, as `{"index","distance","hitPoint":[x,y,z]}`, or `null`.
    #[wasm_bindgen(js_name = pickTree)]
    pub fn pick_tree(
        &self,
        ox: f64,
        oy: f64,
        oz: f64,
        dx: f64,
        dy: f64,
        dz: f64,
    ) -> std::result::Result<String, JsValue> {
        let live = self.borrow()?;
        let pick = live
            .forest
            .pick_tree(Vec3::new(ox, oy, oz), Vec3::new(dx, dy, dz));
        let hit = |p: crate::forest::TreePick| {
            json!({
                "index": p.index,
                "distance": p.distance,
                "hitPoint": [p.point.x, p.point.y, p.point.z],
            })
        };
        Ok(pick.map_or(Value::Null, hit).to_string())
    }

    /// Height of the ground the forest stands on at `(x, z)`, in metres:
    /// the valley's once `loadLandscapeTerrain` has laid it, else zero.
    #[wasm_bindgen(js_name = terrainHeightAt)]
    pub fn terrain_height_at(&self, x: f64, z: f64) -> std::result::Result<f64, JsValue> {
        Ok(self.borrow()?.forest.terrain_height_at(x, z))
    }

    /// Cuts tree `tree_index` at `cut_height_m` (0.6 m when omitted) and
    /// fells it toward the horizontal `(dir_x, dir_z)`; a zero direction
    /// falls downhill, and on level ground away from the camera. `false`
    /// for a tree already cut.
    #[wasm_bindgen(js_name = fellTree)]
    pub fn fell_tree(
        &self,
        tree_index: u32,
        dir_x: f64,
        dir_z: f64,
        cut_height_m: Option<f64>,
    ) -> std::result::Result<bool, JsValue> {
        let mut live = self.borrow()?;
        let cut = FellCut {
            height_m: cut_height_m.unwrap_or(DEFAULT_CUT_HEIGHT_M),
            aim: [dir_x, dir_z],
        };
        let eye = live.camera.position;
        live.forest
            .fell_tree(tree_index as usize, cut, eye)
            .map_err(js_val)
    }

    /// Advances every fall by `dt_seconds` and returns
    /// `{"falling","resting","stumps","contacts":[{tree,centre,radius,velocity}]}`.
    /// The limbs the falling trees reach bend as `setWindTime` advances.
    #[wasm_bindgen(js_name = stepFelling)]
    pub fn step_felling(&self, dt_seconds: f64) -> std::result::Result<String, JsValue> {
        let mut live = self.borrow()?;
        let counts = live.forest.step_felling(dt_seconds);
        Ok(summary(counts, live.forest.felling_contacts()))
    }

    /// Clears every lying log to its stump and returns how many.
    #[wasm_bindgen(js_name = clearFallenLogs)]
    pub fn clear_fallen_logs(&self) -> std::result::Result<u32, JsValue> {
        Ok(self.borrow()?.forest.clear_fallen_logs() as u32)
    }

    /// Clears tree `tree_index`'s lying log to its stump; `false` unless it
    /// was resting.
    #[wasm_bindgen(js_name = setTreeStumpOnly)]
    pub fn set_tree_stump_only(&self, tree_index: u32) -> std::result::Result<bool, JsValue> {
        Ok(self
            .borrow()?
            .forest
            .set_tree_stump_only(tree_index as usize))
    }

    /// The falling trees' envelope spheres as of the last step, as
    /// `[{tree,centre,radius,velocity}]`.
    #[wasm_bindgen(js_name = fellingContactsJson)]
    pub fn felling_contacts_json(&self) -> std::result::Result<String, JsValue> {
        Ok(spheres(self.borrow()?.forest.felling_contacts()).to_string())
    }

    /// Every cut tree as
    /// `[{index,state,tiltRad,restTiltRad,speedRadS,cutHeightM,aim}]`, where
    /// `state` is `falling`, `resting` or `stump`.
    #[wasm_bindgen(js_name = fellingStatesJson)]
    pub fn felling_states_json(&self) -> std::result::Result<String, JsValue> {
        let state = |t: TreeFell| {
            json!({
                "index": t.index,
                "state": t.state.name(),
                "tiltRad": t.tilt_rad,
                "restTiltRad": t.rest_tilt_rad,
                "speedRadS": t.speed_rad_s,
                "cutHeightM": t.cut_height_m,
                "aim": t.aim,
            })
        };
        let live = self.borrow()?;
        let states: Value = live
            .forest
            .felling_states()
            .into_iter()
            .map(state)
            .collect();
        Ok(states.to_string())
    }

    /// Current maximum limb deflection in degrees for a resident Hero tree,
    /// or `NaN` when that tree is not currently a Hero.
    #[wasm_bindgen(js_name = heroBendDegrees)]
    pub fn hero_bend_degrees(&self, tree_index: u32) -> std::result::Result<f64, JsValue> {
        Ok(self
            .borrow()?
            .forest
            .hero_bend_degrees(tree_index as usize)
            .unwrap_or(f64::NAN))
    }
}
