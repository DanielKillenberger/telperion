//! Everything the subject stands in: the ground it stands on, the sky behind
//! it, the sun that lights both, and a 1.75 m person beside it for scale.
//! The scene row controls colours, caster coarsening and the shared shadow
//! filter. Frame-uniform assembly lives beside this file; the clay room keeps
//! its neutral light and never reads the shadow.
use bytemuck::{Pod, Zeroable};
use telperion_core::{
    material::MaterialParams, math::Vec3, supernatural::Reflection, surface::Bounds,
};
use wgpu::util::DeviceExt;

#[cfg(any(test, target_arch = "wasm32"))]
use crate::later::Needs;
use crate::{
    device::Gpu,
    ibl::Ibl,
    later::{Later, Module},
    pass::{depth_only_prepass_pipeline, prepass_pipeline, Depth, Stage, Surface},
    shaders,
    shadow::{Light, Shadow},
    ssao::Ssao,
    view::View,
};

mod beside;
mod frame;
mod person;
#[cfg(any(test, target_arch = "wasm32"))]
pub(crate) use frame::axes;
pub(crate) use frame::{write_tree_uniforms, FrameInput};
pub(crate) use telperion_materials::BandShares;
/// The scene row - the sun, the sky and the ground as numbers - and the room's
/// own geometry, each beside this file rather than in it so none of the three
/// outgrows the project's line rule.
mod room;
mod row;

pub use beside::{
    hero as figure_placement, lit as figure_lit, points as figure_points, reach as figure_reach,
    stand as figure_placement_from, Placement,
};
pub use person::counts as figure_counts;
pub use room::{FIGURE_HEIGHT, GROUND_REACH};
pub use row::SceneRow;

use room::{
    disc, fixture, flat_disc, floor, linear, Vertex, ATTRIBUTES, BACKGROUND, CLAY, FIGURE, GROUND,
    GROUND_LIGHT, SKY_LIGHT,
};

pub const DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

/// What every pipeline in a frame is drawn under. The camera and the room's
/// light came first and keep their places; the sun and its map follow them, so
/// a shader that never grew a sun term reads the block it always read.
#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
struct Uniforms {
    view_projection: [f32; 16],
    sky: [f32; 4],
    ground: [f32; 4],
    /// The clay value, and in its fourth slot whether this frame is the clay
    /// room at all: the one thing every shader branches on.
    clay: [f32; 4],
    light_view_projection: [f32; 16],
    shadow_filter: [f32; 4],
    shadow_offset: [f32; 4],
    sun: [f32; 4],
    /// The direction towards the sun, and a fourth slot the block wants.
    sun_direction: [f32; 4],
    eye: [f32; 4],
    /// The picture's axes, so a pixel knows which way it looks: the forward
    /// axis plus each edge scaled by the pixel's place across the frame.
    ray_right: [f32; 4],
    ray_up: [f32; 4],
    ray_forward: [f32; 4],
    sky_zenith: [f32; 4],
    sky_horizon: [f32; 4],
    ground_colour: [f32; 4],
    /// The material row: bark with its roughness, the leaf's two faces with
    /// the interior darkening amount, and the offsets one leaf may take.
    bark: [f32; 4],
    bark_detail: [f32; 4],
    leaf_detail: [f32; 4],
    transmission: [f32; 4],
    leaf_front: [f32; 4],
    leaf_back: [f32; 4],
    leaf_variation: [f32; 4],
    /// The ellipsoid the crown's placements fill, and whether there is one.
    crown_centre: [f32; 4],
    crown_radii: [f32; 4],
    /// The box the core quantised every leaf position against.
    leaf_box_min: [f32; 4],
    leaf_box_extent: [f32; 4],
    fissure: [f32; 4],            // fissure RGB offsets, strength
    crest: [f32; 4],              // crest RGB offsets, strength
    bark_colour_detail: [f32; 4], // mottle scale, mottle strength, cavity strength, sky occlusion strength
    leaf_colour_detail: [f32; 4], // mottle scale, mottle strength, cuticle gloss, the margin band's area share
    margin: [f32; 4],             // RGB offsets, width
    plate: [f32; 4],              // cell scale in metres, elongation, dome, edge lift
    bark_structure: [f32; 4],     // plate identity, directional occlusion, depth strength, reserved
    weathering: [f32; 4],         // RGB offsets, strength
    orientation: [f32; 4],        // RGB offsets, strength
    shoot: [f32; 4],              // young wood RGB, the radius below which wood is young
    canopy: [f32; 4],             // canopy normal, light wrap, diffuse transmission, sheen
    crown_shade: [f32; 4], // sky loss, lobe shade, organ draw, volumetric sky_visibility active
    lichen: [f32; 4],      // patch RGB, strength
    lichen_detail: [f32; 4], // cell size in metres, coverage, blade expansion and chroma variation
    lenticel: [f32; 4],    // rows per metre, longest dash in metres, strength, tint
    peel: [f32; 4],        // inner bark RGB, curl
    reflectance: [f32; 4], // bark and cuticle reflectance at normal incidence, reserved, reserved
    grain: [f32; 4], // bark grain cell size in metres and strength, blade grain cells per blade and strength
    plate_profile: [f32; 4], // edge shape, reserved, reserved, reserved
    phenology: [f32; 4],
    leaf_dead: [f32; 4],     // a withered leaf's RGB, how far it has turned
    mature: [f32; 4],        // old bark RGB, the furrow strength it takes
    mature_radius: [f32; 4], // mature radius start, radius span, upper bark height, upper bark span
    /// The supernatural group's mirror on a leaf's underside: its tint, and
    /// its reflectance at normal incidence (fn-217 E2); the margin's
    /// reflectance and both mirrors' roughness sit in `reflectance`.
    leaf_reflection: [f32; 4], // back tint RGB, back reflectance
    /// A floret's eye: the colour its petals turn toward at their base and
    /// the share of their length it reaches (fn-217 F1); none on a leaf.
    bloom_eye: [f32; 4], // eye RGB, share of the petal
    /// A floret's stalks (fn-253): the rachis's length, its droop, the
    /// pedicel's half width the stalks narrow to, and the pedicel's length.
    /// Zero on every leaf, and the organ's rachis instances are none.
    stalk: [f32; 4],
    /// The scene row's air (fn-310 D4): the glow round the sun as a
    /// multiple of it, the distance in metres the far floor hazes over, and
    /// the ground disc's reach, whose last stretch fades into the horizon.
    atmosphere: [f32; 4], // glow, haze distance, ground reach, reserved
    volumetric: [f32; 4],
    ground_dry: [f32; 4], // dry ground RGB, how far the ground turns to it
    /// Consumer wind control (`fn-388`): `(dir_x, dir_z, strength, time_s)`.
    /// Dormant (`0.0` displacement) whenever `strength <= 0.0`.
    wind: [f32; 4],
    /// Core `MotionRig` trunk terms: `(height, trunk_compliance, trunk_freq, gust)`.
    motion_trunk: [f32; 4],
    /// Core `MotionRig` branch/leaf terms: `(branch_compliance, branch_freq, flutter_amp, flex_radius)`.
    motion_branch: [f32; 4],
    /// Core `MotionRig` spatial gust term: `(gust_wavelength, reserved, reserved, reserved)`.
    motion_gust: [f32; 4],
    lighting: crate::light::Lighting,
    atlas_layers: [u32; 4],
    /// A contact holds the limbs off rest with no wind to open their sway,
    /// and how many of `twig`'s slots can hold an impulse:
    /// `(posed, twig slots, forest limb base, forest limb count)`.
    contact: [f32; 4],
    /// The contact impulses ringing in the twigs (`wind.wgsl`).
    twig: [crate::wind::TwigImpulseSlot; 8],
    shedding: [[f32; 4]; 4],
    wind_frame: [f32; 4],
    leaf_pose: [f32; 4],
    inner_bark: [f32; 4],
    moss: [f32; 4], // how much the bark carries, the bark's own turn and rise, its long fibres
}

/// The room and the light every pipeline draws under. Owns the one uniform
/// block and the static geometry; the tree is submitted separately.
pub struct Scene {
    pub(crate) grid: crate::wind::grid::Bindings,
    pub(crate) lighting: crate::light::Lighting,
    /// Where the sun stands and what the sky and ground are. Stored the way
    /// the view is stored - the frame reads it, nothing about a tree states
    /// it - and set through the renderer's own setter.
    row: SceneRow,
    /// What the subject is made of, as the family stated it. It arrives with
    /// the tree and outlives nothing: a second tree brings its own row.
    pub(crate) material: MaterialParams,
    pub(crate) bark_seed: u32,
    /// The supernatural group's leaf mirrors, which arrive with the
    /// material and are none on every natural family.
    reflection: Reflection,
    /// The flowers' stalks, which arrive with the family (`Uniforms::stalk`).
    stalk: [f32; 4],
    fruit_load: f32,
    /// Autumn progress, young-tissue flush and anthocyanin propensity.
    pub(crate) phase: [f32; 4],
    /// Per-blade pose parameters: `(scatter_norm, petiole_slenderness, 0, 0)`.
    pub(crate) leaf_pose: [f32; 4],
    /// The organ mask (fn-217 M0): in the clay room, the flowers white and
    /// everything else black, unlit. An instrument, off in every picture.
    mask: bool,
    section_roundness: f64,
    /// The submitted leaf's characteristic thinning radius (`frame::thin_radius`),
    /// which thinning measures its size on screen by (fn-246).
    leaf_radius: f32,
    /// The submitted crown's `Instances::overlap`.
    leaf_overlap: f32,
    /// The submitted leaf's margin band as a share of its area, by width.
    band_shares: BandShares,
    /// The ellipsoid the submitted crown's placements fill, which a leaf's
    /// depth into the crown is measured against. None before a tree is up.
    crown: Option<Bounds>,
    /// `Curve::stood_crown` of the submitted tree.
    stood_crown: f32,
    /// True when the submitted tree provides real 3D volumetric `sky_visibility`.
    volumetric_sky: bool,
    /// The box the submitted crown's leaf positions were quantised against.
    leaf_reference: telperion_core::foliage::Reference,
    /// Physical motion rig exported by `telperion-core` (`fn-388`).
    motion: telperion_core::motion::MotionRig,
    /// Consumer wind animation clock in seconds (zero when calm).
    pub(crate) wind_time: f32,
    /// A contact holds the limbs off rest (`WindSolver::contact_moved`).
    pub(crate) contact_posed: bool,
    /// The contact impulses ringing in the twigs (`WindSolver::twig_contacts`).
    pub(crate) twig_slots: crate::wind::TwigSlots,
    /// Realized leaf prefix share written into `leaf_box_extent.w`.
    foliage_prefix: f32,
    /// Realized organ prefix share written into the organ block's `leaf_box_extent.w`.
    organ_prefix: f32,
    /// How much of the low sun's forward scatter the haze takes, written
    /// into `atmosphere.w` (fn-393): one over a forest's sculpted valley,
    /// nought everywhere else, which leaves every other frame as it was.
    scatter: f32,
    /// Sign of the bank carrying the woodland floor, zero elsewhere.
    pub(crate) bank_side: f32,
    pub(crate) diagnostic: crate::DiagnosticMode,
    /// Additional displacement of the projection, in pixels.
    pub(crate) sample_phase: Option<u8>,
    pub(crate) pixel_offset: [f32; 2],
    /// The sky as light, which every group over a frame block binds
    /// beside it and the frame bakes again when its row changed.
    pub(crate) ibl: Ibl,
    /// Half-res GTAO and screen-space sun contact shadows (`ssao.rs`).
    ssao: Ssao,
    layout: wgpu::BindGroupLayout,
    bind_group: wgpu::BindGroup,
    bind_group_white: wgpu::BindGroup,
    pub(crate) uniforms: crate::buffer::Owned,
    /// The flowers' own block (fn-216): the frame's, with the petals'
    /// colours and the box their florets were quantised against. None
    /// while no tree that flowers is up.
    /// With the box, the floret's bounding radius (fn-246).
    organ_reference: Option<(telperion_core::foliage::Reference, f32, bool)>,
    organ_bind_group: wgpu::BindGroup,
    organ_bind_group_white: wgpu::BindGroup,
    organ_uniforms: crate::buffer::Owned,
    pipeline: Later<wgpu::RenderPipeline>,
    clay_pipeline: Later<wgpu::RenderPipeline>,
    depth_pipeline: Later<wgpu::RenderPipeline>,
    depth_only_pipeline: Later<wgpu::RenderPipeline>,
    sky: Later<wgpu::RenderPipeline>,
    vertices: crate::buffer::Owned,
    indices: crate::buffer::Owned,
    index_count: u32,
    /// The indices that are the lit floor alone; the figure follows them,
    /// and the flat Clay disc sits after the figure.
    floor_index_count: u32,
    flat_floor_indices: std::ops::Range<u32>,
    figure_offset: u64,
    /// The box the person stands in where it is placed, which the sun's map
    /// is fitted to hold, and its depth-only draw into that map.
    figure_bounds: Bounds,
    /// Where the person stands now.
    placement: Placement,
    caster: Later<wgpu::RenderPipeline>,
}

impl Scene {
    pub fn new(gpu: &Gpu, surface: Surface, output: Surface, sun: &Shadow) -> Self {
        let shadow = sun.layout();
        let (ground_colour, figure_colour) = (floor(GROUND), fixture(FIGURE));
        let mut vertices = Vec::new();
        let mut indices = Vec::new();
        disc(ground_colour, &mut vertices, &mut indices);
        let floor_index_count = indices.len() as u32;
        let figure_offset = (vertices.len() * size_of::<Vertex>()) as u64;
        let (body, body_indices) =
            person::person(Vec3::ZERO, 0.0, figure_colour, vertices.len() as u32);
        indices.extend(body_indices);
        let index_count = indices.len() as u32;
        let figure_bounds = bounds_of(&body);
        vertices.extend(body);
        let flat_start = indices.len() as u32;
        flat_disc(ground_colour, &mut vertices, &mut indices);
        let flat_floor_indices = flat_start..indices.len() as u32;

        let vertex_buffer = crate::buffer::Owned::new(
            gpu,
            gpu.device
                .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("scene vertices"),
                    contents: bytemuck::cast_slice(&vertices),
                    usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                }),
        );
        let index_buffer = crate::buffer::Owned::new(
            gpu,
            gpu.device
                .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("scene indices"),
                    contents: bytemuck::cast_slice(&indices),
                    usage: wgpu::BufferUsages::INDEX,
                }),
        );
        let uniforms = crate::buffer::Owned::create(
            gpu,
            &wgpu::BufferDescriptor {
                label: Some("scene uniforms"),
                size: size_of::<Uniforms>() as u64,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            },
        );
        let [sky_map, sky_sampler] = Ibl::layout_entries();
        let [domain, field, linear] = crate::wind::grid::Bindings::layout();
        let grid = sun.grid.bindings.clone();
        let ssao_tex = Ssao::layout_entry();
        let layout = gpu
            .device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("scene"),
                entries: &[
                    wgpu::BindGroupLayoutEntry {
                        binding: 0,
                        // The forest works out its leaves' records under it too.
                        visibility: wgpu::ShaderStages::VERTEX_FRAGMENT
                            | wgpu::ShaderStages::COMPUTE,
                        ty: wgpu::BindingType::Buffer {
                            ty: wgpu::BufferBindingType::Uniform,
                            has_dynamic_offset: false,
                            min_binding_size: None,
                        },
                        count: None,
                    },
                    sky_map,
                    sky_sampler,
                    ssao_tex,
                    domain,
                    field,
                    linear,
                ],
            });
        let ibl = Ibl::new(gpu, &uniforms);
        let ssao = Ssao::new(gpu, &uniforms, surface.samples);
        let bind_group_white = frame_group(
            &grid,
            gpu,
            &layout,
            &uniforms,
            &ibl,
            ssao.white_view(),
            "scene",
        );
        let bind_group = frame_group(
            &grid,
            gpu,
            &layout,
            &uniforms,
            &ibl,
            ssao.final_view(),
            "scene",
        );
        let organ_uniforms = crate::buffer::Owned::create(
            gpu,
            &wgpu::BufferDescriptor {
                label: Some("organ uniforms"),
                size: size_of::<Uniforms>() as u64,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            },
        );
        let organ_bind_group_white = frame_group(
            &grid,
            gpu,
            &layout,
            &organ_uniforms,
            &ibl,
            ssao.white_view(),
            "organ",
        );
        let organ_bind_group = frame_group(
            &grid,
            gpu,
            &layout,
            &organ_uniforms,
            &ibl,
            ssao.final_view(),
            "organ",
        );

        let ground: fn() -> String = if sun.close_search {
            shaders::scene
        } else {
            shaders::forest_scene
        };
        let shader = Module::new(gpu, "scene", ground);
        // The room takes no selection, so the group between the light and the
        // shadow map is a hole in its layout rather than a group it binds.
        let groups = [Some(&layout), None, Some(shadow)];
        let vertex_layout = [Some(wgpu::VertexBufferLayout {
            array_stride: size_of::<Vertex>() as u64,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &ATTRIBUTES,
        })];
        let pipeline = crate::pipeline(
            gpu,
            &groups,
            &shader,
            surface,
            &vertex_layout,
            Depth::SurfaceLe,
            "scene",
        );
        let clay_pipeline = crate::pipeline(
            gpu,
            &groups,
            &shader,
            output,
            &vertex_layout,
            Depth::Surface,
            "scene clay",
        );
        let depth_pipeline = prepass_pipeline(
            gpu,
            &groups,
            &shader,
            surface,
            &vertex_layout,
            Stage {
                vertex: "vertex",
                fragment: "depth_only",
            },
            "scene depth",
        );
        let depth_only_pipeline = depth_only_prepass_pipeline(
            gpu,
            &groups,
            &shader,
            surface.samples,
            &vertex_layout,
            Stage {
                vertex: "vertex",
                fragment: "depth_only",
            },
            "scene depth only",
        );
        // The sky has no geometry and no depth of its own: one triangle over
        // the frame, drawn before anything else stands in front of it.
        let sky = crate::pipeline(
            gpu,
            &groups,
            &Module::new(gpu, "sky", shaders::sky),
            surface,
            &[],
            Depth::Behind,
            "sky",
        );
        // The person casts from its own stationary entry point so wind moves
        // the tree and its shadow without swaying the scale figure.
        let caster = crate::depth_pipeline(
            gpu,
            &[Some(sun.light_layout())],
            sun.module(),
            "figure",
            &[Some(wgpu::VertexBufferLayout {
                array_stride: size_of::<Vertex>() as u64,
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes: &ATTRIBUTES[..1],
            })],
            "person shadow",
        );

        Self {
            row: SceneRow::default(),
            material: MaterialParams::default(),
            bark_seed: 0,
            reflection: Reflection::NONE,
            stalk: [0.0; 4],
            fruit_load: 0.,
            phase: [0.; 4],
            leaf_pose: [0.; 4],
            mask: false,
            section_roundness: 0.0,
            leaf_radius: 0.0,
            leaf_overlap: 0.0,
            band_shares: BandShares::default(),
            crown: None,
            stood_crown: 0.0,
            volumetric_sky: false,
            leaf_reference: telperion_core::foliage::Reference::default(),
            motion: telperion_core::motion::MotionRig::default(),
            grid,
            wind_time: 0.0,
            contact_posed: false,
            twig_slots: Default::default(),
            lighting: Default::default(),
            foliage_prefix: 1.0,
            organ_prefix: 1.0,
            diagnostic: Default::default(),
            sample_phase: None,
            pixel_offset: [0.; 2],
            scatter: 0.0,
            bank_side: 0.0,
            ibl,
            ssao,
            layout,
            bind_group,
            bind_group_white,
            uniforms,
            organ_reference: None,
            organ_bind_group,
            organ_bind_group_white,
            organ_uniforms,
            pipeline,
            clay_pipeline,
            depth_pipeline,
            depth_only_pipeline,
            sky,
            vertices: vertex_buffer,
            indices: index_buffer,
            index_count,
            floor_index_count,
            flat_floor_indices,
            figure_offset,
            figure_bounds,
            placement: Placement {
                foot: Vec3::ZERO,
                facing: 0.0,
            },
            caster,
        }
    }

    pub fn layout(&self) -> &wgpu::BindGroupLayout {
        &self.layout
    }

    pub(crate) fn bind_group(&self) -> &wgpu::BindGroup {
        &self.bind_group
    }

    pub(crate) fn bind_group_white(&self) -> &wgpu::BindGroup {
        &self.bind_group_white
    }

    pub(crate) fn ready_ssao(
        &mut self,
        gpu: &Gpu,
        viewport: (u32, u32),
        depth: &wgpu::TextureView,
        depth_gen: u64,
    ) {
        if self.ssao.ready(gpu, viewport, depth, depth_gen) {
            self.bind_group = frame_group(
                &self.grid,
                gpu,
                &self.layout,
                &self.uniforms,
                &self.ibl,
                self.ssao.final_view(),
                "scene",
            );
            self.organ_bind_group = frame_group(
                &self.grid,
                gpu,
                &self.layout,
                &self.organ_uniforms,
                &self.ibl,
                self.ssao.final_view(),
                "organ",
            );
        }
    }

    pub(crate) fn record_ssao(&self, encoder: &mut wgpu::CommandEncoder) {
        self.ssao.record(encoder);
    }

    pub(crate) fn forget_ssao(&mut self, gpu: &Gpu) {
        self.ssao.forget();
        self.bind_group = frame_group(
            &self.grid,
            gpu,
            &self.layout,
            &self.uniforms,
            &self.ibl,
            self.ssao.white_view(),
            "scene",
        );
        self.organ_bind_group = frame_group(
            &self.grid,
            gpu,
            &self.layout,
            &self.organ_uniforms,
            &self.ibl,
            self.ssao.white_view(),
            "organ",
        );
    }

    pub(crate) fn ssao_bytes(&self) -> u64 {
        self.ssao.bytes()
    }

    /// Allocates a scene-shaped uniform buffer and matching bind group without
    /// duplicating the room's sky/ground geometry.
    pub(crate) fn create_uniform_buffer(
        &self,
        gpu: &Gpu,
        label: &str,
    ) -> (crate::buffer::Owned, wgpu::BindGroup) {
        let buffer = crate::buffer::Owned::create(
            gpu,
            &wgpu::BufferDescriptor {
                label: Some(label),
                size: size_of::<Uniforms>() as u64,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            },
        );
        let group = self.make_bind_group(gpu, &buffer, label);
        (buffer, group)
    }

    pub(crate) fn make_bind_group(
        &self,
        gpu: &Gpu,
        buffer: &wgpu::Buffer,
        label: &str,
    ) -> wgpu::BindGroup {
        frame_group(
            &self.grid,
            gpu,
            &self.layout,
            buffer,
            &self.ibl,
            self.ssao.white_view(),
            label,
        )
    }

    /// The sun, sky and ground the next frame is drawn under.
    pub fn row(&self) -> &SceneRow {
        &self.row
    }

    /// Stands the sun somewhere else. The row is held until the next one
    /// replaces it, exactly as the view is.
    pub fn set_row(&mut self, row: SceneRow) {
        self.row = row;
    }

    /// What the subject that is up is made of. It arrives with the tree, so a
    /// tree submitted without one is drawn in the row every family starts
    /// from rather than in the last tree's colours.
    pub fn set_material(&mut self, material: MaterialParams) {
        self.material = material;
        self.reflection = Reflection::NONE;
    }

    /// The flowers' stalks for the subject that is up, set after its
    /// material (fn-253).
    pub fn set_stalk(&mut self, stalk: [f32; 4], fruit_load: f32) {
        self.fruit_load = fruit_load;
        self.stalk = stalk;
    }

    /// The supernatural group's leaf mirrors for the subject that is up,
    /// set after its material.
    /// What the frame reads of the submitted leaves: how they overlap, their section
    /// and its margin band's area share. Every submission path sets it.
    pub(crate) fn set_leaf(&mut self, leaves: &telperion_core::mesh::Foliage) {
        let element = &leaves.element;
        self.leaf_overlap = leaves.instances.overlap;
        self.section_roundness = element.section_roundness;
        self.leaf_radius = crate::select::frame::thin_radius(element);
        self.band_shares = BandShares::of(element);
    }

    pub fn set_mask(&mut self, on: bool) {
        self.mask = on;
    }

    pub fn set_reflection(&mut self, reflection: Reflection) {
        self.reflection = reflection;
    }

    /// Signed seasonal tint for living foliage.
    pub fn set_colouring(&mut self, colouring: f64) {
        self.phase[0] = colouring.max(0.) as f32;
        self.phase[1] = (-colouring).max(0.) as f32;
    }

    pub fn set_crown(&mut self, crown: Option<Bounds>) {
        self.crown = crown;
    }

    /// The crown the tree had before it was cut, which the soil still shows.
    pub(crate) fn set_stood_crown(&mut self, half_breadth: f64) {
        self.stood_crown = half_breadth as f32;
    }

    /// Enables or disables real 3D volumetric `sky_visibility` shading in Studio shaders.
    pub fn set_volumetric_sky(&mut self, active: bool) {
        self.volumetric_sky = active;
    }

    /// The box the crown that is up was quantised against, which every shader
    /// that reads a placement decodes positions with.
    pub fn set_leaf_reference(&mut self, reference: telperion_core::foliage::Reference) {
        self.leaf_reference = reference;
    }

    /// Physical motion rig exported by `telperion-core` for the submitted tree (`fn-388`).
    pub fn set_motion(&mut self, motion: telperion_core::motion::MotionRig) {
        self.motion = motion;
    }

    /// Elapsed wind animation clock in seconds (consumer-owned; zero by default).
    pub fn set_wind_time(&mut self, seconds: f32) {
        self.wind_time = seconds;
    }

    /// Realized leaf prefix share written into `leaf_box_extent.w`.
    pub fn set_foliage_prefix(&mut self, share: f32) {
        self.foliage_prefix = share.clamp(1e-4, 1.0);
    }

    /// Realized organ prefix share written into the organ block's `leaf_box_extent.w`.
    pub fn set_organ_prefix(&mut self, share: f32) {
        self.organ_prefix = share.clamp(1e-4, 1.0);
    }

    /// How much of the low sun's forward scatter the haze takes (fn-393).
    pub(crate) fn set_scatter(&mut self, share: f32) {
        self.scatter = share.clamp(0.0, 1.0);
    }

    /// The box the flowers that are up were quantised against, and their
    /// floret; none where the tree flowers nowhere, and then no organ block
    /// is written.
    pub fn set_organ(
        &mut self,
        organ: Option<(
            telperion_core::foliage::Reference,
            &telperion_core::foliage::Element,
            bool,
        )>,
    ) {
        // The radius selection judges the drawn floret by, card included.
        self.organ_reference = organ.map(|(reference, element, developing)| {
            (
                reference,
                crate::select::frame::sphere(&crate::card::carded(element))[3],
                developing,
            )
        });
    }

    /// Binds the flowers' block in place of the frame's, for their draw.
    pub fn bind_organ(&self, pass: &mut wgpu::RenderPass<'_>) {
        pass.set_bind_group(0, &self.organ_bind_group, &[]);
    }

    /// That same box, for a caller that has to hand it to another pass.
    pub fn leaf_reference(&self) -> telperion_core::foliage::Reference {
        self.leaf_reference
    }

    /// How much the crown's leaves lie over one another.
    pub(crate) fn leaf_overlap(&self) -> f32 {
        self.leaf_overlap
    }

    /// The background the frame is cleared to: the room's cool neutral, or the
    /// sky at the horizon outdoors, where the sky's own triangle covers it
    /// everywhere the frame draws one.
    pub fn background(&self, view: View) -> wgpu::Color {
        let c = if self.mask {
            [0.0, 0.0, 0.0, 1.0]
        } else if view == View::Clay {
            linear(BACKGROUND)
        } else {
            [
                self.row.sky_horizon_red as f32,
                self.row.sky_horizon_green as f32,
                self.row.sky_horizon_blue as f32,
                1.0,
            ]
        };
        wgpu::Color {
            r: f64::from(c[0]),
            g: f64::from(c[1]),
            b: f64::from(c[2]),
            a: 1.0,
        }
    }

    /// Stands the person where `placement` says (`beside::stand` places it
    /// beside a tree).
    pub fn place_figure(&mut self, gpu: &Gpu, placement: Placement) {
        let (vertices, _) = person::person(placement.foot, placement.facing, fixture(FIGURE), 0);
        self.figure_bounds = bounds_of(&vertices);
        self.placement = placement;
        gpu.queue.write_buffer(
            &self.vertices,
            self.figure_offset,
            bytemuck::cast_slice(&vertices),
        );
    }

    /// Where the person stands now.
    pub fn placement(&self) -> Placement {
        self.placement
    }

    /// The box the person stands in where it was last placed.
    pub fn figure_bounds(&self) -> Bounds {
        self.figure_bounds
    }

    /// Draws the person, and not the floor, into the sun's map: its
    /// triangles. The floor only takes shadow.
    pub fn draw_shadow(&self, pass: &mut wgpu::RenderPass<'_>) -> u32 {
        pass.set_pipeline(&self.caster);
        pass.set_vertex_buffer(0, self.vertices.slice(..));
        pass.set_index_buffer(self.indices.slice(..), wgpu::IndexFormat::Uint32);
        pass.draw_indexed(self.floor_index_count..self.index_count, 0, 0..1);
        (self.index_count - self.floor_index_count) / 3
    }

    /// Binds the camera and the light every pipeline in the pass draws under.
    /// It is bound once per pass and not per subject, because a view that
    /// leaves the room out still needs the light.
    pub fn bind(&self, pass: &mut wgpu::RenderPass<'_>) {
        pass.set_bind_group(0, &self.bind_group, &[]);
    }

    /// Binds the scene group with dormant white screen-space occlusion (used
    /// during depth prepass, Clay mode, and `View::Leaf`).
    pub(crate) fn bind_white(&self, pass: &mut wgpu::RenderPass<'_>) {
        pass.set_bind_group(0, &self.bind_group_white, &[]);
    }

    pub(crate) fn bind_organ_white(&self, pass: &mut wgpu::RenderPass<'_>) {
        pass.set_bind_group(0, &self.organ_bind_group_white, &[]);
    }

    /// Depth-only draw of the Studio floor (and optional scale figure) for the
    /// screen-space occlusion prepass.
    pub(crate) fn draw_depth(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        figure: bool,
    ) -> crate::FrameStats {
        let count = if figure {
            self.index_count
        } else {
            self.floor_index_count
        };
        pass.set_pipeline(&self.depth_pipeline);
        pass.set_vertex_buffer(0, self.vertices.slice(..));
        pass.set_index_buffer(self.indices.slice(..), wgpu::IndexFormat::Uint32);
        pass.draw_indexed(0..count, 0, 0..1);
        crate::FrameStats {
            draw_calls: 1,
            triangles: 0,
            instances: 0,
        }
    }

    /// Depth-only draw of the floor into a colour-free depth prepass (`pass_depth_only`).
    pub(crate) fn draw_depth_only(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        figure: bool,
    ) -> crate::FrameStats {
        let count = if figure {
            self.index_count
        } else {
            self.floor_index_count
        };
        pass.set_pipeline(&self.depth_only_pipeline);
        pass.set_vertex_buffer(0, self.vertices.slice(..));
        pass.set_index_buffer(self.indices.slice(..), wgpu::IndexFormat::Uint32);
        pass.draw_indexed(0..count, 0, 0..1);
        crate::FrameStats {
            draw_calls: 1,
            triangles: 0,
            instances: 0,
        }
    }

    /// The programs the room, its light and the screen's own shade take in
    /// `view`; a pair's trees share a frame without that shade.
    #[cfg(any(test, target_arch = "wasm32"))]
    pub(crate) fn needs<'a>(
        &'a self,
        view: View,
        figure: bool,
        place: crate::Place,
        needs: &mut Needs<'a>,
    ) {
        needs.extend(self.ibl.programs());
        if view == View::Leaf {
            return;
        }
        if figure {
            needs.push(&self.caster);
        }
        if place == crate::Place::Last {
            return;
        }
        if view == View::Clay {
            needs.push(&self.clay_pipeline);
            return;
        }
        needs.push(&self.sky);
        needs.push(&self.pipeline);
        if place == crate::Place::Solo {
            needs.push(&self.depth_pipeline);
            needs.extend(self.ssao.programs());
        }
    }

    /// Draws the room: the sky behind everything outdoors, then the ground and
    /// the 1.75 m person, which share a buffer and one call. A frame that
    /// imitates a photograph leaves the person out and keeps the floor.
    pub fn draw(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        view: View,
        figure: bool,
    ) -> crate::FrameStats {
        let mut sky = 0;
        if view != View::Clay {
            pass.set_pipeline(&self.sky);
            pass.draw(0..3, 0..1);
            sky = 1;
        }
        pass.set_pipeline(if view == View::Clay {
            &self.clay_pipeline
        } else {
            &self.pipeline
        });
        pass.set_vertex_buffer(0, self.vertices.slice(..));
        pass.set_index_buffer(self.indices.slice(..), wgpu::IndexFormat::Uint32);
        if view == View::Clay {
            let floor_tris = self.flat_floor_indices.len() as u32 / 3;
            pass.draw_indexed(self.flat_floor_indices.clone(), 0, 0..1);
            let mut draws = 1;
            let mut tris = floor_tris;
            if figure {
                pass.draw_indexed(self.floor_index_count..self.index_count, 0, 0..1);
                draws += 1;
                tris += (self.index_count - self.floor_index_count) / 3;
            }
            return crate::FrameStats {
                draw_calls: draws,
                triangles: tris,
                instances: 0,
            };
        }
        let count = if figure {
            self.index_count
        } else {
            self.floor_index_count
        };
        pass.draw_indexed(0..count, 0, 0..1);
        crate::FrameStats {
            draw_calls: 1 + sky,
            triangles: count / 3 + sky,
            instances: 0,
        }
    }
}
/// A frame block's group: the block, the sky's light, and screen-space occlusion.
fn frame_group(
    grid: &crate::wind::grid::Bindings,
    gpu: &Gpu,
    layout: &wgpu::BindGroupLayout,
    buffer: &wgpu::Buffer,
    ibl: &Ibl,
    ssao_view: &wgpu::TextureView,
    label: &str,
) -> wgpu::BindGroup {
    let [domain, field, linear] = grid.entries();
    let [sky_map, sky_sampler] = ibl.entries();
    gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some(label),
        layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: buffer.as_entire_binding(),
            },
            sky_map,
            sky_sampler,
            wgpu::BindGroupEntry {
                binding: 3,
                resource: wgpu::BindingResource::TextureView(ssao_view),
            },
            domain,
            field,
            linear,
        ],
    })
}

/// Per-blade pose parameters shared by Studio, Forest, FFI, and UE5:
/// `(scatter_norm, petiole_slenderness, 0, 0)`.
pub(crate) fn leaf_pose_of(family: &telperion_core::Family) -> [f32; 4] {
    let f = family.applied();
    telperion_materials::inputs::leaf_pose_params(
        f.canopy.scatter,
        f.element.connector_length,
        f.element.length,
    )
}

/// The box these vertices stand in.
fn bounds_of(vertices: &[Vertex]) -> Bounds {
    let (mut low, mut high) = ([f32::MAX; 3], [f32::MIN; 3]);
    for v in vertices {
        for axis in 0..3 {
            low[axis] = low[axis].min(v.position[axis]);
            high[axis] = high[axis].max(v.position[axis]);
        }
    }
    let point = |p: [f32; 3]| {
        let [x, y, z] = p.map(f64::from);
        Vec3::new(x, y, z)
    };
    Bounds {
        min: point(low),
        max: point(high),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sky_and_ground_light_bracket_the_hemisphere_term() {
        // Up-facing surfaces take the sky, down-facing the ground, and the
        // ground is the darker of the two or there is no form to read.
        let (sky, ground) = (linear(SKY_LIGHT), linear(GROUND_LIGHT));
        assert!(sky[0] > ground[0] && sky[1] > ground[1] && sky[2] > ground[2]);
        assert!((sky[0] - 1.0).abs() < 1e-6);
    }
}
