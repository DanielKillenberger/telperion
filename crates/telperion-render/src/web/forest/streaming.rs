//! Streamed trees for the page (R2, R3, R5): each tree is grown and packed
//! in a Web Worker (`WebTreeWorker`, in `worker.rs`) and arrives here as
//! bytes the render thread only copies. Its full Hero mesh is refined on
//! demand, also off this thread.
use std::sync::Arc;

use serde_json::json;
use telperion_core::{math::Vec3, mesh, Detail};
use wasm_bindgen::prelude::*;

use super::{js_val, parsed, WebForestRenderer};
use crate::forest::{wire::decode_tree_mesh, TreePlacement};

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

    /// Places a tree packed by `WebTreeWorker::packTree`: its bytes are
    /// copied into the arenas and nothing is meshed, simplified or clustered
    /// on this thread. Returns the tree's index.
    #[wasm_bindgen(js_name = addPackedTree)]
    pub fn add_packed_tree(
        &self,
        packed: &[u8],
        family_json: &str,
        x: f64,
        y: f64,
        z: f64,
        yaw_rad: f64,
    ) -> std::result::Result<u32, JsValue> {
        let family = parsed(family_json).map_err(JsValue::from)?;
        let placement = TreePlacement::new(Vec3::new(x, y, z), yaw_rad);
        let index = self
            .borrow()?
            .forest
            .add_packed_tree(packed, &family, placement)
            .map_err(js_val)?;
        Ok(index as u32)
    }

    /// Puts the next packed year of tree `tree_id` in its place, where it
    /// stands and dressed as it was. `hero_bytes` is the same year's full
    /// mesh from `refineHero`, for a tree `needsHeroRefresh` names.
    #[wasm_bindgen(js_name = updatePackedTree)]
    pub fn update_packed_tree(
        &self,
        tree_id: u32,
        packed: &[u8],
        hero_bytes: Option<Box<[u8]>>,
    ) -> std::result::Result<(), JsValue> {
        let hero = hero_bytes
            .as_deref()
            .map(decode_tree_mesh)
            .transpose()
            .map_err(js_val)?
            .map(|(mesh, _)| mesh);
        self.borrow()?
            .forest
            .update_packed_tree(tree_id as usize, packed, hero.as_ref())
            .map_err(js_val)
    }

    /// For each tree, the pixels (at 1080p) one metre of it spans in the
    /// current view, `0` outside it: what a display pack of its next year
    /// is worth to the eye.
    #[wasm_bindgen(js_name = viewScales)]
    pub fn view_scales(&self) -> std::result::Result<Box<[f32]>, JsValue> {
        let live = self.borrow()?;
        let size = (live.config.width, live.config.height);
        Ok(live.forest.view_scales(&live.camera, size).into())
    }

    /// The settle hook for a pause in growth: repacks the arenas once when
    /// the holes replaced years left hold over a quarter of what the trees
    /// do, and says whether it did. Growth itself never repacks.
    #[wasm_bindgen(js_name = compactIfFragmented)]
    pub fn compact_if_fragmented(&self) -> std::result::Result<bool, JsValue> {
        Ok(self.borrow()?.forest.compact_if_fragmented())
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
