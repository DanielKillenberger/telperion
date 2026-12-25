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
use crate::forest::wire::{encode_tree_mesh, pack_session, refine_hero, shown_leaves};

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

/// A tree as its worker holds it.
struct Grown {
    session: GrowthSession,
    /// The leaves its last pack shows, which its detail shares.
    shown: Option<usize>,
}

/// Per-Web-Worker session holder: grows each tree once off the main thread,
/// year by year, and draws, packs or refines the year it stands at without
/// repeating `grow_to`.
#[wasm_bindgen]
pub struct WebTreeWorker {
    trees: HashMap<u32, Grown>,
    crown: Option<String>,
}

impl Default for WebTreeWorker {
    fn default() -> Self {
        Self::new()
    }
}

impl WebTreeWorker {
    fn tree(&mut self, spec_id: u32) -> Result<&mut Grown, JsValue> {
        self.trees.get_mut(&spec_id).ok_or_else(|| {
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
    ) -> Result<&mut Grown, JsValue> {
        let tree = match self.trees.entry(spec_id) {
            Entry::Occupied(slot) => slot.into_mut(),
            Entry::Vacant(slot) => {
                let family = parsed(family_json).map_err(JsValue::from)?;
                let session = GrowthSession::begin(family).map_err(|e| js_val(e.into()))?;
                slot.insert(Grown {
                    session,
                    shown: None,
                })
            }
        };
        let session = &mut tree.session;
        let age = f64::from(target_age.min(session.horizon()));
        session.set_external_canopies(external_canopies(neighbor_json)?);
        session.grow_to(age).map_err(|e| js_val(e.into()))?;
        Ok(tree)
    }
}

#[wasm_bindgen]
impl WebTreeWorker {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        Self {
            trees: HashMap::new(),
            crown: None,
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
            .map(|tree| crown_json(&tree.session))
    }

    /// The year tree `spec_id` stands at, drawn at the given detail and
    /// packed for the forest's arenas: the bytes `addPackedTree` and
    /// `updatePackedTree` copy in. `full_wood` packs every twig, for a
    /// young tree whose whole wood is still its far wood.
    #[wasm_bindgen(js_name = packTree)]
    pub fn pack_tree(
        &mut self,
        spec_id: u32,
        foliage_prefix: f64,
        min_wood_radius: f64,
        full_wood: bool,
    ) -> Result<Box<[u8]>, JsValue> {
        let detail = Detail {
            min_wood_radius,
            foliage_prefix,
        };
        let tree = self.tree(spec_id)?;
        let (packed, shown) = pack_session(&tree.session, detail, full_wood).map_err(js_val)?;
        tree.shown = shown;
        Ok(packed.into_boxed_slice())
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
    ) -> Result<Box<[u8]>, JsValue> {
        self.trees.remove(&spec_id);
        self.advance_tree_coarse(
            spec_id,
            family_json,
            u32::MAX,
            foliage_prefix,
            min_wood_radius,
            None,
        )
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
        let Grown { session, shown } =
            self.grown(spec_id, family_json, target_age, neighbor_json)?;
        let detail = Detail {
            min_wood_radius,
            foliage_prefix,
        };
        let coarse = session
            .drawn_with_detail(f64::from(session.committed()), detail)
            .map_err(|e| js_val(e.into()))?;
        *shown = shown_leaves(&coarse);
        // The one-shot benchmark path needs no exchange between years.
        let crown = (target_age != u32::MAX).then(|| crown_json(session));
        self.crown = crown;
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
    /// for the card (`submitHeroMeshBytes`, `stageHero`) beside the tree as
    /// it was last packed.
    #[wasm_bindgen(js_name = refineHero)]
    pub fn refine_hero(&mut self, spec_id: u32) -> Result<Box<[u8]>, JsValue> {
        let tree = self.tree(spec_id)?;
        refine_hero(&tree.session, tree.shown)
            .map(Vec::into_boxed_slice)
            .map_err(js_val)
    }

    /// Read synchronously with refinement before processing another job.
    #[wasm_bindgen(js_name = currentAge)]
    pub fn current_age(&self, spec_id: u32) -> Option<u32> {
        let tree = self.trees.get(&spec_id);
        tree.map(|tree| tree.session.committed())
    }

    /// Drops all this worker holds of tree `spec_id`, once it left the
    /// forest. A later step of that id begins a new tree.
    pub fn release(&mut self, spec_id: u32) {
        self.trees.remove(&spec_id);
    }

    /// Drops all retained `GrowthSession`s (for instance on valley reset).
    pub fn clear(&mut self) {
        self.trees.clear();
        self.crown = None;
    }
}
