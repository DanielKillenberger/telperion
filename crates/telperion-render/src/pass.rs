//! The shapes every frame shares: how a pass is opened over the targets, and
//! the two pipelines a subject may be drawn through - the lit one every colour
//! pass uses, and the depth-only one the sun writes its map with. Their
//! shaders are composed in `shaders.rs`.
use crate::{
    device::Gpu,
    later::{Later, Module},
    scene::DEPTH_FORMAT,
};

/// Samples per pixel a frame's colour and depth are drawn at where the device
/// offers it. Four is what a WebGPU implementation that multisamples at all
/// offers, and the count the edges were judged at.
pub const MULTISAMPLE: u32 = 4;

/// How many samples a frame is actually drawn at: the count asked for where
/// the colour target and the depth beside it both take it, and one sample where
/// either does not. Both have to agree, because a pass draws into the pair.
pub fn samples(colour: bool, depth: bool, count: u32) -> u32 {
    if colour && depth {
        count
    } else {
        1
    }
}

/// What a pipeline draws into: the format of the colour target and how many
/// samples a pixel of it carries. The two travel together because a pipeline
/// that disagrees with its target on either one will not validate.
#[derive(Clone, Copy)]
pub struct Surface {
    pub format: wgpu::TextureFormat,
    pub samples: u32,
}

/// Where a frame is drawn: the colour and depth every pass writes, and, when
/// those carry several samples a pixel, the single-sample texture the last pass
/// resolves them into. The resolve is the picture anybody looks at; at one
/// sample there is none and the colour attachment is itself the picture.
#[derive(Clone, Copy)]
pub struct Target<'a> {
    pub colour: &'a wgpu::TextureView,
    pub depth: &'a wgpu::TextureView,
    pub resolve: Option<&'a wgpu::TextureView>,
}

impl<'a> Target<'a> {
    /// The same targets with nothing resolved out of them, which is every pass
    /// but the last: the samples are left where the pass after this one adds to
    /// them.
    pub fn kept(self) -> Self {
        Self {
            resolve: None,
            ..self
        }
    }
}

/// A render target of this format, size and sample count. Only a single-sample
/// texture is ever copied out of, so only it asks to be a copy source.
pub fn attachment(
    gpu: &Gpu,
    label: &str,
    format: wgpu::TextureFormat,
    size: (u32, u32),
    samples: u32,
) -> wgpu::Texture {
    attachment_with_usage(
        gpu,
        label,
        format,
        size,
        samples,
        wgpu::TextureUsages::empty(),
    )
}

pub(crate) fn attachment_with_usage(
    gpu: &Gpu,
    label: &str,
    format: wgpu::TextureFormat,
    size: (u32, u32),
    samples: u32,
    extra: wgpu::TextureUsages,
) -> wgpu::Texture {
    let copied = if samples == 1 {
        wgpu::TextureUsages::COPY_SRC
    } else {
        wgpu::TextureUsages::empty()
    };
    let sampled = if format == DEPTH_FORMAT {
        wgpu::TextureUsages::TEXTURE_BINDING
    } else {
        wgpu::TextureUsages::empty()
    };
    gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d {
            width: size.0,
            height: size.1,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: samples,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | copied | sampled | extra,
        view_formats: &[],
    })
}

/// Whether a pipeline takes its own place in the depth buffer, or stands
/// behind everything that does. Only the sky stands behind: it is not a
/// surface, it is what is left where no surface is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Depth {
    Surface,
    /// A surface that may draw either after a depth prepass (`z == z`) or
    /// directly without one (`z < 1.0`).
    SurfaceLe,
    Behind,
    /// A surface whose depth a prepass already wrote: it shades only where it
    /// is the nearest, and writes nothing (fn-208, host decision 7).
    Prepassed,
    /// A cut-out whose own depth a round before wrote: it shades the samples
    /// that hold exactly that, and writes nothing.
    Seen,
    Additive,
}

/// The frame's aspect, from the pixels it is drawn into. A viewport with no
/// height is a frame nobody sees; it still has to divide.
pub fn aspect_of((width, height): (u32, u32)) -> f64 {
    f64::from(width.max(1)) / f64::from(height.max(1))
}

/// One pass of a frame. The first pass of a frame clears the targets and every
/// later one loads them, which is the whole difference between them.
pub fn pass<'encoder>(
    encoder: &'encoder mut wgpu::CommandEncoder,
    label: &'static str,
    target: Target<'_>,
    clear: Option<wgpu::Color>,
    timestamps: Option<wgpu::RenderPassTimestampWrites<'_>>,
) -> wgpu::RenderPass<'encoder> {
    encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some(label),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view: target.colour,
            depth_slice: None,
            resolve_target: target.resolve,
            ops: wgpu::Operations {
                load: clear.map_or(wgpu::LoadOp::Load, wgpu::LoadOp::Clear),
                // A pass that resolves is the last one over these targets and
                // what is kept is the resolve, so the samples behind it are
                // dropped rather than written out a second time.
                store: match target.resolve {
                    Some(_) => wgpu::StoreOp::Discard,
                    None => wgpu::StoreOp::Store,
                },
            },
        })],
        depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
            view: target.depth,
            depth_ops: Some(wgpu::Operations {
                load: clear.map_or(wgpu::LoadOp::Load, |_| wgpu::LoadOp::Clear(1.0)),
                store: wgpu::StoreOp::Store,
            }),
            stencil_ops: None,
        }),
        timestamp_writes: timestamps,
        occlusion_query_set: None,
        multiview_mask: None,
    })
}

/// Depth-only render pass (zero colour attachments) for opaque forest depth
/// prepasses, avoiding clearing, storing and reloading the multisampled HDR
/// colour target before lit shading begins.
pub fn pass_depth_only<'encoder>(
    encoder: &'encoder mut wgpu::CommandEncoder,
    label: &'static str,
    depth: &wgpu::TextureView,
    load: wgpu::LoadOp<f32>,
    timestamps: Option<wgpu::RenderPassTimestampWrites<'_>>,
) -> wgpu::RenderPass<'encoder> {
    encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some(label),
        color_attachments: &[],
        depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
            view: depth,
            depth_ops: Some(wgpu::Operations {
                load,
                store: wgpu::StoreOp::Store,
            }),
            stencil_ops: None,
        }),
        timestamp_writes: timestamps,
        occlusion_query_set: None,
        multiview_mask: None,
    })
}

/// Like `pass`, clearing colour when requested while preserving the depth
/// buffer written by an earlier prepass.
pub fn pass_load_depth<'encoder>(
    encoder: &'encoder mut wgpu::CommandEncoder,
    label: &'static str,
    target: Target<'_>,
    clear: Option<wgpu::Color>,
    timestamps: Option<wgpu::RenderPassTimestampWrites<'_>>,
) -> wgpu::RenderPass<'encoder> {
    encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some(label),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view: target.colour,
            depth_slice: None,
            resolve_target: target.resolve,
            ops: wgpu::Operations {
                load: clear.map_or(wgpu::LoadOp::Load, wgpu::LoadOp::Clear),
                store: match target.resolve {
                    Some(_) => wgpu::StoreOp::Discard,
                    None => wgpu::StoreOp::Store,
                },
            },
        })],
        depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
            view: target.depth,
            depth_ops: Some(wgpu::Operations {
                load: wgpu::LoadOp::Load,
                store: wgpu::StoreOp::Store,
            }),
            stencil_ops: None,
        }),
        timestamp_writes: timestamps,
        occlusion_query_set: None,
        multiview_mask: None,
    })
}

/// Wood is closed and drawn from outside alone, so an eye that stands in it, or
/// a near plane that cuts a limb open, never shows the inside: every strip, end
/// and ribbon of it goes round the same way. A leaf has two sides.
fn cull(label: &str) -> Option<wgpu::Face> {
    label.contains("wood").then_some(wgpu::Face::Back)
}

/// The one pipeline shape every pass shares: clay under a hemisphere, depth
/// tested.
pub fn pipeline(
    gpu: &Gpu,
    bind_group_layouts: &[Option<&wgpu::BindGroupLayout>],
    shader: &Module,
    surface: Surface,
    buffers: &[Option<wgpu::VertexBufferLayout<'static>>],
    depth: Depth,
    label: &'static str,
) -> Later<wgpu::RenderPipeline> {
    lit_pipeline(
        gpu,
        bind_group_layouts,
        shader,
        surface,
        buffers,
        depth,
        Stage::LIT,
        label,
    )
}

/// The entry points a pipeline draws through.
#[derive(Debug, Clone, Copy)]
pub struct Stage {
    pub vertex: &'static str,
    pub fragment: &'static str,
}

impl Stage {
    pub const LIT: Self = Self {
        vertex: "vertex",
        fragment: "fragment",
    };
}

/// A leaf covers a pixel's samples one by one, or all of its one.
fn sampled(label: &str, samples: u32) -> wgpu::PipelineCompilationOptions<'static> {
    wgpu::PipelineCompilationOptions {
        constants: match label.contains("foliage") && samples == 1 {
            true => &[("single_sample", 1.)],
            false => &[],
        },
        ..Default::default()
    }
}

/// The lit pipeline shape through the given entry points.
#[allow(clippy::too_many_arguments)]
pub fn lit_pipeline(
    gpu: &Gpu,
    bind_group_layouts: &[Option<&wgpu::BindGroupLayout>],
    shader: &Module,
    surface: Surface,
    buffers: &[Option<wgpu::VertexBufferLayout<'static>>],
    depth: Depth,
    stage: Stage,
    label: &'static str,
) -> Later<wgpu::RenderPipeline> {
    let layout = gpu
        .device
        .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some(label),
            bind_group_layouts,
            immediate_size: 0,
        });
    let (shader, buffers) = (shader.clone(), buffers.to_vec());
    Later::render(
        gpu,
        label,
        Box::new(move |told| {
            told(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(&layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some(stage.vertex),
                    compilation_options: Default::default(),
                    buffers: &buffers,
                },
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some(stage.fragment),
                    compilation_options: sampled(label, surface.samples),
                    targets: &[Some(wgpu::ColorTargetState {
                        format: surface.format,
                        blend: (depth == Depth::Additive).then_some(wgpu::BlendState {
                            color: wgpu::BlendComponent {
                                src_factor: wgpu::BlendFactor::One,
                                dst_factor: wgpu::BlendFactor::One,
                                operation: wgpu::BlendOperation::Add,
                            },
                            alpha: wgpu::BlendComponent::OVER,
                        }),
                        // A leaf's alpha has already named the samples it covers.
                        // Keep the resolved sky and ground opaque behind thin leaves.
                        write_mask: if label.contains("foliage") {
                            wgpu::ColorWrites::COLOR
                        } else {
                            wgpu::ColorWrites::ALL
                        },
                    })],
                }),
                primitive: wgpu::PrimitiveState {
                    cull_mode: cull(label),
                    ..Default::default()
                },
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: DEPTH_FORMAT,
                    depth_write_enabled: Some(matches!(depth, Depth::Surface | Depth::SurfaceLe)),
                    depth_compare: Some(match depth {
                        Depth::Surface => wgpu::CompareFunction::Less,
                        Depth::Seen => wgpu::CompareFunction::Equal,
                        Depth::SurfaceLe | Depth::Behind | Depth::Additive | Depth::Prepassed => {
                            wgpu::CompareFunction::LessEqual
                        }
                    }),
                    stencil: Default::default(),
                    bias: Default::default(),
                }),
                multisample: wgpu::MultisampleState {
                    count: surface.samples,
                    ..Default::default()
                },
                multiview_mask: None,
                cache: None,
            })
        }),
    )
}

/// Depth uses the lit vertex stage and sample count. Foliage evaluates
/// the same coverage as the colour pass without writing any colour.
pub fn prepass_pipeline(
    gpu: &Gpu,
    bind_group_layouts: &[Option<&wgpu::BindGroupLayout>],
    shader: &Module,
    surface: Surface,
    buffers: &[Option<wgpu::VertexBufferLayout<'static>>],
    stage: Stage,
    label: &'static str,
) -> Later<wgpu::RenderPipeline> {
    let layout = gpu
        .device
        .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some(label),
            bind_group_layouts,
            immediate_size: 0,
        });
    let (shader, buffers) = (shader.clone(), buffers.to_vec());
    Later::render(
        gpu,
        label,
        Box::new(move |told| {
            told(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(&layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some(stage.vertex),
                    compilation_options: Default::default(),
                    buffers: &buffers,
                },
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some(stage.fragment),
                    compilation_options: sampled(label, surface.samples),
                    targets: &[Some(wgpu::ColorTargetState {
                        format: surface.format,
                        blend: None,
                        write_mask: wgpu::ColorWrites::empty(),
                    })],
                }),
                primitive: wgpu::PrimitiveState {
                    cull_mode: cull(label),
                    ..Default::default()
                },
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: DEPTH_FORMAT,
                    depth_write_enabled: Some(true),
                    depth_compare: Some(wgpu::CompareFunction::Less),
                    stencil: Default::default(),
                    bias: Default::default(),
                }),
                multisample: wgpu::MultisampleState {
                    count: surface.samples,
                    ..Default::default()
                },
                multiview_mask: None,
                cache: None,
            })
        }),
    )
}

/// Depth-only prepass pipeline with zero colour attachments (`pass_depth_only`).
/// Opaque stages (`fragment == "depth_only"`) omit the fragment shader entirely;
/// screen-door fade stages keep a colour-free fragment shader for `discard`.
pub fn depth_only_prepass_pipeline(
    gpu: &Gpu,
    bind_group_layouts: &[Option<&wgpu::BindGroupLayout>],
    shader: &Module,
    samples: u32,
    buffers: &[Option<wgpu::VertexBufferLayout<'static>>],
    stage: Stage,
    label: &'static str,
) -> Later<wgpu::RenderPipeline> {
    let layout = gpu
        .device
        .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some(label),
            bind_group_layouts,
            immediate_size: 0,
        });
    let (shader, buffers) = (shader.clone(), buffers.to_vec());
    Later::render(
        gpu,
        label,
        Box::new(move |told| {
            told(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(&layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some(stage.vertex),
                    compilation_options: Default::default(),
                    buffers: &buffers,
                },
                fragment: (stage.fragment != "depth_only").then_some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some(stage.fragment),
                    compilation_options: sampled(label, samples),
                    targets: &[],
                }),
                primitive: wgpu::PrimitiveState {
                    cull_mode: cull(label),
                    ..Default::default()
                },
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: DEPTH_FORMAT,
                    depth_write_enabled: Some(true),
                    depth_compare: Some(wgpu::CompareFunction::Less),
                    stencil: Default::default(),
                    bias: Default::default(),
                }),
                multisample: wgpu::MultisampleState {
                    count: samples,
                    ..Default::default()
                },
                multiview_mask: None,
                cache: None,
            })
        }),
    )
}

/// Depth written at a grazing angle lands on the wrong side of the surface that
/// wrote it and the surface shadows itself. The slope term carries most of it;
/// the constant covers a face the light hits square on.
const DEPTH_BIAS: wgpu::DepthBiasState = wgpu::DepthBiasState {
    constant: 2,
    slope_scale: 3.0,
    clamp: 0.0,
};

/// A biased depth-only pipeline. Foliage also binds blade coordinates
/// and runs a cutout fragment so only covered surfaces cast shadows.
pub fn depth_pipeline(
    gpu: &Gpu,
    bind_group_layouts: &[Option<&wgpu::BindGroupLayout>],
    shader: &Module,
    entry_point: &'static str,
    buffers: &[Option<wgpu::VertexBufferLayout<'static>>],
    label: &'static str,
) -> Later<wgpu::RenderPipeline> {
    let layout = gpu
        .device
        .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some(label),
            bind_group_layouts,
            immediate_size: 0,
        });
    let (shader, buffers) = (shader.clone(), buffers.to_vec());
    Later::render(
        gpu,
        label,
        Box::new(move |told| {
            told(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(&layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some(entry_point),
                    compilation_options: Default::default(),
                    buffers: &buffers,
                },
                fragment: (entry_point == "foliage").then_some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some("cutout"),
                    compilation_options: Default::default(),
                    targets: &[],
                }),
                primitive: wgpu::PrimitiveState {
                    // A blade has no back, and a limb the light's own near plane
                    // opens still casts its shadow.
                    cull_mode: None,
                    ..Default::default()
                },
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: DEPTH_FORMAT,
                    depth_write_enabled: Some(true),
                    depth_compare: Some(wgpu::CompareFunction::Less),
                    stencil: Default::default(),
                    bias: DEPTH_BIAS,
                }),
                // The sun's map is one sample a texel: nobody looks at it, and a
                // shadow test reads a depth rather than an edge.
                multisample: Default::default(),
                multiview_mask: None,
                cache: None,
            })
        }),
    )
}

#[cfg(test)]
mod tests {
    use super::{samples, MULTISAMPLE};

    #[test]
    fn a_target_that_will_not_multisample_takes_the_whole_frame_down_to_one_sample() {
        assert_eq!(samples(true, true, MULTISAMPLE), MULTISAMPLE);
        assert_eq!(samples(false, true, MULTISAMPLE), 1);
        assert_eq!(samples(true, false, MULTISAMPLE), 1);
        assert_eq!(samples(false, false, MULTISAMPLE), 1);
    }
}
