//! Streamed trees for the page (R2, R3, R5): a background Web Worker holds
//! each tree's retained `GrowthSession` inside `WebTreeWorker`, generates its
//! coarse mesh once at a generation-time level of detail, and refines its full
//! Hero mesh on demand without re-growing or blocking the render thread. Only
//! opaque wire bytes produced by `WebTreeWorker` and tree parameters cross the
//! JavaScript boundary.
use std::collections::HashMap;
use std::sync::Arc;

use serde_json::json;
use telperion_core::{
    math::Vec3,
    mesh::{self, GrowthSession},
    Detail,
};
use wasm_bindgen::prelude::*;

use super::{js_val, parsed, WebForestRenderer};
use crate::forest::{
    wire::{decode_tree_mesh, encode_tree_mesh},
    TreePlacement,
};

/// Per-Web-Worker session holder: grows each tree once off the main thread,
/// emits a coarse mesh at generation-time LOD, and refines the retained
/// `GrowthSession` to full Hero detail on demand without repeating `grow_to`.
#[wasm_bindgen]
pub struct WebTreeWorker {
    sessions: HashMap<u32, (GrowthSession, f64)>,
}

impl Default for WebTreeWorker {
    fn default() -> Self {
        Self::new()
    }
}

#[wasm_bindgen]
impl WebTreeWorker {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        Self {
            sessions: HashMap::new(),
        }
    }

    /// Grows tree `spec_id` from `family_json` once, retains its `GrowthSession`
    /// for later Hero refinement, and returns the binary-encoded coarse `TreeMesh`.
    #[wasm_bindgen(js_name = growCoarse)]
    pub fn grow_coarse(
        &mut self,
        spec_id: u32,
        family_json: &str,
        foliage_prefix: f64,
        min_wood_radius: f64,
    ) -> std::result::Result<Box<[u8]>, JsValue> {
        let family = parsed(family_json).map_err(JsValue::from)?;
        let age = family.age;
        let detail = Detail {
            min_wood_radius,
            foliage_prefix,
        };
        let mut session = GrowthSession::begin(family).map_err(|e| js_val(e.into()))?;
        session.grow_to(age).map_err(|e| js_val(e.into()))?;
        let coarse = session
            .drawn_with_detail(age, detail)
            .map_err(|e| js_val(e.into()))?;
        let bytes = encode_tree_mesh(&coarse).map_err(js_val)?;
        self.sessions.insert(spec_id, (session, age));
        Ok(bytes.into_boxed_slice())
    }

    /// Refines tree `spec_id` to full Hero detail directly from its retained
    /// `GrowthSession` without re-running `grow_to(age)`.
    #[wasm_bindgen(js_name = refineHero)]
    pub fn refine_hero(&mut self, spec_id: u32) -> std::result::Result<Box<[u8]>, JsValue> {
        let Some((session, age)) = self.sessions.get(&spec_id) else {
            return Err(JsValue::from_str(&format!(
                "tree spec {spec_id} is not retained in this worker"
            )));
        };
        let full = session
            .drawn_with_detail(*age, Detail::default())
            .map_err(|e| js_val(e.into()))?;
        let bytes = encode_tree_mesh(&full).map_err(js_val)?;
        Ok(bytes.into_boxed_slice())
    }

    /// Drops all retained `GrowthSession`s (for instance on valley reset).
    pub fn clear(&mut self) {
        self.sessions.clear();
    }
}

#[wasm_bindgen]
impl WebForestRenderer {
    /// Generates one tree from `family_json` at a generation-time level of
    /// detail (`foliage_prefix` of its leaves, wood at least
    /// `min_wood_radius` metres thick), places it at `(x, y, z)` rotated by
    /// `yaw_rad`, and keeps nothing to regenerate it: its Hero mesh comes in
    /// through `submitHeroMeshBytes`. Returns `{"index","leaves","woodPoints"}`.
    #[wasm_bindgen(js_name = addTreeStreaming)]
    #[allow(clippy::too_many_arguments)]
    pub fn add_tree_streaming(
        &self,
        family_json: &str,
        x: f64,
        y: f64,
        z: f64,
        yaw_rad: f64,
        foliage_prefix: f64,
        min_wood_radius: f64,
    ) -> std::result::Result<String, JsValue> {
        let family = parsed(family_json).map_err(JsValue::from)?;
        let detail = Detail {
            min_wood_radius,
            foliage_prefix,
        };
        let built = mesh::drawn_with_detail(&family, detail).map_err(|e| js_val(e.into()))?;
        let leaves = built.foliage.instances.len();
        let wood_points = built.curve.points.len();
        let placement = TreePlacement::new(Vec3::new(x, y, z), yaw_rad);
        let mut live = self.borrow()?;
        let index = live
            .forest
            .add_tree_streaming(&built, &family, placement)
            .map_err(js_val)?;
        Ok(json!({
            "index": index,
            "leaves": leaves,
            "woodPoints": wood_points,
        })
        .to_string())
    }

    /// Places a coarse `TreeMesh` encoded by `WebTreeWorker::growCoarse` without
    /// running generation or meshing on the main thread.
    #[wasm_bindgen(js_name = addTreeMeshBytes)]
    #[allow(clippy::too_many_arguments)]
    pub fn add_tree_mesh_bytes(
        &self,
        mesh_bytes: &[u8],
        family_json: &str,
        x: f64,
        y: f64,
        z: f64,
        yaw_rad: f64,
    ) -> std::result::Result<String, JsValue> {
        let family = parsed(family_json).map_err(JsValue::from)?;
        let built = decode_tree_mesh(mesh_bytes).map_err(js_val)?;
        let leaves = built.foliage.instances.len();
        let wood_points = built.curve.points.len();
        let placement = TreePlacement::new(Vec3::new(x, y, z), yaw_rad);
        let mut live = self.borrow()?;
        let index = live
            .forest
            .add_tree_streaming(&built, &family, placement)
            .map_err(js_val)?;
        Ok(json!({
            "index": index,
            "leaves": leaves,
            "woodPoints": wood_points,
        })
        .to_string())
    }

    /// The streamed trees whose full mesh the page should refine off-thread,
    /// closest first, for the current camera and canvas size.
    #[wasm_bindgen(js_name = wantedHeroes)]
    pub fn wanted_heroes(&self) -> std::result::Result<Box<[u32]>, JsValue> {
        let live = self.borrow()?;
        let size = (live.config.width, live.config.height);
        let wanted = live.forest.wanted_heroes(&live.camera, size);
        Ok(wanted.into_iter().map(|id| id as u32).collect())
    }

    /// The streamed trees whose full mesh the page should refine off-thread,
    /// closest first, for an arbitrary look-ahead camera pose `(px,py,pz) -> (tx,ty,tz)`.
    #[wasm_bindgen(js_name = wantedHeroesAt)]
    pub fn wanted_heroes_at(
        &self,
        px: f64,
        py: f64,
        pz: f64,
        tx: f64,
        ty: f64,
        tz: f64,
    ) -> std::result::Result<Box<[u32]>, JsValue> {
        let live = self.borrow()?;
        let size = (live.config.width, live.config.height);
        let cam = crate::Camera {
            position: Vec3::new(px, py, pz),
            target: Vec3::new(tx, ty, tz),
            ..live.camera
        };
        let wanted = live.forest.wanted_heroes(&cam, size);
        Ok(wanted.into_iter().map(|id| id as u32).collect())
    }

    /// Queues a full Hero `TreeMesh` encoded by `WebTreeWorker::refineHero`;
    /// never runs generation or meshing on the render thread. The next frames
    /// upload it within the per-frame GPU budget.
    #[wasm_bindgen(js_name = submitHeroMeshBytes)]
    pub fn submit_hero_mesh_bytes(
        &self,
        tree_id: u32,
        mesh_bytes: &[u8],
    ) -> std::result::Result<(), JsValue> {
        let built = decode_tree_mesh(mesh_bytes).map_err(js_val)?;
        let mut live = self.borrow()?;
        live.forest
            .submit_hero_mesh(tree_id as usize, Arc::new(built))
            .map_err(js_val)
    }

    /// Whether a submitted Hero mesh still waits for its upload.
    #[wasm_bindgen(js_name = hasPendingHeroes)]
    pub fn has_pending_heroes(&self) -> bool {
        self.borrow()
            .map(|live| live.forest.has_pending_heroes())
            .unwrap_or(false)
    }

    /// Enables hysteresis (`hero_hold = 0.80`, `mid_hold = 0.85`), smooth
    /// distance-coupled detail/foliage/wind glides (`0.06`/frame), and early
    /// Hero pre-warming (`0.42`) so streamed trees upload quietly before the
    /// close-up ramp begins.
    #[wasm_bindgen(js_name = enableSmoothTransitions)]
    pub fn enable_smooth_transitions(&self) {
        if let Ok(mut live) = self.borrow() {
            let mut policy = live.forest.tier_policy();
            policy.hero_hold = 0.80;
            policy.mid_hold = 0.85;
            policy.hero_ramp = 0.25;
            policy.hero_ramp_rate = 0.06;
            policy.prewarm = 0.50;
            policy.horizon_prefix = 0.015;
            live.forest.set_tier_policy(policy);
        }
    }
}
