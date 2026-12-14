//! The float picture, its samples and its glow for one frame size, and the
//! groups the post passes read them through (`hdr.rs`).
use super::{
    glow_size, Grade, Hdr, CINEMA_STRENGTH, CINEMA_VIGNETTE, EXPOSURE, FORMAT, KNEE, STRENGTH,
    THRESHOLD,
};
use crate::{buffer::Owned, device::Gpu, scene::DEPTH_FORMAT};

/// The float picture, its sampleable depth and the two glow textures for one
/// frame size, with the four passes' groups bound over them.
pub(super) struct Targets {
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
    pub(super) glow: [wgpu::TextureView; 2],
    pub(super) params: [Owned; 4],
    pub(super) groups: [wgpu::BindGroup; 3],
    pub(super) composite: wgpu::BindGroup,
}

impl Targets {
    pub(super) fn new(hdr: &Hdr, gpu: &Gpu, size: (u32, u32), grade: Grade) -> Self {
        let small = glow_size(size);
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
        let glow = [float("hdr glow a", small, 1), float("hdr glow b", small, 1)];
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
        let params: [Owned; 4] = std::array::from_fn(|step| {
            let buffer = Owned::create(
                gpu,
                &wgpu::BufferDescriptor {
                    label: Some("hdr post params"),
                    size: 48,
                    usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                },
            );
            let words = params(size, step, grade);
            gpu.queue
                .write_buffer(&buffer, 0, bytemuck::cast_slice(&words));
            buffer
        });
        // Extract reads the picture, each blur the other glow, and the
        // composite reads the picture (or samples), finished glow, and owned depth.
        let sources = [
            (&picture, &picture),
            (&glow[0], &glow[0]),
            (&glow[1], &glow[1]),
        ];
        let groups = std::array::from_fn(|step| {
            let (first, second) = sources[step];
            gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("hdr post"),
                layout: &hdr.layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(first),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::TextureView(second),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: wgpu::BindingResource::Sampler(&hdr.sampler),
                    },
                    wgpu::BindGroupEntry {
                        binding: 3,
                        resource: params[step].as_entire_binding(),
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
                            resource: params[3].as_entire_binding(),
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
                    resource: params[3].as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 5,
                    resource: wgpu::BindingResource::TextureView(single_depth_view),
                },
            ],
        });
        Self {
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

/// One pass's uniform block (`PostParams`): the texel it steps by and the
/// way it blurs, the light the glow is gathered with, and the grade.
pub(super) fn params(size: (u32, u32), step: usize, grade: Grade) -> [f32; 12] {
    let inverse = |(w, h): (u32, u32)| [1.0 / w as f32, 1.0 / h as f32];
    let small = inverse(glow_size(size));
    let (texel, along) = match step {
        1 => (small, [1.0, 0.0]),
        2 => (small, [0.0, 1.0]),
        _ => (inverse(size), [0.0, 0.0]),
    };
    let strength = if grade.cinema {
        CINEMA_STRENGTH
    } else {
        STRENGTH
    };
    let on = |flag: bool| f32::from(u8::from(flag));
    let cinema = on(grade.cinema);
    [
        texel[0],
        texel[1],
        along[0],
        along[1],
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
