//! Studio Web Worker bindings (`WebStudioWorker`) and synchronous pruning
//! picker (`WebWoodPicker`): runs all CPU botanical growth, environment cuts,
//! and pre-upload buffer packing off the main WebGPU render thread.
use serde_json::json;
use telperion_core::mesh::{self, GrowthSession, TreeMesh, WoodPickSnapshot};
use wasm_bindgen::{prelude::*, JsCast};

// The one measuring module, shared with `tune` and `species_measure`.
#[path = "../../../telperion-core/examples/species_metrics/mod.rs"]
mod species_metrics;

use super::{
    growing::{core_error, parsed},
    js_error,
};
use crate::{
    environment,
    studio_wire::{decode_wood_pick, encode_wood_pick, Packer},
};

#[wasm_bindgen]
extern "C" {
    /// The page's byte array, whose refusal comes back as an error.
    #[wasm_bindgen(js_name = Uint8Array, extends = js_sys::Uint8Array)]
    type PageBytes;
    #[wasm_bindgen(constructor, js_class = "Uint8Array", catch)]
    fn new(bytes: u32) -> std::result::Result<PageBytes, JsValue>;
}

/// `mesh` as an `STP1` packet in the page's memory, written there piece by
/// piece: this module's own memory never shrinks, and a whole packet in it
/// would stay for as long as the worker lives.
fn packed(
    mesh: &TreeMesh,
    colouring: f64,
    include_wind_maps: bool,
) -> std::result::Result<js_sys::Uint8Array, JsError> {
    let packer = Packer::new(mesh, colouring, include_wind_maps).map_err(js_error)?;
    let bytes = packer.bytes();
    let refused = || JsError::new(&format!("the page has no {bytes} bytes for this tree"));
    let page = u32::try_from(bytes).map_err(|_| refused())?;
    let page = PageBytes::new(page).map_err(|_| refused())?;
    let mut at = 0;
    packer
        .write(&mut |piece| {
            let end = at + piece.len() as u32;
            page.subarray(at, end).copy_from(piece);
            at = end;
        })
        .map_err(js_error)?;
    Ok(page.unchecked_into())
}

/// Single-tree Studio growth worker state held inside a dedicated Web Worker.
#[wasm_bindgen]
pub struct WebStudioWorker {
    session: Option<GrowthSession>,
    last_pick: Option<Vec<u8>>,
    /// The tree last glimpsed, by its family's text, until it is built.
    glimpsed: Option<(String, TreeMesh)>,
}

impl Default for WebStudioWorker {
    fn default() -> Self {
        Self::new()
    }
}

#[wasm_bindgen]
impl WebStudioWorker {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        Self {
            session: None,
            last_pick: None,
            glimpsed: None,
        }
    }

    /// Releases any retained `GrowthSession` and cached pick snapshot.
    pub fn release(&mut self) {
        self.session = None;
        self.last_pick = None;
        self.glimpsed = None;
    }

    /// The whole age the retained session's tree is seen at as it stands, or 0
    /// when none is held.
    pub fn committed(&self) -> u32 {
        self.session.as_ref().map_or(0, GrowthSession::age)
    }

    /// Horizon of the retained session, or 0 when none is held.
    pub fn horizon(&self) -> u32 {
        self.session.as_ref().map_or(0, GrowthSession::horizon)
    }

    /// Builds a complete tree at its requested age (releasing any held session)
    /// and returns a packed `STP1` buffer ready for zero-copy transfer. The tree
    /// just glimpsed is packed as it stands and not grown again.
    pub fn build(
        &mut self,
        family: &str,
        include_wind_maps: bool,
    ) -> std::result::Result<js_sys::Uint8Array, JsError> {
        let glimpsed = self.glimpsed.take();
        self.release();
        let text = family;
        let family = parsed(text)?;
        let built = match glimpsed {
            Some((of, built)) if of == text => built,
            _ => mesh::drawn(&family).map_err(core_error)?,
        };
        let [autumn, flush, ..] = family.leaf_phase(family.age);
        let tint = f64::from(autumn) - f64::from(flush);
        packed(&built, tint, include_wind_maps)
    }

    /// Grows `family` as it is drawn, keeps it for `build`, and returns the few
    /// measures a sheet of trees chooses by, as JSON.
    pub fn glimpse(&mut self, family: &str) -> std::result::Result<String, JsError> {
        self.release();
        let text = family;
        let (tree, built) = mesh::drawn_with_tree(&parsed(text)?).map_err(core_error)?;
        let seen =
            species_metrics::glimpse::read(&tree, &built).map_err(|why| JsError::new(&why))?;
        self.glimpsed = Some((text.to_owned(), built));
        Ok(seen.to_string())
    }

    /// Builds `family` as a mesh and returns its measures as JSON, with the
    /// digest of its shape under `geometry`. A held session stays.
    pub fn measure(&self, family: &str) -> std::result::Result<String, JsError> {
        let family = parsed(family)?;
        let measured = species_metrics::specimen(&family).map_err(|why| JsError::new(&why))?;
        Ok(measured.metrics.to_string())
    }

    /// Starts a retained `GrowthSession` for `family`, returning its horizon.
    #[wasm_bindgen(js_name = beginGrowth)]
    pub fn begin_growth(&mut self, family: &str) -> std::result::Result<u32, JsError> {
        self.release();
        let family = parsed(family)?;
        let session = GrowthSession::begin(family).map_err(core_error)?;
        let horizon = session.horizon();
        self.session = Some(session);
        Ok(horizon)
    }

    /// Replaces the light obstacles on the retained session.
    #[wasm_bindgen(js_name = setObstacles)]
    pub fn set_obstacles(&mut self, obstacles: &str) -> std::result::Result<(), JsError> {
        let session = self
            .session
            .as_mut()
            .ok_or_else(|| JsError::new("no growth session is active in the worker"))?;
        let parsed = environment::obstacles(obstacles).map_err(js_error)?;
        session.set_occluders(environment::occluders(&parsed));
        Ok(())
    }

    /// Grows the retained session to `age` without packing a mesh (used before
    /// applying a scheduled cut at an intermediate year).
    #[wasm_bindgen(js_name = growTo)]
    pub fn grow_to(&mut self, age: f64) -> std::result::Result<u32, JsError> {
        let session = self
            .session
            .as_mut()
            .ok_or_else(|| JsError::new("no growth session is active in the worker"))?;
        session.grow_to(age).map_err(core_error)?;
        Ok(session.age())
    }

    /// Applies a pruning cut region to the retained session at its committed year.
    pub fn cut(&mut self, region: &str) -> std::result::Result<String, JsError> {
        let session = self
            .session
            .as_mut()
            .ok_or_else(|| JsError::new("no growth session is active in the worker"))?;
        let parsed = environment::region(region).map_err(js_error)?;
        let out = session.cut(&parsed.solid()).map_err(core_error)?;
        self.last_pick = None;
        Ok(json!({
            "severed": out.severed,
            "removedSegments": out.removed_segments,
            "removedCarbon": out.removed_carbon,
            "removedReserve": out.removed_reserve,
        })
        .to_string())
    }

    /// Grows the retained session to `at`, draws it (`drawn_growth` when
    /// `unfolding`, else seasonal `drawn` with `colouring`), and returns the
    /// packed `STP1` packet. When `include_pick_wood` is true, also stages a
    /// `WPK1` snapshot readable via `takePickWood`.
    pub fn step(
        &mut self,
        at: f64,
        unfolding: bool,
        include_wind_maps: bool,
        include_pick_wood: bool,
    ) -> std::result::Result<js_sys::Uint8Array, JsError> {
        let session = self
            .session
            .as_mut()
            .ok_or_else(|| JsError::new("no growth session is active in the worker"))?;
        let (built, colouring) = if unfolding {
            session.unfold_to(at).map_err(core_error)?;
            (session.drawn_growth(at).map_err(core_error)?, 0.0)
        } else {
            session.grow_to(at).map_err(core_error)?;
            let c = session.seasonal_tint(at).map_err(core_error)?;
            (session.drawn(at).map_err(core_error)?, c)
        };
        let packet = packed(&built, colouring, include_wind_maps)?;
        self.last_pick = if include_pick_wood {
            let snap = session.pick_snapshot().map_err(core_error)?;
            Some(encode_wood_pick(&snap).map_err(js_error)?)
        } else {
            None
        };
        Ok(packet)
    }

    /// Takes the `WPK1` wood-pick snapshot staged by the preceding `step`.
    #[wasm_bindgen(js_name = takePickWood)]
    pub fn take_pick_wood(&mut self) -> Option<Box<[u8]>> {
        self.last_pick.take().map(Vec::into_boxed_slice)
    }
}

/// Main-thread synchronous pruning ray-picker hydrated from `WPK1` bytes.
#[wasm_bindgen]
pub struct WebWoodPicker {
    snapshot: WoodPickSnapshot,
}

#[wasm_bindgen]
impl WebWoodPicker {
    #[wasm_bindgen(js_name = fromBytes)]
    pub fn from_bytes(bytes: &[u8]) -> std::result::Result<WebWoodPicker, JsError> {
        let snapshot = decode_wood_pick(bytes).map_err(js_error)?;
        Ok(Self { snapshot })
    }

    #[wasm_bindgen(js_name = pickWood)]
    #[allow(clippy::too_many_arguments)]
    pub fn pick_wood(
        &self,
        x: f64,
        y: f64,
        z: f64,
        ray_x: f64,
        ray_y: f64,
        ray_z: f64,
        tolerance: f64,
    ) -> std::result::Result<String, JsError> {
        let hit = self
            .snapshot
            .pick_wood([x, y, z], [ray_x, ray_y, ray_z], tolerance)
            .map_err(core_error)?;
        Ok(match hit {
            None => "null".into(),
            Some(hit) => json!({
                "segment": hit.segment,
                "fraction": hit.fraction,
                "drawn": hit.drawn,
                "axis": hit.axis,
                "radius": hit.radius,
                "distance": hit.distance,
            })
            .to_string(),
        })
    }
}
