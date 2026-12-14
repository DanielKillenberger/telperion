//! The one way a frame leaves a renderer. Every lit pass - sky, ground, wood,
//! leaves, flowers, water, undergrowth - draws linear radiance into a float
//! picture this module owns; four small passes then gather the glow of what
//! outshines a lit white surface, roll the picture into the display's range
//! with AgX and write it to the caller's target (`shaders/hdr_post.wgsl`).
//! `Renderer` and `ForestRenderer` both draw through it, so a still, a canvas
//! and a forest are toned by the same curve. The clay room passes through
//! exact, and an overlay is drawn after it, over the toned picture.
use crate::{
    device::Gpu,
    pass::{self, Surface, Target},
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
    /// over and resolves: a sample at a time from the scene's own samples,
    /// so the overlay meets at each what stands there. None at one sample,
    /// where the picture is it.
    under_overlay: Option<(wgpu::BindGroupLayout, wgpu::RenderPipeline)>,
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
        let block = wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Uniform,
            has_dynamic_offset: false,
            min_binding_size: None,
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
                    entry(3, block),
                ],
            });
        // The glow, the sampler and the block as above, and the scene's
        // samples where the picture was.
        let samples = wgpu::BindingType::Texture {
            sample_type: wgpu::TextureSampleType::Float { filterable: false },
            view_dimension: wgpu::TextureViewDimension::D2,
            multisampled: true,
        };
        let layered = (output.samples > 1).then(|| {
            gpu.device
                .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                    label: Some("hdr post under overlay"),
                    entries: &[
                        entry(1, picture),
                        entry(
                            2,
                            wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                        ),
                        entry(3, block),
                        entry(4, samples),
                    ],
                })
        });
        let make = |group: &wgpu::BindGroupLayout,
                    fragment: &str,
                    target: Surface,
                    label: &'static str| {
            let pipeline_layout =
                gpu.device
                    .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                        label: Some(label),
                        bind_group_layouts: &[Some(group)],
                        immediate_size: 0,
                    });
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
            extract: make(&layout, "extract", glow, "hdr glow extract"),
            blur: make(&layout, "blur", glow, "hdr glow blur"),
            composite: make(&layout, "composite", flat, "hdr composite"),
            under_overlay: layered.map(|group| {
                let pipeline = make(
                    &group,
                    "composite_samples",
                    output,
                    "hdr composite under overlay",
                );
                (group, pipeline)
            }),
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
            self.targets = Some(Targets::new(self, gpu, size, grade));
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
    /// frame's last pass. With `overlay` it lands in the caller's colour
    /// instead, a sample at a time from the samples the scene's last pass
    /// kept (`Target::kept`), for a pass after it to draw over and resolve. `end` closes a timed frame's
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
        let flat = (&self.composite, &targets.groups[3]);
        let layered = self.under_overlay.as_ref().zip(targets.layered.as_ref());
        let (out, (composite, group)) = match (layered.filter(|_| overlay), target.resolve) {
            (Some(((_, layered), group)), _) => {
                // The scene kept its samples for this composite, so the
                // picture the glow is gathered from is resolved here.
                if let (Some(samples), false) = (&targets.samples, targets.grade.exact) {
                    resolve(encoder, samples, &targets.picture);
                }
                (target.colour, (layered, group))
            }
            (None, Some(picture)) => (picture, flat),
            (None, None) => (target.colour, flat),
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
            let group = if step == last {
                group
            } else {
                &targets.groups[step]
            };
            pass.set_bind_group(0, group, &[]);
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

/// Resolves `samples` into `picture` and keeps both: a pass that draws nothing.
fn resolve(
    encoder: &mut wgpu::CommandEncoder,
    samples: &wgpu::TextureView,
    picture: &wgpu::TextureView,
) {
    encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("hdr resolve"),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view: samples,
            depth_slice: None,
            resolve_target: Some(picture),
            ops: wgpu::Operations {
                load: wgpu::LoadOp::Load,
                store: wgpu::StoreOp::Store,
            },
        })],
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    });
}

mod targets;
#[cfg(test)]
mod tests;
use targets::{params, Targets};
