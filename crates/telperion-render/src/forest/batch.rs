//! Compiled batched forest compute, vegetation, and shadow pipelines plus
//! bind group builders.

mod draw;
mod mirror;
mod pack;
pub(crate) use mirror::MirrorPipelines;
pub(crate) use pack::{
    coprime_golden_step, FoliagePackBuffer, ForestLightUniform, PackFoliageJob, WoodDraws,
};
use pack::{storage_entry, uniform_entry};

use crate::{
    buffer::Owned,
    device::Gpu,
    forest::arena::FOREST_WOOD_VERTEX_FLOATS,
    pass::{depth_only_prepass_pipeline, depth_pipeline, lit_pipeline, Depth, Stage, Surface},
    shaders,
};

const WOOD_ATTRS: [wgpu::VertexAttribute; 6] = wgpu::vertex_attr_array![
    0 => Float32x3, 1 => Float32x3, 2 => Float32x2, 3 => Float32, 4 => Uint32, 5 => Uint32
];
/// Shared batched compute, vegetation, and shadow pipelines compiled once per `ForestRenderer`.
pub(crate) struct ForestBatch {
    grid: crate::wind::grid::Bindings,
    pub(super) pack_foliage: wgpu::ComputePipeline,
    pub(super) pack_foliage_layout: wgpu::BindGroupLayout,
    table_layout: wgpu::BindGroupLayout,
    foliage_draw_layout: wgpu::BindGroupLayout,
    shadow_foliage_batch_layout: wgpu::BindGroupLayout,
    shadow_light_layout: wgpu::BindGroupLayout,
    shadow_trees_layout: wgpu::BindGroupLayout,
    pub(super) wood_depth: wgpu::RenderPipeline,
    pub(super) wood_depth_fade: wgpu::RenderPipeline,
    plain: Plain,
    alternate: Option<Box<Plain>>,
    pub(super) shadow_wood: wgpu::RenderPipeline,
    pub(super) shadow_foliage: wgpu::RenderPipeline,
    /// The depth-only module, kept so sculpted ground builds its caster
    /// from the same source without compiling it twice.
    pub(super) shadow_module: wgpu::ShaderModule,
    /// The lit modules, kept so the creek's mirror builds its one-sample
    /// pipelines from the same source (fn-393).
    wood_module: wgpu::ShaderModule,
    peeling_module: std::sync::Arc<crate::wood::OnDemand<wgpu::ShaderModule>>,
    foliage_module: wgpu::ShaderModule,
    felt_module: FeltModule,
}

impl ForestBatch {
    pub(super) fn swap_inspection(
        &mut self,
        gpu: &Gpu,
        scene: &wgpu::BindGroupLayout,
        shadow: &wgpu::BindGroupLayout,
        surface: Surface,
    ) {
        let other = self.alternate.get_or_insert_with(|| {
            let wood = shaders::module(
                gpu,
                "forest wood inspection",
                shaders::inspection(shaders::forest_wood(), true),
            );
            let foliage = shaders::module(
                gpu,
                "forest foliage inspection",
                shaders::inspection(shaders::forest_foliage(), true),
            );
            Box::new(Plain::new(
                gpu,
                scene,
                shadow,
                &self.table_layout,
                &self.foliage_draw_layout,
                surface,
                &wood,
                &foliage,
                None,
                None,
            ))
        });
        std::mem::swap(&mut self.plain, other);
    }

    pub(crate) fn new(
        gpu: &Gpu,
        scene_layout: &wgpu::BindGroupLayout,
        grid: crate::wind::grid::Bindings,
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
                storage_entry(5, wgpu::ShaderStages::VERTEX, true),
            ],
        );
        let shadow_foliage_batch_layout = layout(
            "forest shadow foliage batch",
            &[
                storage_entry(0, wgpu::ShaderStages::VERTEX, true),
                storage_entry(1, wgpu::ShaderStages::VERTEX, true),
                storage_entry(2, wgpu::ShaderStages::VERTEX, true),
                storage_entry(3, wgpu::ShaderStages::VERTEX, true),
            ],
        );
        let [domain, field, linear] = crate::wind::grid::Bindings::layout();
        let shadow_light_layout = layout(
            "forest shadow light",
            &[
                uniform_entry(0, wgpu::ShaderStages::VERTEX),
                domain,
                field,
                linear,
            ],
        );
        let shadow_trees_layout = layout(
            "forest shadow trees",
            &[
                storage_entry(0, wgpu::ShaderStages::VERTEX, true),
                storage_entry(2, wgpu::ShaderStages::VERTEX, true),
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
        let wood_depth = depth_only_prepass_pipeline(
            gpu,
            &wood_groups,
            &wood_mod,
            surface.samples,
            &wood_buf,
            Stage {
                vertex: "depth_vertex",
                fragment: "depth_only",
            },
            "forest wood depth",
        );
        let wood_depth_fade = depth_only_prepass_pipeline(
            gpu,
            &wood_groups,
            &wood_mod,
            surface.samples,
            &wood_buf,
            Stage {
                vertex: "depth_vertex",
                fragment: "depth_fade_only",
            },
            "forest wood depth fade",
        );
        let peeling_module = {
            let gpu = gpu.clone();
            std::sync::Arc::new(crate::wood::OnDemand::new(Box::new(move || {
                shaders::module(&gpu, "forest shedding bark", shaders::forest_finish(true))
            })))
        };
        let felt_module = {
            let gpu = gpu.clone();
            std::sync::Arc::new(crate::wood::OnDemand::new(Box::new(move || {
                shaders::module(&gpu, "forest felted foliage", shaders::forest_blades(true))
            })))
        };
        let plain = Plain::new(
            gpu,
            scene_layout,
            shadow_layout,
            &table_layout,
            &foliage_draw_layout,
            surface,
            &wood_mod,
            &foliage_mod,
            Some(felt_module.clone()),
            Some(peeling_module.clone()),
        );

        let shadow_wood = depth_pipeline(
            gpu,
            &[
                Some(&shadow_light_layout),
                Some(&table_layout),
                Some(&crate::carving::Carvings::caster_layout(gpu)),
                Some(&crate::material_atlas::MaterialAtlas::cutout_layout(gpu)),
            ],
            &shadow_mod,
            "wood",
            &[vtx(&WOOD_ATTRS, FOREST_WOOD_VERTEX_FLOATS * 4)],
            "forest wood shadow",
        );
        let shadow_foliage = depth_pipeline(
            gpu,
            &[
                Some(&shadow_light_layout),
                Some(&table_layout),
                Some(&shadow_foliage_batch_layout),
                Some(&crate::material_atlas::MaterialAtlas::cutout_layout(gpu)),
            ],
            &shadow_mod,
            "foliage",
            &crate::foliage::vertex_layout(),
            "forest foliage shadow",
        );

        Self {
            grid,
            pack_foliage,
            pack_foliage_layout,
            table_layout,
            foliage_draw_layout,
            shadow_foliage_batch_layout,
            shadow_light_layout,
            shadow_trees_layout,
            wood_depth,
            wood_depth_fade,
            plain,
            alternate: None,
            shadow_wood,
            shadow_foliage,
            shadow_module: shadow_mod,
            wood_module: wood_mod,
            peeling_module,
            foliage_module: foliage_mod,
            felt_module,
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
                    binding: 2,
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
        sky_vis: &wgpu::Buffer,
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
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: sky_vis.as_entire_binding(),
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
        sky_vis: &wgpu::Buffer,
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
                wgpu::BindGroupEntry {
                    binding: 5,
                    resource: sky_vis.as_entire_binding(),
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
        let [domain, field, linear] = self.grid.entries();
        let group = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some(label),
            layout: &self.shadow_light_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: buf.as_entire_binding(),
                },
                domain,
                field,
                linear,
            ],
        });
        (buf, group)
    }

    pub(crate) fn write_shadow_light(gpu: &Gpu, buffer: &wgpu::Buffer, light: &ForestLightUniform) {
        gpu.queue.write_buffer(buffer, 0, bytemuck::bytes_of(light));
    }
}

type FeltModule = std::sync::Arc<crate::wood::OnDemand<wgpu::ShaderModule>>;

// Main, fading and reflected leaves share one optional shader module.
struct Blades<const N: usize> {
    plain: [wgpu::RenderPipeline; N],
    felt: crate::wood::OnDemand<[wgpu::RenderPipeline; N]>,
}

impl<const N: usize> Blades<N> {
    fn new(
        gpu: &Gpu,
        layouts: [&wgpu::BindGroupLayout; 4],
        surface: Surface,
        module: &wgpu::ShaderModule,
        felt: Option<FeltModule>,
        stages: [Stage; N],
    ) -> Self {
        let gpu = gpu.clone();
        let layouts = layouts.map(Clone::clone);
        let build = move |shader: &wgpu::ShaderModule| {
            stages.map(|stage| {
                lit_pipeline(
                    &gpu,
                    &layouts.each_ref().map(Some),
                    shader,
                    surface,
                    &crate::foliage::vertex_layout(),
                    Depth::Surface,
                    stage,
                    "forest foliage",
                )
            })
        };
        let plain = build(module);
        let felt: crate::wood::OnDemand<_> = if let Some(module) = felt {
            crate::wood::OnDemand::new(Box::new(move || build(&module)))
        } else {
            let diagnostic = plain.clone();
            crate::wood::OnDemand::new(Box::new(move || diagnostic))
        };
        Self { plain, felt }
    }

    fn select(&self, active: bool) -> &[wgpu::RenderPipeline; N] {
        if active {
            &self.felt
        } else {
            &self.plain
        }
    }
}

struct Plain {
    wood_plain: [wgpu::RenderPipeline; 2],
    wood_peeling: crate::wood::OnDemand<[wgpu::RenderPipeline; 2]>,
    blades: Blades<2>,
}

impl Plain {
    #[allow(clippy::too_many_arguments)]
    fn new(
        gpu: &Gpu,
        scene_layout: &wgpu::BindGroupLayout,
        shadow_layout: &wgpu::BindGroupLayout,
        table_layout: &wgpu::BindGroupLayout,
        foliage_draw_layout: &wgpu::BindGroupLayout,
        surface: Surface,
        wood_mod: &wgpu::ShaderModule,
        foliage_mod: &wgpu::ShaderModule,
        felt_module: Option<FeltModule>,
        peeling_module: Option<std::sync::Arc<crate::wood::OnDemand<wgpu::ShaderModule>>>,
    ) -> Self {
        let lit_fade_stage = Stage {
            vertex: "vertex",
            fragment: "fragment_fade",
        };
        let wood_pipeline = |gpu: &Gpu,
                             groups: &[Option<&wgpu::BindGroupLayout>],
                             module: &wgpu::ShaderModule,
                             surface| {
            [
                Stage::LIT,
                Stage {
                    vertex: "vertex",
                    fragment: "fragment_fade",
                },
            ]
            .map(|stage| {
                lit_pipeline(
                    gpu,
                    groups,
                    module,
                    surface,
                    &[Some(wgpu::VertexBufferLayout {
                        array_stride: FOREST_WOOD_VERTEX_FLOATS * 4,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &WOOD_ATTRS,
                    })],
                    Depth::Prepassed,
                    stage,
                    "forest wood",
                )
            })
        };
        let wood_groups = [Some(scene_layout), Some(table_layout), Some(shadow_layout)];
        let wood_plain = wood_pipeline(gpu, &wood_groups, wood_mod, surface);
        let wood_peeling: crate::wood::OnDemand<_> = if let Some(module) = peeling_module {
            let gpu = gpu.clone();
            let layouts = [
                scene_layout.clone(),
                table_layout.clone(),
                shadow_layout.clone(),
            ];
            crate::wood::OnDemand::new(Box::new(move || {
                wood_pipeline(&gpu, &layouts.each_ref().map(Some), &module, surface)
            }))
        } else {
            // Inspection replaces pigment and relief, so peeling trees
            // share the same two diagnostic pipelines as all other wood.
            let diagnostic = wood_plain.clone();
            crate::wood::OnDemand::new(Box::new(move || diagnostic))
        };

        let blades = Blades::new(
            gpu,
            [
                scene_layout,
                table_layout,
                shadow_layout,
                foliage_draw_layout,
            ],
            surface,
            foliage_mod,
            felt_module,
            [Stage::LIT, lit_fade_stage],
        );
        Self {
            wood_plain,
            wood_peeling,
            blades,
        }
    }
}
