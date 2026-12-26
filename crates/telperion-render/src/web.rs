//! The browser target: a page canvas, one device, one tree or a pair of them
//! side by side (`pair`). Generation runs
//! here too, in this module's own memory, so nothing about a tree crosses the
//! JavaScript boundary except its parameters going in and its counts coming
//! out. Every failure arrives in JavaScript as the Rust error's own words.
use std::{cell::RefCell, rc::Rc};

use serde_json::json;
use telperion_core::{math::Vec3, mesh, params, surface::Bounds};
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::future_to_promise;
use web_sys::HtmlCanvasElement;

use crate::{
    device::{canvas_format, Gpu, RenderError, Result},
    hero_pose, pair_offset, pair_pose,
    pass::attachment,
    redraw::Clock,
    Camera, FrameStats, Renderer, SceneRow, Submitted, Target, Timed, View, DEPTH_FORMAT,
    GROUND_REACH,
};

/// A point between species, by the core's blend.
mod blend;
/// A trunk carving from the page.
mod carving;
/// Studio's obstacles, cuts, their preview and the pointer's ray.
mod environment;
/// Browser multi-tree forest renderer (`WebForestRenderer`).
#[cfg(target_arch = "wasm32")]
mod forest;
/// A tree growing for the page, on the CPU (fn-270 R6, R7; fn-353).
mod growing;
/// Two trees on the one canvas, and the clock a page holds them at.
mod pair;
mod ready;
/// The timing protocol as a page runs it, kept beside this file rather than in
/// it so neither outgrows the project's line rule.
mod session;
/// Studio off-thread growth worker and synchronous wood-pick snapshot.
mod studio_worker;

#[cfg(target_arch = "wasm32")]
pub use forest::WebForestRenderer;

/// What the camera looks at before a tree has been submitted: a subject one
/// metre across at the origin. A room cannot be fitted to a point, and the
/// clay room the panel came from used the same floor for the same reason.
const EMPTY: Bounds = Bounds {
    min: Vec3::new(-0.5, 0.0, -0.5),
    max: Vec3::new(0.5, 1.0, 0.5),
};

/// Everything one canvas owns. Held behind a cell so an awaited timing session
/// can put it down between frames, and taken out on disposal so the device
/// goes with the page's own lifecycle rather than with the garbage collector.
struct Live {
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    /// The multisampled colour attachment the passes write, where the device
    /// multisamples at all; the canvas's own texture is what it resolves into.
    /// At one sample there is none and the canvas is drawn into directly.
    colour: Option<wgpu::TextureView>,
    depth: wgpu::TextureView,
    renderer: Renderer,
    /// The second tree, while a pair is on the canvas.
    peer: Option<pair::Peer>,
    /// Who moves the light's and the dew's time: the page's clock, or a
    /// caller that plays, holds and seeks it.
    clock: Clock,
    camera: Camera,
    stats: FrameStats,
    /// Whether the last frame's work is still on the device. The page asks
    /// for a frame every animation frame; a frame is drawn only once the
    /// last one's work is done, so a tree that takes longer than a frame to
    /// draw never queues work faster than the device does it, and a build's
    /// readbacks are not starved behind frames (fn-212 task 10, host
    /// decision 1).
    drawing: std::sync::Arc<std::sync::atomic::AtomicBool>,
    /// Whether the picture changed since the last frame drew it (fn-246):
    /// an unchanged picture is not drawn again.
    redraw: crate::redraw::Redraw,
    surfacing: [ready::Compilation; 3],
    /// Whether the most recent `frame()` call actually drew a whole frame into
    /// the swapchain, so synchronous canvas capture knows the buffer is fresh.
    last_frame_drew: bool,
    /// Whether the most recent `frame()` call waited for its programs.
    preparing: bool,
    wind_clock: crate::redraw::WindClock,
    /// Studio's scene as its editor last stated it, for the pointer to meet.
    preview: crate::environment::preview::Preview,
}

impl Live {
    async fn new(canvas: HtmlCanvasElement) -> Result<Self> {
        let (width, height) = (canvas.width().max(1), canvas.height().max(1));
        let gpu = Gpu::request(None).await?;
        let surface = gpu.create_surface(wgpu::SurfaceTarget::Canvas(canvas))?;
        let config = gpu.surface_config(&surface, width, height)?;
        surface.configure(&gpu.device, &config);
        let camera = hero_pose(EMPTY, aspect(&config), GROUND_REACH);
        let renderer = Renderer::new(gpu, canvas_format(&config));
        let (colour, depth) = attachments(&renderer, width, height);
        Ok(Self {
            surface,
            config,
            colour,
            depth,
            renderer,
            peer: None,
            clock: Clock::default(),
            camera,
            stats: FrameStats::default(),
            drawing: Default::default(),
            redraw: Default::default(),
            surfacing: Default::default(),
            last_frame_drew: false,
            preparing: false,
            wind_clock: Default::default(),
            preview: Default::default(),
        })
    }

    /// Steps every tree's wind to the page's `now_ms`.
    fn step_wind(&mut self, now_ms: f64) {
        let seconds = self.wind_clock.run(now_ms);
        for tree in self.trees() {
            tree.set_wind_time(seconds);
        }
    }

    fn resize(&mut self, width: u32, height: u32) {
        let limit = self.renderer.gpu().device.limits().max_texture_dimension_2d;
        let (width, height) = (width.clamp(1, limit), height.clamp(1, limit));
        if (width, height) == (self.config.width, self.config.height) {
            return;
        }
        (self.config.width, self.config.height) = (width, height);
        self.redraw.ask();
        // Between frames by construction: a surface texture is acquired,
        // drawn and presented inside `draw`, and never held across a call.
        self.surface
            .configure(&self.renderer.gpu().device, &self.config);
        (self.colour, self.depth) = attachments(&self.renderer, width, height);
    }

    /// Draws one frame onto the canvas at the pose the camera is at. A timed
    /// frame carries every pair the session resolves, so no query it reads is
    /// left unwritten.
    fn draw(&mut self, timed: Option<Timed<'_>>) -> Result<()> {
        let frame = self.texture()?;
        let canvas = canvas_view(&frame, self.renderer.colour_format());
        // The canvas takes one sample a pixel either way: it is what the
        // multisampled attachment resolves into, or, where there is none, the
        // attachment itself.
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
        // A pair is one frame all the same: one acquired texture, both trees
        // drawn into it by the draw the native still uses, presented once.
        self.stats = match (timed, &mut self.peer) {
            (Some(timed), _) => self.renderer.draw_timed(&self.camera, size, target, timed),
            (None, Some(peer)) => crate::pair::draw(
                &mut self.renderer,
                &mut peer.renderer,
                peer.offset,
                &self.camera,
                size,
                target,
            )?,
            (None, None) => self.renderer.draw(&self.camera, size, target),
        };
        self.renderer.gpu().queue.present(frame);
        Ok(())
    }

    /// The frame to draw into. A swap chain the page has outgrown is
    /// reconfigured once and asked again; a second refusal is the real one.
    fn texture(&mut self) -> Result<wgpu::SurfaceTexture> {
        use wgpu::CurrentSurfaceTexture as Acquired;
        match self.surface.get_current_texture() {
            Acquired::Outdated | Acquired::Lost => {
                self.surface
                    .configure(&self.renderer.gpu().device, &self.config);
                frame_of(self.surface.get_current_texture())
            }
            acquired => frame_of(acquired),
        }
    }
}

/// The acquired frame, or the condition that came instead of one. A suboptimal
/// frame is still a frame: the next resize reconfigures the surface anyway, and
/// a slightly stale picture beats a blank canvas and an alert.
fn frame_of(acquired: wgpu::CurrentSurfaceTexture) -> Result<wgpu::SurfaceTexture> {
    use wgpu::CurrentSurfaceTexture as Acquired;
    let refused = |detail: &str| RenderError::Surface(detail.into());
    match acquired {
        Acquired::Success(frame) | Acquired::Suboptimal(frame) => Ok(frame),
        Acquired::Timeout => Err(refused("the surface timed out")),
        Acquired::Occluded => Err(refused("the canvas is not visible")),
        Acquired::Outdated => Err(refused("the surface configuration is outdated")),
        Acquired::Lost => Err(refused("the surface was lost")),
        Acquired::Validation => Err(refused("the surface raised a validation error")),
    }
}

/// Compiles the wood's surfacing programs and waits for the browser to settle
/// them, so a renderer that exists can draw a tree's wood. The browser
/// compiles them in the background: a synchronous compile on the first build
/// held Chrome's GPU process until its watchdog ended it (fn-243). A program
/// the browser refuses, or the device lost meanwhile, is the error by name.
async fn compile_programs(gpu: &Gpu, sites: bool, burls: bool) -> Result<()> {
    let [validation, memory] = gpu.scopes();
    crate::curve::passes(gpu, sites, burls);
    // An active curve can start compilation while the page is accepting
    // other uploads. Only capture errors from these pipeline requests.
    let (memory, validation) = (memory.pop(), validation.pop());
    let ready = crate::programs::ready(gpu).await;
    let (memory, validation) = (memory.await, validation.await);
    let scoped = match memory.or(validation) {
        Some(error) => Err(RenderError::DeviceRefused {
            requirement: "the wood's programs".into(),
            detail: error.to_string(),
        }),
        None => Ok(()),
    };
    crate::programs::first_cause(gpu.lost(), ready, scoped)
}

fn canvas_view(frame: &wgpu::SurfaceTexture, format: wgpu::TextureFormat) -> wgpu::TextureView {
    frame.texture.create_view(&wgpu::TextureViewDescriptor {
        format: Some(format),
        ..Default::default()
    })
}

fn aspect(config: &wgpu::SurfaceConfiguration) -> f64 {
    f64::from(config.width) / f64::from(config.height)
}

/// What a canvas of this size is drawn through: the colour attachment where
/// the device multisamples, and the depth beside it, both at the renderer's own
/// sample count. The canvas texture is acquired per frame and so is not here.
fn attachments(
    renderer: &Renderer,
    width: u32,
    height: u32,
) -> (Option<wgpu::TextureView>, wgpu::TextureView) {
    let (gpu, samples) = (renderer.gpu(), renderer.samples());
    let view = |texture: wgpu::Texture| texture.create_view(&Default::default());
    let colour = (samples > 1).then(|| {
        view(attachment(
            gpu,
            "canvas colour",
            renderer.colour_format(),
            (width, height),
            samples,
        ))
    });
    let depth = view(attachment(
        gpu,
        "canvas depth",
        DEPTH_FORMAT,
        (width, height),
        samples,
    ));
    (colour, depth)
}

/// One canvas's renderer, as the page holds it. Every method that can fail
/// fails with the renderer's own message, so the panel's alert never has to
/// invent one.
#[wasm_bindgen]
pub struct WebRenderer {
    live: Rc<RefCell<Option<Live>>>,
}

#[wasm_bindgen]
impl WebRenderer {
    /// A renderer on this canvas, or a rejection naming the condition that
    /// stopped it: no WebGPU, a software-only adapter or a refused device.
    /// Its programs compile while the page goes on, and `frame` draws once the
    /// ones it needs are there or names the one the browser refused.
    pub fn create(canvas: HtmlCanvasElement) -> js_sys::Promise {
        future_to_promise(async move {
            let live = Live::new(canvas).await.map_err(js_error)?;
            Ok(JsValue::from(Self {
                live: Rc::new(RefCell::new(Some(live))),
            }))
        })
    }

    /// Generates the tree these parameters describe and uploads it whole,
    /// returning what went up. A set the generator refuses leaves the tree
    /// already on the canvas exactly where it was. One tree is what the
    /// canvas then holds: a pair's second tree is let go (`setPair`).
    #[wasm_bindgen(js_name = setTree)]
    pub fn set_tree(&self, family: &str) -> std::result::Result<String, JsError> {
        let family = growing::parsed(family)?;
        let mut live = self.borrow()?;
        let submitted = upload(&mut live.renderer, &family).map_err(js_error)?;
        live.release_peer();
        live.redraw.ask();
        Ok(submitted_json(&submitted))
    }

    #[wasm_bindgen(js_name = setLodFrozen)]
    pub fn set_lod_frozen(&self, frozen: bool) -> std::result::Result<(), JsError> {
        let mut live = self.borrow()?;
        if live.renderer.lod.frozen == frozen {
            return Ok(());
        }
        for tree in live.trees() {
            tree.set_lod_frozen(frozen);
        }
        live.redraw.ask();
        Ok(())
    }

    #[wasm_bindgen(js_name = setDiagnosticMode)]
    pub fn set_diagnostic_mode(&self, mode: &str) -> std::result::Result<(), JsError> {
        let mode = crate::DiagnosticMode::parse(mode)?;
        let mut live = self.borrow()?;
        if live.renderer.scene.diagnostic == mode {
            return Ok(());
        }
        for tree in live.trees() {
            tree.set_diagnostic_mode(mode);
        }
        live.redraw.ask();
        Ok(())
    }

    /// Selects what the next frame draws of the tree that is up.
    #[wasm_bindgen(js_name = setView)]
    pub fn set_view(&self, view: &str) -> std::result::Result<(), JsError> {
        let view = View::from_id(view).ok_or_else(|| {
            JsError::new(&format!(
                "unknown view \"{view}\"; one of {}",
                View::NAMES.join(", ")
            ))
        })?;
        let mut live = self.borrow()?;
        if view != View::Whole {
            live.single("that view")?;
        }
        live.renderer.set_view(view);
        live.redraw.ask();
        Ok(())
    }

    /// Whether the room draws its 1.75 m scale figure beside a single tree.
    /// While a pair is active, returns the single tree's saved figure state.
    pub fn figure(&self) -> std::result::Result<bool, JsError> {
        let live = self.borrow()?;
        Ok(match &live.peer {
            Some(peer) => peer.figure,
            None => live.renderer.figure(),
        })
    }

    /// Shows or hides the 1.75 m scale figure beside a single tree.
    /// While a pair is active, updates the saved single-tree preference without
    /// showing a figure beside the pair (which stays hidden until pair mode ends).
    #[wasm_bindgen(js_name = setFigure)]
    pub fn set_figure(&self, visible: bool) -> std::result::Result<(), JsError> {
        let mut live = self.borrow()?;
        if let Some(peer) = live.peer.as_mut() {
            peer.figure = visible;
            return Ok(());
        }
        if live.renderer.figure() == visible {
            return Ok(());
        }
        live.renderer.set_figure(visible);
        live.redraw.ask();
        Ok(())
    }

    /// The sun, sky and ground the next frame is drawn under, as the row's
    /// own JSON. The panel reads the default out of here rather than keeping a
    /// second copy of it.
    pub fn scene(&self) -> std::result::Result<String, JsError> {
        Ok(self.borrow()?.renderer.scene().to_json())
    }

    /// Stands the sun somewhere else and paints the sky and the ground with
    /// it. The text is one whole row: what it names it states, and what it
    /// leaves out takes the default rather than whatever was set before. A row
    /// the renderer will not have leaves the sky exactly where it was and
    /// arrives in JavaScript as the renderer's own words.
    #[wasm_bindgen(js_name = setScene)]
    pub fn set_scene(&self, scene: &str) -> std::result::Result<(), JsError> {
        let row = SceneRow::parse(scene).map_err(js_error)?;
        let mut live = self.borrow()?;
        // Two trees stand under one sky.
        for tree in live.trees() {
            tree.set_scene(row);
        }
        live.redraw.ask();
        Ok(())
    }

    #[wasm_bindgen(js_name = setWindField)]
    pub fn set_wind_field(&self, enabled: bool) -> std::result::Result<(), JsError> {
        let mut live = self.borrow()?;
        for tree in live.trees() {
            tree.set_wind_field(enabled);
        }
        live.redraw.ask();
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
    ) -> std::result::Result<(), JsError> {
        let mut live = self.borrow()?;
        live.single("a wind emitter")?;
        live.renderer.add_wind_emitter(x, z, radius, strength);
        live.redraw.ask();
        Ok(())
    }

    /// Replaces the spheres pressing on the tree, packed seven floats each
    /// (`cx, cy, cz, radius, px, py, pz`, push in units of 400 newtons).
    /// An invalid array is refused whole and the contacts held stay.
    #[wasm_bindgen(js_name = setContacts)]
    pub fn set_contacts(&self, packed: &[f32]) -> std::result::Result<(), JsError> {
        let contacts = unpack_contacts(packed).map_err(js_error)?;
        let mut live = self.borrow()?;
        live.single("a contact")?;
        live.renderer.set_contacts(&contacts);
        live.redraw.ask();
        Ok(())
    }

    /// Replaces the wireframe collision capsule overlay from packed
    /// `(ax, ay, az, bx, by, bz, radius)` floats and per-capsule curve run
    /// indices. Empty slices clear and release all overlay GPU resources.
    #[wasm_bindgen(js_name = setColliders)]
    pub fn set_colliders(
        &self,
        geometry: &[f32],
        runs: &[u32],
    ) -> std::result::Result<(), JsError> {
        let mut live = self.borrow()?;
        if geometry.is_empty() && runs.is_empty() {
            live.renderer.clear_colliders();
            live.redraw.ask();
            return Ok(());
        }
        live.single("colliders")?;
        live.renderer
            .set_colliders_packed(geometry, runs)
            .map_err(js_error)?;
        live.redraw.ask();
        Ok(())
    }

    /// Dormant/active resource and draw counts for the collider overlay.
    #[wasm_bindgen(js_name = colliderOverlayStats)]
    pub fn collider_overlay_stats(&self) -> std::result::Result<String, JsError> {
        let stats = self.borrow()?.renderer.collider_overlay_stats();
        Ok(json!({
            "active": stats.active,
            "allocated": stats.allocated,
            "count": stats.count,
            "allocations": stats.allocations,
            "draws": stats.draws,
        })
        .to_string())
    }

    /// Where the camera stands and what it looks at, as JSON, or `null` before
    /// a tree has been submitted. The pose is solved from the bounds alone, so
    /// a browser frame and a headless still of one tree are one picture. A
    /// pair is framed as one subject: both crowns, on a wide screen or a tall.
    #[wasm_bindgen(js_name = heroCamera)]
    pub fn hero_camera(&self) -> std::result::Result<String, JsError> {
        let mut live = self.borrow()?;
        let Some(bounds) = live.renderer.bounds() else {
            return Ok("null".into());
        };
        let aspect = aspect(&live.config);
        let beside = live
            .peer
            .as_ref()
            .and_then(|peer| Some((peer.renderer.bounds()?, peer.offset)));
        let camera = match beside {
            Some((second, offset)) => pair_pose(bounds, second, offset, aspect),
            None => hero_pose(bounds, aspect, GROUND_REACH),
        };
        live.camera = camera;
        live.redraw.ask();
        Ok(json!({
            "position": [camera.position.x, camera.position.y, camera.position.z],
            "target": [camera.target.x, camera.target.y, camera.target.z],
        })
        .to_string())
    }

    /// Stands the camera somewhere else, looking at the same kind of point.
    /// The near and far planes stay the pose's: they are solved from the
    /// subject, and orbiting does not change the subject.
    #[wasm_bindgen(js_name = setCamera)]
    pub fn set_camera(
        &self,
        x: f64,
        y: f64,
        z: f64,
        target_x: f64,
        target_y: f64,
        target_z: f64,
    ) -> std::result::Result<(), JsError> {
        let mut live = self.borrow()?;
        live.camera.position = Vec3::new(x, y, z);
        live.camera.target = Vec3::new(target_x, target_y, target_z);
        live.redraw.ask();
        Ok(())
    }

    /// Reconfigures the canvas for a new size, clamped to what the device can
    /// hold. A size that has not changed costs nothing.
    pub fn resize(&self, width: u32, height: u32) -> std::result::Result<(), JsError> {
        self.borrow()?.resize(width, height);
        Ok(())
    }

    /// Forces the next animation frame to draw even on a calm, unchanged
    /// canvas so a synchronous swapchain capture reads live pixels.
    #[wasm_bindgen(js_name = requestRedraw)]
    pub fn request_redraw(&self) -> std::result::Result<(), JsError> {
        self.borrow()?.redraw.ask();
        Ok(())
    }

    /// Whether the last `frame()` call drew a complete frame into the canvas
    /// swapchain (rather than skipping because the picture was settled or a
    /// prior submit was still in flight).
    #[wasm_bindgen(js_name = drewFrame)]
    pub fn drew_frame(&self) -> bool {
        self.live
            .borrow()
            .as_ref()
            .is_some_and(|live| live.last_frame_drew)
    }

    /// Whether the last `frame()` call still waited for the programs its
    /// picture is drawn through: the canvas shows the one before it.
    pub fn preparing(&self) -> bool {
        self.live
            .borrow()
            .as_ref()
            .is_some_and(|live| live.preparing)
    }

    /// Draws one frame, when the picture changed (or the last frame failed)
    /// and the last one's work is no longer on the device; otherwise nothing.
    /// Returns `true` when the page should schedule another animation frame
    /// (active wind or a pending/failed redraw still waiting on the GPU), and
    /// `false` once calm and settled so `requestAnimationFrame` goes idle.
    /// A lost device is named, never drawn on: the page stops its frame loop
    /// on the error and rebuilds on a fresh device only when asked (fn-235).
    pub fn frame(&self) -> std::result::Result<bool, JsError> {
        let mut live = self.borrow()?;
        let live = &mut *live;
        live.last_frame_drew = false;
        if let Some(lost) = live.renderer.gpu().lost() {
            return Err(js_error(lost));
        }
        // Every tree takes the frame's time before its programs are asked
        // for: dew falls, or not, by the instant. Light the page holds moves
        // when the page says so (`setTime`), which asks for its own frame;
        // only a clock that runs asks for one here.
        let light_active = live.clock.runs() && live.trees().any(|tree| tree.light_moves());
        if light_active {
            live.redraw.ask();
        }
        if let Some(seconds) = live.clock.seconds(light_active.then(page_ms)) {
            for tree in live.trees() {
                tree.set_time(seconds);
            }
        }
        // A refused program leaves it so: no picture is there.
        live.preparing = true;
        live.preparing = !live.programs_ready()?;
        if live.preparing {
            return Ok(true);
        }
        let order = std::sync::atomic::Ordering::Relaxed;
        let failed = live.trees().any(|tree| tree.frame_error().is_some());
        let in_flight = live.drawing.load(order);
        // A jump into the crown can exhaust the previous view's wood
        // capacity. Apply completed feedback even when the camera stopped.
        if !in_flight && live.trees().any(|tree| tree.wood.camera_grew()) {
            live.redraw.ask();
        }
        let tree = &live.renderer;
        let wind_active = tree.view() != View::Leaf
            && (tree.scene().wind_strength > 0.0
                || tree.wind_touched()
                || tree.shadow.grid.running(tree.scene(), tree.scene.wind_time));
        if wind_active {
            live.redraw.ask();
        } else if let Some(seconds) = live.wind_clock.stop() {
            for tree in live.trees() {
                tree.set_wind_time(seconds);
            }
            live.redraw.ask();
        }
        if !live.redraw.due(in_flight, failed) {
            return Ok(wind_active || live.redraw.pending() || failed || in_flight);
        }
        // Trees in motion are drawn where their last step left them and take
        // the next one once the device has the picture: a step before it holds
        // the device up, and a tree that nearly fills a frame then misses every
        // second one. A tree at rest or just set steps first, so its first
        // picture is its own.
        // Wind's clock is its own, and advances only when a frame is drawn.
        let wind = wind_active.then(page_ms);
        let running = live.trees().all(|tree| tree.wind_running());
        if let (false, Some(now)) = (running, wind) {
            live.step_wind(now);
        }
        live.draw(None).map_err(js_error)?;
        let whole = live.trees().all(|tree| tree.drew_whole());
        live.last_frame_drew = whole;
        live.redraw.submitted(whole);
        let drawing = live.drawing.clone();
        drawing.store(true, order);
        let queue = &live.renderer.gpu().queue;
        queue.on_submitted_work_done(move || drawing.store(false, order));
        if let (true, Some(now)) = (running, wind) {
            live.step_wind(now);
        }
        // Keep one follow-up tick armed while the submitted frame is in flight
        // so asynchronous GPU error scopes (gpu.watch) are observed and retried
        // before requestAnimationFrame goes idle.
        Ok(true)
    }

    /// What the last frame cost, as JSON. `triangles` leaves out the wood,
    /// which the device writes and `wood()` reads back (fn-208):
    /// `woodCounted` says so.
    pub fn stats(&self) -> std::result::Result<String, JsError> {
        let stats = self.borrow()?.stats;
        Ok(json!({
            "drawCalls": stats.draw_calls,
            "triangles": stats.triangles,
            "woodCounted": false,
            "instances": stats.instances,
        })
        .to_string())
    }

    /// What the last frame's wood was, for the camera and the sun's map,
    /// read back from the device and resolved as JSON: the scale its budget
    /// let it be drawn at, its overrun bits and its triangles. The frame's
    /// own `stats` count none of it, since the device writes it (fn-208).
    pub fn wood(&self) -> js_sys::Promise {
        let live = Rc::clone(&self.live);
        future_to_promise(async move {
            let reports = {
                let live = borrow(&live)?;
                live.single("the wood's report")?;
                live.renderer.curve_reports_async()
            };
            let view = |r: Option<crate::CurveReport>| {
                r.map(|r| {
                    json!({
                        "scale": r.scale,
                        "overrun": r.overrun,
                        "tubeTriangles": r.tube_triangles,
                        "ribbonTriangles": r.ribbon_triangles,
                    })
                })
            };
            let [camera, sun] = reports.await;
            Ok(JsValue::from(
                json!({ "camera": view(camera), "sun": view(sun) }).to_string(),
            ))
        })
    }

    /// Runs the whole timing protocol on what is up and resolves with the
    /// record, verdict included. An adapter that cannot be timed resolves with
    /// an unavailable record rather than rejecting: a missing measurement is a
    /// result the panel still has to show.
    pub fn timing(&self) -> js_sys::Promise {
        let live = Rc::clone(&self.live);
        future_to_promise(async move {
            session::measure(&live)
                .await
                .map(JsValue::from)
                .map_err(JsValue::from)
        })
    }

    /// Runs the same protocol while the camera makes one full turn about the
    /// pose it stands at, and resolves with the record: the GPU numbers when
    /// the adapter can be timed, and either way the frame-to-frame wall clock
    /// of ten seconds of turning, which is the frame rate a viewer would see.
    pub fn orbit(&self) -> js_sys::Promise {
        let live = Rc::clone(&self.live);
        future_to_promise(async move {
            session::orbit(&live)
                .await
                .map(JsValue::from)
                .map_err(JsValue::from)
        })
    }

    /// Drops the device and the canvas surface with it. Every later call says
    /// the renderer is disposed rather than reaching a device that is gone.
    pub fn dispose(&self) {
        self.live.borrow_mut().take();
    }
}

impl WebRenderer {
    fn borrow(&self) -> std::result::Result<std::cell::RefMut<'_, Live>, JsError> {
        borrow(&self.live)
    }
}

/// The live canvas, or the reason there is none. Kept out of the exported impl
/// so the timing session can reach it with a clone of the cell alone.
fn borrow(
    live: &Rc<RefCell<Option<Live>>>,
) -> std::result::Result<std::cell::RefMut<'_, Live>, JsError> {
    let cell = live
        .try_borrow_mut()
        .map_err(|_| JsError::new("the renderer is already drawing"))?;
    std::cell::RefMut::filter_map(cell, Option::as_mut)
        .map_err(|_| JsError::new("the renderer is disposed"))
}

/// Generates the tree `family` describes and uploads it whole onto
/// `renderer`. The material rides with the tree: the parameters state both,
/// and a tree drawn in the last tree's colours would be nobody's family. A
/// family the generator or the device refuses leaves the renderer's tree
/// exactly as it was.
fn upload(renderer: &mut Renderer, family: &telperion_core::Family) -> Result<Submitted> {
    let mesh = mesh::drawn(family)?;
    let submitted = renderer.submit(&mesh)?;
    renderer.set_family(family);
    Ok(submitted)
}

fn submitted_value(submitted: &Submitted) -> serde_json::Value {
    let (min, max) = (submitted.bounds.min, submitted.bounds.max);
    json!({
        "foliageInstances": submitted.foliage_instances,
        "floretInstances": submitted.floret_instances,
        "bounds": { "min": [min.x, min.y, min.z], "max": [max.x, max.y, max.z] },
    })
}

fn submitted_json(submitted: &Submitted) -> String {
    submitted_value(submitted).to_string()
}

/// Every renderer failure reaches JavaScript as its own `Display` text, which
/// is what the panel's alert shows the owner.
/// Contacts packed seven floats each (`Contact::unpack`), refused as the
/// renderer's own invalid input.
fn unpack_contacts(packed: &[f32]) -> Result<Vec<crate::Contact>> {
    crate::Contact::unpack(packed).map_err(|error| match error {
        telperion_core::Error::InvalidValue { field, value } => {
            RenderError::InvalidInput(format!("{field} = {value}"))
        }
        other => other.into(),
    })
}

/// The page's own monotonic clock, in milliseconds.
fn page_ms() -> f64 {
    web_sys::window()
        .and_then(|w| w.performance())
        .map_or_else(js_sys::Date::now, |p| p.now())
}

fn js_error(error: RenderError) -> JsError {
    JsError::new(&error.to_string())
}
