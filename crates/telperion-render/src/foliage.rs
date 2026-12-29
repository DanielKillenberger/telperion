//! The crown: one leaf element, drawn once per instance at the level selection
//! chose for it. The placements go up as the core wrote them, as a storage
//! buffer the vertex shader reads through the level's own index list; only the
//! element's f64 positions are narrowed, once per tree, because a vertex
//! buffer holds f32.
mod fruit;
use telperion_core::foliage::Develops;
use telperion_core::{foliage::Element, math::Vec3, mesh, surface::Bounds};

#[cfg(any(test, target_arch = "wasm32"))]
use crate::later::{Needed, Needs};
use crate::{
    buffer::{self, Held, Region},
    device::Gpu,
    later::{Later, Module},
    select::{CrownHead, Level, Select, SelectPipelines},
    view::View,
    Camera, FrameStats,
};

/// Coarsest-level triangle count ceiling for the opaque foliage depth prepass,
/// and for what Clay, which is cheap to shade, draws twice.
pub(crate) const PREPASS_MAX_COARSEST_TRIS: u32 = 64;
/// An element of more triangles than this at its finest is a shoot, a compound
/// leaf or a flower of many parts. Only what is drawn twice is shaded by what
/// stands beside it on the screen, which takes near half its skylight: drawing
/// its cheap levels so and its finest not, it would darken with distance.
const PREPASS_MAX_FINEST_TRIS: u32 = 512;

/// Positions, normals and surface coordinates step per vertex. Nothing steps per
/// instance any more: the placement is looked up, not fed in.
const POSITION: [wgpu::VertexAttribute; 1] = wgpu::vertex_attr_array![0 => Float32x3];
const NORMAL: [wgpu::VertexAttribute; 1] = wgpu::vertex_attr_array![1 => Float32x3];
const COORD: [wgpu::VertexAttribute; 4] = wgpu::vertex_attr_array![
    2 => Float32x2, 3 => Float32x4, 4 => Float32x4, 5 => Float32x3
];
/// Floats a vertex holds in `COORD`: `[u, v, frame.xyzw, pivot.xyzw, face.xyz]`.
pub(crate) const COORD_FLOATS: usize = 13;

/// One interleaved template format for camera, shadow and creek reflection.
pub(crate) fn vertex_layout() -> [Option<wgpu::VertexBufferLayout<'static>>; 3] {
    let vertex = |attributes, floats: u64| {
        Some(wgpu::VertexBufferLayout {
            array_stride: floats * size_of::<f32>() as u64,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes,
        })
    };
    [
        vertex(&POSITION, 3),
        vertex(&NORMAL, 3),
        vertex(&COORD, COORD_FLOATS as u64),
    ]
}

pub(crate) fn coordinates(element: &Element) -> Vec<f32> {
    let (coords, sheets) = telperion_materials::frame::template(element);
    let uv = buffer::attributes(&coords, element.positions.len() * 2);
    let mut each = uv
        .chunks_exact(2)
        .zip(sheets.frames)
        .zip(sheets.pivots)
        .zip(sheets.faces)
        .flat_map(|(((c, frame), pivot), face)| {
            c.iter().copied().chain(frame).chain(pivot).chain(face)
        })
        .collect::<Vec<f32>>();
    // A flower reads neither where its petals stand nor how they face, so a
    // cone's hinges take those places.
    for (row, [foot, turn]) in each.chunks_exact_mut(COORD_FLOATS).zip(&element.hinges) {
        row[6..9].copy_from_slice(foot);
        row[10..13].copy_from_slice(turn);
    }
    each
}

/// Where each vertex lies on the leaf's outline, of what [`coordinates`] says.
pub(crate) fn places(coordinates: &[f32]) -> Vec<f32> {
    let place = |c: &[f32]| [c[0], c[1]];
    coordinates
        .chunks_exact(COORD_FLOATS)
        .flat_map(place)
        .collect()
}

/// The element's own vertex normals, area-weighted over the triangles that
/// share each vertex. The core ships positions and indices only, and a leaf
/// with no normal has no cup and no curl to see. The whole element is summed,
/// whichever level ends up drawn: a coarse level's vertices are the fine
/// one's, so the leaf keeps the shading it had.
pub(crate) fn normals(element: &Element) -> Vec<f32> {
    let mut summed = vec![Vec3::ZERO; element.positions.len()];
    for triangle in element.indices.as_chunks::<3>().0 {
        let [a, b, c] = triangle.map(|i| element.positions[i as usize]);
        // The cross product's length is twice the triangle's area, so summing
        // it weights each face by how much of the vertex it accounts for.
        let face = (b - a).cross(c - a);
        for index in triangle {
            summed[*index as usize] += face;
        }
    }
    // A vertex no finest triangle uses belongs to a coarser level alone, the
    // flowers' card (fn-246), and takes that level's own faces.
    let finest: std::collections::HashSet<u32> = element.indices.iter().copied().collect();
    for triangle in element.level_indices.as_chunks::<3>().0 {
        let [a, b, c] = triangle.map(|i| element.positions[i as usize]);
        let face = (b - a).cross(c - a);
        for index in triangle.iter().filter(|i| !finest.contains(i)) {
            summed[*index as usize] += face;
        }
    }
    let turns = telperion_materials::frame::turns(
        &element.positions,
        &element.coords,
        &element.indices,
        &element.level_indices,
    );
    summed
        .iter()
        .zip(turns)
        .flat_map(|(n, turn)| {
            let n = if n.length_squared() > 0.0 {
                (n.normalized() + turn).normalized()
            } else {
                Vec3::Y
            };
            [n.x as f32, n.y as f32, n.z as f32]
        })
        .collect()
}

pub(crate) fn positions(element: &Element) -> Vec<f32> {
    element
        .positions
        .iter()
        .flat_map(|p| [p.x as f32, p.y as f32, p.z as f32])
        .collect()
}

/// Surface centre and first connector vertex index for shadow caster expansion.
/// Trailing vertices with no surface coordinate form the connector and stay fixed
/// while expanding the surface about its own centre.
pub(crate) fn caster_shape(element: &Element) -> [f32; 4] {
    let end = element
        .coords
        .as_chunks::<2>()
        .0
        .iter()
        .rposition(|uv| *uv != [0.0; 2])
        .map_or(element.positions.len(), |i| i + 1);
    element_bounds(&element.positions[..end]).map_or([0.0; 4], |b| {
        let c = (b.min + b.max) * 0.5;
        [c.x as f32, c.y as f32, c.z as f32, end as f32]
    })
}

/// The element as it stands at the origin, which is what the leaf view frames.
fn element_bounds(positions: &[Vec3]) -> Option<Bounds> {
    positions.iter().fold(None, |bounds, &p| match bounds {
        None => Some(Bounds { min: p, max: p }),
        Some(b) => Some(Bounds {
            min: Vec3::new(b.min.x.min(p.x), b.min.y.min(p.y), b.min.z.min(p.z)),
            max: Vec3::new(b.max.x.max(p.x), b.max.y.max(p.y), b.max.z.max(p.z)),
        }),
    })
}

/// Shared foliage render, shadow, and selection compute pipelines compiled once
/// for an entire forest.
#[derive(Clone)]
pub(crate) struct FoliagePipelines {
    pub(crate) inspecting: bool,
    variants: std::sync::Arc<Variants>,
    shadow: Later<wgpu::RenderPipeline>,
    select: SelectPipelines,
}

impl FoliagePipelines {
    /// States what flowers or fruit are drawn through before a frame draws
    /// some, by what those carry of their own.
    #[cfg(any(test, target_arch = "wasm32"))]
    pub(crate) fn expect(&self, gpu: &Gpu, develops: Develops) {
        self.variants.of(gpu, self.inspecting).draw(gpu, develops);
    }

    pub(crate) fn new(
        gpu: &Gpu,
        layout: &wgpu::BindGroupLayout,
        shadow: &crate::shadow::Shadow,
        wind: &wgpu::BindGroupLayout,
        surface: crate::pass::Surface,
        output: crate::pass::Surface,
    ) -> Self {
        let select = SelectPipelines::new(gpu);
        let layouts = [
            layout.clone(),
            select.draw_layout.clone(),
            shadow.layout().clone(),
            wind.clone(),
        ];
        let programs = std::sync::Arc::new(Programs {
            standard: Draw::compile(
                gpu,
                &layouts,
                surface,
                output,
                None,
                false,
                shadow.close_search,
            ),
            inspecting: false,
            close_search: shadow.close_search,
            own: Default::default(),
            layouts,
            surface,
            output,
        });
        let buffers = vertex_layout();
        Self {
            inspecting: false,
            variants: std::sync::Arc::new(Variants {
                normal: programs,
                inspection: Default::default(),
            }),
            // The sun sees a position and a placement. The placements are bound
            // through the same layout the frame draws a level through; the list
            // beside them is not read: the sun uses a fixed placement stride.
            shadow: crate::depth_pipeline(
                gpu,
                &[
                    Some(shadow.light_layout()),
                    Some(&select.draw_layout),
                    Some(wind),
                    Some(&crate::material_atlas::MaterialAtlas::cutout_layout(gpu)),
                ],
                shadow.module(),
                "foliage",
                &buffers,
                "foliage shadow",
            ),
            select,
        }
    }
}

// A forest with no flowering Heroes needs no standalone inspection
// pipeline. Compile on first use and share it across promotions.
struct Variants {
    normal: std::sync::Arc<Programs>,
    inspection: std::sync::OnceLock<std::sync::Arc<Programs>>,
}

impl Variants {
    fn of(&self, gpu: &Gpu, inspecting: bool) -> &std::sync::Arc<Programs> {
        let p = &self.normal;
        if !inspecting {
            return p;
        }
        self.inspection.get_or_init(|| {
            std::sync::Arc::new(Programs {
                inspecting: true,
                close_search: p.close_search,
                standard: Draw::compile(
                    gpu,
                    &p.layouts,
                    p.surface,
                    p.output,
                    None,
                    true,
                    p.close_search,
                ),
                own: Default::default(),
                layouts: p.layouts.clone(),
                surface: p.surface,
                output: p.output,
            })
        })
    }
}

struct Programs {
    inspecting: bool,
    /// `Shadow::close_search` of the map they read.
    close_search: bool,
    standard: Draw,
    /// For organs that carry a stage of growth, and for cones.
    own: [std::sync::OnceLock<Draw>; 2],
    layouts: [wgpu::BindGroupLayout; 4],
    surface: crate::pass::Surface,
    output: crate::pass::Surface,
}

impl Programs {
    /// The set for organs that carry this of their own, stated at first use.
    fn draw(&self, gpu: &Gpu, develops: Develops) -> &Draw {
        let own = match develops {
            Develops::Not => return &self.standard,
            Develops::Stage => &self.own[0],
            Develops::Cone => &self.own[1],
        };
        own.get_or_init(|| {
            let light = fruit::Fruit::light_layout(gpu);
            let light = Some((&light, develops));
            Draw::compile(
                gpu,
                &self.layouts,
                self.surface,
                self.output,
                light,
                self.inspecting,
                self.close_search,
            )
        })
    }
}

struct Draw {
    fruit_shadow: Option<Later<wgpu::RenderPipeline>>,
    depth: Later<wgpu::RenderPipeline>,
    pipeline: Later<wgpu::RenderPipeline>,
    dew: Option<Later<wgpu::RenderPipeline>>,
    plain: Later<wgpu::RenderPipeline>,
    clay_depth: Later<wgpu::RenderPipeline>,
    clay_pipeline: Later<wgpu::RenderPipeline>,
    clay_plain: Later<wgpu::RenderPipeline>,
    depth_fade: Later<wgpu::RenderPipeline>,
    pipeline_fade: Later<wgpu::RenderPipeline>,
}

impl Draw {
    fn compile(
        gpu: &Gpu,
        layouts: &[wgpu::BindGroupLayout; 4],
        surface: crate::pass::Surface,
        output: crate::pass::Surface,
        own: Option<(&wgpu::BindGroupLayout, Develops)>,
        inspecting: bool,
        close_search: bool,
    ) -> Self {
        let groups = layouts.each_ref().map(Some);
        let light = own.map(|(light, _)| light);
        let (device, develops) = (gpu.clone(), own.map_or(Develops::Not, |(_, own)| own));
        let shader = Module::from(move || {
            let source = crate::shaders::foliage_variant(develops);
            let mut source = crate::shaders::inspection(source, inspecting);
            if !close_search {
                source = crate::shaders::without_close_search(source);
            }
            crate::shaders::module(&device, "foliage", source)
        });
        let buffers = vertex_layout();
        let depth = crate::pass::prepass_pipeline(
            gpu,
            &groups,
            &shader,
            surface,
            &buffers,
            crate::pass::Stage {
                vertex: "vertex",
                fragment: "depth_only",
            },
            "foliage depth",
        );
        let seen = crate::pass::Stage {
            vertex: "vertex",
            fragment: "fragment_seen",
        };
        let pipeline = crate::pass::lit_pipeline(
            gpu,
            &groups,
            &shader,
            surface,
            &buffers,
            crate::pass::Depth::Seen,
            seen,
            "foliage",
        );
        let plain = crate::pass::lit_pipeline(
            gpu,
            &groups,
            &shader,
            surface,
            &buffers,
            crate::pass::Depth::Surface,
            crate::pass::Stage::LIT,
            "foliage surface",
        );
        let clay_depth = crate::pass::prepass_pipeline(
            gpu,
            &groups,
            &shader,
            output,
            &buffers,
            crate::pass::Stage {
                vertex: "vertex",
                fragment: "depth_only",
            },
            "foliage clay depth",
        );
        let clay_pipeline = crate::pass::lit_pipeline(
            gpu,
            &groups,
            &shader,
            output,
            &buffers,
            crate::pass::Depth::Seen,
            seen,
            "foliage clay",
        );
        let clay_plain = crate::pass::lit_pipeline(
            gpu,
            &groups,
            &shader,
            output,
            &buffers,
            crate::pass::Depth::Surface,
            crate::pass::Stage::LIT,
            "foliage clay surface",
        );
        let depth_fade = crate::pass::prepass_pipeline(
            gpu,
            &groups,
            &shader,
            surface,
            &buffers,
            crate::pass::Stage {
                vertex: "vertex",
                fragment: "depth_fade",
            },
            "foliage depth fade",
        );
        let fade_stage = crate::pass::Stage {
            vertex: "vertex",
            fragment: "fragment_fade",
        };
        let pipeline_fade = crate::pass::lit_pipeline(
            gpu,
            &groups,
            &shader,
            surface,
            &buffers,
            crate::pass::Depth::Seen,
            fade_stage,
            "foliage fade",
        );
        Self {
            fruit_shadow: light.map(|layout| {
                crate::depth_pipeline(
                    gpu,
                    &[groups[0], groups[1], Some(layout), groups[3]],
                    &shader,
                    "fruit_shadow",
                    &buffers,
                    "fruit shadow",
                )
            }),
            depth,
            pipeline,
            dew: surface
                .format
                .guaranteed_format_features(gpu.device.features())
                .flags
                .contains(wgpu::TextureFormatFeatureFlags::BLENDABLE)
                .then(|| {
                    crate::pass::lit_pipeline(
                        gpu,
                        &groups,
                        &shader,
                        surface,
                        &[],
                        crate::pass::Depth::Additive,
                        crate::pass::Stage {
                            vertex: "dew_vertex",
                            fragment: "dew_fragment",
                        },
                        "dew",
                    )
                }),
            plain,
            clay_depth,
            clay_pipeline,
            clay_plain,
            depth_fade,
            pipeline_fade,
        }
    }
}

/// The foliage pipeline, the buffers one tree's crown lives in, and the pass
/// that decides which level each of its leaves is drawn at.
pub struct Foliage {
    fruit: Option<fruit::Fruit>,
    programs: std::sync::Arc<Programs>,
    variants: std::sync::Arc<Variants>,
    develops: Develops,
    shadow: Later<wgpu::RenderPipeline>,
    select: Select,
    positions: Option<Held>,
    normals: Option<Held>,
    coords: Option<Held>,
    /// Every level's triangles in one index buffer, as the core packed them.
    indices: Option<Held>,
    bounds: Option<Bounds>,
    pub(crate) caster_shape: [f32; 4],
    /// Whether the element is drawn with a far card in front of its levels:
    /// the flowers' foliage, never the leaves' (fn-246).
    card: bool,
}

impl Foliage {
    #[cfg(test)]
    pub fn new(
        gpu: &Gpu,
        layout: &wgpu::BindGroupLayout,
        shadow: &crate::shadow::Shadow,
        wind: &wgpu::BindGroupLayout,
        surface: crate::pass::Surface,
        output: crate::pass::Surface,
        card: bool,
    ) -> Self {
        let pipelines = FoliagePipelines::new(gpu, layout, shadow, wind, surface, output);
        Self::with_pipelines(gpu, &pipelines, card)
    }

    pub(crate) fn with_pipelines(gpu: &Gpu, pipelines: &FoliagePipelines, card: bool) -> Self {
        Self {
            programs: pipelines.variants.normal.clone(),
            variants: pipelines.variants.clone(),
            develops: Develops::Not,
            fruit: None,
            shadow: pipelines.shadow.clone(),
            select: Select::with_shared(gpu, &pipelines.select),
            positions: None,
            normals: None,
            coords: None,
            indices: None,
            bounds: None,
            caster_shape: [0.0; 4],
            card,
        }
    }

    pub(crate) fn inspect(&mut self, gpu: &Gpu, enabled: bool) {
        if self.programs.inspecting == enabled {
            return;
        }
        let next = self.variants.of(gpu, enabled);
        next.draw(gpu, self.develops);
        self.select.inspecting = enabled;
        self.programs = next.clone();
    }

    fn program(&self) -> &Draw {
        let own = match self.develops {
            Develops::Not => return &self.programs.standard,
            Develops::Stage => &self.programs.own[0],
            Develops::Cone => &self.programs.own[1],
        };
        own.get().expect("compiled at organ submission")
    }

    pub(crate) fn developing(&self) -> bool {
        self.develops != Develops::Not
    }

    /// Lets the crown's buffers go: nothing is drawn until the next submit.
    pub(crate) fn release(&mut self) {
        self.fruit = None;
        self.select.release();
        for held in [
            &mut self.positions,
            &mut self.normals,
            &mut self.coords,
            &mut self.indices,
        ] {
            *held = None;
        }
        self.bounds = None;
    }

    /// Uploads the element once with every level's triangles, and the
    /// placements selection reads. The level asked for changes what each
    /// instance draws and nothing about how many there are.
    /// The rachis and pedicel lengths its inflorescences are sized by, and
    /// the rachis's droop (fn-253): the organ's, zero on the leaves.
    pub(crate) fn set_stalk(&mut self, rachis: f32, pedicel: f32, droop: f32) {
        self.select.set_stalk(rachis, pedicel, droop);
    }

    pub(crate) fn set_limbs(&mut self, gpu: &Gpu, limbs: &[u32]) {
        self.select.set_limbs(gpu, limbs);
    }

    pub(crate) fn set_prefix(&mut self, share: Option<f32>) {
        self.select.set_prefix(share);
    }

    pub(crate) fn set_emerge_coeff(&mut self, coeff: f32) {
        self.select.set_emerge_coeff(coeff);
    }

    pub(crate) fn set_form_variation(&mut self, value: f32) {
        self.select.set_form_variation(value);
    }

    pub fn active_instances(&self) -> u32 {
        self.select.active_instances()
    }

    pub fn prefix_share(&self) -> f32 {
        self.select.prefix_share()
    }

    pub(crate) fn shadow_prefix(&self) -> (u32, f32) {
        self.select.shadow_prefix()
    }

    #[cfg(test)]
    pub fn submit(&mut self, gpu: &Gpu, foliage: &mesh::Foliage, level: Level) -> Option<Bounds> {
        self.submit_with_prepared(gpu, foliage, level, None, None)
    }

    pub(crate) fn submit_with_prepared(
        &mut self,
        gpu: &Gpu,
        foliage: &mesh::Foliage,
        level: Level,
        masses: Option<&[f32]>,
        limbs: Option<&[u32]>,
    ) -> Option<Bounds> {
        let element = self.drawn(&foliage.element);
        self.develop(gpu, &element, &CrownHead::of(&foliage.instances));
        let crown = self
            .select
            .submit_with_prepared(gpu, foliage, &element, level, masses, limbs);
        self.submit_element(gpu, &element);
        crown
    }

    /// `submit` for a crown whose arrays follow piece by piece into
    /// `crown_buffers` (`Select::reserve_crown`).
    pub(crate) fn reserve_crown(
        &mut self,
        gpu: &Gpu,
        element: &Element,
        crown: &CrownHead,
        sizes: [u64; 4],
    ) {
        let element = self.drawn(element);
        self.develop(gpu, &element, crown);
        self.select
            .reserve_crown(gpu, &element, crown, sizes, Level::Chosen);
        self.submit_element(gpu, &element);
    }

    pub(crate) fn crown_buffers(&self) -> [Option<&wgpu::Buffer>; 4] {
        self.select.crown_buffers()
    }

    fn develop(&mut self, gpu: &Gpu, element: &Element, crown: &CrownHead) {
        self.develops = crown.develops;
        self.programs.draw(gpu, self.develops);
        self.fruit = crown
            .fruiting
            .then(|| fruit::Fruit::new(gpu, element))
            .flatten();
    }

    /// The element as this foliage draws it: the flowers' with their card.
    fn drawn<'e>(&self, element: &'e Element) -> std::borrow::Cow<'e, Element> {
        if self.card {
            crate::card::carded(element)
        } else {
            std::borrow::Cow::Borrowed(element)
        }
    }

    fn submit_element(&mut self, gpu: &Gpu, element: &telperion_core::foliage::Element) {
        self.bounds = element_bounds(&element.positions);
        self.caster_shape = caster_shape(element);
        if element.level_indices.is_empty() {
            return;
        }
        buffer::write(
            gpu,
            &mut self.positions,
            "foliage positions",
            wgpu::BufferUsages::VERTEX,
            bytemuck::cast_slice(&positions(element)),
        );
        buffer::write(
            gpu,
            &mut self.normals,
            "foliage normals",
            wgpu::BufferUsages::VERTEX,
            bytemuck::cast_slice(&normals(element)),
        );
        buffer::write(
            gpu,
            &mut self.coords,
            "foliage coordinates",
            wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::STORAGE,
            bytemuck::cast_slice(&coordinates(element)),
        );
        if let Some(coords) = &self.coords {
            self.select.set_sheets(gpu, coords.buffer());
        }
        buffer::write(
            gpu,
            &mut self.indices,
            "foliage level indices",
            wgpu::BufferUsages::INDEX,
            bytemuck::cast_slice(&element.level_indices),
        );
    }

    /// Whether `view` draws any of this. A bare tree has no leaf and no flower
    /// on it, and all the prickles its bark bears.
    fn shows(&self, view: View) -> bool {
        view != View::Bare || self.select.bears_prickles()
    }

    /// Whether `view` chooses levels here, and of what.
    fn selects(&mut self, view: View) -> bool {
        self.select.prickles_alone = view == View::Bare;
        view.selects() || view == View::Bare && self.shows(view)
    }

    pub(crate) fn prepare_dispatch(
        &mut self,
        gpu: &Gpu,
        encoder: &mut wgpu::CommandEncoder,
        camera: &Camera,
        viewport: (u32, u32),
        view: View,
    ) -> Option<u32> {
        let crown = self.selects(view);
        self.select
            .prepare_dispatch(gpu, encoder, camera, viewport, crown)
    }

    pub(crate) fn dispatch_into_pass(
        &self,
        gpu: &Gpu,
        pass: &mut wgpu::ComputePass<'_>,
        active: u32,
    ) {
        self.select.dispatch_into_pass(gpu, pass, active);
    }

    pub(crate) fn finest_triangles(&self) -> u32 {
        self.select
            .levels()
            .last()
            .map_or(0, |finest| finest.len() as u32 / 3)
    }

    /// Chooses a level for every leaf of the crown, before the frame draws
    /// any of it. The bare view has no crown to select from, only prickles, and the leaf view is one instance at one known level. The
    /// pass is still opened for a timed frame that selects nothing, so its
    /// timestamp pair is written either way.
    pub fn dispatch(
        &mut self,
        gpu: &Gpu,
        encoder: &mut wgpu::CommandEncoder,
        camera: &Camera,
        viewport: (u32, u32),
        view: View,
        timestamps: Option<wgpu::ComputePassTimestampWrites<'_>>,
    ) {
        let crown = self.selects(view);
        self.select
            .dispatch(gpu, encoder, camera, viewport, crown, timestamps);
    }

    pub fn supports_dew(&self) -> bool {
        self.program().dew.is_some()
    }

    pub fn draw_dew(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        wind: &wgpu::BindGroup,
        drops: u32,
    ) -> FrameStats {
        pass.set_pipeline(
            self.program()
                .dew
                .as_ref()
                .expect("blendable target checked before draw"),
        );
        pass.set_bind_group(3, wind, &[]);
        assert!(self.select.bind_level(pass, 0));
        pass.draw(0..6, 0..drops);
        FrameStats {
            draw_calls: 1,
            triangles: 2 * drops,
            instances: drops,
        }
    }

    /// Draws the crown this view asks for: every placement at the level
    /// selection gave it, one leaf at the origin whole, or none at all.
    ///
    /// No count comes back from the device, so the statistics are what was
    /// issued: one indirect draw per level, and the triangles they can reach
    /// between them, which is the whole crown at its finest.
    pub fn draw(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        view: View,
        wind: &wgpu::BindGroup,
    ) -> FrameStats {
        self.draw_with_fade(pass, view, wind, false)
    }

    // Include dense solid organs in the depth field that shades the receiving surface.
    fn prepass(&self, indices: usize) -> bool {
        self.casts_fruit() || self.light(indices)
    }

    /// Whether a level of so many indices is cheap enough to draw twice.
    fn light(&self, indices: usize) -> bool {
        let finest = self.select.levels().last().map_or(0, |l| l.len());
        indices as u32 / 3 <= PREPASS_MAX_COARSEST_TRIS
            && finest as u32 / 3 <= PREPASS_MAX_FINEST_TRIS
    }

    /// Binds what every draw of the crown reads, where this view has one.
    fn bind(&self, pass: &mut wgpu::RenderPass<'_>, wind: &wgpu::BindGroup) -> bool {
        let (Some(positions), Some(normals), Some(coords), Some(indices)) =
            (&self.positions, &self.normals, &self.coords, &self.indices)
        else {
            return false;
        };
        pass.set_bind_group(3, wind, &[]);
        pass.set_vertex_buffer(0, positions.live());
        pass.set_vertex_buffer(1, normals.live());
        pass.set_vertex_buffer(2, coords.live());
        pass.set_index_buffer(indices.live(), wgpu::IndexFormat::Uint32);
        true
    }

    /// Draws through `program` the levels whose index counts `of` picks:
    /// how many draws it took. A program no level is drawn through is not set.
    fn draw_levels(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        program: &Later<wgpu::RenderPipeline>,
        of: impl Fn(usize) -> bool,
    ) -> u32 {
        let mut draws = 0;
        for (level, range) in self.select.levels().iter().enumerate() {
            if !of(range.len()) {
                continue;
            }
            let Some((arguments, offset)) = self.select.arguments(level) else {
                break;
            };
            if draws == 0 {
                pass.set_pipeline(program);
            }
            if !self.select.bind_level(pass, level) {
                break;
            }
            pass.draw_indexed_indirect(arguments, offset);
            draws += 1;
        }
        draws
    }

    /// What `draws` of the whole crown are counted as.
    fn drawn_crown(&self, draws: u32) -> FrameStats {
        let instances = self.select.instances();
        FrameStats {
            draw_calls: draws,
            triangles: self.finest_triangles().saturating_mul(instances),
            instances,
        }
    }

    /// Depth prepass only for prepass-eligible foliage levels (used before SSAO).
    pub(crate) fn draw_depth(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        view: View,
        wind: &wgpu::BindGroup,
    ) -> FrameStats {
        if !self.shows(view) || view == View::Leaf || !self.bind(pass, wind) {
            return FrameStats::default();
        }
        FrameStats {
            draw_calls: self.draw_levels(pass, &self.program().depth, |l| self.prepass(l)),
            triangles: 0,
            instances: 0,
        }
    }

    /// Lit pass after `draw_depth`. A dense level that pass left out lays its
    /// depth here, after the screen's shade was read, which it must not
    /// change. Shading a leaf costs far more than placing it, so in either
    /// case only the nearest one is shaded.
    pub(crate) fn draw_lit(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        view: View,
        wind: &wgpu::BindGroup,
    ) -> FrameStats {
        if !self.shows(view) || !self.bind(pass, wind) {
            return FrameStats::default();
        }
        let program = self.program();
        let laid = self.draw_levels(pass, &program.depth, |l| !self.prepass(l));
        self.drawn_crown(laid + self.draw_levels(pass, &program.pipeline, |_| true))
    }

    /// Direct-to-output Clay draw, bypassing `Rgba16Float`: the clay room has no
    /// light to keep a float picture for. Clay is cheap to shade, so a dense
    /// level is drawn once.
    pub(crate) fn draw_clay(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        view: View,
        wind: &wgpu::BindGroup,
    ) -> FrameStats {
        if !self.shows(view) || !self.bind(pass, wind) {
            return FrameStats::default();
        }
        let program = self.program();
        let mut draws = self.draw_levels(pass, &program.clay_plain, |l| !self.light(l));
        for pipeline in [&program.clay_depth, &program.clay_pipeline] {
            draws += self.draw_levels(pass, pipeline, |l| self.light(l));
        }
        self.drawn_crown(draws)
    }

    pub(crate) fn draw_with_fade(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        view: View,
        wind: &wgpu::BindGroup,
        crossfade: bool,
    ) -> FrameStats {
        if !self.shows(view) || !self.bind(pass, wind) {
            return FrameStats::default();
        }
        let program = self.program();
        if view == View::Leaf {
            let Some(finest) = self.select.levels().last().cloned() else {
                return FrameStats::default();
            };
            pass.set_pipeline(&program.plain);
            self.select.bind_leaf(pass);
            pass.draw_indexed(finest, 0, 0..1);
            return FrameStats {
                draw_calls: 1,
                triangles: self.finest_triangles(),
                instances: 1,
            };
        }
        let pipelines = if crossfade {
            [&program.depth_fade, &program.pipeline_fade]
        } else {
            [&program.depth, &program.pipeline]
        };
        self.drawn_crown(
            pipelines
                .into_iter()
                .map(|pipeline| self.draw_levels(pass, pipeline, |_| true))
                .sum(),
        )
    }

    /// The programs a crown still to come is drawn through, by what its organs
    /// carry of their own.
    #[cfg(target_arch = "wasm32")]
    pub(crate) fn expected<'a>(&'a self, gpu: &Gpu, develops: Develops, needs: &mut Needs<'a>) {
        let program = self.programs.draw(gpu, develops);
        needs.extend([&self.shadow, &program.depth, &program.pipeline].map(|p| p as &dyn Needed));
        needs.extend(self.select.programs());
    }

    /// The programs this crown is drawn through in `view`.
    #[cfg(any(test, target_arch = "wasm32"))]
    pub(crate) fn needs<'a>(&'a self, view: View, dew: bool, needs: &mut Needs<'a>) {
        if self.positions.is_none() || !self.shows(view) {
            return;
        }
        let program = self.program();
        if view == View::Leaf {
            needs.push(&program.plain);
            return;
        }
        needs.push(&self.shadow);
        needs.extend(self.select.programs());
        if view == View::Clay {
            let levels = self.select.levels();
            if levels.iter().any(|l| self.light(l.len())) {
                needs.push(&program.clay_depth);
                needs.push(&program.clay_pipeline);
            }
            if levels.iter().any(|l| !self.light(l.len())) {
                needs.push(&program.clay_plain);
            }
        } else {
            needs.push(&program.depth);
            needs.push(&program.pipeline);
        }
        if self.casts_fruit() {
            needs.extend(program.fruit_shadow.as_ref().map(|p| p as &dyn Needed));
        }
        if dew {
            needs.extend(program.dew.as_ref().map(|p| p as &dyn Needed));
        }
    }

    /// Writes a fixed stride of the placement buffer at the coarsest level.
    /// The light uniform gives the shader the same stride and its square-root
    /// scale, so the sun needs neither a compacted list nor camera selection.
    pub fn draw_shadow(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        stride: u32,
        wind: &wgpu::BindGroup,
        cutout: &wgpu::BindGroup,
    ) {
        let (Some(positions), Some(indices), Some(coords), Some(normals)) =
            (&self.positions, &self.indices, &self.coords, &self.normals)
        else {
            return;
        };
        let Some(coarsest) = self.select.levels().first().cloned() else {
            return;
        };
        pass.set_pipeline(&self.shadow);
        if !self.select.bind_level(pass, 0) {
            return;
        }
        pass.set_bind_group(2, wind, &[]);
        pass.set_bind_group(3, cutout, &[]);
        pass.set_vertex_buffer(0, positions.live());
        pass.set_vertex_buffer(1, normals.live());
        pass.set_vertex_buffer(2, coords.live());
        pass.set_index_buffer(indices.live(), wgpu::IndexFormat::Uint32);
        pass.draw_indexed(coarsest, 0, 0..self.caster_instances(stride));
    }

    pub(crate) fn effective_caster_stride(&self, stride: u32) -> u32 {
        let active = self.select.shadow_prefix().0;
        if active == 0 {
            0
        } else {
            stride.max(1).min(active)
        }
    }

    pub(crate) fn caster_instances(&self, stride: u32) -> u32 {
        let active = self.select.shadow_prefix().0;
        if active == 0 {
            0
        } else {
            active.div_ceil(self.effective_caster_stride(stride))
        }
    }

    /// The element's bounds at the origin, which frames the leaf view.
    pub fn bounds(&self) -> Option<Bounds> {
        self.bounds
    }

    /// Total GPU buffer bytes held by this crown and its selection state.
    pub(crate) fn bytes(&self) -> u64 {
        let elem = [&self.positions, &self.normals, &self.coords, &self.indices]
            .into_iter()
            .flatten()
            .map(|h| h.buffer().size())
            .sum::<u64>();
        elem + self.select.bytes() + self.fruit_bytes()
    }

    /// The live placement range, for a caller that wants to see what went up.
    pub fn region(&self) -> Option<Region> {
        self.select.region()
    }

    /// What the last frame's selection counted per level, the unseen bucket
    /// last. A stall on the device: a check and a record, not a frame's work.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn counted(&self, gpu: &Gpu) -> Option<Vec<u32>> {
        self.select.counted(gpu)
    }
}

#[cfg(test)]
mod tests {
    use telperion_core::foliage::ElementParams;
    use telperion_core::pipeline::executor;

    use super::*;

    #[test]
    fn a_notched_leaf_is_drawn_with_the_foot_that_turns() {
        let leaf = ElementParams {
            cordation: 0.3,
            ..ElementParams::default()
        };
        let element = executor::element(leaf).expect("the core built a leaf");
        let (coords, _) = telperion_materials::frame::template(&element);
        assert!(coords[0] > element.coords[0]);
        let drawn = coordinates(&element);
        let each = drawn.chunks_exact(COORD_FLOATS).zip(coords.chunks_exact(2));
        assert!(each.into_iter().all(|(drawn, on)| drawn[..2] == *on));
    }

    #[test]
    fn a_leaf_carries_a_normal_off_its_own_face() {
        let element = executor::element(ElementParams::default()).expect("the core built a leaf");
        let normals = normals(&element);
        assert_eq!(normals.len(), element.positions.len() * 3);
        for normal in normals.as_chunks::<3>().0 {
            let length = normal.iter().map(|v| v * v).sum::<f32>().sqrt();
            assert!(
                (length - 1.0).abs() < 1e-4,
                "{normal:?} is not a unit normal"
            );
        }
        // A leaf faces +Z, so every normal leans that way rather than along
        // the leaf's own axis; a normal that did not would flat-shade the cup.
        let facing = normals
            .as_chunks::<3>()
            .0
            .iter()
            .filter(|n| n[2] > 0.5)
            .count();
        assert!(facing > 0, "no normal faces the leaf's own front");
    }

    #[test]
    fn an_element_at_the_origin_bounds_itself() {
        let element = executor::element(ElementParams::default()).expect("the core built a leaf");
        let bounds = element_bounds(&element.positions).expect("a leaf has vertices");
        assert!(bounds.max.y > bounds.min.y, "the leaf has no length");
        assert!(bounds.max.x > bounds.min.x, "the leaf has no width");
        assert_eq!(element_bounds(&[]), None);
    }

    #[test]
    fn small_active_prefix_clamps_caster_stride_instead_of_dropping_shadows() {
        let Ok(gpu) = pollster::block_on(Gpu::request(None)) else {
            return;
        };
        let surface = crate::pass::Surface {
            format: crate::STILL_FORMAT,
            samples: 1,
        };
        let atlas = crate::material_atlas::MaterialAtlas::new(&gpu);
        let shadow = crate::shadow::Shadow::new(&gpu, &atlas);
        let scene = crate::scene::Scene::new(&gpu, surface, surface, &shadow);
        let wind = crate::wind::WindGpu::new(&gpu);
        let mut foliage = Foliage::new(
            &gpu,
            scene.layout(),
            &shadow,
            wind.layout(),
            surface,
            surface,
            false,
        );
        let element = executor::element(ElementParams::default()).expect("element");
        let mut instances =
            telperion_core::foliage::Instances::new(telperion_core::foliage::Reference::spanning(
                Vec3::new(-1.0, 0.0, -1.0),
                Vec3::new(1.0, 2.0, 1.0),
            ));
        let identity = [
            1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 1.0,
        ];
        for _ in 0..100 {
            instances.push(&identity);
        }
        foliage.submit(&gpu, &mesh::Foliage { element, instances }, Level::Chosen);
        // 4% of 100 leaves => active = 4, smaller than stride = 8.
        foliage.set_prefix(Some(0.04));
        assert_eq!(foliage.shadow_prefix().0, 4);
        assert_eq!(foliage.effective_caster_stride(8), 4);
        assert_eq!(foliage.caster_instances(8), 1);
        assert_eq!(foliage.effective_caster_stride(0), 1);
        assert_eq!(foliage.caster_instances(0), 4);
        foliage.release();
        assert_eq!(foliage.effective_caster_stride(8), 0);
        assert_eq!(foliage.caster_instances(8), 0);
    }
}
