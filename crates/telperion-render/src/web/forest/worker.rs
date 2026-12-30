//! A Web Worker's trees: each `GrowthSession` lives here, off the render
//! thread, for as long as its tree stands. A year of growth is two separate
//! things (fn G1): the simulation step, which every tree takes every year
//! under its neighbours' crowns (`stepTreeYear`), and the display pack of
//! the year the session stands at (`packTree`), which the page asks for
//! only as often as the tree's place in the view is worth.
use std::collections::{hash_map::Entry, HashMap};

use telperion_core::{
    mesh::{GrowthSession, RestingSession},
    CrownSummary, Detail, ExternalCanopy,
};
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
/// repeating `grow_to`. Between two jobs a tree is held small.
#[wasm_bindgen]
pub struct WebTreeWorker {
    sessions: HashMap<u32, RestingSession>,
    crown: Option<String>,
    hero: Option<Vec<u8>>,
    widths: Option<Vec<f64>>,
}

impl Default for WebTreeWorker {
    fn default() -> Self {
        Self::new()
    }
}

impl WebTreeWorker {
    fn held(&mut self, spec_id: u32) -> Result<&mut RestingSession, JsValue> {
        self.sessions.get_mut(&spec_id).ok_or_else(|| {
            JsValue::from_str(&format!(
                "tree spec {spec_id} is not retained in this worker"
            ))
        })
    }

    /// What `job` makes of tree `spec_id` as it stands.
    fn drawn<T>(
        &mut self,
        spec_id: u32,
        job: impl FnOnce(&GrowthSession) -> crate::Result<T>,
    ) -> Result<T, JsValue> {
        let drawn = self.held(spec_id)?.read(job);
        drawn.map_err(|e| js_val(e.into()))?.map_err(js_val)
    }

    /// Grows `spec_id` to `target_age` under its neighbours' crowns and leaves
    /// it awake. The session begins lazily: a spec id owns one family until
    /// `release` or `clear`.
    fn advanced(
        &mut self,
        spec_id: u32,
        family_json: &str,
        target_age: u32,
        neighbor_json: Option<String>,
    ) -> Result<&GrowthSession, JsValue> {
        if let Entry::Vacant(slot) = self.sessions.entry(spec_id) {
            let family = parsed(family_json).map_err(JsValue::from)?;
            let seed = GrowthSession::begin(family).map_err(|e| js_val(e.into()))?;
            slot.insert(RestingSession::new(seed));
        }
        let session = self.held(spec_id)?.wake().map_err(|e| js_val(e.into()))?;
        let age = f64::from(target_age.min(session.horizon()));
        session.set_external_canopies(external_canopies(neighbor_json)?);
        session.step_to(age).map_err(|e| js_val(e.into()))?;
        Ok(session)
    }

    /// `advanced`, what the caller reads from it, and the tree small again.
    fn grown<T>(
        &mut self,
        spec_id: u32,
        family_json: &str,
        target_age: u32,
        neighbor_json: Option<String>,
        read: impl FnOnce(&GrowthSession) -> Result<T, JsValue>,
    ) -> Result<T, JsValue> {
        let grown = self
            .advanced(spec_id, family_json, target_age, neighbor_json)
            .and_then(read);
        if let Some(tree) = self.sessions.get_mut(&spec_id) {
            tree.rest();
        }
        grown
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
            widths: None,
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
        self.grown(spec_id, family_json, target_age, neighbor_json, |tree| {
            Ok(crown_json(tree))
        })
    }

    /// A year of a tree that stood and is grown again for the job at hand: it
    /// is not written small after each, but stays awake for that job.
    #[wasm_bindgen(js_name = growYearAgain)]
    pub fn grow_year_again(
        &mut self,
        spec_id: u32,
        family_json: &str,
        target_age: u32,
        neighbor_json: Option<String>,
    ) -> Result<(), JsValue> {
        self.advanced(spec_id, family_json, target_age, neighbor_json)
            .map(drop)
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
        let year = self.drawn(spec_id, |tree| pack_session(tree, how))?;
        (self.hero, self.widths) = (year.hero, year.widths);
        Ok(year.packed.into_boxed_slice())
    }

    /// Some fifty numbers the preceding `packTree` or `growPacked` worked out,
    /// for `refineHero` of the same year in any worker; none of a `passing`
    /// year. Read synchronously, before the next job.
    #[wasm_bindgen(js_name = takeWidths)]
    pub fn take_widths(&mut self) -> Option<Vec<f64>> {
        self.widths.take()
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
        self.grown(spec_id, family_json, u32::MAX, None, |_| Ok(()))?;
        self.pack_tree(spec_id, false, false, false)
    }

    /// A step and its coarse `TreeMesh` in one call. The crown waits in
    /// `takeCrownJson`.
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
        let detail = Detail {
            min_wood_radius,
            foliage_prefix,
        };
        let (coarse, crown) =
            self.grown(spec_id, family_json, target_age, neighbor_json, |tree| {
                let coarse = tree.drawn_with_detail(f64::from(tree.age()), detail);
                Ok((coarse.map_err(|e| js_val(e.into()))?, crown_json(tree)))
            })?;
        self.crown = Some(crown);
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
    /// for the card (`submitHeroMeshBytes`, `stageHero`). With the `widths`
    /// `takeWidths` gave for the year it is the same, and sooner; those of
    /// another year go unused.
    #[wasm_bindgen(js_name = refineHero)]
    pub fn refine_hero(
        &mut self,
        spec_id: u32,
        widths: Option<Vec<f64>>,
    ) -> Result<Box<[u8]>, JsValue> {
        self.drawn(spec_id, |tree| refine_hero(tree, widths.as_deref()))
            .map(Vec::into_boxed_slice)
    }

    /// Read synchronously with refinement before processing another job.
    #[wasm_bindgen(js_name = currentAge)]
    pub fn current_age(&self, spec_id: u32) -> Option<u32> {
        self.sessions.get(&spec_id).map(RestingSession::age)
    }

    /// Tree `spec_id` whole, for `takeTree` in another worker; none where this
    /// one does not hold it. It stays here until the worker ends.
    #[wasm_bindgen(js_name = carryTree)]
    pub fn carry_tree(&mut self, spec_id: u32) -> Result<Option<Box<[u8]>>, JsValue> {
        let Some(tree) = self.sessions.get_mut(&spec_id) else {
            return Ok(None);
        };
        let state = tree.carried().map_err(|e| js_val(e.into()))?;
        Ok(Some(state.into_boxed_slice()))
    }

    /// Holds the tree another worker's `carryTree` wrote.
    #[wasm_bindgen(js_name = takeTree)]
    pub fn take_tree(
        &mut self,
        spec_id: u32,
        family_json: &str,
        state: &[u8],
    ) -> Result<(), JsValue> {
        let family = parsed(family_json).map_err(JsValue::from)?;
        let tree = RestingSession::taken(family, state).map_err(|e| js_val(e.into()))?;
        self.sessions.insert(spec_id, tree);
        Ok(())
    }

    /// Bytes of this worker's memory beyond the trees it holds. Wasm never
    /// gives them back.
    pub fn spare(&self) -> f64 {
        let held: usize = self.sessions.values().map(RestingSession::held).sum();
        core::arch::wasm32::memory_size(0) as f64 * 65536.0 - held as f64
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
        self.widths = None;
    }
}
