//! The layouts selection binds through, and the groups built to them. The
//! compute pass reads and writes every selection buffer; the foliage pass sees
//! only the placements, the lists and the start word of the level it is
//! drawing, read-only, that word at the level's own offset.
use crate::{
    buffer::Held,
    device::Gpu,
    later::{Later, Module},
};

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

/// What the draws read a level through. A blade's fragments look its values
/// up by its placement, so all but the lists are theirs to read too.
pub fn draw_layout(gpu: &Gpu) -> wgpu::BindGroupLayout {
    let vertex = wgpu::ShaderStages::VERTEX;
    let both = wgpu::ShaderStages::VERTEX_FRAGMENT;
    gpu.device
        .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("foliage selection"),
            entries: &[
                storage(0, both, true, false),
                storage(1, vertex, true, false),
                // How deep each cell of the crown stands in its own mass.
                storage(2, both, true, false),
                // The level being drawn arrives as a dynamic offset to its
                // start word in the lists, read as a uniform.
                uniform(3, both, true),
                // Per-placement limb index for hierarchical wind (dummy [0] when calm).
                storage(4, both, true, false),
                // Per-placement quantized volumetric sky_visibility (4 u8 per u32).
                storage(5, both, true, false),
                // The element's surface coordinates, sheets and pivots, by vertex.
                storage(6, wgpu::ShaderStages::FRAGMENT, true, false),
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
    [limbs, sky_vis, sheets]: [&wgpu::Buffer; 3],
) -> wgpu::BindGroup {
    let whole = [placements, lists, masses].map(|held| held.buffer().as_entire_binding());
    group(
        gpu,
        layout,
        "foliage selection",
        whole,
        starts.buffer(),
        [limbs, sky_vis, sheets],
    )
}

/// A draw group: the three whole buffers, then a start word's window at
/// offset zero (which the dynamic offset moves), then per-placement limb IDs,
/// per-placement quantized volumetric `sky_visibility` and the element's
/// sheets.
fn group(
    gpu: &Gpu,
    layout: &wgpu::BindGroupLayout,
    label: &'static str,
    whole: [wgpu::BindingResource<'_>; 3],
    starts: &wgpu::Buffer,
    beside: [&wgpu::Buffer; 3],
) -> wgpu::BindGroup {
    let start = wgpu::BindingResource::Buffer(wgpu::BufferBinding {
        buffer: starts,
        offset: 0,
        size: wgpu::BufferSize::new(48),
    });
    let entries: Vec<wgpu::BindGroupEntry<'_>> = whole
        .into_iter()
        .chain([start])
        .chain(beside.map(|b| b.as_entire_binding()))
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
/// naming it, and its start at zero, beside the element's `sheets`.
pub fn leaf_group(
    gpu: &Gpu,
    layout: &wgpu::BindGroupLayout,
    sheets: &wgpu::Buffer,
) -> wgpu::BindGroup {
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
    let start = held("leaf start", bytemuck::cast_slice(&[0u32; 12]));
    let limbs = held("leaf limbs", bytemuck::cast_slice(&[0u32]));
    let sky_vis = held("leaf sky vis", bytemuck::cast_slice(&[0xFFFF_FFFFu32]));
    let whole = [&placements, &list, &masses].map(|b| b.as_entire_binding());
    group(
        gpu,
        layout,
        "leaf selection",
        whole,
        &start,
        [&limbs, &sky_vis, sheets],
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
pub fn pipelines(gpu: &Gpu, bind: &wgpu::BindGroupLayout) -> [Later<wgpu::ComputePipeline>; 3] {
    let shader = Module::new(gpu, "select", crate::shaders::select);
    let layout = gpu
        .device
        .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("select"),
            bind_group_layouts: &[Some(bind)],
            immediate_size: 0,
        });
    ["select", "prefix", "scatter"].map(|entry| {
        let (layout, shader) = (layout.clone(), shader.clone());
        Later::compute(
            gpu,
            entry,
            Box::new(move |told| {
                told(&wgpu::ComputePipelineDescriptor {
                    label: Some(entry),
                    layout: Some(&layout),
                    module: &shader,
                    entry_point: Some(entry),
                    compilation_options: Default::default(),
                    cache: None,
                })
            }),
        )
    })
}
