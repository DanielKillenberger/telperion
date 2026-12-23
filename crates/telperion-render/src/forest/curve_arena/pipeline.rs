//! Compute pipelines and cached bind groups for `ForestCurveArena`.

use crate::{device::Gpu, shaders};

pub(super) type BindKey = (u64, u64, u64, u64, u64, u64);

/// Six compute pipelines compiled once for `ForestCurveArena`.
pub(crate) struct CurvePipelines {
    pub(super) count_layout: wgpu::BindGroupLayout,
    pub(super) scan_local_layout: wgpu::BindGroupLayout,
    pub(super) scan_blocks_layout: wgpu::BindGroupLayout,
    pub(super) scan_add_layout: wgpu::BindGroupLayout,
    pub(super) emit_layout: wgpu::BindGroupLayout,
    pub(super) count: wgpu::ComputePipeline,
    pub(super) scan_local: wgpu::ComputePipeline,
    pub(super) scan_blocks: wgpu::ComputePipeline,
    pub(super) scan_add: wgpu::ComputePipeline,
    pub(super) emit: wgpu::ComputePipeline,
    pub(super) emit_slices: wgpu::ComputePipeline,
}

fn layout_entry(binding: u32, ty: wgpu::BufferBindingType) -> wgpu::BindGroupLayoutEntry {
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

impl CurvePipelines {
    pub(crate) fn new(gpu: &Gpu) -> Self {
        let module = shaders::module(gpu, "forest curve", shaders::forest_curve());
        let uniform = |b| layout_entry(b, wgpu::BufferBindingType::Uniform);
        let ro = |b| layout_entry(b, wgpu::BufferBindingType::Storage { read_only: true });
        let rw = |b| layout_entry(b, wgpu::BufferBindingType::Storage { read_only: false });
        let make = |label, entries: &[wgpu::BindGroupLayoutEntry]| {
            gpu.device
                .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                    label: Some(label),
                    entries,
                })
        };
        let count_layout = make(
            "forest curve count",
            &[uniform(0), ro(1), ro(2), ro(3), ro(4), rw(5), rw(6)],
        );
        let scan_local_layout = make("forest curve scan_local", &[uniform(0), rw(5), rw(7)]);
        let scan_blocks_layout = make(
            "forest curve scan_blocks",
            &[uniform(0), rw(7), rw(8), rw(11)],
        );
        let scan_add_layout = make("forest curve scan_add", &[uniform(0), rw(5), rw(7)]);
        let emit_layout = make(
            "forest curve emit",
            &[
                uniform(0),
                ro(1),
                ro(2),
                ro(3),
                ro(4),
                rw(5),
                rw(8),
                rw(9),
                rw(10),
            ],
        );
        let pipe = |label, bgl: &wgpu::BindGroupLayout, entry| {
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
                    entry_point: Some(entry),
                    compilation_options: Default::default(),
                    cache: None,
                })
        };
        Self {
            count: pipe("forest curve count", &count_layout, "count_segments"),
            scan_local: pipe("forest curve scan_local", &scan_local_layout, "scan_local"),
            scan_blocks: pipe(
                "forest curve scan_blocks",
                &scan_blocks_layout,
                "scan_blocks_pass",
            ),
            scan_add: pipe("forest curve scan_add", &scan_add_layout, "scan_add"),
            emit: pipe("forest curve emit", &emit_layout, "emit_segments"),
            emit_slices: pipe("forest curve emit slices", &emit_layout, "emit_slices"),
            count_layout,
            scan_local_layout,
            scan_blocks_layout,
            scan_add_layout,
            emit_layout,
        }
    }
}

pub(super) struct PassGroups {
    pub(super) key: BindKey,
    pub(super) count: wgpu::BindGroup,
    pub(super) scan_local: wgpu::BindGroup,
    pub(super) scan_blocks: wgpu::BindGroup,
    pub(super) scan_add: wgpu::BindGroup,
    pub(super) emit: wgpu::BindGroup,
}

#[allow(clippy::too_many_arguments)]
pub(super) fn build_groups(
    gpu: &Gpu,
    pipelines: &CurvePipelines,
    key: BindKey,
    config: &wgpu::Buffer,
    points: &wgpu::Buffer,
    segments: &wgpu::Buffer,
    trees: &wgpu::Buffer,
    jobs: &wgpu::Buffer,
    segment_work: &wgpu::Buffer,
    dense: &wgpu::Buffer,
    scan_blocks: &wgpu::Buffer,
    draw_args: &wgpu::Buffer,
    shared_cursor: &wgpu::Buffer,
    out_vertices: &wgpu::Buffer,
    out_indices: &wgpu::Buffer,
) -> PassGroups {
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
    PassGroups {
        key,
        count: make(
            "forest curve count",
            &pipelines.count_layout,
            &[
                e(0, config),
                e(1, points),
                e(2, segments),
                e(3, trees),
                e(4, jobs),
                e(5, segment_work),
                e(6, dense),
            ],
        ),
        scan_local: make(
            "forest curve scan_local",
            &pipelines.scan_local_layout,
            &[e(0, config), e(5, segment_work), e(7, scan_blocks)],
        ),
        scan_blocks: make(
            "forest curve scan_blocks",
            &pipelines.scan_blocks_layout,
            &[
                e(0, config),
                e(7, scan_blocks),
                e(8, draw_args),
                e(11, shared_cursor),
            ],
        ),
        scan_add: make(
            "forest curve scan_add",
            &pipelines.scan_add_layout,
            &[e(0, config), e(5, segment_work), e(7, scan_blocks)],
        ),
        emit: make(
            "forest curve emit",
            &pipelines.emit_layout,
            &[
                e(0, config),
                e(1, points),
                e(2, segments),
                e(3, trees),
                e(4, jobs),
                e(5, segment_work),
                e(8, draw_args),
                e(9, out_vertices),
                e(10, out_indices),
            ],
        ),
    }
}
