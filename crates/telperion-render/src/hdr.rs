//! The one way a frame leaves a renderer. Every lit pass - sky, ground, wood,
//! leaves, flowers, water, undergrowth - draws linear radiance into a float
//! picture this module owns; small passes then gather the glow of what
//! outshines a lit white surface, roll the picture into the display's range
//! with AgX and write it to the caller's target (`shaders/hdr_post.wgsl`).
//! `Renderer` and `ForestRenderer` both draw through it, so a still, a canvas
//! and a forest are toned by the same curve, a sample at a time where a frame
//! has several. The clay room passes through exact, and an overlay is drawn
//! after it, over the toned samples.
use crate::{
    device::Gpu,
    later::{Later, Module},
    pass::{self, Surface, Target},
    scene::DEPTH_FORMAT,
    shaders,
};

/// What the scene is drawn into: sixteen-bit float, so a sun of radiance
/// three and its glints keep their own values until the curve rolls them off.
pub(crate) const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
/// Neutral daylight exposure: puts a 0.18 grey surface under the default
/// clear day right near photographic middle grey under neutral AgX while
/// keeping deep dark shadows and crevices grounded (no milky shadow lift).
const EXPOSURE: f32 = 0.86;
/// The luminance a pixel has to pass before any of it glows. A white surface
/// in the default sun reflects under this, so only the sun's disc, its halo
/// and a mirror's glint glow.
const THRESHOLD: f32 = 1.15;
const KNEE: f32 = 0.5;
/// How strongly the glow is laid back over the picture, plain and graded.
const STRENGTH: f32 = 0.04;
const CINEMA_STRENGTH: f32 = 0.10;
/// How far the corners darken under the cinema grade.
const CINEMA_VIGNETTE: f32 = 0.06;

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
    composite_layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    extract: Later<wgpu::RenderPipeline>,
    down: Later<wgpu::RenderPipeline>,
    up: Later<wgpu::RenderPipeline>,
    /// The frame's last pass, into the caller's colour and depth. At more than
    /// one sample it tones and copies depth a sample at a time from the scene's
    /// own samples, so an edge is the mean of what it shows, toned, and any
    /// overlay or caller draw after it meets at each sample what stands there.
    composite: Later<wgpu::RenderPipeline>,
    colour_only: Later<wgpu::RenderPipeline>,
    /// What that pass reads through at more than one sample.
    layered: Option<wgpu::BindGroupLayout>,
    /// The sunlit air's programs, stated by the first scene with fog.
    veil: crate::later::OnDemand<veil::Veil>,
    #[cfg(any(test, target_arch = "wasm32"))]
    filter: crate::later::OnDemand<(wgpu::BindGroupLayout, Later<wgpu::RenderPipeline>)>,
    backing: Option<display::Picture>,
    #[cfg(any(test, target_arch = "wasm32"))]
    edge_filter: crate::later::OnDemand<(wgpu::BindGroupLayout, Later<wgpu::RenderPipeline>)>,
    moving: Option<motion::Moving>,
    #[cfg(any(test, target_arch = "wasm32"))]
    history_filter: crate::later::OnDemand<(wgpu::BindGroupLayout, Later<wgpu::RenderPipeline>)>,
    history: Option<history::History>,
    targets: Option<Targets>,
    depth_generation: u64,
    pub(super) resolved_for_glow: std::sync::atomic::AtomicBool,
}

/// The last pass needs depth only for an overlay or for a caller that
/// will keep drawing into its own target. A browser canvas only takes colour.
#[derive(Clone, Copy)]
pub(crate) struct Output<'a> {
    pub colour: &'a wgpu::TextureView,
    pub resolve: Option<&'a wgpu::TextureView>,
    pub depth: Option<&'a wgpu::TextureView>,
}

impl<'a> From<Target<'a>> for Output<'a> {
    fn from(t: Target<'a>) -> Self {
        Self {
            colour: t.colour,
            resolve: t.resolve,
            depth: Some(t.depth),
        }
    }
}

impl Hdr {
    pub(crate) fn new(gpu: &Gpu, output: Surface) -> Self {
        let module = Module::new(gpu, "hdr post", shaders::hdr_post);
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
        let depth_single = wgpu::BindingType::Texture {
            sample_type: wgpu::TextureSampleType::Depth,
            view_dimension: wgpu::TextureViewDimension::D2,
            multisampled: false,
        };
        let depth_msaa = wgpu::BindingType::Texture {
            sample_type: wgpu::TextureSampleType::Depth,
            view_dimension: wgpu::TextureViewDimension::D2,
            multisampled: true,
        };
        let composite_layout =
            gpu.device
                .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                    label: Some("hdr post composite"),
                    entries: &[
                        entry(0, picture),
                        entry(1, picture),
                        entry(
                            2,
                            wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                        ),
                        entry(3, block),
                        entry(5, depth_single),
                    ],
                });
        // The glow, the sampler and the block as above, and the scene's
        // samples + depth samples where the picture was.
        let samples = wgpu::BindingType::Texture {
            sample_type: wgpu::TextureSampleType::Float { filterable: false },
            view_dimension: wgpu::TextureViewDimension::D2,
            multisampled: true,
        };
        let layered = (output.samples > 1).then(|| {
            gpu.device
                .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                    label: Some("hdr post samples"),
                    entries: &[
                        entry(1, picture),
                        entry(
                            2,
                            wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                        ),
                        entry(3, block),
                        entry(4, samples),
                        entry(6, depth_msaa),
                    ],
                })
        });
        let device = gpu.clone();
        let make = move |group: &wgpu::BindGroupLayout,
                         fragment: &'static str,
                         target: Surface,
                         write_depth: bool,
                         label: &'static str| {
            let gpu = &device;
            let pipeline_layout =
                gpu.device
                    .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                        label: Some(label),
                        bind_group_layouts: &[Some(group)],
                        immediate_size: 0,
                    });
            let module = module.clone();
            let colour = wgpu::ColorTargetState {
                format: target.format,
                blend: (fragment == "upsample").then_some(wgpu::BlendState {
                    color: wgpu::BlendComponent {
                        src_factor: wgpu::BlendFactor::One,
                        dst_factor: wgpu::BlendFactor::One,
                        operation: wgpu::BlendOperation::Add,
                    },
                    alpha: wgpu::BlendComponent::REPLACE,
                }),
                write_mask: wgpu::ColorWrites::ALL,
            };
            let mut targets = vec![Some(colour)];
            if fragment == "accumulate" {
                targets.push(targets[0].clone());
                targets.push(Some(wgpu::TextureFormat::R16Float.into()));
            }
            Later::render(
                gpu,
                label,
                Box::new(move |told| {
                    told(&wgpu::RenderPipelineDescriptor {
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
                            targets: &targets,
                        }),
                        primitive: Default::default(),
                        depth_stencil: write_depth.then_some(wgpu::DepthStencilState {
                            format: DEPTH_FORMAT,
                            depth_write_enabled: Some(true),
                            depth_compare: Some(wgpu::CompareFunction::Always),
                            stencil: Default::default(),
                            bias: Default::default(),
                        }),
                        multisample: wgpu::MultisampleState {
                            count: target.samples,
                            ..Default::default()
                        },
                        multiview_mask: None,
                        cache: None,
                    })
                }),
            )
        };
        let glow = Surface {
            format: FORMAT,
            samples: 1,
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
            extract: make(&layout, "extract", glow, false, "hdr glow extract"),
            down: make(&layout, "downsample", glow, false, "hdr glow down"),
            up: make(&layout, "upsample", glow, false, "hdr glow up"),
            colour_only: match &layered {
                Some(group) => make(group, "colour_samples", output, false, "hdr colour"),
                None => make(&composite_layout, "colour", output, false, "hdr colour"),
            },
            composite: match &layered {
                Some(group) => make(group, "composite_samples", output, true, "hdr composite"),
                None => make(
                    &composite_layout,
                    "composite",
                    output,
                    true,
                    "hdr composite",
                ),
            },
            layered,
            output,
            layout,
            composite_layout,
            sampler,
            veil: {
                let gpu = gpu.clone();
                crate::later::OnDemand::new(Box::new(move || veil::Veil::new(&gpu, output.samples)))
            },
            #[cfg(any(test, target_arch = "wasm32"))]
            edge_filter: {
                let gpu = gpu.clone();
                let make = make.clone();
                crate::later::OnDemand::new(Box::new(move || {
                    let layout =
                        gpu.device
                            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                                label: Some("moving forest"),
                                entries: &[entry(4, samples), entry(7, block)],
                            });
                    let surface = Surface {
                        samples: 1,
                        ..output
                    };
                    let filter = make(&layout, "moving_edges", surface, false, "moving forest");
                    (layout, filter)
                }))
            },
            moving: None,
            history: None,
            #[cfg(any(test, target_arch = "wasm32"))]
            history_filter: {
                let gpu = gpu.clone();
                let make = make.clone();
                crate::later::OnDemand::new(Box::new(move || {
                    let layout =
                        gpu.device
                            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                                label: Some("forest history"),
                                entries: &[
                                    entry(0, picture),
                                    entry(1, picture),
                                    entry(
                                        2,
                                        wgpu::BindingType::Sampler(
                                            wgpu::SamplerBindingType::Filtering,
                                        ),
                                    ),
                                    entry(5, depth_single),
                                    entry(8, block),
                                    entry(9, picture),
                                ],
                            });
                    let pipeline = make(&layout, "accumulate", output, false, "forest history");
                    (layout, pipeline)
                }))
            },
            #[cfg(any(test, target_arch = "wasm32"))]
            filter: {
                let gpu = gpu.clone();
                crate::later::OnDemand::new(Box::new(move || {
                    let layout =
                        gpu.device
                            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                                label: Some("forest display"),
                                entries: &[entry(0, picture)],
                            });
                    let surface = Surface {
                        samples: 1,
                        ..output
                    };
                    let filter = make(&layout, "display_size", surface, false, "forest display");
                    (layout, filter)
                }))
            },
            backing: None,
            targets: None,
            depth_generation: 0,
            resolved_for_glow: std::sync::atomic::AtomicBool::new(false),
        }
    }

    /// What a frame is finished through, in air this foggy.
    #[cfg(any(test, target_arch = "wasm32"))]
    pub(crate) fn programs(&self, fog: f64) -> crate::later::Needs<'_> {
        let mut needs: crate::later::Needs<'_> = vec![
            &self.extract,
            &self.down,
            &self.up,
            &self.colour_only,
            &self.composite,
        ];
        if fog > 0.0 {
            needs.extend([
                &self.veil.march as &dyn crate::later::Needed,
                &self.veil.apply,
            ]);
        }
        needs
    }

    /// States the sunlit air's programs, where a frame will draw them.
    #[cfg(any(test, target_arch = "wasm32"))]
    pub(crate) fn expect_fog(&self) {
        std::sync::LazyLock::force(&self.veil);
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
            self.depth_generation = self.depth_generation.wrapping_add(1);
            self.targets = Some(Targets::new(self, gpu, size, grade));
            // History reads this exact depth texture, even when recovery
            // replaced it at the same size.
            #[cfg(any(test, target_arch = "wasm32"))]
            if self.history.take().is_some() {
                self.bind_history(gpu);
            }
        }
        let targets = self.targets.as_mut().expect("made above");
        if targets.grade != grade {
            targets.grade = grade;
            gpu.queue
                .write_buffer(&targets.params, 0, bytemuck::cast_slice(&params(grade)));
        }
    }

    /// Sampleable depth view and monotonic generation token for cached SSAO bind groups.
    pub(crate) fn depth_source(&self) -> (&wgpu::TextureView, u64) {
        let targets = self
            .targets
            .as_ref()
            .expect("`ready` stands the picture up");
        (&targets.depth, self.depth_generation)
    }

    /// Where the scene's passes draw, over the HDR pipeline's own sampleable
    /// depth: the float picture, or its samples where the frame has several.
    /// No pass resolves them; `present` reads them as they are.
    pub(crate) fn scene(&self) -> Target<'_> {
        self.resolved_for_glow
            .store(false, std::sync::atomic::Ordering::Relaxed);
        let targets = self
            .targets
            .as_ref()
            .expect("`ready` stands the picture up");
        Target {
            colour: targets.samples.as_ref().unwrap_or(&targets.picture),
            depth: &targets.depth,
            resolve: None,
        }
    }

    /// Records the frame's way out: the glow pyramid and the toned composite into the caller's colour,
    /// which resolves into the caller's picture where it has one. With
    /// `overlay` the composite resolves nothing: a pass after it draws over
    /// the samples and resolves them. `end` closes a timed frame's
    /// vegetation pair on the composite.
    pub(crate) fn present<'a>(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        target: impl Into<Output<'a>>,
        overlay: bool,
        end: Option<wgpu::RenderPassTimestampWrites<'_>>,
    ) {
        let targets = self
            .targets
            .as_ref()
            .expect("`ready` stands the picture up");
        let (clear, keep) = (
            wgpu::LoadOp::Clear(wgpu::Color::BLACK),
            wgpu::StoreOp::Store,
        );
        // The clay room takes no glow, so nothing of it is drawn.
        let already_resolved = self
            .resolved_for_glow
            .swap(false, std::sync::atomic::Ordering::Relaxed);
        if !targets.grade.exact {
            // The glow is gathered from the samples' mean, which no pass
            // of the scene's resolved unless `scatter` resolved in-pass.
            if !already_resolved {
                if let Some(samples) = &targets.samples {
                    let mean = Some(&targets.picture);
                    open(
                        encoder,
                        "hdr resolve",
                        samples,
                        None,
                        wgpu::LoadOp::Load,
                        mean,
                        keep,
                        None,
                    );
                }
            }
            let down =
                (0..4).map(|i| (i, i, if i == 0 { &self.extract } else { &self.down }, clear));
            let up = (0..3)
                .rev()
                .map(|i| (i, i + 2, &self.up, wgpu::LoadOp::Load));
            for (level, source, pipeline, load) in down.chain(up) {
                let mut pass = open(
                    encoder,
                    "hdr glow",
                    &targets.glow[level],
                    None,
                    load,
                    None,
                    keep,
                    None,
                );
                pass.set_pipeline(pipeline);
                pass.set_bind_group(0, &targets.groups[source], &[]);
                pass.draw(0..3, 0..1);
            }
        }
        // The frame's last pass resolves and drops its samples, unless an
        // overlay is still to be drawn over them.
        let target = target.into();
        debug_assert!(!overlay || target.depth.is_some());
        let canvas = target.resolve.unwrap_or(target.colour);
        let target = self.backing.as_ref().map_or(target, |p| p.target(target));
        let moving = self
            .moving
            .as_ref()
            .filter(|m| m.active() && target.depth.is_none() && self.backing.is_none() && !overlay);
        let picture = target.resolve.filter(|_| !overlay && moving.is_none());
        let store = match picture {
            Some(_) => wgpu::StoreOp::Discard,
            None => keep,
        };
        let history = self
            .history
            .as_ref()
            .filter(|h| h.active() && target.depth.is_none() && !overlay);
        let mut end = end;
        let label = "hdr composite";
        let mut pass = open(
            encoder,
            label,
            history.map_or(target.colour, |h| &h.current),
            target.depth,
            clear,
            picture,
            store,
            if history.is_some() { None } else { end.take() },
        );
        pass.set_pipeline(if target.depth.is_some() {
            &self.composite
        } else {
            &self.colour_only
        });
        pass.set_bind_group(
            0,
            targets.layered.as_ref().unwrap_or(&targets.composite),
            &[],
        );
        pass.draw(0..3, 0..1);
        drop(pass);
        if let Some(h) = history {
            h.finish(encoder, target.colour, end);
        }
        if let Some(backing) = &self.backing {
            backing.finish(encoder, canvas);
        } else if let Some(moving) = moving {
            moving.finish(encoder, canvas);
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
        let depth_bytes = u64::from(targets.size.0)
            * u64::from(targets.size.1)
            * 4
            * u64::from(self.output.samples);
        texels(targets.size) * (1 + samples)
            + depth_bytes
            + targets
                .veil
                .get()
                .map_or(0, |_| texels(glow_size(targets.size)))
            + (0..4)
                .map(|i| texels(targets::mip_size(targets.size, i)))
                .sum::<u64>()
            + targets.params.size()
            + self.history.as_ref().map_or(0, |h| h.bytes)
            + self.moving.as_ref().map_or(0, |m| m.weight.size())
            + self.backing.as_ref().map_or(0, |p| texels(p.size) / 2)
    }
}

/// One post pass over `view`, resolved into `resolve_target` where there is
/// one, and optionally copying per-sample depth into `depth`.
#[allow(clippy::too_many_arguments)]
fn open<'encoder>(
    encoder: &'encoder mut wgpu::CommandEncoder,
    label: &'static str,
    view: &wgpu::TextureView,
    depth: Option<&wgpu::TextureView>,
    load: wgpu::LoadOp<wgpu::Color>,
    resolve_target: Option<&wgpu::TextureView>,
    store: wgpu::StoreOp,
    timestamp_writes: Option<wgpu::RenderPassTimestampWrites<'_>>,
) -> wgpu::RenderPass<'encoder> {
    encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some(label),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view,
            depth_slice: None,
            resolve_target,
            ops: wgpu::Operations { load, store },
        })],
        depth_stencil_attachment: depth.map(|view| wgpu::RenderPassDepthStencilAttachment {
            view,
            depth_ops: Some(wgpu::Operations {
                load: wgpu::LoadOp::Clear(1.0),
                store: wgpu::StoreOp::Store,
            }),
            stencil_ops: None,
        }),
        timestamp_writes,
        occlusion_query_set: None,
        multiview_mask: None,
    })
}

mod display;
mod history;
mod motion;
mod targets;
#[cfg(test)]
mod tests;
mod veil;
use targets::{params, Targets};
