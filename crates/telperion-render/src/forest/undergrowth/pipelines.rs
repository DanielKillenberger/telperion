//! The pipelines the undergrowth is drawn through, compiled once.
use crate::{
    device::Gpu,
    forest::{batch::ForestBatch, curve_arena::VERTEX_BYTES},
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
/// A mesh's vertex and an instance of it.
pub(super) const STRIDE: u64 = 32;
/// Plants and stones lit into the frame and at one sample into the creek's
/// mirror, and stones into the near shadow cascade.
pub(crate) struct UndergrowthPipelines {
    pub(super) kind_layout: wgpu::BindGroupLayout,
    pub(super) blade: Later<wgpu::RenderPipeline>,
    pub(super) blade_mirror: Later<wgpu::RenderPipeline>,
    pub(super) stone: Later<wgpu::RenderPipeline>,
    pub(super) stone_mirror: Later<wgpu::RenderPipeline>,
    pub(super) stone_caster: Later<wgpu::RenderPipeline>,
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
        let blade_stage = stage("blade_vertex", "fragment");
        let blade_mirror_stage = stage("blade_vertex", "mirror_fragment");
        let stone_stage = stage("stone_vertex", "stone_fragment");
        let stone_mirror_stage = stage("stone_vertex", "stone_mirror_fragment");
        Self {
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
