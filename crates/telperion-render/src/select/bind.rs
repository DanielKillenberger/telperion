//! The layouts selection binds through, and the groups built to them. The
//! compute pass reads and writes every selection buffer; the foliage pass sees
//! only the placements, the lists and the start word of the level it is
//! drawing, read-only, that word at the level's own offset.
use crate::{buffer::Held, device::Gpu};

/// Column-major, the transform the leaf view's single placement carries. It
/// is packed through the core's own encoder, so the one leaf on stage is read
/// by exactly the arithmetic the crown's millions are.
const IDENTITY: [f32; 16] = [
    1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
];

pub fn compute_layout(gpu: &Gpu) -> wgpu::BindGroupLayout {
    let compute = wgpu::ShaderStages::COMPUTE;
    gpu.device
        .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("select"),
            entries: &[
                uniform(0, compute, false),
                storage(1, compute, true, false),
                storage(2, compute, true, false),
                storage(3, compute, false, false),
                storage(4, compute, false, false),
                storage(5, compute, false, false),
                storage(6, compute, false, false),
                storage(7, compute, false, false),
            ],
        })
}

pub fn draw_layout(gpu: &Gpu) -> wgpu::BindGroupLayout {
    let vertex = wgpu::ShaderStages::VERTEX;
    gpu.device
        .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("foliage selection"),
            entries: &[
                storage(0, vertex, true, false),
                storage(1, vertex, true, false),
                // How deep each cell of the crown stands in its own mass.
                storage(2, vertex, true, false),
                // The level being drawn arrives as a dynamic offset to its
                // start word in the lists, read as a uniform.
                uniform(3, vertex, true),
                // Per-placement limb index for hierarchical wind (dummy [0] when calm).
                storage(4, vertex, true, false),
                // Per-placement quantized volumetric sky_visibility (4 u8 per u32).
                storage(5, vertex, true, false),
            ],
        })
}

/// The group the pass fills the lists, the counters, the indirect blocks and
/// the starts through. Every buffer is bound whole.
pub fn compute_group(
    gpu: &Gpu,
    layout: &wgpu::BindGroupLayout,
    uniforms: &wgpu::Buffer,
    buffers: [&Held; 7],
) -> wgpu::BindGroup {
    let mut entries = vec![wgpu::BindGroupEntry {
        binding: 0,
        resource: uniforms.as_entire_binding(),
    }];
    entries.extend(
        buffers
            .iter()
            .enumerate()
            .map(|(n, held)| wgpu::BindGroupEntry {
                binding: n as u32 + 1,
                resource: held.buffer().as_entire_binding(),
            }),
    );
    gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("select"),
        layout,
        entries: &entries,
    })
}

/// The group the foliage pass draws a level through: the whole crown's
/// placements, lists and masses, one start word offset to the level at bind,
/// and per-placement limb indices for hierarchical wind.
pub fn draw_group(
    gpu: &Gpu,
    layout: &wgpu::BindGroupLayout,
    [placements, lists, masses]: [&Held; 3],
    starts: &Held,
    limbs: &wgpu::Buffer,
    sky_vis: &wgpu::Buffer,
) -> wgpu::BindGroup {
    let whole = [placements, lists, masses].map(|held| held.buffer().as_entire_binding());
    group(
        gpu,
        layout,
        "foliage selection",
        whole,
        starts.buffer(),
        limbs,
        sky_vis,
    )
}

/// A draw group: the three whole buffers, then a start word's window at
/// offset zero (which the dynamic offset moves), per-placement limb IDs,
/// and per-placement quantized volumetric `sky_visibility`.
fn group(
    gpu: &Gpu,
    layout: &wgpu::BindGroupLayout,
    label: &'static str,
    whole: [wgpu::BindingResource<'_>; 3],
    starts: &wgpu::Buffer,
    limbs: &wgpu::Buffer,
    sky_vis: &wgpu::Buffer,
) -> wgpu::BindGroup {
    let start = wgpu::BindingResource::Buffer(wgpu::BufferBinding {
        buffer: starts,
        offset: 0,
        size: wgpu::BufferSize::new(size_of::<u32>() as u64),
    });
    let entries: Vec<wgpu::BindGroupEntry<'_>> = whole
        .into_iter()
        .chain([
            start,
            limbs.as_entire_binding(),
            sky_vis.as_entire_binding(),
        ])
        .enumerate()
        .map(|(binding, resource)| wgpu::BindGroupEntry {
            binding: binding as u32,
            resource,
        })
        .collect();
    gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some(label),
        layout,
        entries: &entries,
    })
}

/// The leaf view's own placements and list: one matrix at identity, a list
/// naming it, and its start at zero. It never changes, so it is built once
/// with the device.
pub fn leaf_group(gpu: &Gpu, layout: &wgpu::BindGroupLayout) -> wgpu::BindGroup {
    let held = |label: &'static str, bytes: &[u8]| {
        let buffer = gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some(label),
            size: bytes.len() as u64,
            usage: wgpu::BufferUsages::STORAGE
                | wgpu::BufferUsages::UNIFORM
                | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        gpu.queue.write_buffer(&buffer, 0, bytes);
        buffer
    };
    let leaf = telperion_core::foliage::Reference::default().pack(&IDENTITY);
    let placements = held("leaf placement", bytemuck::cast_slice(&leaf));
    let list = held("leaf list", bytemuck::cast_slice(&[0u32]));
    let masses = held("leaf masses", bytemuck::cast_slice(&crate::mass::empty()));
    let start = held("leaf start", bytemuck::cast_slice(&[0u32]));
    let limbs = held("leaf limbs", bytemuck::cast_slice(&[0u32]));
    let sky_vis = held("leaf sky vis", bytemuck::cast_slice(&[0xFFFF_FFFFu32]));
    let whole = [&placements, &list, &masses].map(|b| b.as_entire_binding());
    group(
        gpu,
        layout,
        "leaf selection",
        whole,
        &start,
        &limbs,
        &sky_vis,
    )
}

fn uniform(
    binding: u32,
    visibility: wgpu::ShaderStages,
    has_dynamic_offset: bool,
) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility,
        ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Uniform,
            has_dynamic_offset,
            min_binding_size: None,
        },
        count: None,
    }
}

fn storage(
    binding: u32,
    visibility: wgpu::ShaderStages,
    read_only: bool,
    has_dynamic_offset: bool,
) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility,
        ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Storage { read_only },
            has_dynamic_offset,
            min_binding_size: None,
        },
        count: None,
    }
}

/// Dispatch boundaries make classification, prefixing and scattering visible
/// to one another without a device-wide spin barrier.
pub fn pipelines(gpu: &Gpu, bind: &wgpu::BindGroupLayout) -> [wgpu::ComputePipeline; 3] {
    let shader = crate::shaders::module(gpu, "select", crate::shaders::select());
    let layout = gpu
        .device
        .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("select"),
            bind_group_layouts: &[Some(bind)],
            immediate_size: 0,
        });
    ["select", "prefix", "scatter"].map(|entry| {
        gpu.device
            .create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                label: Some(entry),
                layout: Some(&layout),
                module: &shader,
                entry_point: Some(entry),
                compilation_options: Default::default(),
                cache: None,
            })
    })
}
