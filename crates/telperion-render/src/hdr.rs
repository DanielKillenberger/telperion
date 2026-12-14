//! The one way a frame leaves a renderer. Every lit pass - sky, ground, wood,
//! leaves, flowers, water, undergrowth - draws linear radiance into a float
//! picture this module owns; four small passes then gather the glow of what
//! outshines a lit white surface, roll the picture into the display's range
//! with AgX and write it to the caller's target (`shaders/hdr_post.wgsl`).
//! `Renderer` and `ForestRenderer` both draw through it, so a still, a canvas
//! and a forest are toned by the same curve. The clay room passes through
//! exact, and an overlay is drawn after it, over the toned picture.
use crate::{
    buffer::Owned,
    device::Gpu,
    pass::{self, attachment, Surface, Target},
    scene::DEPTH_FORMAT,
    shaders,
};

/// What the scene is drawn into: sixteen-bit float, so a sun of radiance
/// three and its glints keep their own values until the curve rolls them off.
pub(crate) const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
/// Radiance is handed to the curve as it is: the scene rows were fitted with
/// a lit bark of reflectance 0.15 landing where AgX puts it.
const EXPOSURE: f32 = 1.25;
/// The luminance a pixel has to pass before any of it glows. A white surface
/// in the default sun reflects under this, so only the sun's disc, its halo
/// and a mirror's glint glow.
const THRESHOLD: f32 = 1.15;
const KNEE: f32 = 0.5;
/// How strongly the glow is laid back over the picture, plain and graded.
const STRENGTH: f32 = 0.05;
const CINEMA_STRENGTH: f32 = 0.16;
/// How far the corners darken under the cinema grade.
const CINEMA_VIGNETTE: f32 = 0.085;

/// How a frame is finished on its way out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct Grade {
    /// The clay room and the organ mask: the picture as drawn, no curve.
    pub exact: bool,
    /// The forest's cinema grade (fn-393) over the curve.
    pub cinema: bool,
}

/// The surface a caller makes its targets for: its colour format at the
/// count asked for where that format, the float picture and the depth beside
/// them all multisample, and one sample where any does not. The whole frame
/// takes one count because a pass draws into the pair.
pub(crate) fn output(gpu: &Gpu, format: wgpu::TextureFormat, samples: u32) -> Surface {
    let colour = gpu.supports_samples(format, samples) && gpu.supports_samples(FORMAT, samples);
    Surface {
        format,
        samples: pass::samples(colour, gpu.supports_samples(DEPTH_FORMAT, samples), samples),
    }
}

/// The float picture and the two glow textures for one frame size, with the
/// four passes' groups bound over them.
struct Targets {
    size: (u32, u32),
    grade: Grade,
    /// The multisampled colour the scene's passes write, at more than one
    /// sample; the picture is what they resolve into.
    samples: Option<wgpu::TextureView>,
    picture: wgpu::TextureView,
    glow: [wgpu::TextureView; 2],
    params: [Owned; 4],
    groups: [wgpu::BindGroup; 4],
}

/// The quarter size the glow is gathered at.
pub(crate) fn glow_size((w, h): (u32, u32)) -> (u32, u32) {
    ((w / 4).max(1), (h / 4).max(1))
}

/// The post passes' pipelines and the targets of the size last drawn.
pub(crate) struct Hdr {
    output: Surface,
    layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    extract: wgpu::RenderPipeline,
    blur: wgpu::RenderPipeline,
    /// Into the caller's single-sample picture.
    composite: wgpu::RenderPipeline,
    /// Into the caller's multisampled colour, which an overlay then draws
    /// over and resolves; none at one sample, where the picture is it.
    under_overlay: Option<wgpu::RenderPipeline>,
    targets: Option<Targets>,
}

impl Hdr {
    pub(crate) fn new(gpu: &Gpu, output: Surface) -> Self {
        let module = shaders::module(gpu, "hdr post", shaders::hdr_post());
        let entry = |binding, ty| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty,
            count: None,
        };
        let picture = wgpu::BindingType::Texture {
            sample_type: wgpu::TextureSampleType::Float { filterable: true },
            view_dimension: wgpu::TextureViewDimension::D2,
            multisampled: false,
        };
        let layout = gpu
            .device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("hdr post"),
                entries: &[
                    entry(0, picture),
                    entry(1, picture),
                    entry(
                        2,
                        wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    ),
                    entry(
                        3,
                        wgpu::BindingType::Buffer {
                            ty: wgpu::BufferBindingType::Uniform,
                            has_dynamic_offset: false,
                            min_binding_size: None,
                        },
                    ),
                ],
            });
        let pipeline_layout = gpu
            .device
            .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("hdr post"),
                bind_group_layouts: &[Some(&layout)],
                immediate_size: 0,
            });
        let make = |fragment: &str, target: Surface, label: &'static str| {
            gpu.device
                .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                    label: Some(label),
                    layout: Some(&pipeline_layout),
                    vertex: wgpu::VertexState {
                        module: &module,
                        entry_point: Some("vertex"),
                        compilation_options: Default::default(),
                        buffers: &[],
                    },
                    fragment: Some(wgpu::FragmentState {
                        module: &module,
                        entry_point: Some(fragment),
                        compilation_options: Default::default(),
                        targets: &[Some(target.format.into())],
                    }),
                    primitive: Default::default(),
                    depth_stencil: None,
                    multisample: wgpu::MultisampleState {
                        count: target.samples,
                        ..Default::default()
                    },
                    multiview_mask: None,
                    cache: None,
                })
        };
        let glow = Surface {
            format: FORMAT,
            samples: 1,
        };
        let flat = Surface {
            samples: 1,
            ..output
        };
        let sampler = gpu.device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("hdr post"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        Self {
            extract: make("extract", glow, "hdr glow extract"),
            blur: make("blur", glow, "hdr glow blur"),
            composite: make("composite", flat, "hdr composite"),
            under_overlay: (output.samples > 1)
                .then(|| make("composite", output, "hdr composite under overlay")),
            output,
            layout,
            sampler,
            targets: None,
        }
    }

    /// What a caller makes its targets for.
    pub(crate) fn output(&self) -> Surface {
        self.output
    }

    /// What every lit pipeline is built to draw into: the float format at
    /// the frame's own sample count.
    pub(crate) fn surface(&self) -> Surface {
        Surface {
            format: FORMAT,
            samples: self.output.samples,
        }
    }

    /// Lets the picture go, so the next frame makes it again: what a frame
    /// that failed on the device leaves behind is not drawn into twice.
    pub(crate) fn forget(&mut self) {
        self.targets = None;
    }

    /// Stands the picture up for a frame of `size` finished as `grade`,
    /// making its textures again only when the size changed.
    pub(crate) fn ready(&mut self, gpu: &Gpu, size: (u32, u32), grade: Grade) {
        let size = (size.0.max(1), size.1.max(1));
        if self.targets.as_ref().is_none_or(|t| t.size != size) {
            self.targets = Some(self.targets_of(gpu, size, grade));
        }
        let targets = self.targets.as_mut().expect("made above");
        if targets.grade != grade {
            targets.grade = grade;
            for (step, buffer) in targets.params.iter().enumerate() {
                let words = params(size, step, grade);
                gpu.queue
                    .write_buffer(buffer, 0, bytemuck::cast_slice(&words));
            }
        }
    }

    fn targets_of(&self, gpu: &Gpu, size: (u32, u32), grade: Grade) -> Targets {
        let small = glow_size(size);
        let sampled = |label: &str, size: (u32, u32)| {
            gpu.device
                .create_texture(&wgpu::TextureDescriptor {
                    label: Some(label),
                    size: wgpu::Extent3d {
                        width: size.0,
                        height: size.1,
                        depth_or_array_layers: 1,
                    },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format: FORMAT,
                    usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                        | wgpu::TextureUsages::TEXTURE_BINDING,
                    view_formats: &[],
                })
                .create_view(&Default::default())
        };
        let picture = sampled("hdr picture", size);
        let glow = [sampled("hdr glow a", small), sampled("hdr glow b", small)];
        let samples = (self.output.samples > 1).then(|| {
            attachment(gpu, "hdr samples", FORMAT, size, self.output.samples)
                .create_view(&Default::default())
        });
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
            let words = self::params(size, step, grade);
            gpu.queue
                .write_buffer(&buffer, 0, bytemuck::cast_slice(&words));
            buffer
        });
        // Extract reads the picture, each blur the other glow, and the
        // composite the picture with the finished glow.
        let sources = [
            (&picture, &picture),
            (&glow[0], &glow[0]),
            (&glow[1], &glow[1]),
            (&picture, &glow[0]),
        ];
        let groups = std::array::from_fn(|step| {
            let (first, second) = sources[step];
            gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("hdr post"),
                layout: &self.layout,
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
                        resource: wgpu::BindingResource::Sampler(&self.sampler),
                    },
                    wgpu::BindGroupEntry {
                        binding: 3,
                        resource: params[step].as_entire_binding(),
                    },
                ],
            })
        });
        Targets {
            size,
            grade,
            samples,
            picture,
            glow,
            params,
            groups,
        }
    }

    /// Where the scene's passes draw: the float picture, multisampled and
    /// resolved where the frame is, over the caller's own depth.
    pub(crate) fn scene<'a>(&'a self, depth: &'a wgpu::TextureView) -> Target<'a> {
        let targets = self
            .targets
            .as_ref()
            .expect("`ready` stands the picture up");
        match &targets.samples {
            Some(samples) => Target {
                colour: samples,
                depth,
                resolve: Some(&targets.picture),
            },
            None => Target {
                colour: &targets.picture,
                depth,
                resolve: None,
            },
        }
    }

    /// Records the four passes: extract, blur across, blur down, and the
    /// toned composite. The composite lands in the caller's picture, the
    /// frame's last pass; with `overlay`, or where the caller kept its
    /// samples unresolved, it lands in the caller's colour instead, for a
    /// pass after it to draw over and resolve. `end` closes a timed frame's
    /// vegetation pair on the composite.
    pub(crate) fn present(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        target: Target<'_>,
        overlay: bool,
        mut end: Option<wgpu::RenderPassTimestampWrites<'_>>,
    ) {
        let targets = self
            .targets
            .as_ref()
            .expect("`ready` stands the picture up");
        let (out, composite) = match (target.resolve.filter(|_| !overlay), &self.under_overlay) {
            (Some(picture), _) => (picture, &self.composite),
            (None, Some(layered)) => (target.colour, layered),
            (None, None) => (target.colour, &self.composite),
        };
        let steps = [
            ("hdr glow extract", &targets.glow[0], &self.extract),
            ("hdr glow blur across", &targets.glow[1], &self.blur),
            ("hdr glow blur down", &targets.glow[0], &self.blur),
            ("hdr composite", out, composite),
        ];
        let last = steps.len() - 1;
        for (step, (label, view, pipeline)) in steps.into_iter().enumerate() {
            // The clay room takes no glow, so its three passes are not drawn.
            if targets.grade.exact && step != last {
                continue;
            }
            let timestamp_writes = if step == last { end.take() } else { None };
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some(label),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_pipeline(pipeline);
            pass.set_bind_group(0, &targets.groups[step], &[]);
            pass.draw(0..3, 0..1);
        }
    }

    /// Bytes the picture and its glow hold on the device.
    pub(crate) fn bytes(&self) -> u64 {
        let Some(targets) = &self.targets else {
            return 0;
        };
        let texels = |(w, h): (u32, u32)| u64::from(w) * u64::from(h) * 8;
        let samples = targets
            .samples
            .as_ref()
            .map_or(0, |_| u64::from(self.output.samples));
        texels(targets.size) * (1 + samples)
            + 2 * texels(glow_size(targets.size))
            + targets.params.iter().map(|p| p.size()).sum::<u64>()
    }
}

/// One pass's uniform block (`PostParams`): the texel it steps by and the
/// way it blurs, the light the glow is gathered with, and the grade.
fn params(size: (u32, u32), step: usize, grade: Grade) -> [f32; 12] {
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

#[cfg(test)]
mod tests;
