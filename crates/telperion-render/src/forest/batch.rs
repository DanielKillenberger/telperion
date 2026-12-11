//! Compiled batched forest compute, vegetation, and shadow pipelines plus
//! bind group builders.

mod draw;
mod mirror;
mod pack;
pub(crate) use mirror::MirrorPipelines;
pub(crate) use pack::{
    coprime_golden_step, FoliagePackBuffer, ForestLightUniform, PackFoliageJob, PackWoodJob,
    WoodPackBuffer,
};
use pack::{storage_entry, uniform_entry};

use crate::{
    buffer::Owned,
    device::Gpu,
    forest::arena::FOREST_WOOD_VERTEX_FLOATS,
    pass::{depth_pipeline, lit_pipeline, Depth, Stage, Surface},
    shaders,
};

const WOOD_ATTRS: [wgpu::VertexAttribute; 6] = wgpu::vertex_attr_array![
    0 => Float32x3, 1 => Float32x3, 2 => Float32x2, 3 => Float32, 4 => Uint32, 5 => Uint32
];
const WOOD_SHADOW_ATTRS: [wgpu::VertexAttribute; 3] = [
    wgpu::VertexAttribute {
        format: wgpu::VertexFormat::Float32x3,
        offset: 0,
        shader_location: 0,
    },
    wgpu::VertexAttribute {
        format: wgpu::VertexFormat::Uint32,
        offset: 36,
        shader_location: 4,
    },
    wgpu::VertexAttribute {
        format: wgpu::VertexFormat::Uint32,
        offset: 40,
        shader_location: 5,
    },
];
const FOLIAGE_POS: [wgpu::VertexAttribute; 1] = wgpu::vertex_attr_array![0 => Float32x3];
const FOLIAGE_NRM: [wgpu::VertexAttribute; 1] = wgpu::vertex_attr_array![1 => Float32x3];
const FOLIAGE_UV: [wgpu::VertexAttribute; 1] = wgpu::vertex_attr_array![2 => Float32x2];

/// Shared batched compute, vegetation, and shadow pipelines compiled once per `ForestRenderer`.
pub(crate) struct ForestBatch {
    pub(super) pack_foliage: wgpu::ComputePipeline,
    pub(super) pack_foliage_layout: wgpu::BindGroupLayout,
    pub(super) pack_wood: wgpu::ComputePipeline,
    pub(super) pack_wood_layout: wgpu::BindGroupLayout,
    table_layout: wgpu::BindGroupLayout,
    foliage_draw_layout: wgpu::BindGroupLayout,
    shadow_foliage_batch_layout: wgpu::BindGroupLayout,
    shadow_light_layout: wgpu::BindGroupLayout,
    shadow_trees_layout: wgpu::BindGroupLayout,
    pub(super) wood_plain: wgpu::RenderPipeline,
    pub(super) wood_plain_fade: wgpu::RenderPipeline,
    pub(super) foliage_plain: wgpu::RenderPipeline,
    pub(super) foliage_plain_fade: wgpu::RenderPipeline,
    pub(super) shadow_wood: wgpu::RenderPipeline,
    pub(super) shadow_foliage: wgpu::RenderPipeline,
    /// The depth-only module, kept so sculpted ground builds its caster
    /// from the same source without compiling it twice.
    pub(super) shadow_module: wgpu::ShaderModule,
    /// The lit modules, kept so the creek's mirror builds its one-sample
    /// pipelines from the same source (fn-393).
    wood_module: wgpu::ShaderModule,
    foliage_module: wgpu::ShaderModule,
}

impl ForestBatch {
    pub(crate) fn new(
        gpu: &Gpu,
        scene_layout: &wgpu::BindGroupLayout,
        shadow_layout: &wgpu::BindGroupLayout,
        surface: Surface,
    ) -> Self {
        let pack_mod = shaders::module(gpu, "forest pack", shaders::forest_pack());
        let wood_mod = shaders::module(gpu, "forest wood", shaders::forest_wood());
        let foliage_mod = shaders::module(gpu, "forest foliage", shaders::forest_foliage());
        let shadow_mod = shaders::module(gpu, "forest shadow", shaders::forest_shadow());

        let layout = |label, entries: &[wgpu::BindGroupLayoutEntry]| {
            gpu.device
                .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                    label: Some(label),
                    entries,
                })
        };
        let pack_foliage_layout = layout(
            "forest pack foliage",
            &[
                uniform_entry(0, wgpu::ShaderStages::COMPUTE),
                storage_entry(1, wgpu::ShaderStages::COMPUTE, true),
                storage_entry(2, wgpu::ShaderStages::COMPUTE, false),
            ],
        );
        let pack_wood_layout = layout(
            "forest pack wood",
            &[
                uniform_entry(3, wgpu::ShaderStages::COMPUTE),
                storage_entry(4, wgpu::ShaderStages::COMPUTE, true),
                storage_entry(5, wgpu::ShaderStages::COMPUTE, true),
                storage_entry(6, wgpu::ShaderStages::COMPUTE, false),
            ],
        );
        let compute = |label, bgl: &wgpu::BindGroupLayout, entry| {
            let pl = gpu
                .device
                .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                    label: Some(label),
                    bind_group_layouts: &[Some(bgl)],
                    immediate_size: 0,
                });
            gpu.device
                .create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                    label: Some(label),
                    layout: Some(&pl),
                    module: &pack_mod,
                    entry_point: Some(entry),
                    compilation_options: Default::default(),
                    cache: None,
                })
        };
        let pack_foliage = compute("forest pack foliage", &pack_foliage_layout, "pack_foliage");
        let pack_wood = compute("forest pack wood", &pack_wood_layout, "pack_wood");

        let table_layout = layout(
            "forest tables",
            &[
                storage_entry(0, wgpu::ShaderStages::VERTEX, true),
                storage_entry(1, wgpu::ShaderStages::VERTEX_FRAGMENT, true),
                storage_entry(2, wgpu::ShaderStages::VERTEX, true),
            ],
        );
        let foliage_draw_layout = layout(
            "forest foliage draw",
            &[
                storage_entry(0, wgpu::ShaderStages::VERTEX, true),
                storage_entry(1, wgpu::ShaderStages::VERTEX, true),
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::VERTEX,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: true,
                        min_binding_size: None,
                    },
                    count: None,
                },
                storage_entry(3, wgpu::ShaderStages::VERTEX, true),
                storage_entry(4, wgpu::ShaderStages::VERTEX, true),
            ],
        );
        let shadow_foliage_batch_layout = layout(
            "forest shadow foliage batch",
            &[
                storage_entry(0, wgpu::ShaderStages::VERTEX, true),
                storage_entry(1, wgpu::ShaderStages::VERTEX, true),
                storage_entry(2, wgpu::ShaderStages::VERTEX, true),
            ],
        );
        let shadow_light_layout = layout(
            "forest shadow light",
            &[uniform_entry(0, wgpu::ShaderStages::VERTEX)],
        );
        let shadow_trees_layout = layout(
            "forest shadow trees",
            &[
                storage_entry(0, wgpu::ShaderStages::VERTEX, true),
                storage_entry(1, wgpu::ShaderStages::VERTEX, true),
            ],
        );

        let vtx = |attributes, stride: u64| {
            Some(wgpu::VertexBufferLayout {
                array_stride: stride,
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes,
            })
        };
        let wood_buf = [vtx(&WOOD_ATTRS, FOREST_WOOD_VERTEX_FLOATS * 4)];
        let wood_groups = [Some(scene_layout), Some(&table_layout), Some(shadow_layout)];
        let wood_plain = lit_pipeline(
            gpu,
            &wood_groups,
            &wood_mod,
            surface,
            &wood_buf,
            Depth::Surface,
            Stage::LIT,
            "forest wood plain",
        );
        let lit_fade_stage = Stage {
            vertex: "vertex",
            fragment: "fragment_fade",
        };
        let wood_plain_fade = lit_pipeline(
            gpu,
            &wood_groups,
            &wood_mod,
            surface,
            &wood_buf,
            Depth::Surface,
            lit_fade_stage,
            "forest wood plain fade",
        );

        let fol_bufs = [
            vtx(&FOLIAGE_POS, 12),
            vtx(&FOLIAGE_NRM, 12),
            vtx(&FOLIAGE_UV, 8),
        ];
        let fol_groups = [
            Some(scene_layout),
            Some(&table_layout),
            Some(shadow_layout),
            Some(&foliage_draw_layout),
        ];
        let foliage_plain = lit_pipeline(
            gpu,
            &fol_groups,
            &foliage_mod,
            surface,
            &fol_bufs,
            Depth::Surface,
            Stage::LIT,
            "forest foliage plain",
        );
        let foliage_plain_fade = lit_pipeline(
            gpu,
            &fol_groups,
            &foliage_mod,
            surface,
            &fol_bufs,
            Depth::Surface,
            lit_fade_stage,
            "forest foliage plain fade",
        );

        let shadow_wood = depth_pipeline(
            gpu,
            &[Some(&shadow_light_layout), Some(&shadow_trees_layout)],
            &shadow_mod,
            "wood",
            &[vtx(&WOOD_SHADOW_ATTRS, FOREST_WOOD_VERTEX_FLOATS * 4)],
            "forest wood shadow",
        );
        let shadow_foliage = depth_pipeline(
            gpu,
            &[
                Some(&shadow_light_layout),
                Some(&shadow_trees_layout),
                Some(&shadow_foliage_batch_layout),
            ],
            &shadow_mod,
            "foliage",
            &[vtx(&FOLIAGE_POS, 12)],
            "forest foliage shadow",
        );

        Self {
            pack_foliage,
            pack_foliage_layout,
            pack_wood,
            pack_wood_layout,
            table_layout,
            foliage_draw_layout,
            shadow_foliage_batch_layout,
            shadow_light_layout,
            shadow_trees_layout,
            wood_plain,
            wood_plain_fade,
            foliage_plain,
            foliage_plain_fade,
            shadow_wood,
            shadow_foliage,
            shadow_module: shadow_mod,
            wood_module: wood_mod,
            foliage_module: foliage_mod,
        }
    }

    /// The layout of the forest's shadow light, which the ground's caster
    /// is drawn under too.
    pub(super) fn shadow_light_layout(&self) -> &wgpu::BindGroupLayout {
        &self.shadow_light_layout
    }

    pub(crate) fn create_table_group(
        &self,
        gpu: &Gpu,
        trees: &wgpu::Buffer,
        materials: &wgpu::Buffer,
        limbs: &wgpu::Buffer,
    ) -> wgpu::BindGroup {
        gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("forest tables"),
            layout: &self.table_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: trees.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: materials.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: limbs.as_entire_binding(),
                },
            ],
        })
    }

    pub(crate) fn create_shadow_trees_group(
        &self,
        gpu: &Gpu,
        trees: &wgpu::Buffer,
        limbs: &wgpu::Buffer,
    ) -> wgpu::BindGroup {
        gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("forest shadow trees"),
            layout: &self.shadow_trees_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: trees.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: limbs.as_entire_binding(),
                },
            ],
        })
    }

    pub(crate) fn create_foliage_batch_group(
        &self,
        gpu: &Gpu,
        placements: &wgpu::Buffer,
        packed: &wgpu::Buffer,
        leaf_limbs: &wgpu::Buffer,
    ) -> wgpu::BindGroup {
        gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("forest shadow foliage batch"),
            layout: &self.shadow_foliage_batch_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: placements.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: packed.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: leaf_limbs.as_entire_binding(),
                },
            ],
        })
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn create_foliage_draw_group(
        &self,
        gpu: &Gpu,
        placements: &wgpu::Buffer,
        packed: &wgpu::Buffer,
        starts: &wgpu::Buffer,
        morph_targets: &wgpu::Buffer,
        clusters: &wgpu::Buffer,
    ) -> wgpu::BindGroup {
        gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("forest foliage draw"),
            layout: &self.foliage_draw_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: placements.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: packed.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                        buffer: starts,
                        offset: 0,
                        size: wgpu::BufferSize::new(size_of::<[u32; 4]>() as u64),
                    }),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: morph_targets.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 4,
                    resource: clusters.as_entire_binding(),
                },
            ],
        })
    }

    pub(crate) fn create_shadow_light_buffer(
        &self,
        gpu: &Gpu,
        label: &str,
    ) -> (Owned, wgpu::BindGroup) {
        let buf = Owned::create(
            gpu,
            &wgpu::BufferDescriptor {
                label: Some(label),
                size: size_of::<ForestLightUniform>() as u64,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            },
        );
        let group = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some(label),
            layout: &self.shadow_light_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: buf.as_entire_binding(),
            }],
        });
        (buf, group)
    }

    pub(crate) fn write_shadow_light(gpu: &Gpu, buffer: &wgpu::Buffer, light: &ForestLightUniform) {
        gpu.queue.write_buffer(buffer, 0, bytemuck::bytes_of(light));
    }
}
