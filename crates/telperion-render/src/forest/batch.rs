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

#[cfg(any(test, target_arch = "wasm32"))]
use std::sync::LazyLock;

use crate::{
    buffer::Owned,
    device::Gpu,
    forest::{
        arena::{ElementBucket, FOREST_WOOD_VERTEX_FLOATS},
        foliage_select::DRAW_SLOT_BYTES,
    },
    pass::{depth_only_prepass_pipeline, depth_pipeline, lit_pipeline, Depth, Stage, Surface},
    shaders,
};

const WOOD_ATTRS: [wgpu::VertexAttribute; 6] = wgpu::vertex_attr_array![
    0 => Float32x3, 1 => Float32x3, 2 => Float32x2, 3 => Float32, 4 => Uint32, 5 => Uint32
];
pub(super) fn wood_layout(gpu: &Gpu) -> wgpu::BindGroupLayout {
    gpu.device
        .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("wood vertices and strip ends"),
            entries: &[storage_entry(0, wgpu::ShaderStages::VERTEX, true)],
        })
}

/// Shared batched compute, vegetation, and shadow pipelines compiled once per `ForestRenderer`.
pub(crate) struct ForestBatch {
    /// Every leaf placed and shaded at once.
    #[cfg(test)]
    pub(crate) test_one_round: bool,
    grid: crate::wind::grid::Bindings,
    pub(super) pack_foliage: crate::later::Later<wgpu::ComputePipeline>,
    pub(super) pack_foliage_layout: wgpu::BindGroupLayout,
    table_layout: wgpu::BindGroupLayout,
    foliage_draw_layout: wgpu::BindGroupLayout,
    shadow_foliage_batch_layout: wgpu::BindGroupLayout,
    shadow_light_layout: wgpu::BindGroupLayout,
    strip_indices: wgpu::Buffer,
    plain: Plain,
    alternate: Option<Box<Plain>>,
    pub(super) shadow_wood: crate::later::Later<wgpu::RenderPipeline>,
    pub(super) shadow_foliage: crate::later::Later<wgpu::RenderPipeline>,
    /// The depth-only module, kept so sculpted ground builds its caster
    /// from the same source without compiling it twice.
    pub(super) shadow_module: crate::later::Module,
    /// The lit modules, kept so the creek's mirror builds its one-sample
    /// pipelines from the same source (fn-393).
    wood_module: crate::later::Module,
    peeling_module: crate::later::Module,
    foliage_module: crate::later::Module,
    felt_module: crate::later::Module,
    flower_module: crate::later::Module,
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
            let module = crate::later::Module::new;
            let wood = module(gpu, "forest wood inspection", || {
                shaders::inspection(shaders::forest_wood(), true)
            });
            let foliage = module(gpu, "forest foliage inspection", || {
                shaders::inspection(shaders::forest_foliage(), true)
            });
            let flower = module(gpu, "forest flower inspection", || {
                shaders::inspection(shaders::forest_flower(), true)
            });
            Box::new(Plain::new(
                gpu,
                scene,
                shadow,
                &self.table_layout,
                &self.foliage_draw_layout,
                surface,
                &wood,
                &foliage,
                &flower,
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
        let pack_mod = crate::later::Module::new(gpu, "forest pack", shaders::forest_pack);
        let wood_mod = crate::later::Module::new(gpu, "forest wood", shaders::forest_wood);
        let foliage_mod = crate::later::Module::new(gpu, "forest foliage", shaders::forest_foliage);
        let shadow_mod = crate::later::Module::new(gpu, "forest shadow", shaders::forest_shadow);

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
            let layout = gpu
                .device
                .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                    label: Some(label),
                    bind_group_layouts: &[Some(bgl)],
                    immediate_size: 0,
                });
            crate::later::Later::entry(gpu, label, Some(layout), &pack_mod, entry)
        };
        let pack_foliage = compute("forest pack foliage", &pack_foliage_layout, "pack_foliage");

        // The leaves' records are worked out of them too.
        let every_stage = wgpu::ShaderStages::VERTEX_FRAGMENT | wgpu::ShaderStages::COMPUTE;
        let table_layout = layout(
            "forest tables",
            &[
                storage_entry(0, every_stage, true),
                storage_entry(1, every_stage, true),
                storage_entry(
                    2,
                    wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::COMPUTE,
                    true,
                ),
            ],
        );
        let foliage_draw_layout = layout(
            "forest foliage draw",
            &[
                storage_entry(0, wgpu::ShaderStages::VERTEX_FRAGMENT, true),
                storage_entry(1, wgpu::ShaderStages::VERTEX_FRAGMENT, true),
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
                storage_entry(4, wgpu::ShaderStages::VERTEX_FRAGMENT, true),
                storage_entry(5, wgpu::ShaderStages::FRAGMENT, true),
                storage_entry(6, wgpu::ShaderStages::VERTEX_FRAGMENT, true),
            ],
        );
        let shadow_foliage_batch_layout = layout(
            "forest shadow foliage batch",
            &[
                storage_entry(0, wgpu::ShaderStages::VERTEX, true),
                storage_entry(1, wgpu::ShaderStages::VERTEX, true),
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

        let vtx = |attributes, stride: u64| {
            Some(wgpu::VertexBufferLayout {
                array_stride: stride,
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes,
            })
        };
        let peeling_module = {
            let gpu = gpu.clone();
            crate::later::Module::from(move || {
                shaders::module(
                    &gpu,
                    "forest shedding bark",
                    shaders::forest_finish(shaders::Bark::Layered),
                )
            })
        };
        let felt_module = {
            let gpu = gpu.clone();
            crate::later::Module::from(move || {
                shaders::module(&gpu, "forest felted foliage", shaders::forest_blades(true))
            })
        };
        let flower_module = crate::later::Module::new(gpu, "forest flower", shaders::forest_flower);
        let plain = Plain::new(
            gpu,
            scene_layout,
            shadow_layout,
            &table_layout,
            &foliage_draw_layout,
            surface,
            &wood_mod,
            &foliage_mod,
            &flower_module,
            Some(felt_module.clone()),
            Some(peeling_module.clone()),
        );

        let shadow_wood = depth_pipeline(
            gpu,
            &[
                Some(&shadow_light_layout),
                Some(&table_layout),
                Some(&crate::carving::Carvings::caster_layout(gpu)),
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
            #[cfg(test)]
            test_one_round: surface.samples == 1,
            strip_indices: {
                use wgpu::util::DeviceExt;
                gpu.device
                    .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                        label: Some("rounded and gathered wood strips"),
                        usage: wgpu::BufferUsages::INDEX,
                        contents: bytemuck::cast_slice(&[
                            0u16, 3, 1, 3, 4, 1, 1, 4, 2, 4, 5, 2, 0, 2, 1, 2, 3, 1,
                        ]),
                    })
            },
            grid,
            pack_foliage,
            pack_foliage_layout,
            table_layout,
            foliage_draw_layout,
            shadow_foliage_batch_layout,
            shadow_light_layout,
            plain,
            alternate: None,
            shadow_wood,
            shadow_foliage,
            shadow_module: shadow_mod,
            wood_module: wood_mod,
            peeling_module,
            foliage_module: foliage_mod,
            felt_module,
            flower_module,
        }
    }

    pub(super) fn table_layout(&self) -> &wgpu::BindGroupLayout {
        &self.table_layout
    }

    /// States the optional programs a frame of these trees draws through, so
    /// none is first stated, and made, in the middle of one.
    #[cfg(any(test, target_arch = "wasm32"))]
    pub(super) fn expect(&self, optional: Optional) {
        if optional.shedding {
            LazyLock::force(&self.plain.wood_peeling);
        }
        self.plain.blades.expect(optional);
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

    pub(crate) fn create_foliage_batch_group(
        &self,
        gpu: &Gpu,
        placements: &wgpu::Buffer,
        packed: &wgpu::Buffer,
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
        sheets: &wgpu::Buffer,
        records: &wgpu::Buffer,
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
                        size: wgpu::BufferSize::new(DRAW_SLOT_BYTES),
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
                    resource: sheets.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 6,
                    resource: records.as_entire_binding(),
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

/// What of the placed trees is drawn by programs few forests need.
#[cfg(any(test, target_arch = "wasm32"))]
#[derive(Clone, Copy)]
pub(super) struct Optional {
    pub shedding: bool,
    pub felt: bool,
    pub flowers: bool,
}

// Main, fading and reflected leaves share one optional shader module, and
// flowers and fruit another.
struct Blades<const N: usize> {
    plain: [crate::later::Later<wgpu::RenderPipeline>; N],
    felt: crate::later::OnDemand<[crate::later::Later<wgpu::RenderPipeline>; N]>,
    flower: crate::later::OnDemand<[crate::later::Later<wgpu::RenderPipeline>; N]>,
}

/// The stage that shades a flower where `leaves` shades a leaf.
fn flowers((leaves, depth): (Stage, Depth)) -> (Stage, Depth) {
    let fragment = match leaves.fragment {
        "fragment_fade" => "flower_fade",
        _ => "flower",
    };
    (Stage { fragment, ..leaves }, depth)
}

impl<const N: usize> Blades<N> {
    fn new(
        gpu: &Gpu,
        layouts: [&wgpu::BindGroupLayout; 4],
        surface: Surface,
        module: &crate::later::Module,
        flower: &crate::later::Module,
        felt: Option<crate::later::Module>,
        stages: [(Stage, Depth); N],
    ) -> Self {
        let gpu = gpu.clone();
        let layouts = layouts.map(Clone::clone);
        let build = move |shader: &crate::later::Module, stages: [(Stage, Depth); N]| {
            stages.map(|(stage, depth)| {
                lit_pipeline(
                    &gpu,
                    &layouts.each_ref().map(Some),
                    shader,
                    surface,
                    &crate::foliage::vertex_layout(),
                    depth,
                    stage,
                    "forest foliage",
                )
            })
        };
        let plain = build(module, stages);
        let flower = {
            let (build, module) = (build.clone(), flower.clone());
            let own = stages.map(flowers);
            crate::later::OnDemand::new(Box::new(move || build(&module, own)))
        };
        let felt: crate::later::OnDemand<_> = if let Some(module) = felt {
            crate::later::OnDemand::new(Box::new(move || build(&module, stages)))
        } else {
            let diagnostic = plain.clone();
            crate::later::OnDemand::new(Box::new(move || diagnostic))
        };
        Self {
            plain,
            felt,
            flower,
        }
    }

    /// States the optional ones a frame of these leaves draws through.
    #[cfg(any(test, target_arch = "wasm32"))]
    fn expect(&self, optional: Optional) {
        if optional.felt {
            LazyLock::force(&self.felt);
        }
        if optional.flowers {
            LazyLock::force(&self.flower);
        }
    }

    /// Those that draw the elements of `bucket`, felted leaves or plain ones.
    fn select(
        &self,
        bucket: &ElementBucket,
        felt: bool,
    ) -> &[crate::later::Later<wgpu::RenderPipeline>; N] {
        if bucket.blossom {
            &self.flower
        } else if felt {
            &self.felt
        } else {
            &self.plain
        }
    }
}

/// One finish of wood: where it is and then what it looks like, each whole and
/// in a fade. Both come of one module, for its bark moves the surface and the
/// colour is drawn only where the depth is exactly its own.
#[derive(Clone)]
struct Wood {
    depth: [crate::later::Later<wgpu::RenderPipeline>; 2],
    lit: [crate::later::Later<wgpu::RenderPipeline>; 2],
}

struct Plain {
    /// Where the leaves are, before any of them is shaded.
    leaf_depth: Option<crate::later::Later<wgpu::RenderPipeline>>,
    wood_plain: Wood,
    wood_peeling: crate::later::OnDemand<Wood>,
    /// Shaded at once, where the depth is already theirs, and in a fade.
    blades: Blades<3>,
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
        wood_mod: &crate::later::Module,
        foliage_mod: &crate::later::Module,
        flower_mod: &crate::later::Module,
        felt_module: Option<crate::later::Module>,
        peeling_module: Option<crate::later::Module>,
    ) -> Self {
        const LIT_FADE: Stage = Stage {
            vertex: "vertex",
            fragment: "fragment_fade",
        };
        let wood_pipeline = |gpu: &Gpu,
                             groups: &[Option<&wgpu::BindGroupLayout>],
                             module: &crate::later::Module,
                             surface: Surface| {
            let buffers = [];
            Wood {
                depth: [
                    if surface.samples == 1 {
                        "depth_sample"
                    } else {
                        "depth_only"
                    },
                    "depth_fade_only",
                ]
                .map(|fragment| {
                    depth_only_prepass_pipeline(
                        gpu,
                        groups,
                        module,
                        surface.samples,
                        &buffers,
                        Stage {
                            vertex: "depth_vertex",
                            fragment,
                        },
                        "forest wood depth",
                    )
                }),
                lit: [Stage::LIT, LIT_FADE].map(|stage| {
                    let stage = Stage {
                        vertex: "curve_vertex",
                        ..stage
                    };
                    lit_pipeline(
                        gpu,
                        groups,
                        module,
                        surface,
                        &buffers,
                        Depth::Prepassed,
                        stage,
                        "forest wood",
                    )
                }),
            }
        };
        let wood_layout = wood_layout(gpu);
        let wood_groups = [
            Some(scene_layout),
            Some(table_layout),
            Some(shadow_layout),
            Some(&wood_layout),
        ];
        let wood_plain = wood_pipeline(gpu, &wood_groups, wood_mod, surface);
        let wood_peeling: crate::later::OnDemand<_> = if let Some(module) = peeling_module {
            let gpu = gpu.clone();
            let layouts = [
                scene_layout.clone(),
                table_layout.clone(),
                shadow_layout.clone(),
                wood_layout,
            ];
            crate::later::OnDemand::new(Box::new(move || {
                wood_pipeline(&gpu, &layouts.each_ref().map(Some), &module, surface)
            }))
        } else {
            // Inspection replaces pigment and relief, so peeling trees
            // share the same two diagnostic pipelines as all other wood.
            let diagnostic = wood_plain.clone();
            crate::later::OnDemand::new(Box::new(move || diagnostic))
        };

        let leaf_groups = [
            scene_layout,
            table_layout,
            shadow_layout,
            foliage_draw_layout,
        ];
        // At one sample a second placement costs more than hidden shading.
        // Tests compare both orders on the same target.
        let leaf_depth = (surface.samples > 1 || cfg!(test)).then(|| {
            depth_only_prepass_pipeline(
                gpu,
                &leaf_groups.map(Some),
                foliage_mod,
                surface.samples,
                &crate::foliage::vertex_layout(),
                Stage {
                    vertex: "vertex",
                    fragment: "fragment_depth",
                },
                "forest foliage depth",
            )
        });
        let blades = Blades::new(
            gpu,
            leaf_groups,
            surface,
            foliage_mod,
            flower_mod,
            felt_module,
            // Of two leaves equally near, the later one is seen.
            [
                (Stage::LIT, Depth::SurfaceLe),
                (Stage::LIT, Depth::Seen),
                (LIT_FADE, Depth::Surface),
            ],
        );
        Self {
            leaf_depth,
            wood_plain,
            wood_peeling,
            blades,
        }
    }
}
