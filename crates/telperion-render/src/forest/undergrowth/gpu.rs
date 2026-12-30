//! The undergrowth on the device: the pipelines it is drawn through, each
//! kind's uniform, the plants tessellated from their curves for every view
//! (`curve_arena/floor.rs`), and the layers still drawn as one shared mesh.
use bytemuck::{Pod, Zeroable};
use wgpu::util::DeviceExt;

use super::{
    beds::{self, Bed, Sight},
    blades::{self, Kind},
    mesh::{self, GrowthMesh},
    UndergrowthData,
};
use crate::{
    buffer::Owned,
    device::{Gpu, RenderError, Result},
    forest::{
        batch::ForestBatch,
        curve_arena::{CurvePointGpu, FloorJobs, ForestCurveArena, VERTEX_BYTES},
        reflection::WATER_PLANE,
        ForestStats,
    },
    later::{Later, Module},
    pass::{depth_pipeline, Stage, Surface},
    scene::DEPTH_FORMAT,
    shaders,
};

const VERTEX_ATTRS: [wgpu::VertexAttribute; 4] =
    wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32, 2 => Float32x3, 3 => Float32];
const INSTANCE_ATTRS: [wgpu::VertexAttribute; 2] =
    wgpu::vertex_attr_array![4 => Float32x4, 5 => Float32x4];
/// A drawn blade's point (`write_blade` in shaders/forest_blade.wgsl).
const BLADE_ATTRS: [wgpu::VertexAttribute; 5] = wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Float32x2, 3 => Float32x2, 4 => Float32];
const CASTER_ATTRS: [wgpu::VertexAttribute; 1] = wgpu::vertex_attr_array![0 => Float32x3];
const STRIDE: u64 = 32;
/// The kinds, in the order of `UndergrowthData::layers`.
const TUFTS: usize = 0;
const FRONDS: usize = 1;
const REEDS: usize = 2;
const STONES: usize = 3;
const NAMES: [&str; 4] = [
    "undergrowth tufts",
    "undergrowth fronds",
    "undergrowth reeds",
    "undergrowth stones",
];

/// What one kind is drawn as (`64` bytes): `fade` = `(fade_start_m,
/// fade_end_m, translucency, kind)`, `root` = root colour and sway, `tip` =
/// tip colour and the water's height, `accent` = the tips' warm colour
/// (a stone's moss).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
struct KindUniform {
    fade: [f32; 4],
    root: [f32; 4],
    tip: [f32; 4],
    accent: [f32; 4],
}

/// The four kinds' looks in linear albedo: damp dark-green roots rising to
/// sunlit green with straw tips; cool fern green; rush green to ochre;
/// cool and warm granite under emerald moss.
fn kinds() -> [KindUniform; 4] {
    let water = WATER_PLANE as f32;
    let kind =
        |fade: [f32; 3], id: f32, root: [f32; 4], tip: [f32; 3], accent: [f32; 3]| KindUniform {
            fade: [fade[0], fade[1], fade[2], id],
            root,
            tip: [tip[0], tip[1], tip[2], water],
            accent: [accent[0], accent[1], accent[2], 0.0],
        };
    [
        kind(
            [58.0, 96.0, 0.9],
            0.0,
            [0.040, 0.062, 0.020, 0.55],
            [0.118, 0.172, 0.050],
            [0.255, 0.205, 0.090],
        ),
        kind(
            [54.0, 90.0, 1.1],
            1.0,
            [0.026, 0.058, 0.022, 0.22],
            [0.072, 0.138, 0.046],
            [0.135, 0.150, 0.052],
        ),
        kind(
            [72.0, 118.0, 0.7],
            2.0,
            [0.038, 0.066, 0.030, 0.75],
            [0.150, 0.148, 0.060],
            [0.290, 0.225, 0.100],
        ),
        kind(
            [1.0e5, 1.0e5, 0.0],
            3.0,
            [0.150, 0.152, 0.158, 0.0],
            [0.205, 0.182, 0.150],
            [0.052, 0.085, 0.030],
        ),
    ]
}

/// The pipelines every layer shares, compiled once: plants and stones lit
/// into the frame and at one sample into the creek's mirror, and stones
/// into the near shadow cascade.
pub(crate) struct UndergrowthPipelines {
    kind_layout: wgpu::BindGroupLayout,
    plant: Later<wgpu::RenderPipeline>,
    blade: Later<wgpu::RenderPipeline>,
    blade_mirror: Later<wgpu::RenderPipeline>,
    stone: Later<wgpu::RenderPipeline>,
    stone_mirror: Later<wgpu::RenderPipeline>,
    stone_caster: Later<wgpu::RenderPipeline>,
}

fn layouts(attributes: &[wgpu::VertexAttribute]) -> [Option<wgpu::VertexBufferLayout<'_>>; 2] {
    [
        Some(wgpu::VertexBufferLayout {
            array_stride: STRIDE,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes,
        }),
        Some(wgpu::VertexBufferLayout {
            array_stride: STRIDE,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &INSTANCE_ATTRS,
        }),
    ]
}

/// What a drawn blade's points come in.
fn blade_layout() -> [Option<wgpu::VertexBufferLayout<'static>>; 1] {
    [Some(wgpu::VertexBufferLayout {
        array_stride: VERTEX_BYTES,
        step_mode: wgpu::VertexStepMode::Vertex,
        attributes: &BLADE_ATTRS,
    })]
}

#[allow(clippy::too_many_arguments)]
fn lit(
    gpu: &Gpu,
    layout: &wgpu::PipelineLayout,
    module: &Module,
    curved: bool,
    surface: Surface,
    stage: Stage,
    cull: Option<wgpu::Face>,
    label: &'static str,
) -> Later<wgpu::RenderPipeline> {
    let (layout, module) = (layout.clone(), module.clone());
    Later::render(
        gpu,
        label,
        Box::new(move |told| {
            let (blade, mesh) = (blade_layout(), layouts(&VERTEX_ATTRS));
            told(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(&layout),
                vertex: wgpu::VertexState {
                    module: &module,
                    entry_point: Some(stage.vertex),
                    compilation_options: Default::default(),
                    buffers: if curved { &blade } else { &mesh },
                },
                fragment: Some(wgpu::FragmentState {
                    module: &module,
                    entry_point: Some(stage.fragment),
                    compilation_options: Default::default(),
                    targets: &[Some(surface.format.into())],
                }),
                primitive: wgpu::PrimitiveState {
                    cull_mode: cull,
                    ..Default::default()
                },
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: DEPTH_FORMAT,
                    depth_write_enabled: Some(true),
                    depth_compare: Some(wgpu::CompareFunction::LessEqual),
                    stencil: Default::default(),
                    bias: Default::default(),
                }),
                multisample: wgpu::MultisampleState {
                    count: surface.samples,
                    ..Default::default()
                },
                multiview_mask: None,
                cache: None,
            })
        }),
    )
}

impl UndergrowthPipelines {
    pub(crate) fn new(
        gpu: &Gpu,
        scene_layout: &wgpu::BindGroupLayout,
        shadow_layout: &wgpu::BindGroupLayout,
        batch: &ForestBatch,
        surface: Surface,
    ) -> Self {
        let module = Module::new(gpu, "forest undergrowth", shaders::forest_undergrowth);
        let kind_layout = gpu
            .device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("undergrowth kind"),
                entries: &[wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                }],
            });
        let layout = gpu
            .device
            .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("forest undergrowth"),
                bind_group_layouts: &[Some(scene_layout), Some(&kind_layout), Some(shadow_layout)],
                immediate_size: 0,
            });
        let mirror = Surface {
            format: surface.format,
            samples: 1,
        };
        let stage = |vertex, fragment| Stage { vertex, fragment };
        let back = Some(wgpu::Face::Back);
        let plant_stage = stage("vertex", "fragment");
        let blade_stage = stage("blade_vertex", "fragment");
        let blade_mirror_stage = stage("blade_vertex", "mirror_fragment");
        let stone_stage = stage("stone_vertex", "stone_fragment");
        let stone_mirror_stage = stage("stone_vertex", "stone_mirror_fragment");
        Self {
            plant: lit(
                gpu,
                &layout,
                &module,
                false,
                surface,
                plant_stage,
                None,
                "undergrowth",
            ),
            blade: lit(
                gpu,
                &layout,
                &module,
                true,
                surface,
                blade_stage,
                None,
                "undergrowth blades",
            ),
            blade_mirror: lit(
                gpu,
                &layout,
                &module,
                true,
                mirror,
                blade_mirror_stage,
                None,
                "undergrowth blades mirror",
            ),
            stone: lit(
                gpu,
                &layout,
                &module,
                false,
                surface,
                stone_stage,
                back,
                "undergrowth stones",
            ),
            stone_mirror: lit(
                gpu,
                &layout,
                &module,
                false,
                mirror,
                stone_mirror_stage,
                back,
                "undergrowth stones mirror",
            ),
            stone_caster: depth_pipeline(
                gpu,
                &[Some(batch.shadow_light_layout())],
                &batch.shadow_module,
                "stone",
                &layouts(&CASTER_ATTRS),
                "undergrowth stones shadow",
            ),
            kind_layout,
        }
    }
}

/// One layer drawn as a shared mesh: its instances, bed by bed, up to `far`
/// metres away.
struct Layer {
    vertices: Owned,
    indices: Owned,
    index_count: u32,
    group: wgpu::BindGroup,
    instances: Option<(Owned, u32)>,
    beds: Vec<Bed>,
    far: f32,
}

/// One kind drawn from its curves: the plants in the arena's page of the same
/// place, from row `first` on.
struct Blades {
    kind: Kind,
    first: u32,
    sway: f32,
    beds: Vec<Bed>,
    group: wgpu::BindGroup,
}

/// Every layer uploaded, ready to draw.
pub(crate) struct UndergrowthGpu {
    blades: Vec<Blades>,
    fronds: Layer,
    stones: Layer,
    kinds: Vec<Owned>,
}

/// How many instances a layer of this length draws, by name when its
/// buffer would pass the device's largest.
fn fit(limits: &wgpu::Limits, name: &'static str, count: usize) -> Result<u32> {
    let bytes = (count as u64).checked_mul(STRIDE).unwrap_or(u64::MAX);
    let limit = limits.max_buffer_size.min(u64::from(u32::MAX) * STRIDE);
    if bytes > limit {
        return Err(RenderError::Oversize {
            buffer: name,
            bytes,
            limit,
        });
    }
    Ok(count as u32)
}

impl UndergrowthGpu {
    /// The layers, and the rows of each kind that is drawn from its curves for
    /// the arena to hold (`ForestCurveArena::set_floor`).
    pub(crate) fn upload(
        gpu: &Gpu,
        pipelines: &UndergrowthPipelines,
        data: &UndergrowthData,
    ) -> Result<(Self, Vec<Vec<CurvePointGpu>>)> {
        let limits = gpu.device.limits();
        let init = |label: &str, contents: &[u8], usage| {
            let desc = wgpu::util::BufferInitDescriptor {
                label: Some(label),
                contents,
                usage,
            };
            Owned::new(gpu, gpu.device.create_buffer_init(&desc))
        };
        let looks = kinds();
        let uniforms: Vec<Owned> = (looks.iter())
            .map(|look| {
                let bytes = bytemuck::bytes_of(look);
                init("undergrowth kind", bytes, wgpu::BufferUsages::UNIFORM)
            })
            .collect();
        let group = |i: usize| {
            gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("undergrowth kind"),
                layout: &pipelines.kind_layout,
                entries: &[wgpu::BindGroupEntry {
                    binding: 0,
                    resource: uniforms[i].as_entire_binding(),
                }],
            })
        };
        let layer = |i: usize, shape: &GrowthMesh| -> Result<Layer> {
            let count = fit(&limits, NAMES[i], data.layers()[i].len())?;
            let (placed, beds) = beds::lay(data.layers()[i], shape.reach());
            let bytes = bytemuck::cast_slice(&placed);
            Ok(Layer {
                vertices: init(
                    "undergrowth mesh",
                    bytemuck::cast_slice(&shape.vertices),
                    wgpu::BufferUsages::VERTEX,
                ),
                indices: init(
                    "undergrowth mesh indices",
                    bytemuck::cast_slice(&shape.indices),
                    wgpu::BufferUsages::INDEX,
                ),
                index_count: shape.indices.len() as u32,
                group: group(i),
                instances: (count > 0)
                    .then(|| (init(NAMES[i], bytes, wgpu::BufferUsages::VERTEX), count)),
                beds,
                far: looks[i].fade[1],
            })
        };
        let mut blades = Vec::new();
        let mut pages = Vec::new();
        for (i, shape) in [(TUFTS, blades::tuft()), (REEDS, blades::reed())] {
            let [near, far, ..] = looks[i].fade;
            let kind = Kind {
                blades: shape,
                fade: [near, far],
                mirrored: i == REEDS,
            };
            let (placed, beds) = beds::lay(data.layers()[i], kind.reach());
            let (rows, first) = kind.rows(&placed);
            pages.push(rows);
            blades.push(Blades {
                kind,
                first,
                sway: looks[i].root[3],
                beds,
                group: group(i),
            });
        }
        let growth = Self {
            blades,
            fronds: layer(FRONDS, &mesh::frond())?,
            stones: layer(STONES, &mesh::stone())?,
            kinds: uniforms,
        };
        Ok((growth, pages))
    }

    /// Bytes the undergrowth holds on the device beside its curves.
    pub(crate) fn bytes(&self) -> u64 {
        let layers = [&self.fronds, &self.stones].map(|layer| {
            let instances = layer.instances.as_ref().map_or(0, |(b, _)| b.size());
            layer.vertices.size() + layer.indices.size() + instances
        });
        let kinds = self.kinds.iter().map(|kind| kind.size());
        layers.into_iter().chain(kinds).sum()
    }

    /// What each kind of blade draws in this wind: the beds `eye` or, where it
    /// is mirrored, the creek's eye holds.
    pub(crate) fn jobs(&self, eye: Sight, creek: Option<Sight>, wind: f32) -> Vec<FloorJobs> {
        let sights: Vec<Sight> = [eye].into_iter().chain(creek).collect();
        let jobs = self.blades.iter().map(|blades| {
            let kind = &blades.kind;
            let sights = &sights[..if kind.mirrored { sights.len() } else { 1 }];
            let runs = beds::runs(sights, &blades.beds, kind.fade[1]);
            kind.jobs(blades.first, &runs, wind * blades.sway)
        });
        jobs.collect()
    }

    fn draw_layer(
        layer: &Layer,
        sight: &Sight,
        pass: &mut wgpu::RenderPass<'_>,
        stats: &mut ForestStats,
    ) {
        let Some((instances, _)) = layer.instances.as_ref() else {
            return;
        };
        pass.set_bind_group(1, &layer.group, &[]);
        pass.set_vertex_buffer(0, layer.vertices.slice(..));
        pass.set_vertex_buffer(1, instances.slice(..));
        pass.set_index_buffer(layer.indices.slice(..), wgpu::IndexFormat::Uint32);
        for run in beds::runs(std::slice::from_ref(sight), &layer.beds, layer.far) {
            stats.draw_calls += 1;
            let triangles = (layer.index_count / 3).saturating_mul(run.len() as u32);
            stats.triangles = stats.triangles.saturating_add(triangles);
            pass.draw_indexed(0..layer.index_count, 0, run);
        }
    }

    /// Draws the kinds `wanted` as the arena holds their curves now, and how
    /// many triangles that was when last heard.
    fn draw_blades(
        &self,
        wanted: impl Fn(&Kind) -> bool,
        curves: &ForestCurveArena,
        pass: &mut wgpu::RenderPass<'_>,
        stats: &mut ForestStats,
    ) -> u32 {
        let mut drawn = 0u32;
        for (i, blades) in self.blades.iter().enumerate() {
            let Some((vertices, indices, args, triangles)) =
                curves.floor_target(i).filter(|_| wanted(&blades.kind))
            else {
                continue;
            };
            pass.set_bind_group(1, &blades.group, &[]);
            pass.set_vertex_buffer(0, vertices.slice(..));
            pass.set_index_buffer(indices.slice(..), wgpu::IndexFormat::Uint32);
            pass.draw_indexed_indirect(args, 0);
            stats.draw_calls += 1;
            stats.triangles = stats.triangles.saturating_add(triangles);
            drawn = drawn.saturating_add(triangles);
        }
        drawn
    }

    /// Draws every layer in `sight` lit into the frame, plants then stones, under the
    /// scene's group and the forest's two shadow cascades; how many triangles
    /// of it are the curves'.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn draw(
        &self,
        pipelines: &UndergrowthPipelines,
        curves: &ForestCurveArena,
        pass: &mut wgpu::RenderPass<'_>,
        scene: &wgpu::BindGroup,
        shadow: &wgpu::BindGroup,
        sight: &Sight,
        stats: &mut ForestStats,
    ) -> u32 {
        pass.set_bind_group(0, scene, &[]);
        pass.set_bind_group(2, shadow, &[]);
        pass.set_pipeline(&pipelines.blade);
        let drawn = self.draw_blades(|_| true, curves, pass, stats);
        pass.set_pipeline(&pipelines.plant);
        Self::draw_layer(&self.fronds, sight, pass, stats);
        pass.set_pipeline(&pipelines.stone);
        Self::draw_layer(&self.stones, sight, pass, stats);
        drawn
    }

    /// Draws the reeds and stones above the water into the creek's mirror.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn draw_mirror(
        &self,
        pipelines: &UndergrowthPipelines,
        curves: &ForestCurveArena,
        pass: &mut wgpu::RenderPass<'_>,
        scene: &wgpu::BindGroup,
        shadow: &wgpu::BindGroup,
        sight: &Sight,
        stats: &mut ForestStats,
    ) {
        pass.set_bind_group(0, scene, &[]);
        pass.set_bind_group(2, shadow, &[]);
        pass.set_pipeline(&pipelines.blade_mirror);
        self.draw_blades(|kind| kind.mirrored, curves, pass, stats);
        pass.set_pipeline(&pipelines.stone_mirror);
        Self::draw_layer(&self.stones, sight, pass, stats);
    }

    /// Whether the floor carries any shadow-casting stones.
    pub(crate) fn has_stones(&self) -> bool {
        self.stones.instances.is_some()
    }

    /// Draws the stones depth-only into a shadow map under this light.
    pub(crate) fn draw_caster(
        &self,
        pipelines: &UndergrowthPipelines,
        pass: &mut wgpu::RenderPass<'_>,
        light: &wgpu::BindGroup,
    ) {
        let layer = &self.stones;
        let Some((instances, count)) = layer.instances.as_ref() else {
            return;
        };
        pass.set_pipeline(&pipelines.stone_caster);
        pass.set_bind_group(0, light, &[]);
        pass.set_vertex_buffer(0, layer.vertices.slice(..));
        pass.set_vertex_buffer(1, instances.slice(..));
        pass.set_index_buffer(layer.indices.slice(..), wgpu::IndexFormat::Uint32);
        pass.draw_indexed(0..layer.index_count, 0, 0..*count);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_layer_past_the_device_is_refused_by_name_with_its_bytes() {
        let limits = wgpu::Limits {
            max_buffer_size: 3_200,
            ..wgpu::Limits::default()
        };
        assert_eq!(fit(&limits, NAMES[0], 100).unwrap(), 100);
        let refused = fit(&limits, NAMES[3], 101).unwrap_err().to_string();
        assert!(refused.contains("undergrowth stones"), "{refused}");
        assert!(refused.contains("3232"), "{refused}");
        assert_eq!(size_of::<KindUniform>(), 64);
        let looks = kinds();
        assert!(looks[..STONES].iter().all(|k| k.fade[0] < k.fade[1]));
        assert!(looks.iter().all(|k| k.tip[3] == WATER_PLANE as f32));
    }
}
