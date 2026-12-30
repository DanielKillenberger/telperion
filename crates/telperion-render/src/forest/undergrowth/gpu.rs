//! The undergrowth on the device: the pipelines it is drawn through, and
//! each layer's shared mesh, its kind's uniform and its instance buffer.
use bytemuck::{Pod, Zeroable};
use wgpu::util::DeviceExt;

use super::{mesh, patches, UndergrowthData, UndergrowthInstance};
use crate::{
    buffer::Owned,
    device::{Gpu, RenderError, Result},
    forest::{batch::ForestBatch, reflection::WATER_PLANE, ForestStats},
    later::{Later, Module},
    pass::{depth_pipeline, Stage, Surface},
    scene::DEPTH_FORMAT,
    shaders,
};

const VERTEX_ATTRS: [wgpu::VertexAttribute; 4] =
    wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32, 2 => Float32x3, 3 => Float32];
const PLANT_ATTRS: [wgpu::VertexAttribute; 5] = wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32, 2 => Float32x3, 3 => Float32, 6 => Float32x3];
const INSTANCE_ATTRS: [wgpu::VertexAttribute; 2] =
    wgpu::vertex_attr_array![4 => Float32x4, 5 => Float32x4];
const CASTER_ATTRS: [wgpu::VertexAttribute; 1] = wgpu::vertex_attr_array![0 => Float32x3];
const STRIDE: u64 = 32;
/// The stones' layer; the three before it are plants.
const STONES: usize = 3;
/// The reeds' layer, which the creek mirrors with the stones.
const REEDS: usize = 2;
const NAMES: [&str; 4] = [
    "undergrowth tufts",
    "undergrowth fronds",
    "undergrowth reeds",
    "undergrowth stones",
];

/// What one kind is drawn as (`64` bytes): `fade` = `(fade_start_m,
/// fade_end_m, translucency, kind)`, `root` = root colour and sway, `tip` =
/// tip colour and the water's height, `accent` = the tips' warm colour
/// (a stone's moss). Its fourth component marks multisampled grass ribbons.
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
    multisampled: bool,
    kind_layout: wgpu::BindGroupLayout,
    plant: Later<wgpu::RenderPipeline>,
    ribbon: Later<wgpu::RenderPipeline>,
    plant_mirror: Later<wgpu::RenderPipeline>,
    stone: Later<wgpu::RenderPipeline>,
    stone_mirror: Later<wgpu::RenderPipeline>,
    stone_depth: Later<wgpu::RenderPipeline>,
    stone_caster: Later<wgpu::RenderPipeline>,
}

// Only multisampled grass needs the distance from the blade axis.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct PlantVertex {
    vertex: mesh::UndergrowthVertex,
    edge: [f32; 3],
}

fn layouts(
    attributes: &[wgpu::VertexAttribute],
    stride: u64,
) -> [Option<wgpu::VertexBufferLayout<'_>>; 2] {
    [
        Some(wgpu::VertexBufferLayout {
            array_stride: stride,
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

fn lit(
    gpu: &Gpu,
    layout: &wgpu::PipelineLayout,
    module: &Module,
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
            let plants = matches!(stage.vertex, "vertex" | "ribbon");
            let buffers = if stage.vertex == "ribbon" {
                layouts(&PLANT_ATTRS, size_of::<PlantVertex>() as u64)
            } else {
                layouts(&VERTEX_ATTRS, STRIDE)
            };
            told(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(&layout),
                vertex: wgpu::VertexState {
                    module: &module,
                    entry_point: Some(stage.vertex),
                    compilation_options: Default::default(),
                    buffers: &buffers,
                },
                fragment: (stage.fragment != "depth_only").then_some(wgpu::FragmentState {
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
                    alpha_to_coverage_enabled: plants && surface.samples > 1,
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
        let plant_mirror_stage = stage("vertex", "mirror_fragment");
        let stone_stage = stage("stone_vertex", "stone_fragment");
        let stone_mirror_stage = stage("stone_vertex", "stone_mirror_fragment");
        Self {
            multisampled: surface.samples > 1,
            plant: lit(
                gpu,
                &layout,
                &module,
                surface,
                plant_stage,
                None,
                "undergrowth",
            ),
            ribbon: lit(
                gpu,
                &layout,
                &module,
                surface,
                stage("ribbon", "fragment"),
                None,
                "undergrowth ribbons",
            ),
            plant_mirror: lit(
                gpu,
                &layout,
                &module,
                mirror,
                plant_mirror_stage,
                None,
                "undergrowth mirror",
            ),
            stone: lit(
                gpu,
                &layout,
                &module,
                surface,
                stone_stage,
                back,
                "undergrowth stones",
            ),
            stone_mirror: lit(
                gpu,
                &layout,
                &module,
                mirror,
                stone_mirror_stage,
                back,
                "undergrowth stones mirror",
            ),
            stone_depth: lit(
                gpu,
                &layout,
                &module,
                surface,
                stage("stone_vertex", "depth_only"),
                back,
                "woodland stones and litter depth",
            ),
            stone_caster: depth_pipeline(
                gpu,
                &[Some(batch.shadow_light_layout())],
                &batch.shadow_module,
                "stone",
                &layouts(&CASTER_ATTRS, STRIDE),
                "undergrowth stones shadow",
            ),
            kind_layout,
        }
    }
}

/// One layer on the device: its shared mesh, its kind and its instances.
struct Layer {
    ribbon: bool,
    vertices: Owned,
    indices: Owned,
    index_count: u32,
    kind: Owned,
    group: wgpu::BindGroup,
    instances: Option<(Owned, u32)>,
    patches: Vec<patches::Patch>,
}

/// Every layer uploaded, ready to draw.
pub(crate) struct UndergrowthGpu {
    layers: Vec<Layer>,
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
    pub(crate) fn upload(
        gpu: &Gpu,
        pipelines: &UndergrowthPipelines,
        data: &UndergrowthData,
        litter: Option<&mesh::GrowthMesh>,
    ) -> Result<Self> {
        let limits = gpu.device.limits();
        let counts = data
            .layers()
            .iter()
            .zip(NAMES)
            .map(|(layer, name)| fit(&limits, name, layer.len()))
            .collect::<Result<Vec<u32>>>()?;
        let init = |label: &str, contents: &[u8], usage| {
            Owned::new(
                gpu,
                gpu.device
                    .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                        label: Some(label),
                        contents,
                        usage,
                    }),
            )
        };
        let (tuft, frond) = if litter.is_some() {
            (mesh::woodland_tuft(), mesh::woodland_herb())
        } else {
            (mesh::tuft(), mesh::frond())
        };
        let meshes = [tuft, frond, mesh::reed(), mesh::stone()];
        let mut layers = Vec::with_capacity(5);
        let mut add = |shape: &mesh::GrowthMesh,
                       kind: KindUniform,
                       placed: &[UndergrowthInstance],
                       name: &str,
                       count| {
            // Only the woodland grasses. Overlapping herb leaflets
            // can tie at equal depth, so retain their planting order.
            let mut grouped;
            let mut patches = Vec::new();
            let placed = if litter.is_some() && matches!(layers.len(), 0 | REEDS) {
                grouped = placed.to_vec();
                let radius = if layers.len() == REEDS { 2. } else { 1. };
                patches = patches::group(&mut grouped, kind.fade[1], radius);
                &grouped[..]
            } else {
                placed
            };
            let instances = (count > 0).then(|| {
                let bytes = bytemuck::cast_slice(placed);
                (init(name, bytes, wgpu::BufferUsages::VERTEX), count)
            });
            let uniform = init(
                "undergrowth kind",
                bytemuck::bytes_of(&kind),
                wgpu::BufferUsages::UNIFORM,
            );
            let group = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("undergrowth kind"),
                layout: &pipelines.kind_layout,
                entries: &[wgpu::BindGroupEntry {
                    binding: 0,
                    resource: uniform.as_entire_binding(),
                }],
            });
            let upload = |bytes| init("undergrowth mesh", bytes, wgpu::BufferUsages::VERTEX);
            let ribbon = kind.accent[3] > 0.;
            let vertices = if ribbon {
                let edges = mesh::woodland_edges(shape);
                assert_eq!(shape.vertices.len(), edges.len());
                let plants: Vec<_> = shape
                    .vertices
                    .iter()
                    .zip(edges)
                    .map(|(&vertex, edge)| PlantVertex { vertex, edge })
                    .collect();
                upload(bytemuck::cast_slice(&plants))
            } else {
                upload(bytemuck::cast_slice(&shape.vertices))
            };
            layers.push(Layer {
                ribbon,
                vertices,
                indices: init(
                    "undergrowth mesh indices",
                    bytemuck::cast_slice(&shape.indices),
                    wgpu::BufferUsages::INDEX,
                ),
                index_count: shape.indices.len() as u32,
                kind: uniform,
                group,
                instances,
                patches,
            });
        };
        for (i, (shape, mut kind)) in meshes.iter().zip(kinds()).enumerate() {
            if i == 0 && litter.is_some() {
                // Beyond the bank, let the ground carry the colour of
                // fine grass before even the seed heads drop below a pixel.
                kind.fade[..2].copy_from_slice(&[19., 28.]);
                kind.accent[3] = if pipelines.multisampled { 1. } else { 0. };
            }
            add(shape, kind, data.layers()[i], NAMES[i], counts[i]);
        }
        if let Some(bed) = litter.filter(|m| !m.indices.is_empty()) {
            fit(&limits, "litter vertices", bed.vertices.len())?;
            let bytes = bed.indices.len() as u64 * 4;
            let limit = limits.max_buffer_size.min(u64::from(u32::MAX) * 4);
            if bytes > limit {
                return Err(RenderError::Oversize {
                    buffer: "litter indices",
                    bytes,
                    limit,
                });
            }
            // The scattered pieces already lie in world space.
            let identity = UndergrowthInstance {
                pos_scale: [0., 0., 0., 1.],
                rot_tint: [0., 1., 0., 0.],
            };
            let mut kind = kinds()[STONES];
            kind.fade[3] = 4.;
            add(bed, kind, &[identity], "litter bed", 1);
        }
        Ok(Self { layers })
    }

    /// Bytes the undergrowth holds on the device.
    pub(crate) fn bytes(&self) -> u64 {
        (self.layers.iter())
            .map(|l| {
                l.vertices.size()
                    + l.indices.size()
                    + l.kind.size()
                    + l.instances.as_ref().map_or(0, |(b, _)| b.size())
            })
            .sum()
    }

    fn draw_layer(
        layer: &Layer,
        pass: &mut wgpu::RenderPass<'_>,
        stats: &mut ForestStats,
        view: Option<&patches::PatchView>,
    ) {
        let Some((instances, count)) = layer.instances.as_ref() else {
            return;
        };
        pass.set_bind_group(1, &layer.group, &[]);
        pass.set_vertex_buffer(0, layer.vertices.slice(..));
        pass.set_vertex_buffer(1, instances.slice(..));
        pass.set_index_buffer(layer.indices.slice(..), wgpu::IndexFormat::Uint32);
        let mut send = |range: std::ops::Range<u32>| {
            let triangles = (layer.index_count / 3).saturating_mul(range.end - range.start);
            pass.draw_indexed(0..layer.index_count, 0, range);
            stats.draw_calls += 1;
            stats.triangles = stats.triangles.saturating_add(triangles);
        };
        if let Some(view) = view.filter(|_| !layer.patches.is_empty()) {
            patches::draw(&layer.patches, view, send);
        } else {
            send(0..*count);
        }
    }

    /// Draws every layer lit into the frame, plants then stones, under the
    /// scene's group and the forest's two shadow cascades.
    pub(in crate::forest) fn draw(
        &self,
        view: &patches::PatchView,
        pipelines: &UndergrowthPipelines,
        pass: &mut wgpu::RenderPass<'_>,
        scene: &wgpu::BindGroup,
        shadow: &wgpu::BindGroup,
        stats: &mut ForestStats,
    ) {
        pass.set_bind_group(0, scene, &[]);
        pass.set_bind_group(2, shadow, &[]);
        for (i, layer) in self.layers.iter().enumerate() {
            let pipeline = if i >= STONES {
                &pipelines.stone
            } else if layer.ribbon {
                &pipelines.ribbon
            } else {
                &pipelines.plant
            };
            pass.set_pipeline(pipeline);
            Self::draw_layer(layer, pass, stats, Some(view));
        }
    }

    /// Feed stones and curled blades to the same occlusion trace as the terrain.
    pub(crate) fn draw_depth(
        &self,
        pipelines: &UndergrowthPipelines,
        pass: &mut wgpu::RenderPass<'_>,
        stats: &mut ForestStats,
    ) {
        pass.set_pipeline(&pipelines.stone_depth);
        for layer in &self.layers[STONES..] {
            Self::draw_layer(layer, pass, stats, None);
        }
    }

    /// Draws the reeds and stones above the water into the creek's mirror.
    pub(crate) fn draw_mirror(
        &self,
        pipelines: &UndergrowthPipelines,
        pass: &mut wgpu::RenderPass<'_>,
        scene: &wgpu::BindGroup,
        shadow: &wgpu::BindGroup,
        stats: &mut ForestStats,
    ) {
        pass.set_bind_group(0, scene, &[]);
        pass.set_bind_group(2, shadow, &[]);
        pass.set_pipeline(&pipelines.plant_mirror);
        Self::draw_layer(&self.layers[REEDS], pass, stats, None);
        pass.set_pipeline(&pipelines.stone_mirror);
        Self::draw_layer(&self.layers[STONES], pass, stats, None);
    }

    /// Stones and the pieces of litter both cast into the near map.
    pub(crate) fn has_casters(&self) -> bool {
        self.layers[STONES..].iter().any(|l| l.instances.is_some())
    }

    /// Draws the stones depth-only into a shadow map under this light.
    pub(crate) fn draw_caster(
        &self,
        pipelines: &UndergrowthPipelines,
        pass: &mut wgpu::RenderPass<'_>,
        light: &wgpu::BindGroup,
    ) {
        pass.set_pipeline(&pipelines.stone_caster);
        pass.set_bind_group(0, light, &[]);
        for layer in &self.layers[STONES..] {
            let Some((instances, count)) = layer.instances.as_ref() else {
                continue;
            };
            pass.set_vertex_buffer(0, layer.vertices.slice(..));
            pass.set_vertex_buffer(1, instances.slice(..));
            pass.set_index_buffer(layer.indices.slice(..), wgpu::IndexFormat::Uint32);
            pass.draw_indexed(0..layer.index_count, 0, 0..*count);
        }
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
