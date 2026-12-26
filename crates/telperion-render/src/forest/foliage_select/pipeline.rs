//! Compute pipelines and cached bind groups for `ForestFoliageSelector`.

use super::slot::DRAW_SLOT_BYTES;
use crate::{device::Gpu, shaders};

pub(super) type SlotBindKey = (u64, u64, u64, u64, u64);

/// Compute pipelines compiled once per `ForestRenderer` for view-evaluated
/// batched foliage selection (`classify`, `prefix`, `finalize`, `scatter`) and
/// for the records of the leaves it leaves (`record`).
pub(crate) struct FoliageSelectPipelines {
    pub(super) classify_layout: wgpu::BindGroupLayout,
    pub(super) prefix_layout: wgpu::BindGroupLayout,
    pub(super) finalize_layout: wgpu::BindGroupLayout,
    pub(super) scatter_layout: wgpu::BindGroupLayout,
    pub(super) classify: wgpu::ComputePipeline,
    pub(super) prefix: wgpu::ComputePipeline,
    pub(super) finalize: wgpu::ComputePipeline,
    pub(super) scatter: wgpu::ComputePipeline,
    record_layout: wgpu::BindGroupLayout,
    pub(super) record: crate::later::Later<wgpu::ComputePipeline>,
}

fn entry(binding: u32, ty: wgpu::BufferBindingType) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::COMPUTE,
        ty: wgpu::BindingType::Buffer {
            ty,
            has_dynamic_offset: false,
            min_binding_size: None,
        },
        count: None,
    }
}

impl FoliageSelectPipelines {
    /// `scene` and `tables` are the frame's groups 0 and 1, which its records read.
    pub(crate) fn new(
        gpu: &Gpu,
        scene: &wgpu::BindGroupLayout,
        tables: &wgpu::BindGroupLayout,
    ) -> Self {
        let module = shaders::module(
            gpu,
            "forest foliage select",
            shaders::forest_foliage_select(),
        );
        let uniform = |b| entry(b, wgpu::BufferBindingType::Uniform);
        let ro = |b| entry(b, wgpu::BufferBindingType::Storage { read_only: true });
        let rw = |b| entry(b, wgpu::BufferBindingType::Storage { read_only: false });
        let make = |label, entries: &[wgpu::BindGroupLayoutEntry]| {
            gpu.device
                .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                    label: Some(label),
                    entries,
                })
        };
        let classify_layout = make(
            "forest foliage classify",
            &[uniform(0), ro(1), ro(2), ro(3), rw(4), rw(5), ro(12)],
        );
        let prefix_layout = make("forest foliage prefix", &[uniform(0), rw(5), rw(6)]);
        let finalize_layout = make(
            "forest foliage finalize",
            &[uniform(0), rw(6), rw(7), rw(8), rw(9)],
        );
        let scatter_layout = make(
            "forest foliage scatter",
            &[
                uniform(0),
                ro(1),
                ro(3),
                rw(4),
                rw(5),
                rw(8),
                rw(9),
                rw(10),
                ro(12),
            ],
        );
        let pipe = |label, bgl: &wgpu::BindGroupLayout, ep| {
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
                    module: &module,
                    entry_point: Some(ep),
                    compilation_options: Default::default(),
                    cache: None,
                })
        };
        let record_layout = make(
            "forest leaf record",
            &[ro(0), ro(1), uniform(2), ro(4), rw(6)],
        );
        let record = {
            let groups = gpu
                .device
                .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                    label: Some("forest leaf record"),
                    bind_group_layouts: &[Some(scene), Some(tables), None, Some(&record_layout)],
                    immediate_size: 0,
                });
            let module =
                crate::later::Module::new(gpu, "forest leaf record", shaders::forest_leaf_record);
            crate::later::Later::compute(
                gpu,
                "forest leaf record",
                Box::new(move |told| {
                    told(&wgpu::ComputePipelineDescriptor {
                        label: Some("forest leaf record"),
                        layout: Some(&groups),
                        module: &module,
                        entry_point: Some("record"),
                        compilation_options: Default::default(),
                        cache: None,
                    })
                }),
            )
        };
        Self {
            record_layout,
            record,
            classify: pipe("forest foliage classify", &classify_layout, "classify"),
            prefix: pipe("forest foliage prefix", &prefix_layout, "prefix"),
            finalize: pipe("forest foliage finalize", &finalize_layout, "finalize"),
            scatter: pipe("forest foliage scatter", &scatter_layout, "scatter"),
            classify_layout,
            prefix_layout,
            finalize_layout,
            scatter_layout,
        }
    }
}

impl FoliageSelectPipelines {
    /// Over the placements, the selected leaves, the slot's draws, the groups
    /// and the records.
    pub(super) fn record_group(&self, gpu: &Gpu, buffers: [&wgpu::Buffer; 5]) -> wgpu::BindGroup {
        let [placements, packed, starts, clusters, records] = buffers;
        let slot = wgpu::BindingResource::Buffer(wgpu::BufferBinding {
            buffer: starts,
            offset: 0,
            size: wgpu::BufferSize::new(DRAW_SLOT_BYTES),
        });
        let entry = |binding, resource| wgpu::BindGroupEntry { binding, resource };
        gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("forest leaf record"),
            layout: &self.record_layout,
            entries: &[
                entry(0, placements.as_entire_binding()),
                entry(1, packed.as_entire_binding()),
                entry(2, slot),
                entry(4, clusters.as_entire_binding()),
                entry(6, records.as_entire_binding()),
            ],
        })
    }
}

pub(super) struct SlotComputeGroups {
    pub(super) key: SlotBindKey,
    pub(super) classify: wgpu::BindGroup,
    pub(super) prefix: wgpu::BindGroup,
    pub(super) finalize: wgpu::BindGroup,
    pub(super) scatter: wgpu::BindGroup,
}

#[allow(clippy::too_many_arguments)]
pub(super) fn build_slot_groups(
    gpu: &Gpu,
    pipelines: &FoliageSelectPipelines,
    key: SlotBindKey,
    config: &wgpu::Buffer,
    placements: &wgpu::Buffer,
    clusters: &wgpu::Buffer,
    trees: &wgpu::Buffer,
    jobs: &wgpu::Buffer,
    leaf_meta: &wgpu::Buffer,
    group_counts: &wgpu::Buffer,
    level_counts: &wgpu::Buffer,
    global_cursor: &wgpu::Buffer,
    starts: &wgpu::Buffer,
    draw_args: &wgpu::Buffer,
    out_packed: &wgpu::Buffer,
) -> SlotComputeGroups {
    fn e<'a>(binding: u32, buf: &'a wgpu::Buffer) -> wgpu::BindGroupEntry<'a> {
        wgpu::BindGroupEntry {
            binding,
            resource: buf.as_entire_binding(),
        }
    }
    let make = |label, layout, entries: &[wgpu::BindGroupEntry<'_>]| {
        gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some(label),
            layout,
            entries,
        })
    };
    SlotComputeGroups {
        key,
        classify: make(
            "forest foliage classify",
            &pipelines.classify_layout,
            &[
                e(0, config),
                e(1, placements),
                e(2, trees),
                e(3, jobs),
                e(4, leaf_meta),
                e(5, group_counts),
                e(12, clusters),
            ],
        ),
        prefix: make(
            "forest foliage prefix",
            &pipelines.prefix_layout,
            &[e(0, config), e(5, group_counts), e(6, level_counts)],
        ),
        finalize: make(
            "forest foliage finalize",
            &pipelines.finalize_layout,
            &[
                e(0, config),
                e(6, level_counts),
                e(7, global_cursor),
                e(8, starts),
                e(9, draw_args),
            ],
        ),
        scatter: make(
            "forest foliage scatter",
            &pipelines.scatter_layout,
            &[
                e(0, config),
                e(1, placements),
                e(3, jobs),
                e(4, leaf_meta),
                e(5, group_counts),
                e(8, starts),
                e(9, draw_args),
                e(10, out_packed),
                e(12, clusters),
            ],
        ),
    }
}
