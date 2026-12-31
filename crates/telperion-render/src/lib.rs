//! One tree, one sun, one GPU. The renderer takes the core's mesh, the
//! material row that colours it and the scene row it stands under, and draws
//! it outdoors: sky, sun, one shadow map and the sky's baked light, as linear
//! radiance into a float picture that one post pass tones (`hdr`). The clay
//! room it used to be is one of the four views it offers, kept for judging
//! geometry with nothing over it. It knows nothing about which tree it is or
//! where the parameters came from.
mod buffer;
mod camera;
mod card;
#[doc(hidden)] // the ladder a flower is drawn by, for the tests that force a level
pub use card::carded;
mod carving;
pub use carving::{TrunkCarving, CARVING_SIDE, MAX_CARVINGS};
mod collider_overlay;
#[cfg(test)]
mod compile_size;
#[cfg(test)]
#[path = "../../telperion-core/tests/shoot_controls/mod.rs"]
mod controls;
mod curve;
mod device;
mod encoder;
#[cfg(any(test, target_arch = "wasm32"))]
mod environment;
mod foliage;
mod forest;
#[cfg(target_arch = "wasm32")]
mod guides;
mod inspect;
#[cfg(test)]
#[path = "../../telperion-core/tests/over_seeds/mod.rs"]
mod over_seeds;
pub use inspect::DiagnosticMode;
mod hdr;
#[cfg(not(target_arch = "wasm32"))]
mod headless;
mod ibl;
mod later;
mod light;
mod mass;
mod material_atlas;
mod offscreen;
mod pair;
mod pass;
mod programs;
mod reach;
#[cfg(any(test, target_arch = "wasm32"))]
mod redraw;
mod scene;
mod select;
#[cfg(test)]
mod shader_tests;
mod shaders;
mod shadow;
mod shot;
mod ssao;
#[cfg(not(target_arch = "wasm32"))]
mod structure;
#[cfg(any(test, target_arch = "wasm32"))]
mod studio_wire;
mod submit;
mod sun;
mod thorn;
mod timing;
#[cfg(test)]
mod tint_mix;
#[cfg(test)]
mod tint_mix_tests;
#[cfg(test)]
mod tint_rule_tests;
#[cfg(test)]
mod tint_rules;
#[cfg(test)]
mod trace;
mod view;
#[cfg(target_arch = "wasm32")]
mod web;
#[cfg(test)]
mod whole_tree;
mod wind;
mod wood;

pub use buffer::Region;
pub use camera::{
    hero_pose, orbit_pose, shot_pose, walk_pose, Camera, FIELD_OF_VIEW, FRAME_MARGIN,
};
pub use collider_overlay::{OverlayCapsule, OverlayStats};
pub use curve::{viewer as curve_viewer, CurveReport};
pub use device::{Gpu, RenderError, Result};
pub use encoder::{Encoder, Recorded};
pub use forest::{
    landscape, FellCut, FellSphere, FellState, FellingSummary, ForestMemory, ForestRenderer,
    ForestStats, ForestTier, GroundHeight, HeroMesh, NearWindSolvers, TerrainMesh, TierPolicy,
    TreeFell, TreePick, TreePlacement, UndergrowthData, UndergrowthInstance, DEFAULT_CUT_HEIGHT_M,
};
pub use offscreen::{Frame, STILL_FORMAT};
pub use pair::{pair_offset, pair_pose};
pub use scene::{
    figure_counts, figure_lit, figure_placement, figure_placement_from, figure_points,
    figure_reach, Placement, SceneRow, DEPTH_FORMAT, GROUND_REACH,
};
pub use select::{Level, MAX_LEVELS};
pub use shadow::{light as sun_light, Light as SunLight, RESOLUTION as SUN_RESOLUTION};
pub use shot::Shot;
pub use submit::{fits, Submitted};
pub use timing::{
    judge, Hardware, LevelCount, Report, Session, Verdict, CONDITIONING, CONTENTION_RATIO,
    MEASURED, WARMUP,
};
pub use view::View;
pub use wind::Contact;

#[cfg(target_arch = "wasm32")]
pub use web::{WebForestRenderer, WebRenderer};

#[cfg(not(target_arch = "wasm32"))]
pub use headless::{render, render_pair, write_png, Still};
#[cfg(not(target_arch = "wasm32"))]
pub use structure::{centroid, crop_mean, measure_frame, measure_png, Structure, CROP};
#[cfg(not(target_arch = "wasm32"))]
pub use timing::{orbit as measure_orbit, run as measure};

use pass::pass;
pub(crate) use pass::{depth_pipeline, pipeline, Surface};
pub use pass::{Target, MULTISAMPLE};
#[cfg(target_arch = "wasm32")]
use telperion_core::foliage::Develops;
use telperion_core::{material::MaterialParams, mesh::TreeMesh, surface::Bounds};

/// What one frame cost, in the terms a reader of a timing record needs.
/// `instances` counts the foliage placements drawn, which is the number the
/// view changes.
/// The wood's triangles are written by the device, so a frame's own count
/// leaves them out and a still (`render`) adds them from the readback.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FrameStats {
    pub draw_calls: u32,
    pub triangles: u32,
    pub instances: u32,
}

impl std::ops::Add for FrameStats {
    type Output = Self;

    /// A frame's cost is what each pass in it cost, so the passes add up.
    fn add(self, other: Self) -> Self {
        Self {
            draw_calls: self.draw_calls + other.draw_calls,
            triangles: self.triangles.saturating_add(other.triangles),
            instances: self.instances.saturating_add(other.instances),
        }
    }
}

/// The four timestamp pairs a timed frame writes: the primary vegetation span
/// (opening on the depth prepass on lit solo frames to span depth prepass,
/// half-res SSAO, room, vegetation shading, and HDR tone/composite inside the
/// existing 4-pair contract), the selection compute pass that decides what it
/// draws, the sun's own depth pass, and the compute pass that surfaces the
/// wood for the camera and the sun (fn-208). Every pair is written on every
/// timed frame, whatever the view is showing, so a session never resolves a
/// query no pass wrote.
pub struct Timed<'a> {
    pub vegetation: wgpu::RenderPassTimestampWrites<'a>,
    pub selection: wgpu::ComputePassTimestampWrites<'a>,
    pub shadow: wgpu::RenderPassTimestampWrites<'a>,
    pub surfacing: wgpu::ComputePassTimestampWrites<'a>,
}

/// A device with the room built on it, holding at most one tree.
pub struct Renderer {
    lod: crate::inspect::LodCamera,
    scene: scene::Scene,
    shadow: shadow::Shadow,
    atlas: material_atlas::MaterialAtlas,
    blade: material_atlas::Anatomy,
    wood: wood::Wood,
    foliage: foliage::Foliage,
    /// The flowers (fn-216): a second foliage drawn by the same shader under
    /// a colour block of their own; empty where the tree flowers nowhere.
    organ: foliage::Foliage,
    bloom: light::Bloom,
    /// Stateful physical wind solver and GPU limb pose buffer (dormant while calm).
    wind: wind::WindSolver,
    wind_gpu: wind::WindGpu,
    /// Lazy wireframe collision capsule overlay (dormant with zero GPU resources while off).
    colliders: collider_overlay::ColliderOverlay,
    /// What the sun's map and its wood were last drawn for (fn-246).
    sun: sun::Sun,
    /// Last `(camera, viewport, view)` that ran foliage/organ selection, so
    /// wind-only animation frames reuse the compacted level lists untouched.
    last_selection: Option<(Camera, (u32, u32), View)>,
    /// Whether the last frame drew all of the tree: false while the wood's
    /// programs compile and its surfacing waits.
    whole: bool,
    view: View,
    /// Whether the room draws the 1.75 m person for scale. On unless a still
    /// imitates a photograph.
    figure: bool,
    /// The person's triangles in the sun's map as it was last drawn.
    figure_casters: u32,
    bounds: Option<Bounds>,
    /// The tree's trunk points, `[x, y, z, radius]` (`carving::trunk_profile`).
    trunk: Vec<[f32; 4]>,
    /// The tolerance of each level of the crown's element, coarsest first, as
    /// the core built them. Kept here because a timing record names each
    /// level by the error it accepts, not by its position in the ladder.
    level_deviations: Vec<f64>,
    /// What this renderer's caller has to make its targets as: its colour
    /// format, at the frame's sample count. The lit pipelines draw into the
    /// float picture `hdr` owns, at the same count; an overlay draws over
    /// the toned frame, into the caller's own targets.
    surface: Surface,
    /// The float picture every lit pass draws into, and its way out.
    hdr: hdr::Hdr,
    /// Set when a frame met a device error (a target the device could not
    /// allocate while a build held its memory): the next frame makes its
    /// targets again rather than drawing from invalid ones (fn-212 task 10,
    /// host decision 2).
    frame_failed: std::sync::Arc<std::sync::Mutex<Option<String>>>,
    /// Studio's scene guides, while its editor has something to show.
    #[cfg(target_arch = "wasm32")]
    guides: Option<guides::Guides>,
    /// Declared last: what is above holds the device too, and the device's
    /// last hold is the one that closes it in turn (`device::Closing`).
    gpu: Gpu,
}

enum Layer<'a> {
    Solo,
    First(light::Emitter),
    Last(&'a Renderer, light::Emitter),
}

/// Which layer of the next frame a tree is, as its list of programs reads it.
#[cfg(any(test, target_arch = "wasm32"))]
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Place {
    Solo,
    First,
    Last,
}

impl Renderer {
    /// Freeze selection at the last drawn pose (or the first draw if new).
    /// Projection, lighting and animation keep following the live frame.
    pub fn set_lod_frozen(&mut self, frozen: bool) {
        if self.lod.frozen != frozen {
            self.lod.frozen = frozen;
            self.inspect_foliage();
        }
    }

    fn inspect_foliage(&mut self) {
        let enabled = self.lod.frozen || self.scene.diagnostic != DiagnosticMode::Off;
        self.foliage.inspect(&self.gpu, enabled);
        self.organ.inspect(&self.gpu, enabled);
        self.last_selection = None;
    }

    /// Change vegetation shading independently of the subject view.
    pub fn set_diagnostic_mode(&mut self, mode: DiagnosticMode) {
        if self.scene.diagnostic == mode {
            return;
        }
        if mode == DiagnosticMode::Off || self.scene.diagnostic == DiagnosticMode::Off {
            self.wood.swap_inspection(
                &self.gpu,
                self.scene.layout(),
                &self.shadow,
                self.wind_gpu.layout(),
                self.hdr.surface(),
                self.hdr.output(),
            );
        }
        self.scene.diagnostic = mode;
        self.inspect_foliage();
    }

    /// Builds the room on an existing device. The colour format is the target's:
    /// an offscreen texture natively, the configured surface in a browser.
    pub fn new(gpu: Gpu, colour_format: wgpu::TextureFormat) -> Self {
        Self::with_samples(gpu, colour_format, MULTISAMPLE)
    }

    /// The same renderer drawing at another multisample count, which is how a
    /// measurement compares counts (fn-208); one where the device does not
    /// offer it.
    /// The device error the last frame met, if it met one: the next frame
    /// makes its targets again.
    pub fn frame_error(&self) -> Option<String> {
        self.frame_failed.lock().ok()?.clone()
    }

    pub fn with_samples(gpu: Gpu, colour_format: wgpu::TextureFormat, samples: u32) -> Self {
        // Asked of the device once, here, because every pipeline below has to
        // be built at the count the frame will be drawn at, and the frame's
        // targets made at the same one.
        let hdr = hdr::Hdr::new(&gpu, hdr::output(&gpu, colour_format, samples));
        let (output, surface) = (hdr.output(), hdr.surface());
        let atlas = material_atlas::MaterialAtlas::new(&gpu);
        let shadow = shadow::Shadow::new(&gpu, &atlas);
        let scene = scene::Scene::new(&gpu, surface, output, &shadow);
        let wind_gpu = wind::WindGpu::new(&gpu);
        let wood = wood::Wood::new(
            &gpu,
            scene.layout(),
            &shadow,
            wind_gpu.layout(),
            surface,
            output,
        );
        let foliage_pipelines = foliage::FoliagePipelines::new(
            &gpu,
            scene.layout(),
            &shadow,
            wind_gpu.layout(),
            surface,
            output,
        );
        let foliage = foliage::Foliage::with_pipelines(&gpu, &foliage_pipelines, false);
        let organ = foliage::Foliage::with_pipelines(&gpu, &foliage_pipelines, true);
        Self {
            lod: Default::default(),
            gpu,
            scene,
            shadow,
            atlas,
            blade: Default::default(),
            wood,
            foliage,
            organ,
            bloom: Default::default(),
            wind: wind::WindSolver::waking(),
            wind_gpu,
            colliders: collider_overlay::ColliderOverlay::default(),
            sun: sun::Sun::default(),
            last_selection: None,
            whole: false,
            view: View::default(),
            frame_failed: Default::default(),
            figure: true,
            figure_casters: 0,
            bounds: None,
            trunk: Vec::new(),
            level_deviations: Vec::new(),
            surface: output,
            hdr,
            #[cfg(target_arch = "wasm32")]
            guides: None,
        }
    }

    pub fn gpu(&self) -> &Gpu {
        &self.gpu
    }

    pub fn colour_format(&self) -> wgpu::TextureFormat {
        self.surface.format
    }

    /// How many samples a pixel of this renderer's frames carries: the
    /// multisample count on a device that offers it, and one where it does not.
    /// A caller makes its targets at this count, and a record says which it
    /// was measured at.
    pub fn samples(&self) -> u32 {
        self.surface.samples
    }

    /// Uploads one tree in place from the core's arrays and stands the scale
    /// figure beside it. A tree the device cannot hold is refused whole,
    /// before anything of it goes up.
    pub fn submit(&mut self, mesh: &TreeMesh) -> Result<Submitted> {
        self.submit_at(mesh, Level::default())
    }

    /// The same upload with the crown held at one level, which is how a
    /// measurement asks what the leaves cost. The level travels with the tree
    /// rather than sitting on the renderer, so no later frame inherits it.
    pub fn submit_at(&mut self, mesh: &TreeMesh, level: Level) -> Result<Submitted> {
        let blade = material_atlas::anatomy(&mesh.foliage.element)?;
        self.submit_inner(mesh, level, blade, None, None, None, None)
    }

    /// Uploads a pre-packed Studio worker packet, skipping main-thread mass
    /// grid construction and (when supplied) spatial leaf-to-limb resolution.
    #[cfg(target_arch = "wasm32")]
    pub(crate) fn submit_studio(
        &mut self,
        packet: &studio_wire::StudioPacket,
    ) -> Result<Submitted> {
        self.submit_inner(
            &packet.mesh,
            Level::default(),
            packet.blade,
            packet.foliage_masses.as_deref(),
            packet.organ_masses.as_deref(),
            packet.foliage_limbs.as_deref(),
            packet.organ_limbs.as_deref(),
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn submit_inner(
        &mut self,
        mesh: &TreeMesh,
        level: Level,
        blade: material_atlas::Anatomy,
        foliage_masses: Option<&[f32]>,
        organ_masses: Option<&[f32]>,
        foliage_limbs: Option<&[u32]>,
        organ_limbs: Option<&[u32]>,
    ) -> Result<Submitted> {
        fits(&self.gpu.device.limits(), mesh)?;
        let organ = thorn::borne(mesh);
        let organ = organ.as_deref();
        let lazy_foliage = foliage_limbs.is_none().then_some(&mesh.foliage.instances);
        let lazy_organ = organ_limbs
            .is_none()
            .then(|| organ.map(|o| &o.instances))
            .flatten();
        if foliage_limbs.is_some() || organ_limbs.is_some() {
            let mut next_wind = wind::WindSolver::waking();
            next_wind.set_tree(
                &mesh.curve,
                mesh.motion,
                mesh.bounds,
                lazy_foliage,
                lazy_organ,
            );
            let limb_cap = next_wind.branch_count().max(1) as u32;
            for limbs in [foliage_limbs, organ_limbs].into_iter().flatten() {
                if limbs.iter().any(|&id| id >= limb_cap) {
                    return Err(RenderError::InvalidInput(
                        "studio packet limb index out of range".into(),
                    ));
                }
            }
            self.wind = next_wind;
        } else {
            self.wind.set_tree(
                &mesh.curve,
                mesh.motion,
                mesh.bounds,
                lazy_foliage,
                lazy_organ,
            );
            self.wind.stand_on(thorn::runs(mesh));
        }
        self.sun.forget();
        self.last_selection = None;
        self.colliders.clear();
        self.wood
            .submit(&self.gpu, &mesh.curve, self.wind.run_to_branch());
        self.wind_gpu.upload(&self.gpu, &mut self.wind);
        let crown = self.foliage.submit_with_prepared(
            &self.gpu,
            &mesh.foliage,
            level,
            foliage_masses,
            foliage_limbs,
        );
        self.foliage
            .set_form_variation(self.scene.material.leaf_form_variation as f32);
        self.submit_organ_with_prepared(organ, level, organ_masses, organ_limbs);
        let sun = self.scene.row().sun_azimuth;
        self.scene
            .place_figure(&self.gpu, scene::figure_placement(mesh.bounds, sun).0);
        self.scene.set_crown(crown);
        self.scene.set_stood_crown(mesh.curve.stood_crown);
        let volumetric_sky = !mesh.foliage.instances.sky_visibility.is_empty()
            || mesh.curve.points.iter().any(|p| p.sky_visibility < 0.999);
        self.scene.set_volumetric_sky(volumetric_sky);
        self.scene
            .set_leaf_reference(mesh.foliage.instances.reference);
        self.scene.set_leaf(&mesh.foliage);
        self.blade = blade;
        self.atlas.hero(&self.gpu, &self.scene.material, self.blade);
        self.scene.set_foliage_prefix(1.0);
        self.scene.set_organ_prefix(1.0);
        self.scene.set_motion(mesh.motion);
        self.bounds = Some(mesh.bounds);
        self.trunk = carving::trunk_profile(&mesh.curve);
        let trunk = self.trunk_line();
        self.atlas.carvings.recentre(&self.gpu, 0, &trunk);
        self.level_deviations = mesh
            .foliage
            .element
            .levels
            .iter()
            .map(|level| level.deviation)
            .collect();
        Ok(Submitted {
            foliage_instances: mesh.foliage_instances(),
            floret_instances: mesh.organ.as_ref().map_or(0, |o| o.instances.len()),
            bounds: mesh.bounds,
            height: mesh.height(),
        })
    }

    /// Uploads the flowers, or lets the last tree's go where there are
    /// none, so no later tree inherits or is charged for them.
    fn submit_organ_with_prepared(
        &mut self,
        organ: Option<&telperion_core::mesh::Foliage>,
        level: Level,
        masses: Option<&[f32]>,
        limbs: Option<&[u32]>,
    ) {
        self.bloom.count = organ.map_or(0, |o| o.instances.len() as u32);
        self.bloom.bounds = match organ {
            Some(o) => self
                .organ
                .submit_with_prepared(&self.gpu, o, level, masses, limbs),
            None => {
                self.organ.release();
                None
            }
        };
        self.scene
            .set_organ(organ.map(|o| (o.instances.reference, &o.element, self.organ.developing())));
    }

    /// Surfaces the wood as if every frame were `viewport` in size, so
    /// frames of different sizes draw the same triangles; `None` ends it. A
    /// measurement's override (fn-208, host decision 22), not a production
    /// path: a test of shading under a box reduction holds the geometry.
    pub fn pin_curve_viewport(&mut self, viewport: Option<(u32, u32)>) {
        self.wood.pin_viewport(viewport);
    }

    /// What the last frame's passes wrote for the sun's map, read back.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn curve_sun_report(&self) -> Option<CurveReport> {
        let sun = self.wood.curve().and_then(|c| c.sun.as_ref());
        sun.map(|t| t.report(&self.gpu))
    }

    /// What the last frame's passes wrote for the camera, read back.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn curve_report(&self) -> Option<CurveReport> {
        self.wood
            .curve()
            .and_then(|c| c.camera.as_ref())
            .map(|t| t.report(&self.gpu))
    }

    /// The last frame's surfaced wood for the camera: nine floats a vertex
    /// (position, normal, along, angle, radius), tube and ribbon
    /// indices. What a test holds against the CPU reference.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn curve_mesh(&self) -> Option<(Vec<f32>, Vec<u32>, Vec<u32>)> {
        self.wood
            .curve()
            .and_then(|c| c.camera.as_ref())
            .map(|t| t.mesh(&self.gpu))
    }

    /// Bytes the curve's wood holds on the device: its points, clusters and
    /// both views' budgets.
    pub fn curve_bytes(&self) -> Option<u64> {
        self.wood.curve().map(|c| c.bytes())
    }

    pub fn set_view(&mut self, view: View) {
        self.view = view;
    }

    /// Overrides the foliage prefix share (`Some(s)` clamped to `[1e-4, 1.0]`),
    /// or restores automatic lossless distance prefix (`None`, non-finite, or
    /// `<= 0.0`). Invalidates cached selection and forces a shadow redraw.
    pub fn set_foliage_prefix(&mut self, share: Option<f32>) {
        self.foliage.set_prefix(share);
        self.last_selection = None;
        self.sun.forget();
    }

    /// Realized foliage prefix share from the last selection dispatch (`(0, 1]`).
    pub fn foliage_prefix_share(&self) -> f32 {
        self.foliage.prefix_share()
    }

    /// Active foliage placement count evaluated by the last selection dispatch.
    pub fn foliage_active_instances(&self) -> u32 {
        self.foliage.active_instances()
    }

    /// The organ mask (fn-217 M0), an instrument for measuring coverage:
    /// in the clay view the flowers draw white and every other surface and
    /// the room black, unlit, so a still's resolved mean is the share of the
    /// frame the florets cover as the frame draws them. In every other view
    /// leaves and flowers alike draw one flat grey where they would be lit,
    /// deformed and cut as they are there. Off by default.
    pub fn set_organ_mask(&mut self, on: bool) {
        self.scene.set_mask(on);
    }

    pub fn view(&self) -> View {
        self.view
    }

    /// Whether the room currently draws its 1.75 m scale figure.
    pub fn figure(&self) -> bool {
        self.figure
    }

    /// Whether the room keeps its 1.75 m person for scale. A still that imitates a
    /// photograph leaves it out; every other frame keeps it, so no pin moves.
    pub fn set_figure(&mut self, figure: bool) {
        self.figure = figure;
    }

    /// Stands the person where `placement` says, until the next submit, or a
    /// sun moved round, stands it beside its own tree again
    /// (`figure_placement`). A film states one
    /// placement for every render of a frame (fn-310 D5); the sun's map is
    /// drawn again when the person moved.
    pub fn place_figure(&mut self, placement: Placement) {
        if self.scene.placement() != placement {
            self.sun.forget();
            self.last_selection = None;
            self.scene.place_figure(&self.gpu, placement);
        }
    }

    /// Where the person stands now.
    pub fn placement(&self) -> Placement {
        self.scene.placement()
    }

    /// Live atlas texels, including every mip of both surface pairs.
    pub fn material_atlas_bytes(&self) -> u64 {
        self.atlas.bytes()
    }

    /// What the tree that is up is made of, as the family stated it. It is set
    /// beside the tree rather than carried by the mesh: a mesh is geometry,
    /// and no vertex of it changes when the bark does.
    pub fn set_material(&mut self, material: MaterialParams) {
        self.wood.set_material(&self.gpu, &material);
        self.atlas.hero(&self.gpu, &material, self.blade);
        let old = &self.scene.material;
        if old.leaf_form_variation != material.leaf_form_variation
            || old.thickness != material.thickness
        {
            self.sun.forget();
        }
        if (old.leaf_form_variation > 0.0) != (material.leaf_form_variation > 0.0) {
            self.last_selection = None;
        }
        self.foliage
            .set_form_variation(material.leaf_form_variation as f32);
        self.scene.set_material(material);
    }

    /// Override the material phase for playback. Negative values are spring
    /// flush, positive values autumn, and zero denotes mature green foliage.
    pub fn set_colouring(&mut self, colouring: f64) {
        let prev = self.scene.phase;
        self.scene.set_colouring(colouring);
        if self.scene.phase != prev {
            self.sun.forget();
        }
    }

    pub fn set_family(&mut self, family: &telperion_core::Family) {
        let next_phase = family.leaf_phase(family.age);
        let next_pose = scene::leaf_pose_of(family);
        if self.scene.phase != next_phase || self.scene.leaf_pose != next_pose {
            self.sun.forget();
        }
        self.scene.phase = next_phase;
        self.scene.leaf_pose = next_pose;
        self.scene.bark_seed = family.skeleton.seed;
        self.set_material(family.drawn_material());
        self.bloom.rows = family.supernatural.applied().light;
        self.scene.set_reflection(family.supernatural.reflection());
        // The flowers' stalks (fn-253): the rachis and its droop, the
        // pedicel's half width and its length.
        let p = &family.applied().bloom;
        let stalk = [p.axis(), p.droop, 0.5 * p.pedicel_width, p.pedicel].map(|v| v as f32);
        self.scene.set_stalk(stalk, p.fruit_load());
        self.organ.set_stalk(stalk[0], stalk[3], stalk[1]);
        self.last_selection = None;
    }

    /// Puts the sun somewhere else and paints the sky and the ground with it.
    /// A scene is not a property of a tree, so it outlives every submission
    /// and no blend between two families touches it. A sun moved round
    /// stands the person on its side of the tree that is up (fn-310 D7).
    pub fn set_scene(&mut self, row: SceneRow) {
        let moved = row.sun_azimuth != self.scene.row().sun_azimuth;
        self.scene.set_row(row);
        if self.scene.row().wind_strength <= 0.0 && self.wind.calm() {
            self.wind_gpu.upload(&self.gpu, &mut self.wind);
        }
        if let (true, Some(bounds)) = (moved, self.bounds) {
            self.place_figure(scene::figure_placement(bounds, row.sun_azimuth).0);
        }
    }

    /// Wood triangles the last frame drew into the sun's map, outside the
    /// frame statistics: the curve's sun view, read back from the device, so
    /// a record reads it and a frame never does.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn caster_triangles(&self) -> u32 {
        let sun = self.wood.curve().and_then(|c| c.sun.as_ref());
        match (self.view, sun) {
            (View::Leaf, _) | (_, None) => 0,
            (_, Some(t)) => {
                let r = t.report(&self.gpu);
                r.tube_triangles + r.ribbon_triangles
            }
        }
    }

    /// What the last frame's passes wrote for the camera and for the sun's
    /// map, awaited rather than polled: the browser's readback, which holds
    /// no borrow of the renderer across the wait. `None` where no wood is up.
    #[cfg(target_arch = "wasm32")]
    pub fn curve_reports_async(
        &self,
    ) -> impl std::future::Future<Output = [Option<CurveReport>; 2]> + 'static {
        let curve = self.wood.curve();
        let pending = [
            curve
                .and_then(|c| c.camera.as_ref())
                .map(|t| t.report_async(&self.gpu)),
            curve
                .and_then(|c| c.sun.as_ref())
                .map(|t| t.report_async(&self.gpu)),
        ];
        async move {
            let [camera, sun] = pending;
            let camera = match camera {
                Some(p) => p.await,
                None => None,
            };
            let sun = match sun {
                Some(p) => p.await,
                None => None,
            };
            [camera, sun]
        }
    }

    /// Whether the last frame drew all of what is up, rather than the tree
    /// without its wood while the wood's programs compile.
    pub fn drew_whole(&self) -> bool {
        self.whole
    }

    /// Whether the last frame reused the sun's map and its wood rather than
    /// drawing them: nothing the sun sees had changed since they were drawn.
    pub fn shadow_cached(&self) -> bool {
        self.sun.reused
    }

    /// The person's triangles in the sun's map as the last frame left it:
    /// all of them while the room draws the person, none without it.
    pub fn figure_casters(&self) -> u32 {
        self.figure_casters
    }

    /// Placements submitted to the sun's pass, outside the frame statistics.
    pub fn caster_instances(&self) -> u32 {
        if self.view.selects() {
            self.foliage
                .caster_instances(self.scene.row().caster_stride as u32)
                .saturating_add(self.organ.fruit_caster_instances())
        } else {
            0
        }
    }

    /// The sun, sky and ground the next frame is drawn under.
    pub fn scene(&self) -> &SceneRow {
        self.scene.row()
    }

    /// Replaces the spheres pressing on the tree, in its own space. They move
    /// the limbs as the wind clock advances (`set_wind_time`), in calm too.
    pub fn set_contacts(&mut self, contacts: &[Contact]) {
        self.wind.set_contacts(contacts);
    }

    /// Replaces the wireframe collision capsule overlay from packed
    /// `(ax, ay, az, bx, by, bz, radius)` floats and per-capsule curve run
    /// indices. An empty slice clears and releases all overlay GPU resources.
    pub fn set_colliders_packed(&mut self, geometry: &[f32], runs: &[u32]) -> Result<()> {
        if runs.is_empty() && geometry.is_empty() {
            self.colliders.clear();
            return Ok(());
        }
        let instances =
            collider_overlay::unpack_capsules(geometry, runs, self.wind.run_to_branch())?;
        self.colliders.set(
            &self.gpu,
            self.surface,
            self.scene.layout(),
            self.wind_gpu.layout(),
            &instances,
        );
        Ok(())
    }

    /// Removes the collider overlay and releases its GPU resources.
    pub fn clear_colliders(&mut self) {
        self.colliders.clear();
    }

    /// Dormant/active resource and draw counts for the collider overlay.
    pub fn collider_overlay_stats(&self) -> OverlayStats {
        self.colliders.stats()
    }

    /// Whether contacts hold the tree or the motion they left is settling,
    /// so the wind clock must keep advancing.
    pub fn wind_touched(&self) -> bool {
        self.wind.touched()
    }

    /// Whether the limbs on the device are where a step of this tree's wind
    /// or contacts left them. Not on a tree just submitted, nor at rest.
    #[cfg(target_arch = "wasm32")]
    pub(crate) fn wind_running(&self) -> bool {
        self.wind.running()
    }

    /// Toggle spatial gusts independently of the baseline mechanical wind.
    pub fn set_wind_field(&mut self, enabled: bool) {
        self.shadow.grid.enable(enabled);
        self.sun.forget();
    }

    /// Start a three-second downwind pulse at world XZ in metres.
    pub fn add_wind_emitter(&mut self, x: f32, z: f32, radius: f32, strength: f32) {
        self.shadow
            .grid
            .pulse(x, z, radius, strength, self.scene.wind_time);
        self.sun.forget();
    }

    /// Advances the consumer-driven wind clock (seconds) and integrates the
    /// hierarchical spring-damper limb solver. Dormant while `wind_strength == 0.0`
    /// and no contact holds the tree.
    pub fn set_wind_time(&mut self, seconds: f32) {
        self.scene.set_wind_time(seconds);
        let (strength, dir_rad, gust) = {
            let row = self.scene.row();
            (
                row.wind_strength as f32,
                row.wind_direction.to_radians() as f32,
                row.wind_gust as f32,
            )
        };
        if (strength > 0.0 || self.wind.touched()) && self.view != View::Leaf {
            self.ensure_wind_maps();
            self.wind.advance(seconds, strength, dir_rad, gust);
            self.wind_gpu.upload(&self.gpu, &mut self.wind);
        } else if self.wind.reset() {
            self.wind_gpu.upload(&self.gpu, &mut self.wind);
        }
    }

    fn ensure_wind_maps(&mut self) {
        let (foliage_map, organ_map) = self.wind.take_lazy_maps();
        if let Some(limbs) = foliage_map {
            self.foliage.set_limbs(&self.gpu, &limbs);
        }
        if let Some(limbs) = organ_map {
            self.organ.set_limbs(&self.gpu, &limbs);
        }
    }

    /// The bounds of what the current view draws, which is what a caller frames
    /// the camera on. The leaf view frames the element, not the tree.
    pub fn bounds(&self) -> Option<Bounds> {
        match self.view {
            View::Leaf => self.foliage.bounds(),
            _ => self.bounds,
        }
    }

    /// The live foliage instance range.
    pub fn foliage_region(&self) -> Option<Region> {
        self.foliage.region()
    }

    /// What the last frame's selection counted: one entry per level, coarsest
    /// first, and last the leaves no level drew because the frame did not
    /// show them. Reading it stalls on the device, so it belongs to a check or
    /// a record and never to a frame.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn level_counts(&self) -> Option<Vec<u32>> {
        self.foliage.counted(&self.gpu)
    }

    /// What each level of the submitted crown accepts as error, in metres,
    /// coarsest first. One shorter than `level_counts`, which ends with the
    /// bucket of leaves no level drew and so has no tolerance of its own.
    pub fn level_deviations(&self) -> &[f64] {
        &self.level_deviations
    }

    /// The sun's depth map as the last frame left it, a depth per texel, row by
    /// row: one where nothing stood between that texel and the sun. Reading it
    /// waits on the device and brings a whole map back, so it belongs to a
    /// check or a record and never to a frame.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn shadow_depths(&self) -> Option<Vec<f32>> {
        self.shadow.depths(&self.gpu)
    }

    /// Draws one frame into the given targets, at the size in pixels they were
    /// made at: the crown's levels are chosen first,
    /// then the sun's depth map, then the room, then the vegetation in a pass
    /// of its own.
    pub fn draw(
        &mut self,
        camera: &Camera,
        viewport: (u32, u32),
        target: Target<'_>,
    ) -> FrameStats {
        self.draw_with(camera, viewport, target, None, Layer::Solo, false)
    }

    fn has_overlay(&self) -> bool {
        #[cfg(target_arch = "wasm32")]
        if self.guides.is_some() {
            return true;
        }
        self.colliders.stats().active
    }

    /// The programs the next frame draws this tree through, and the room
    /// where this tree brings it. One it leaves out is made while it draws.
    #[cfg(any(test, target_arch = "wasm32"))]
    pub(crate) fn needs(&self, place: Place, canvas: bool) -> later::Needs<'_> {
        let mut needs = later::Needs::new();
        let figure = self.figure && self.view != View::Leaf;
        needs.extend(self.atlas.programs());
        self.scene.needs(self.view, figure, place, &mut needs);
        if place == Place::First || (place == Place::Solo && self.view != View::Clay) {
            // A close look at one leaf has no air before it.
            let fog = match self.view {
                View::Leaf => 0.0,
                _ => self.scene.row().volumetric_fog,
            };
            let overlay = place == Place::Solo && self.view != View::Leaf && self.has_overlay();
            needs.extend(self.hdr.programs(fog, !canvas || overlay));
        }
        if self.view != View::Leaf
            && self
                .shadow
                .grid
                .running(self.scene.row(), self.scene.wind_time)
        {
            needs.push(&self.shadow.grid.pipeline);
        }
        let dew = self.view == View::Whole && self.bloom.frame(Default::default()).dew[3] > 0.0;
        self.wood.needs(self.view, &mut needs);
        self.foliage.needs(self.view, false, &mut needs);
        if self.view != View::Leaf {
            self.organ.needs(self.view, dew, &mut needs);
        }
        needs
    }

    /// The programs `family`'s tree, still growing, will be drawn through.
    #[cfg(target_arch = "wasm32")]
    pub(crate) fn expected(&self, family: &telperion_core::Family) -> later::Needs<'_> {
        let mut needs = later::Needs::new();
        needs.extend(self.atlas.programs());
        self.wood.expected(&family.drawn_material(), &mut needs);
        self.foliage.expected(&self.gpu, Develops::Not, &mut needs);
        if let Some(develops) = family.applied().bloom.flowers() {
            self.organ.expected(&self.gpu, develops, &mut needs);
        }
        needs
    }

    /// The same frame with a pair around each of the passes the tree costs:
    /// selection, sun shadow, camera surfacing, and the vegetation span (which
    /// opens on the depth prepass on lit solo frames — covering depth prepass,
    /// half-res SSAO, room, vegetation shading, and HDR glow/tone composite —
    /// so every look-dev pass is measured inside the timed frame budget).
    pub fn draw_timed(
        &mut self,
        camera: &Camera,
        viewport: (u32, u32),
        target: Target<'_>,
        timed: Timed<'_>,
    ) -> FrameStats {
        self.draw_with(camera, viewport, target, Some(timed), Layer::Solo, false)
    }

    /// The statistics are the picture's: the room and the vegetation. The
    /// sun's pass draws no pixels anybody looks at, and its cost is the third
    /// pair of a timing record rather than a line in the frame's own count.
    fn draw_with(
        &mut self,
        camera: &Camera,
        viewport: (u32, u32),
        target: Target<'_>,
        timed: Option<Timed<'_>>,
        layer: Layer<'_>,
        canvas: bool,
    ) -> FrameStats {
        // A frame's errors are its own: its scopes keep them out of a build
        // awaiting its readbacks meanwhile, and a frame that failed has its
        // targets made again by the next.
        if self.frame_error().is_some() {
            *self.frame_failed.lock().unwrap_or_else(|e| e.into_inner()) = None;
            self.wood.forget_targets();
            self.sun.forget();
            self.hdr.forget();
            self.scene.forget_ssao(&self.gpu);
            self.last_selection = None;
        }
        self.scene.lighting = if self.view == View::Whole {
            let mut frame = self.bloom.frame(Default::default());
            if let Layer::First(peer) | Layer::Last(_, peer) = layer {
                frame.sources[1] = peer;
            }
            frame
        } else {
            Default::default()
        };
        if self.scene.lighting.dew[3] > 0.0 && !self.organ.supports_dew() {
            *self.frame_failed.lock().unwrap_or_else(|e| e.into_inner()) = Some(format!(
                "falling dew requires additive blending, unavailable on {:?}",
                self.hdr.surface().format
            ));
            return FrameStats::default();
        }
        let scopes = self.gpu.scopes();
        self.atlas.bake(&self.gpu);
        let direct_clay = self.view == View::Clay && matches!(layer, Layer::Solo);
        // The clay room draws straight into the caller's target (no float
        // roundtrip); every lit frame leaves
        // through the float picture and tone curve. The second of a pair draws
        // into the first's picture, which the first stood up.
        if !direct_clay && !matches!(layer, Layer::Last(..)) {
            let grade = hdr::Grade {
                exact: false,
                cinema: false,
            };
            self.hdr.ready(&self.gpu, viewport, grade);
            if self.view != View::Leaf && matches!(layer, Layer::Solo) {
                let (depth, depth_gen) = self.hdr.depth_source();
                self.scene.ready_ssao(&self.gpu, viewport, depth, depth_gen);
            }
        }
        // The person casts wherever the room draws it, so the sun's map
        // holds it and the shadow it throws beside the tree's (fn-310).
        let figure = self.figure && self.view != View::Leaf;
        let mut casters: Vec<Bounds> = self.bounds().into_iter().collect();
        if figure {
            casters.push(self.scene.figure_bounds());
        }
        let light = shadow::light(self.scene.row(), &casters);
        let stride = self.scene.row().caster_stride as u32;
        if self.scene.row().wind_strength > 0.0 && self.view != View::Leaf {
            self.ensure_wind_maps();
        }
        let wind = self.scene.wind_uniforms(self.view);
        let untimed = timed.is_none();
        let (vegetation_writes, selection_writes, shadow_writes, surfacing_writes) = match timed {
            Some(timed) => (
                Some(timed.vegetation),
                Some(timed.selection),
                Some(timed.shadow),
                Some(timed.surfacing),
            ),
            None => (None, None, None, None),
        };
        let mut encoder = self.gpu.encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("frame"),
        });
        let grid_changed = if self.view == View::Leaf {
            self.shadow.grid.sleep(&self.gpu)
        } else {
            self.shadow.grid.record(
                &self.gpu,
                &mut encoder,
                self.scene.row(),
                self.scene.wind_time,
                self.bounds,
            )
        };
        if grid_changed && self.scene.row().wind_strength == 0. {
            self.sun.forget();
        }
        let (lod, size) = self.lod.frame(camera, viewport);
        let sel_key = (lod, size, self.view);
        if !untimed || self.last_selection != Some(sel_key) {
            self.foliage.dispatch(
                &self.gpu,
                &mut encoder,
                &lod,
                size,
                self.view,
                selection_writes,
            );
            self.organ
                .dispatch(&self.gpu, &mut encoder, &lod, size, self.view, None);
            if self.view.selects() {
                self.last_selection = Some(sel_key);
            }
        }
        self.scene.set_foliage_prefix(self.foliage.prefix_share());
        self.scene.set_organ_prefix(self.organ.prefix_share());
        self.scene.contact_posed = self.wind.contact_moved();
        self.scene.twig_slots = wind::TwigSlots::of(&self.wind);
        self.scene
            .set_frame(&self.gpu, camera, viewport, &light, self.view);
        let (shadow_active, shadow_prefix) = self.foliage.shadow_prefix();
        let effective_stride = self.foliage.effective_caster_stride(stride);
        let casting = shadow_prefix.clamp(select::prefix::MIN_PREFIX_SHARE, 1.0);
        let enlarged = telperion_core::foliage::enlarged(
            casting / effective_stride as f32,
            self.scene.leaf_overlap(),
        );
        self.shadow.set_light(
            &self.gpu,
            &light,
            effective_stride,
            enlarged,
            self.foliage.caster_shape,
            self.scene.leaf_reference(),
            wind,
            self.scene.contact_posed,
            &self.scene.twig_slots,
            [
                self.scene.material.thickness as f32,
                if self.view == View::Clay {
                    -1.
                } else {
                    self.scene.material.leaf_form_variation as f32
                },
            ],
            [self.scene.leaf_pose[0], self.scene.leaf_pose[1]],
            self.scene.phase,
        );
        // The sun's side is drawn again only when what it sees changed
        // (fn-246), its wood surfaced into the buffers the camera's is
        // written over after the map is drawn (fn-258).
        let key = sun::Key::new(
            light,
            self.view,
            effective_stride,
            shadow_active,
            figure,
            wind,
            self.scene.contact_posed,
        );
        self.wood.carve_band(self.atlas.carvings.bands()[0]);
        let fitted = self.wood.fit(&self.gpu, &lod, size, &light);
        if fitted == Some(true) {
            // The sun's view was made again empty: its map is drawn again.
            self.sun.forget();
        }
        let map = self.sun.plan(&key);
        let wind_reuse_wood = untimed
            && map
            && self.sun.wind_only_change(&key)
            && self.wood.camera_holds_whole(self.bounds);
        let skip_camera_surface =
            untimed && (!map || wind_reuse_wood) && self.wood.camera_holds_whole(self.bounds);
        let surfaced = fitted.is_some();
        self.sun.drew(key, map, surfaced);
        self.whole = surfaced;
        let mut ran_wood_compute = false;
        if map || shadow_writes.is_some() {
            // The sun's surfacing is the sun's cost: a timed frame's shadow
            // pair opens before it and closes after the map.
            let casts = map && !matches!(self.view, View::Leaf);
            let (mut sun_writes, mut shadow_writes) = (None, shadow_writes);
            if let (true, Some(w)) = (casts, shadow_writes.as_mut()) {
                sun_writes = Some(wgpu::ComputePassTimestampWrites {
                    query_set: w.query_set,
                    beginning_of_pass_write_index: w.beginning_of_pass_write_index.take(),
                    end_of_pass_write_index: None,
                });
            }
            if casts && !wind_reuse_wood {
                let read = self
                    .wood
                    .surface(&self.gpu, &mut encoder, curve::Side::Sun, sun_writes);
                if !read {
                    // The map is kept only with its wood's demand read back,
                    // as the camera's wood is.
                    self.sun.forget();
                }
                ran_wood_compute = true;
            }
            let mut pass = self.shadow.begin(&mut encoder, map, shadow_writes);
            match self.view {
                _ if !map => {}
                // One blade at the origin is judged on its own shape, with
                // nothing above it to cast and nothing below it to catch.
                View::Leaf => {}
                // Bare wood casts its own shadow and takes it; the crown that
                // is not drawn is not in the sun's view either.
                View::Bare => self.wood.draw_shadow(
                    &mut pass,
                    self.wind_gpu.group(),
                    &self.atlas.carvings.caster,
                    wind_reuse_wood,
                ),
                _ => {
                    self.wood.draw_shadow(
                        &mut pass,
                        self.wind_gpu.group(),
                        &self.atlas.carvings.caster,
                        wind_reuse_wood,
                    );
                    self.foliage.draw_shadow(
                        &mut pass,
                        stride,
                        self.wind_gpu.group(),
                        &self.atlas.cutout,
                    );
                }
            }
            if map {
                self.figure_casters = match figure {
                    true => self.scene.draw_shadow(&mut pass),
                    false => 0,
                };
                if self.organ.casts_fruit() && !matches!(self.view, View::Leaf | View::Bare) {
                    self.scene.bind_organ_white(&mut pass);
                    self.organ.draw_fruit_shadow(
                        &self.gpu,
                        &mut pass,
                        &light,
                        false,
                        false,
                        self.wind_gpu.group(),
                    );
                }
            }
        }
        if !skip_camera_surface {
            self.wood.surface(
                &self.gpu,
                &mut encoder,
                curve::Side::Camera,
                surfacing_writes,
            );
            ran_wood_compute = true;
        }
        // An overlay is the editor's and not the tree's: it is drawn over
        // the toned frame, never through the curve, and a timed frame or a
        // pair leaves it out.
        let editing = matches!(layer, Layer::Solo) && untimed && self.view != View::Leaf;
        #[cfg(target_arch = "wasm32")]
        let guides = self.guides.as_ref().filter(|_| editing);
        #[cfg(target_arch = "wasm32")]
        if let Some(guides) = guides {
            guides.set_frame(&self.gpu, camera, viewport);
        }
        let overlay = editing && self.has_overlay();
        if direct_clay {
            let room = {
                let mut pass = pass(
                    &mut encoder,
                    "room",
                    target.kept(),
                    Some(self.scene.background(View::Clay)),
                    None,
                );
                self.scene.bind_white(&mut pass);
                self.shadow.bind(&mut pass);
                self.scene.draw(&mut pass, View::Clay, self.figure)
            };
            let veg_target = if overlay { target.kept() } else { target };
            let vegetation = {
                let mut pass = pass(
                    &mut encoder,
                    "vegetation",
                    veg_target,
                    None,
                    vegetation_writes,
                );
                self.scene.bind_white(&mut pass);
                self.shadow.bind(&mut pass);
                let wind_group = self.wind_gpu.group();
                let tree = self.wood.draw_clay(&mut pass, wind_group)
                    + self.foliage.draw_clay(&mut pass, View::Clay, wind_group);
                self.scene.bind_organ_white(&mut pass);
                tree + self.organ.draw_clay(&mut pass, View::Clay, wind_group)
            };
            let drawn_over = if overlay {
                let mut pass = pass(&mut encoder, "overlay", target, None, None);
                #[cfg(target_arch = "wasm32")]
                let drawn = guides.map_or(FrameStats::default(), |guides| guides.draw(&mut pass));
                #[cfg(not(target_arch = "wasm32"))]
                let drawn = FrameStats::default();
                self.scene.bind_white(&mut pass);
                self.colliders.draw(&mut pass, self.wind_gpu.group());
                drawn
            } else {
                FrameStats::default()
            };
            self.gpu.submit([encoder.finish()]);
            if ran_wood_compute {
                self.wood.submitted();
            }
            self.gpu.watch(scopes, self.frame_failed.clone());
            return room + vegetation + drawn_over;
        }
        let hdr = match layer {
            Layer::Last(first, _) => &first.hdr,
            _ => &self.hdr,
        };
        let picture = hdr.scene();
        let use_ssao =
            matches!(layer, Layer::Solo) && self.view != View::Clay && self.view != View::Leaf;
        let mut vegetation_writes = vegetation_writes;
        let mut take_veg_start = || {
            let w = vegetation_writes.as_mut()?;
            let begin = w.beginning_of_pass_write_index.take()?;
            Some(wgpu::RenderPassTimestampWrites {
                query_set: w.query_set,
                beginning_of_pass_write_index: Some(begin),
                end_of_pass_write_index: None,
            })
        };
        let mut room_prepass = FrameStats::default();
        let mut prepass_stats = FrameStats::default();
        if use_ssao {
            // Depth prepass for floor, wood, foliage and organs, followed by
            // half-res GTAO + screen-space sun contact shadows before lit shading.
            {
                let mut depth_p = pass(
                    &mut encoder,
                    "depth prepass",
                    picture,
                    Some(self.scene.background(self.view)),
                    take_veg_start(),
                );
                self.scene.bind_white(&mut depth_p);
                self.shadow.bind(&mut depth_p);
                room_prepass = self.scene.draw_depth(&mut depth_p, self.figure);
                let wind_group = self.wind_gpu.group();
                prepass_stats = prepass_stats
                    + self.wood.draw_depth(&mut depth_p, wind_group)
                    + self.foliage.draw_depth(&mut depth_p, self.view, wind_group);
                self.scene.bind_organ_white(&mut depth_p);
                prepass_stats =
                    prepass_stats + self.organ.draw_depth(&mut depth_p, self.view, wind_group);
            }
            self.scene.record_ssao(&mut encoder);
        }
        let room = if matches!(layer, Layer::Last(..)) {
            FrameStats::default()
        } else if use_ssao {
            let mut pass = crate::pass::pass_load_depth(&mut encoder, "room", picture, None, None);
            self.scene.bind(&mut pass);
            self.shadow.bind(&mut pass);
            room_prepass + self.scene.draw(&mut pass, self.view, self.figure)
        } else {
            // The room clears the float picture and the vegetation draws into
            // it after it. Its samples are never resolved by a pass of the
            // scene's: the tone pass reads them as they are (`hdr.rs`).
            let mut pass = pass(
                &mut encoder,
                "room",
                picture,
                Some(self.scene.background(self.view)),
                None,
            );
            self.scene.bind_white(&mut pass);
            self.shadow.bind(&mut pass);
            match self.view {
                // A leaf is judged on its own: at 0.1 m the room around it is a
                // wall, and the scale figure is not a scale for a leaf.
                View::Leaf => FrameStats::default(),
                view => self.scene.draw(&mut pass, view, self.figure),
            }
        };
        let vegetation = {
            let mut pass = pass(&mut encoder, "vegetation", picture, None, take_veg_start());
            if use_ssao {
                self.scene.bind(&mut pass);
            } else {
                self.scene.bind_white(&mut pass);
            }
            self.shadow.bind(&mut pass);
            match self.view {
                View::Leaf => self
                    .foliage
                    .draw(&mut pass, self.view, self.wind_gpu.group()),
                view if use_ssao => {
                    let wind_group = self.wind_gpu.group();
                    let tree = self.wood.draw_lit(&mut pass, wind_group)
                        + self.foliage.draw_lit(&mut pass, view, wind_group);
                    self.scene.bind_organ(&mut pass);
                    let opaque = tree + self.organ.draw_lit(&mut pass, view, wind_group);
                    prepass_stats + opaque + self.dew(&mut pass)
                }
                view => {
                    let wind_group = self.wind_gpu.group();
                    let tree = self.wood.draw(&mut pass, wind_group)
                        + self.foliage.draw(&mut pass, view, wind_group);
                    self.scene.bind_organ_white(&mut pass);
                    let opaque = tree + self.organ.draw(&mut pass, view, wind_group);
                    // Both crowns write depth before either adds translucent drops.
                    match layer {
                        Layer::Solo => opaque + self.dew(&mut pass),
                        Layer::First(_) => opaque,
                        Layer::Last(first, _) => {
                            opaque + self.dew(&mut pass) + first.dew(&mut pass)
                        }
                    }
                }
            }
        };
        if !matches!(layer, Layer::First(_)) {
            let end = vegetation_writes.filter(|w| {
                w.beginning_of_pass_write_index.is_some() || w.end_of_pass_write_index.is_some()
            });
            if !matches!(self.view, View::Leaf | View::Clay) {
                let owner = match layer {
                    Layer::Last(first, _) => first,
                    _ => self,
                };
                hdr.scatter(&self.gpu, &mut encoder, &owner.scene, &owner.shadow, None);
            }
            // Only our own canvas ends here. On every platform the owner
            // of a public Target can add depth-tested geometry afterwards.
            let target = hdr::Output {
                depth: (!canvas || overlay).then_some(target.depth),
                ..target.into()
            };
            hdr.present(&mut encoder, target, overlay, end);
        }
        let drawn_over = if overlay {
            // Over the toned frame, against the caller's depth (populated by
            // `hdr.present`), and resolved into the caller's picture.
            let mut pass = pass(&mut encoder, "overlay", target, None, None);
            #[cfg(target_arch = "wasm32")]
            let drawn = guides.map_or(FrameStats::default(), |guides| guides.draw(&mut pass));
            #[cfg(not(target_arch = "wasm32"))]
            let drawn = FrameStats::default();
            self.scene.bind(&mut pass);
            self.colliders.draw(&mut pass, self.wind_gpu.group());
            drawn
        } else {
            FrameStats::default()
        };
        self.gpu.submit([encoder.finish()]);
        if ran_wood_compute {
            self.wood.submitted();
        }
        self.gpu.watch(scopes, self.frame_failed.clone());
        room + vegetation + drawn_over
    }
}
