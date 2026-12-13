//! Streamed trees for the page (R2, R3, R5): a background Web Worker holds
//! each tree's retained `GrowthSession` inside `WebTreeWorker`, generates its
//! coarse mesh at a generation-time level of detail, and refines its full
//! Hero mesh on demand without re-growing or blocking the render thread.
//! Annual growth results include summer crown measurements alongside opaque mesh bytes.
use std::collections::HashMap;
use std::sync::Arc;

use serde_json::json;
use telperion_core::{
    math::Vec3,
    mesh::{self, GrowthSession},
    CrownSummary, Detail, ExternalCanopy,
};
use wasm_bindgen::prelude::*;

use super::{js_val, parsed, WebForestRenderer};
use crate::forest::{
    wire::{decode_tree_mesh, encode_tree_mesh},
    TreePlacement,
};

// Each world placement packs x, y, z and yaw. Crowns stay in growth
// coordinates until the receiving tree is known.
type Neighborhood = ([f64; 4], Vec<([f64; 4], CrownSummary)>);

fn external_canopies(payload: Option<String>) -> Result<Vec<ExternalCanopy>, JsValue> {
    let Some(json) = payload else {
        return Ok(Vec::new());
    };
    let ([x, y, z, yaw], neighbors): Neighborhood = serde_json::from_str(&json)
        .map_err(|err| JsValue::from_str(&format!("invalid canopy neighborhood: {err}")))?;
    Ok(neighbors
        .into_iter()
        .map(|([nx, ny, nz, nyaw], crown)| {
            ExternalCanopy::from_world([x, y, z], yaw, [nx, ny, nz], nyaw, crown)
        })
        .collect())
}

/// Per-Web-Worker session holder: grows each tree once off the main thread,
/// emits a coarse mesh at generation-time LOD, and refines the retained
/// `GrowthSession` to full Hero detail on demand without repeating `grow_to`.
#[wasm_bindgen]
pub struct WebTreeWorker {
    sessions: HashMap<u32, GrowthSession>,
    crown: Option<String>,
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
            crown: None,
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
        self.sessions.remove(&spec_id);
        self.advance_tree_coarse(
            spec_id,
            family_json,
            u32::MAX,
            foliage_prefix,
            min_wood_radius,
            None,
        )
    }

    /// Begin lazily. A spec id owns one family until clear. The optional
    /// neighbor payload comes from the latest available crowns.
    #[wasm_bindgen(js_name = advanceTreeCoarse)]
    pub fn advance_tree_coarse(
        &mut self,
        spec_id: u32,
        family_json: &str,
        target_age: u32,
        foliage_prefix: f64,
        min_wood_radius: f64,
        neighbor_json: Option<String>,
    ) -> std::result::Result<Box<[u8]>, JsValue> {
        use std::collections::hash_map::Entry;
        let session = match self.sessions.entry(spec_id) {
            Entry::Occupied(slot) => slot.into_mut(),
            Entry::Vacant(slot) => {
                let family = parsed(family_json).map_err(JsValue::from)?;
                slot.insert(GrowthSession::begin(family).map_err(|e| js_val(e.into()))?)
            }
        };
        let age = f64::from(target_age.min(session.horizon()));
        session.set_external_canopies(external_canopies(neighbor_json)?);
        session.grow_to(age).map_err(|e| js_val(e.into()))?;
        let detail = Detail {
            min_wood_radius,
            foliage_prefix,
        };
        let coarse = session
            .drawn_with_detail(age, detail)
            .map_err(|e| js_val(e.into()))?;
        // The one-shot benchmark path needs no exchange between years.
        self.crown = (target_age != u32::MAX).then(|| {
            serde_json::to_string(&session.crown_summary()).expect("numeric crown summary")
        });
        Ok(encode_tree_mesh(&coarse)
            .map_err(js_val)?
            .into_boxed_slice())
    }

    /// Read synchronously with the preceding advance, before the next job.
    #[wasm_bindgen(js_name = takeCrownJson)]
    pub fn take_crown_json(&mut self) -> Option<String> {
        self.crown.take()
    }

    /// Refines tree `spec_id` to full Hero detail directly from its retained
    /// `GrowthSession` without re-running `grow_to(age)`.
    #[wasm_bindgen(js_name = refineHero)]
    pub fn refine_hero(&mut self, spec_id: u32) -> std::result::Result<Box<[u8]>, JsValue> {
        let Some(session) = self.sessions.get(&spec_id) else {
            return Err(JsValue::from_str(&format!(
                "tree spec {spec_id} is not retained in this worker"
            )));
        };
        Ok(crate::forest::wire::refine_hero(session)
            .map_err(js_val)?
            .into_boxed_slice())
    }

    /// Read synchronously with refinement before processing another job.
    #[wasm_bindgen(js_name = currentAge)]
    pub fn current_age(&self, spec_id: u32) -> Option<u32> {
        self.sessions.get(&spec_id).map(GrowthSession::committed)
    }

    /// Drops all retained `GrowthSession`s (for instance on valley reset).
    pub fn clear(&mut self) {
        self.sessions.clear();
        self.crown = None;
    }
}

#[wasm_bindgen]
impl WebForestRenderer {
    /// Generates one tree from `family_json` at a generation-time level of
    /// detail (retaining support for `foliage_prefix` of its leaves even
    /// below `min_wood_radius`), places it at `(x, y, z)` rotated by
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
        full_wood: bool,
    ) -> std::result::Result<String, JsValue> {
        let family = parsed(family_json).map_err(JsValue::from)?;
        let (built, blade) = decode_tree_mesh(mesh_bytes).map_err(js_val)?;
        let leaves = built.foliage.instances.len();
        let wood_points = built.curve.points.len();
        let placement = TreePlacement::new(Vec3::new(x, y, z), yaw_rad);
        let mut live = self.borrow()?;
        let index = live
            .forest
            .add_streamed(&built, &family, placement, blade, full_wood)
            .map_err(js_val)?;
        Ok(json!({
            "index": index,
            "leaves": leaves,
            "woodPoints": wood_points,
        })
        .to_string())
    }

    #[wasm_bindgen(js_name = updateTreeMeshBytes)]
    #[allow(clippy::too_many_arguments)]
    pub fn update_tree_mesh_bytes(
        &self,
        tree_id: usize,
        mesh_bytes: &[u8],
        family_json: &str,
        x: f64,
        y: f64,
        z: f64,
        yaw: f64,
        full_wood: bool,
        hero_bytes: Option<Box<[u8]>>,
    ) -> std::result::Result<(), JsValue> {
        let family = parsed(family_json).map_err(JsValue::from)?;
        let (built, blade) = decode_tree_mesh(mesh_bytes).map_err(js_val)?;
        let placement = TreePlacement::new(Vec3::new(x, y, z), yaw);
        let hero = hero_bytes
            .as_deref()
            .map(decode_tree_mesh)
            .transpose()
            .map_err(js_val)?
            .map(|(mesh, _)| mesh);
        self.borrow()?
            .forest
            .update_streamed(tree_id, &built, &family, placement, blade, full_wood, hero)
            .map_err(js_val)
    }

    #[wasm_bindgen(js_name = needsHeroRefresh)]
    pub fn needs_hero_refresh(&self, tree_id: usize) -> Result<bool, JsValue> {
        Ok(self.borrow()?.forest.needs_hero_refresh(tree_id))
    }

    #[wasm_bindgen(js_name = compactGrowthArenas)]
    pub fn compact_growth_arenas(&self) -> std::result::Result<(), JsValue> {
        self.borrow()?.forest.compact_growth_arenas();
        Ok(())
    }

    #[wasm_bindgen(js_name = growthCompactions)]
    pub fn growth_compactions(&self) -> std::result::Result<u32, JsValue> {
        Ok(self.borrow()?.forest.growth_compactions())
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
        let (built, _) = decode_tree_mesh(mesh_bytes).map_err(js_val)?;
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
    /// Hero pre-warming (`0.50`) so streamed trees upload quietly before the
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
