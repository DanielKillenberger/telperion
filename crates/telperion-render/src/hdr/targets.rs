//! The float picture, its samples and its glow for one frame size, and the
//! groups the post passes read them through (`hdr.rs`).
use super::{
    glow_size, Grade, Hdr, CINEMA_STRENGTH, CINEMA_VIGNETTE, EXPOSURE, FORMAT, KNEE, STRENGTH,
    THRESHOLD,
};
use crate::{buffer::Owned, device::Gpu, scene::DEPTH_FORMAT};

/// The float picture, its sampleable depth and the glow pyramid for one
/// frame size, with the post passes' groups bound over them.
pub(super) struct Targets {
    pub(super) veil: std::sync::OnceLock<super::veil::Bindings>,
    pub(super) size: (u32, u32),
    pub(super) grade: Grade,
    /// The multisampled colour the scene's passes write, at more than one
    /// sample; the picture is what they resolve into.
    pub(super) samples: Option<wgpu::TextureView>,
    /// Sampleable depth attachment owned by the HDR pipeline so external
    /// callers can pass `RENDER_ATTACHMENT`-only `Target.depth` views while
    /// SSAO and overlays still read the frame's depth without validation errors.
    pub(super) depth: wgpu::TextureView,
    /// What the composite reads at more than one sample: those samples
    /// themselves, and the glow.
    pub(super) layered: Option<wgpu::BindGroup>,
    pub(super) picture: wgpu::TextureView,
    pub(super) glow: [wgpu::TextureView; 4],
    pub(super) params: Owned,
    pub(super) groups: [wgpu::BindGroup; 5],
    pub(super) composite: wgpu::BindGroup,
}

impl Targets {
    pub(super) fn new(hdr: &Hdr, gpu: &Gpu, size: (u32, u32), grade: Grade) -> Self {
        let float = |label: &str, size: (u32, u32), sample_count: u32| {
            gpu.device
                .create_texture(&wgpu::TextureDescriptor {
                    label: Some(label),
                    size: wgpu::Extent3d {
                        width: size.0,
                        height: size.1,
                        depth_or_array_layers: 1,
                    },
                    mip_level_count: 1,
                    sample_count,
                    dimension: wgpu::TextureDimension::D2,
                    format: FORMAT,
                    usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                        | wgpu::TextureUsages::TEXTURE_BINDING,
                    view_formats: &[],
                })
                .create_view(&Default::default())
        };
        let picture = float("hdr picture", size, 1);
        let glow = std::array::from_fn(|i| float("hdr glow", mip_size(size, i), 1));
        let samples =
            (hdr.output.samples > 1).then(|| float("hdr samples", size, hdr.output.samples));
        let depth = gpu
            .device
            .create_texture(&wgpu::TextureDescriptor {
                label: Some("hdr depth"),
                size: wgpu::Extent3d {
                    width: size.0,
                    height: size.1,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: hdr.output.samples,
                dimension: wgpu::TextureDimension::D2,
                format: DEPTH_FORMAT,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                    | wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            })
            .create_view(&Default::default());
        let params = {
            let buffer = Owned::create(
                gpu,
                &wgpu::BufferDescriptor {
                    label: Some("hdr post params"),
                    size: 32,
                    usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                },
            );
            let words = params(grade);
            gpu.queue
                .write_buffer(&buffer, 0, bytemuck::cast_slice(&words));
            buffer
        };
        // Each level serves as the source of both its neighbours.
        let groups = std::array::from_fn(|step| {
            let source = if step == 0 { &picture } else { &glow[step - 1] };
            gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("hdr post"),
                layout: &hdr.layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(source),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::TextureView(source),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: wgpu::BindingResource::Sampler(&hdr.sampler),
                    },
                    wgpu::BindGroupEntry {
                        binding: 3,
                        resource: params.as_entire_binding(),
                    },
                ],
            })
        });
        let layered = hdr
            .layered
            .as_ref()
            .zip(samples.as_ref())
            .map(|(layout, samples)| {
                gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("hdr post samples"),
                    layout,
                    entries: &[
                        wgpu::BindGroupEntry {
                            binding: 1,
                            resource: wgpu::BindingResource::TextureView(&glow[0]),
                        },
                        wgpu::BindGroupEntry {
                            binding: 2,
                            resource: wgpu::BindingResource::Sampler(&hdr.sampler),
                        },
                        wgpu::BindGroupEntry {
                            binding: 3,
                            resource: params.as_entire_binding(),
                        },
                        wgpu::BindGroupEntry {
                            binding: 4,
                            resource: wgpu::BindingResource::TextureView(samples),
                        },
                        wgpu::BindGroupEntry {
                            binding: 6,
                            resource: wgpu::BindingResource::TextureView(&depth),
                        },
                    ],
                })
            });
        // Single-sample composite bind group (when `samples == 1`, `depth` is single-sample).
        // When `samples > 1`, `layered` is used instead; avoid binding MSAA depth into a
        // non-MSAA layout by building a dummy single-sample depth view only if needed.
        let composite_depth;
        let single_depth_view = if hdr.output.samples == 1 {
            &depth
        } else {
            composite_depth = gpu
                .device
                .create_texture(&wgpu::TextureDescriptor {
                    label: Some("hdr single depth dummy"),
                    size: wgpu::Extent3d {
                        width: 1,
                        height: 1,
                        depth_or_array_layers: 1,
                    },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format: DEPTH_FORMAT,
                    usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                        | wgpu::TextureUsages::TEXTURE_BINDING,
                    view_formats: &[],
                })
                .create_view(&Default::default());
            &composite_depth
        };
        let composite = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("hdr post composite"),
            layout: &hdr.composite_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&picture),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&glow[0]),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(&hdr.sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: params.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 5,
                    resource: wgpu::BindingResource::TextureView(single_depth_view),
                },
            ],
        });
        Self {
            veil: Default::default(),
            size,
            grade,
            samples,
            depth,
            layered,
            picture,
            glow,
            params,
            groups,
            composite,
        }
    }
}

pub(super) fn mip_size(size: (u32, u32), level: usize) -> (u32, u32) {
    let (w, h) = glow_size(size);
    ((w >> level).max(1), (h >> level).max(1))
}

pub(super) fn params(grade: Grade) -> [f32; 8] {
    let strength = if grade.cinema {
        CINEMA_STRENGTH
    } else {
        STRENGTH
    };
    let on = |flag: bool| f32::from(u8::from(flag));
    let cinema = on(grade.cinema);
    [
        EXPOSURE,
        THRESHOLD,
        KNEE,
        strength,
        on(!grade.exact),
        CINEMA_VIGNETTE * cinema,
        cinema,
        0.0,
    ]
}
