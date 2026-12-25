//! A Web Worker's trees: each `GrowthSession` lives here, off the render
//! thread, for as long as its tree stands. A year of growth is two separate
//! things (fn G1): the simulation step, which every tree takes every year
//! under its neighbours' crowns (`stepTreeYear`), and the display pack of
//! the year the session stands at (`packTree`), which the page asks for
//! only as often as the tree's place in the view is worth.
use std::collections::{hash_map::Entry, HashMap};

use telperion_core::{mesh::GrowthSession, CrownSummary, Detail, ExternalCanopy};
use wasm_bindgen::prelude::*;

use super::{js_val, parsed};
use crate::forest::wire::{encode_tree_mesh, pack_session, refine_hero, PackedAs};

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

fn crown_json(session: &GrowthSession) -> String {
    serde_json::to_string(&session.crown_summary()).expect("numeric crown summary")
}

/// Per-Web-Worker session holder: grows each tree once off the main thread,
/// year by year, and draws, packs or refines the year it stands at without
/// repeating `grow_to`.
#[wasm_bindgen]
pub struct WebTreeWorker {
    sessions: HashMap<u32, GrowthSession>,
    crown: Option<String>,
    hero: Option<Vec<u8>>,
}

impl Default for WebTreeWorker {
    fn default() -> Self {
        Self::new()
    }
}

impl WebTreeWorker {
    fn session(&self, spec_id: u32) -> Result<&GrowthSession, JsValue> {
        self.sessions.get(&spec_id).ok_or_else(|| {
            JsValue::from_str(&format!(
                "tree spec {spec_id} is not retained in this worker"
            ))
        })
    }

    /// Grows `spec_id` to `target_age` under its neighbours' crowns. The
    /// session begins lazily: a spec id owns one family until `release` or
    /// `clear`.
    fn grown(
        &mut self,
        spec_id: u32,
        family_json: &str,
        target_age: u32,
        neighbor_json: Option<String>,
    ) -> Result<&GrowthSession, JsValue> {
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
        Ok(session)
    }
}

#[wasm_bindgen]
impl WebTreeWorker {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        Self {
            sessions: HashMap::new(),
            crown: None,
            hero: None,
        }
    }

    /// One simulation step and nothing else: grows tree `spec_id` to
    /// `target_age` (its whole botanical year, under the crowns in
    /// `neighbor_json`) and returns its `CrownSummary` as JSON for its
    /// neighbours' next step. No mesh is built.
    #[wasm_bindgen(js_name = stepTreeYear)]
    pub fn step_tree_year(
        &mut self,
        spec_id: u32,
        family_json: &str,
        target_age: u32,
        neighbor_json: Option<String>,
    ) -> Result<String, JsValue> {
        self.grown(spec_id, family_json, target_age, neighbor_json)
            .map(crown_json)
    }

    /// The year tree `spec_id` stands at, packed for the forest's arenas: the
    /// bytes `addPackedTree` and `updatePackedTree` copy in. `full_wood`
    /// packs every twig, for a young tree whose whole wood is still its far
    /// wood. A `passing` year, which another soon takes the place of, is
    /// packed from a share of its leaves. With `hero` what `refineHero` makes
    /// of the year waits in `takeHero`.
    #[wasm_bindgen(js_name = packTree)]
    pub fn pack_tree(
        &mut self,
        spec_id: u32,
        full_wood: bool,
        passing: bool,
        hero: bool,
    ) -> Result<Box<[u8]>, JsValue> {
        let how = PackedAs {
            full_wood,
            passing,
            hero,
        };
        let (packed, hero) = pack_session(self.session(spec_id)?, how).map_err(js_val)?;
        self.hero = hero;
        Ok(packed.into_boxed_slice())
    }

    /// Read synchronously with the preceding `packTree`, before the next job.
    #[wasm_bindgen(js_name = takeHero)]
    pub fn take_hero(&mut self) -> Option<Vec<u8>> {
        self.hero.take()
    }

    /// Grows tree `spec_id` from `family_json` once, retains its `GrowthSession`
    /// for later Hero refinement, and returns it packed as `packTree`
    /// does.
    #[wasm_bindgen(js_name = growPacked)]
    pub fn grow_packed(&mut self, spec_id: u32, family_json: &str) -> Result<Box<[u8]>, JsValue> {
        self.sessions.remove(&spec_id);
        self.crown = None;
        self.grown(spec_id, family_json, u32::MAX, None)?;
        self.pack_tree(spec_id, false, false, false)
    }

    /// A step and its coarse `TreeMesh` in one call, for a caller that
    /// packs on the render thread. The crown waits in `takeCrownJson`.
    #[wasm_bindgen(js_name = advanceTreeCoarse)]
    pub fn advance_tree_coarse(
        &mut self,
        spec_id: u32,
        family_json: &str,
        target_age: u32,
        foliage_prefix: f64,
        min_wood_radius: f64,
        neighbor_json: Option<String>,
    ) -> Result<Box<[u8]>, JsValue> {
        let session = self.grown(spec_id, family_json, target_age, neighbor_json)?;
        let detail = Detail {
            min_wood_radius,
            foliage_prefix,
        };
        let coarse = session
            .drawn_with_detail(f64::from(session.committed()), detail)
            .map_err(|e| js_val(e.into()))?;
        self.crown = Some(crown_json(session));
        Ok(encode_tree_mesh(&coarse)
            .map_err(js_val)?
            .into_boxed_slice())
    }

    /// Read synchronously with the preceding advance, before the next job.
    #[wasm_bindgen(js_name = takeCrownJson)]
    pub fn take_crown_json(&mut self) -> Option<String> {
        self.crown.take()
    }

    /// The full detail of the year tree `spec_id` stands at, from its
    /// retained `GrowthSession` without re-running `grow_to(age)`, made ready
    /// for the card (`submitHeroMeshBytes`, `stageHero`).
    #[wasm_bindgen(js_name = refineHero)]
    pub fn refine_hero(&mut self, spec_id: u32) -> Result<Box<[u8]>, JsValue> {
        refine_hero(self.session(spec_id)?)
            .map(Vec::into_boxed_slice)
            .map_err(js_val)
    }

    /// Read synchronously with refinement before processing another job.
    #[wasm_bindgen(js_name = currentAge)]
    pub fn current_age(&self, spec_id: u32) -> Option<u32> {
        self.sessions.get(&spec_id).map(GrowthSession::committed)
    }

    /// Drops all this worker holds of tree `spec_id`, once it left the
    /// forest. A later step of that id begins a new tree.
    pub fn release(&mut self, spec_id: u32) {
        self.sessions.remove(&spec_id);
    }

    /// Drops all retained `GrowthSession`s (for instance on valley reset).
    pub fn clear(&mut self) {
        self.sessions.clear();
        self.crown = None;
        self.hero = None;
    }
}
