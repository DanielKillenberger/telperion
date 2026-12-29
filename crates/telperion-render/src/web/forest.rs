//! Browser WebGPU wrapper around `ForestRenderer`: one canvas, one device,
//! and an arbitrary grove of unique placed trees rendered in shared passes.
use std::{
    cell::{OnceCell, RefCell},
    rc::Rc,
    sync::{
        atomic::{AtomicU32, Ordering},
        Arc,
    },
};

use serde_json::json;
use telperion_core::{math::Vec3, mesh};
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::future_to_promise;
use web_sys::HtmlCanvasElement;

use crate::{
    device::{Gpu, RenderError, Result},
    forest::{
        landscape::{self, Stand},
        ForestRenderer, ForestTier, TreePlacement,
    },
    pass::attachment,
    Camera, SceneRow, Target, DEPTH_FORMAT, FIELD_OF_VIEW,
};

use super::{canvas_format, canvas_view, compile_programs, frame_of, growing::parsed, js_error};

/// Trunk carvings on placed trees and the valley's gift clearings.
mod carving;
/// Picking, cutting and felling trees.
mod felling;
/// The near trees' sway, stepped in a worker.
mod near_wind;
/// Streamed trees and their Hero meshes (R3, R5).
mod streaming;
/// The Web Worker side: sessions, simulation steps and display packs.
mod worker;

/// Maximum GPU submissions allowed in flight simultaneously on the browser
/// swapchain: double-buffered pipelining prevents Chromium `on_submitted_work_done`
/// IPC latency from straddling a 16.7 ms vsync and dropping frames, while still
/// preventing unbounded GPU queue backlog.
const MAX_IN_FLIGHT_FRAMES: u32 = 2;
/// Bytes of near trees' detail one frame hands to the card.
const NEAR_BYTES_PER_FRAME: usize = 2 * 1024 * 1024;

/// Everything one forest canvas owns. Held behind a cell so disposal drops the
/// device and surface cleanly with the page lifecycle.
struct LiveForest {
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    entry_pixels: Option<f64>,
    colour: Option<wgpu::TextureView>,
    depth: wgpu::TextureView,
    forest: ForestRenderer,
    camera: Camera,
    stats: crate::ForestStats,
    /// Programs stated since the last frame, while the browser compiles them;
    /// kept where it refused one, so every later draw says so too.
    compiling: Option<Rc<OnceCell<Result<()>>>>,
    /// Number of submitted GPU frames currently in flight.
    in_flight: Arc<AtomicU32>,
}

impl LiveForest {
    async fn new(canvas: HtmlCanvasElement) -> Result<Self> {
        let (width, height) = (canvas.width().max(1), canvas.height().max(1));
        let gpu = Gpu::request(None).await?;
        let surface = gpu.create_surface(wgpu::SurfaceTarget::Canvas(canvas))?;
        let config = gpu.surface_config(&surface, width, height)?;
        surface.configure(&gpu.device, &config);
        let mut forest = ForestRenderer::new(gpu, canvas_format(&config));
        forest.set_upload_budget(Some(NEAR_BYTES_PER_FRAME));
        let (colour, depth) = forest_attachments(&forest, width, height);
        let camera = Camera {
            position: Vec3::new(3.0, 5.5, 42.0),
            target: Vec3::new(-2.0, 9.0, -35.0),
            field_of_view: FIELD_OF_VIEW,
            near: 0.5,
            far: 2500.0,
        };
        Ok(Self {
            surface,
            config,
            entry_pixels: None,
            colour,
            depth,
            forest,
            camera,
            stats: crate::ForestStats::default(),
            compiling: None,
            in_flight: Arc::new(AtomicU32::new(0)),
        })
    }

    fn resize(&mut self, width: u32, height: u32) -> std::result::Result<(), JsError> {
        let limit = self.forest.gpu().device.limits().max_texture_dimension_2d;
        let display = (width.clamp(1, limit), height.clamp(1, limit));
        if display == (self.config.width, self.config.height) {
            return Ok(());
        }
        self.attach(display, self.entry_pixels.unwrap_or(1.0))?;
        (self.config.width, self.config.height) = display;
        self.surface
            .configure(&self.forest.gpu().device, &self.config);
        Ok(())
    }

    fn attach(&mut self, (w, h): (u32, u32), pixels: f64) -> std::result::Result<(), JsError> {
        let scale = |n| (f64::from(n) * pixels.sqrt()).round() as u32;
        let (width, height) = (scale(w), scale(h));
        if pixels > 1.0 {
            let limit = self.forest.gpu().device.limits().max_texture_dimension_2d;
            if width.max(height) > limit {
                return Err(JsError::new(&format!(
                    "Forest backing needs {width} × {height}, device limit {limit}"
                )));
            }
            self.forest.set_backing((width, height));
        }
        (self.colour, self.depth) = forest_attachments(&self.forest, width, height);
        Ok(())
    }

    fn texture(&mut self) -> Result<wgpu::SurfaceTexture> {
        use wgpu::CurrentSurfaceTexture as Acquired;
        match self.surface.get_current_texture() {
            Acquired::Outdated | Acquired::Lost => {
                self.surface
                    .configure(&self.forest.gpu().device, &self.config);
                frame_of(self.surface.get_current_texture())
            }
            acquired => frame_of(acquired),
        }
    }

    /// Whether everything the next frame draws through is compiled. What
    /// ground, trees or a scene brought since the last one is asked for in
    /// the background, and the last picture stays up meanwhile.
    fn programs_ready(&mut self) -> std::result::Result<bool, JsError> {
        self.forest.expect();
        let gpu = self.forest.gpu();
        if self.compiling.is_none() && !gpu.programs.borrow().is_empty() {
            let (gpu, compiled) = (gpu.clone(), Rc::new(OnceCell::new()));
            self.compiling = Some(compiled.clone());
            wasm_bindgen_futures::spawn_local(async move {
                let _ = compiled.set(crate::programs::ready(&gpu).await);
            });
        }
        let Some(compiling) = &self.compiling else {
            return Ok(true);
        };
        match compiling.get() {
            None => return Ok(false),
            Some(Err(error)) => return Err(JsError::new(&error.to_string())),
            Some(Ok(())) => self.compiling = None,
        }
        Ok(self.forest.gpu().programs.borrow().is_empty())
    }

    fn draw(&mut self) -> Result<crate::ForestStats> {
        let frame = self.texture()?;
        let canvas = canvas_view(&frame, self.forest.surface().format);
        let target = match &self.colour {
            Some(colour) => Target {
                colour,
                depth: &self.depth,
                resolve: Some(&canvas),
            },
            None => Target {
                colour: &canvas,
                depth: &self.depth,
                resolve: None,
            },
        };
        let size = (self.config.width, self.config.height);
        let stats = self.forest.draw(&self.camera, size, target);
        self.forest.gpu().queue.present(frame);
        Ok(stats)
    }
}

/// Colour and depth attachments matching `forest.surface()` at `(width, height)`.
fn forest_attachments(
    forest: &ForestRenderer,
    width: u32,
    height: u32,
) -> (Option<wgpu::TextureView>, wgpu::TextureView) {
    let gpu = forest.gpu();
    let surface = forest.surface();
    let view = |texture: wgpu::Texture| texture.create_view(&Default::default());
    let colour = (surface.samples > 1).then(|| {
        view(attachment(
            gpu,
            "forest canvas colour",
            surface.format,
            (width, height),
            surface.samples,
        ))
    });
    let depth = view(attachment(
        gpu,
        "forest canvas depth",
        DEPTH_FORMAT,
        (width, height),
        surface.samples,
    ));
    (colour, depth)
}

/// Browser WebGPU multi-tree forest renderer bound to a single HTML canvas.
#[wasm_bindgen]
pub struct WebForestRenderer {
    live: Rc<RefCell<Option<LiveForest>>>,
}

#[wasm_bindgen]
impl WebForestRenderer {
    /// Creates a `WebForestRenderer` on `canvas` and waits for the curve
    /// surfacing programs to compile asynchronously.
    pub fn create(canvas: HtmlCanvasElement) -> js_sys::Promise {
        future_to_promise(async move {
            let live = LiveForest::new(canvas).await.map_err(js_error)?;
            compile_programs(live.forest.gpu(), 0)
                .await
                .map_err(js_error)?;
            Ok(JsValue::from(Self {
                live: Rc::new(RefCell::new(Some(live))),
            }))
        })
    }

    /// Generates one tree from `family_json` and places it at `(x, y, z)`
    /// rotated by `yaw_rad` around Y, returning `{"index","leaves","woodPoints"}`.
    /// For small plants, `retain_detail` trades host memory and placement
    /// time for avoiding growth and packing during close-up promotion.
    #[wasm_bindgen(js_name = addTree)]
    pub fn add_tree(
        &self,
        family_json: &str,
        x: f64,
        y: f64,
        z: f64,
        yaw_rad: f64,
        retain_detail: Option<bool>,
    ) -> std::result::Result<String, JsValue> {
        let family = parsed(family_json).map_err(JsValue::from)?;
        let built = mesh::drawn(&family).map_err(|e| js_val(e.into()))?;
        let leaves = built.foliage.instances.len();
        let wood_points = built.curve.points.len();
        let placement = TreePlacement::new(Vec3::new(x, y, z), yaw_rad);
        let mut live = self.borrow()?;
        let index = if retain_detail.unwrap_or(false) {
            live.forest.add_prepared_tree(built, &family, placement)
        } else {
            live.forest.add_tree_with_recipe(&built, family, placement)
        }
        .map_err(js_val)?;
        Ok(json!({
            "index": index,
            "leaves": leaves,
            "woodPoints": wood_points,
        })
        .to_string())
    }

    /// Removes all placed trees from the forest and resets stats.
    pub fn clear(&self) {
        if let Ok(mut live) = self.borrow() {
            live.forest.clear();
            live.stats = crate::ForestStats::default();
        }
    }

    /// Total live GPU bytes including the material atlas and forest buffers.
    #[wasm_bindgen(js_name = gpuBytes)]
    pub fn gpu_bytes(&self) -> f64 {
        self.borrow()
            .map(|live| live.forest.gpu_bytes().total as f64)
            .unwrap_or(0.0)
    }

    /// Sets the LRU HeroPool capacity (maximum concurrently resident Hero trees).
    #[wasm_bindgen(js_name = setMaxHeroes)]
    pub fn set_max_heroes(&self, max: u32) {
        if let Ok(mut live) = self.borrow() {
            let mut policy = live.forest.tier_policy();
            policy.max_heroes = max as usize;
            live.forest.set_tier_policy(policy);
        }
    }

    /// Sets the tier policy's hero capacity, hero and mid thresholds in
    /// pixels, and the mid and far foliage prefix shares; the rest stays.
    #[wasm_bindgen(js_name = setTierPolicy)]
    pub fn set_tier_policy(
        &self,
        max_heroes: u32,
        hero_px: f64,
        mid_px: f64,
        mid_prefix: f32,
        far_prefix: f32,
    ) {
        if let Ok(mut live) = self.borrow() {
            let mut policy = live.forest.tier_policy();
            policy.max_heroes = max_heroes as usize;
            policy.hero_px = hero_px;
            policy.mid_px = mid_px;
            policy.mid_prefix = mid_prefix;
            policy.far_prefix = far_prefix;
            live.forest.set_tier_policy(policy);
        }
    }

    /// Updates the camera position and look-at target (metres, Y up).
    #[wasm_bindgen(js_name = setCamera)]
    pub fn set_camera(&self, px: f64, py: f64, pz: f64, tx: f64, ty: f64, tz: f64) {
        if let Ok(mut live) = self.borrow() {
            live.camera = Camera {
                position: Vec3::new(px, py, pz),
                target: Vec3::new(tx, ty, tz),
                field_of_view: FIELD_OF_VIEW,
                near: 0.5,
                far: 2500.0,
            };
        }
    }

    #[wasm_bindgen(js_name = setPixelOffset)]
    pub fn set_pixel_offset(&self, x: f32, y: f32) -> std::result::Result<(), JsValue> {
        if !(x.abs() <= 0.5 && y.abs() <= 0.5) {
            return Err(JsError::new("The offset must lie within the pixel").into());
        }
        self.borrow()?.forest.set_pixel_offset([x, y]);
        Ok(())
    }

    /// Applies `scene_json` (partial or full `SceneRow` fields on top of
    /// `SceneRow::default()`).
    #[wasm_bindgen(js_name = setScene)]
    pub fn set_scene(&self, scene_json: &str) -> std::result::Result<(), JsValue> {
        let row = SceneRow::parse(scene_json).map_err(js_val)?;
        let mut live = self.borrow()?;
        live.forest.set_scene(row);
        Ok(())
    }

    #[wasm_bindgen(js_name = setLodFrozen)]
    pub fn set_lod_frozen(&self, frozen: bool) -> std::result::Result<(), JsValue> {
        let mut live = self.borrow()?;
        live.forest.set_lod_frozen(frozen);
        Ok(())
    }

    #[wasm_bindgen(js_name = setDiagnosticMode)]
    pub fn set_diagnostic_mode(&self, mode: &str) -> std::result::Result<(), JsValue> {
        let mode = crate::DiagnosticMode::parse(mode)?;
        let mut live = self.borrow()?;
        live.forest.set_diagnostic_mode(mode);
        Ok(())
    }

    /// Sets the LOD tier policy: `"auto"`, `"hero"`, `"mid"`, or `"far"`.
    #[wasm_bindgen(js_name = setTierMode)]
    pub fn set_tier_mode(&self, mode: &str) {
        let forced = match mode {
            "auto" => None,
            "hero" => Some(ForestTier::Hero),
            "mid" => Some(ForestTier::Mid),
            "far" => Some(ForestTier::Far),
            _ => return,
        };
        if let Ok(mut live) = self.borrow() {
            let mut policy = live.forest.tier_policy();
            policy.forced = forced;
            live.forest.set_tier_policy(policy);
        }
    }

    #[wasm_bindgen(js_name = setWindField)]
    pub fn set_wind_field(&self, enabled: bool) -> std::result::Result<(), JsValue> {
        self.borrow()?.forest.set_wind_field(enabled);
        Ok(())
    }

    /// Starts a gust at world (x, z), with radius in metres.
    #[wasm_bindgen(js_name = addWindEmitter)]
    pub fn add_wind_emitter(
        &self,
        x: f32,
        z: f32,
        radius: f32,
        strength: f32,
    ) -> std::result::Result<(), JsValue> {
        self.borrow()?
            .forest
            .add_wind_emitter(x, z, radius, strength);
        Ok(())
    }

    /// Advances the spatial wind clock (seconds) across all placed trees.
    #[wasm_bindgen(js_name = setWindTime)]
    pub fn set_wind_time(&self, seconds: f32) {
        if let Ok(mut live) = self.borrow() {
            live.forest.set_wind_time(seconds);
        }
    }

    /// Replaces the world-space spheres pressing on the forest, packed seven
    /// floats each (`cx, cy, cz, radius, px, py, pz`). Resident detailed trees
    /// respond as `setWindTime` advances, in calm too. An invalid array is
    /// refused whole and the contacts held stay.
    #[wasm_bindgen(js_name = setContacts)]
    pub fn set_contacts(&self, packed: &[f32]) -> std::result::Result<(), JsValue> {
        let contacts = super::unpack_contacts(packed).map_err(js_val)?;
        self.borrow()?.forest.set_contacts(&contacts);
        Ok(())
    }

    /// Reconfigures the canvas surface and attachments for `(width, height)`.
    pub fn resize(&self, width: u32, height: u32) -> std::result::Result<(), JsValue> {
        self.borrow()?.resize(width, height).map_err(Into::into)
    }

    /// Choose once behind the opening still. The canvas and streaming
    /// queries continue to use display pixels at every window size.
    #[wasm_bindgen(js_name = selectEntryPixels)]
    pub fn select_entry_pixels(&self, pixels: f64) -> std::result::Result<(), JsValue> {
        let mut live = self.borrow()?;
        if live.entry_pixels.is_some() || ![1.0, 1.25, 1.5].contains(&pixels) {
            return Err(JsError::new("Expected one forest entry choice of 1, 1.25 or 1.5").into());
        }
        if pixels > 1.0 {
            let display = (live.config.width, live.config.height);
            live.attach(display, pixels)?;
        }
        live.entry_pixels = Some(pixels);
        Ok(())
    }

    /// Draws one frame onto the canvas and returns per-frame forest statistics JSON.
    /// When the previous GPU submission is still in flight, skips queuing a duplicate
    /// frame and returns the last completed statistics with `"skipped": true`; so
    /// it does while the browser compiles what the frame first draws through.
    pub fn draw(&self) -> std::result::Result<String, JsValue> {
        let mut live = self.borrow()?;
        if let Some(lost) = live.forest.gpu().lost() {
            return Err(js_val(lost));
        }
        if !live.programs_ready()? {
            return Ok(stats_json(live.stats, live.forest.shadow_cached(), true));
        }
        let prev = live
            .in_flight
            .fetch_update(Ordering::AcqRel, Ordering::Acquire, |n| {
                (n < MAX_IN_FLIGHT_FRAMES).then_some(n + 1)
            });
        if prev.is_err() {
            return Ok(stats_json(live.stats, live.forest.shadow_cached(), true));
        }
        let stats = match live.draw() {
            Ok(stats) => stats,
            Err(err) => {
                live.in_flight.fetch_sub(1, Ordering::AcqRel);
                return Err(js_val(err));
            }
        };
        live.stats = stats;
        let in_flight = Arc::clone(&live.in_flight);
        live.forest.gpu().queue.on_submitted_work_done(move || {
            in_flight.fetch_sub(1, Ordering::AcqRel);
        });
        Ok(stats_json(stats, live.forest.shadow_cached(), false))
    }

    /// Releases the GPU device, surface, and all forest resources.
    pub fn dispose(&self) {
        self.live.borrow_mut().take();
    }

    /// Builds the valley terrain shaded for `tree_count` trees and uploads it.
    #[wasm_bindgen(js_name = loadLandscapeTerrain)]
    pub fn load_landscape_terrain(&self, tree_count: u32) -> std::result::Result<(), JsValue> {
        let specs = landscape::landscape_specs(tree_count as usize);
        let terrain = landscape::landscape_terrain(&specs);
        let mut live = self.borrow()?;
        live.forest.set_terrain(Some(&terrain)).map_err(js_val)?;
        live.forest
            .set_ground_height(Some(Box::new(landscape::terrain_height)));
        Ok(())
    }

    /// Builds the valley floor's undergrowth for `tree_count` trees and lays it,
    /// scaling grass/fern density cleanly for smaller browser tree counts while
    /// keeping 100% of shoreline reeds and mossy boulders.
    #[wasm_bindgen(js_name = loadLandscapeUndergrowth)]
    pub fn load_landscape_undergrowth(&self, tree_count: u32) -> std::result::Result<(), JsValue> {
        let data = valley_floor(tree_count);
        let mut live = self.borrow()?;
        live.forest.set_undergrowth(Some(&data)).map_err(js_val)
    }

    /// Scatter the floor off-thread. Each of the four layers carries its
    /// byte length followed by the packed instance records.
    #[wasm_bindgen(js_name = landscapeFloorBytes)]
    pub fn landscape_floor_bytes(tree_count: u32) -> Box<[u8]> {
        let floor = valley_floor(tree_count);
        let mut out = Vec::new();
        for layer in floor.layers() {
            let bytes: &[u8] = bytemuck::cast_slice(layer);
            out.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
            out.extend_from_slice(bytes);
        }
        out.into_boxed_slice()
    }

    #[wasm_bindgen(js_name = setLandscapeFloorBytes)]
    pub fn set_landscape_floor_bytes(&self, bytes: &[u8]) -> std::result::Result<(), JsValue> {
        let invalid = || JsValue::from_str("invalid valley floor layer");
        let mut rest = bytes;
        let mut data = crate::forest::UndergrowthData::default();
        for layer in [
            &mut data.tufts,
            &mut data.fronds,
            &mut data.reeds,
            &mut data.stones,
        ] {
            let (len, tail) = rest.split_first_chunk::<4>().ok_or_else(invalid)?;
            let (records, tail) = tail
                .split_at_checked(u32::from_le_bytes(*len) as usize)
                .ok_or_else(invalid)?;
            *layer = bytemuck::try_cast_slice(records)
                .map_err(|_| invalid())?
                .to_vec();
            rest = tail;
        }
        if !rest.is_empty() {
            return Err(invalid());
        }
        self.borrow()?
            .forest
            .set_undergrowth(Some(&data))
            .map_err(js_val)
    }

    /// Removes the undergrowth from the floor.
    #[wasm_bindgen(js_name = clearUndergrowth)]
    pub fn clear_undergrowth(&self) {
        if let Ok(mut live) = self.borrow() {
            let _ = live.forest.set_undergrowth(None);
        }
    }

    /// Turns the cinema grade on or off.
    #[wasm_bindgen(js_name = setCinemaGrade)]
    pub fn set_cinema_grade(&self, enabled: bool) {
        if let Ok(mut live) = self.borrow() {
            live.forest.set_cinema_grade(enabled);
        }
    }

    /// Returns `tree_count` deterministic valley placements as compact JSON.
    #[wasm_bindgen(js_name = landscapeSpecsJson)]
    pub fn landscape_specs_json(tree_count: u32) -> String {
        use std::fmt::Write;
        let specs = landscape::landscape_specs(tree_count as usize);
        let mut out = String::with_capacity(specs.len() * 96 + 2);
        out.push('[');
        for (i, t) in specs.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            let _ = write!(
                out,
                r#"{{"x":{:.4},"y":{:.4},"z":{:.4},"yaw":{:.4},"seed":{},"age":{},"stand":"{}","safeRootReachM":{:.4}}}"#,
                t.position.x,
                t.position.y,
                t.position.z,
                t.yaw,
                t.seed,
                t.age as u32,
                stand_name(t.stand),
                t.safe_root_reach_m(),
            );
        }
        out.push(']');
        out
    }

    /// Indices into the same deterministic ordering as landscapeSpecsJson.
    #[wasm_bindgen(js_name = landscapeNeighborsJson)]
    pub fn landscape_neighbors_json(
        tree_count: u32,
        max_distance_m: f64,
        max_neighbors: u32,
    ) -> String {
        let specs = landscape::landscape_specs(tree_count as usize);
        let graph = landscape::landscape_competition_neighbors(
            &specs,
            max_distance_m,
            max_neighbors as usize,
        );
        serde_json::to_string(&graph).expect("indices are JSON integers")
    }

    /// Returns a named valley mood (`"golden"`, `"mist"`, `"noon"`) as SceneRow JSON.
    #[wasm_bindgen(js_name = landscapeMoodJson)]
    pub fn landscape_mood_json(mood: &str) -> std::result::Result<String, JsError> {
        landscape::landscape_mood_row(mood)
            .map(|row| row.to_json())
            .map_err(js_error)
    }

    /// Samples the valley fly-through spline at `time_s`, returning `[ex, ey, ez, tx, ty, tz]`.
    #[wasm_bindgen(js_name = landscapeCameraAt)]
    pub fn landscape_camera_at(time_s: f64) -> Box<[f64]> {
        let c = landscape::landscape_camera_at(time_s);
        Box::new([
            c.position.x,
            c.position.y,
            c.position.z,
            c.target.x,
            c.target.y,
            c.target.z,
        ])
    }

    /// Evaluates the sculpted valley height in metres at `(x, z)`.
    #[wasm_bindgen(js_name = landscapeTerrainHeight)]
    pub fn landscape_terrain_height(x: f64, z: f64) -> f64 {
        landscape::terrain_height(x, z)
    }

    /// Returns the total duration of the valley fly-through in seconds.
    #[wasm_bindgen(js_name = landscapeDuration)]
    pub fn landscape_duration() -> f64 {
        landscape::FLIGHT_SECONDS
    }
}

impl WebForestRenderer {
    fn borrow(&self) -> std::result::Result<std::cell::RefMut<'_, LiveForest>, JsValue> {
        let cell = self
            .live
            .try_borrow_mut()
            .map_err(|_| JsValue::from(JsError::new("the forest renderer is already drawing")))?;
        std::cell::RefMut::filter_map(cell, Option::as_mut)
            .map_err(|_| JsValue::from(JsError::new("the forest renderer is disposed")))
    }
}

fn stats_json(stats: crate::ForestStats, shadow_cached: bool, skipped: bool) -> String {
    json!({
        "drawCalls": stats.draw_calls,
        "triangles": stats.triangles,
        "foliageInstances": stats.foliage_instances,
        "hero": stats.hero_trees,
        "mid": stats.mid_trees,
        "far": stats.far_trees,
        "culled": stats.culled_trees,
        "shadowCached": shadow_cached,
        "skipped": skipped,
    })
    .to_string()
}

fn stand_name(stand: Stand) -> &'static str {
    match stand {
        Stand::Knoll => "knoll",
        Stand::Glade => "glade",
        Stand::Shade => "shade",
        Stand::Ridge => "ridge",
    }
}

fn js_val(error: RenderError) -> JsValue {
    JsValue::from(js_error(error))
}

fn valley_floor(tree_count: u32) -> crate::forest::UndergrowthData {
    let specs = landscape::landscape_specs(tree_count as usize);
    let mut data = landscape::landscape_undergrowth(&specs);
    let keep_share = if tree_count <= 256 {
        0.45_f64
    } else if tree_count <= 512 {
        0.70_f64
    } else {
        1.0_f64
    };
    if keep_share < 1.0 {
        let thin = |items: &mut Vec<crate::forest::UndergrowthInstance>| {
            let target = ((items.len() as f64) * keep_share).round() as usize;
            if target < items.len() && target > 0 {
                let mut kept = Vec::with_capacity(target);
                let step = items.len() as f64 / target as f64;
                for i in 0..target {
                    let idx = ((i as f64) * step).floor() as usize;
                    kept.push(items[idx.min(items.len() - 1)]);
                }
                *items = kept;
            }
        };
        thin(&mut data.tufts);
        thin(&mut data.fronds);
    }
    data
}
