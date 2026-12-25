//! One sun over a forest and its host. The host renders what it casts into
//! two depth maps of its own under the forest's two lights, and each frame
//! joins them with the trees' maps: the trees are lit through the joined
//! maps, and so is the host's ground, so either throws its shadow on both.
//! The trees' own maps stay as they were drawn, so a wide map that is kept
//! from frame to frame is kept here too, whatever the host moves.
use telperion_core::surface::Bounds;

use crate::{
    device::Gpu,
    scene::DEPTH_FORMAT,
    shadow::{Light, Shadow, RESOLUTION},
};

/// The sun as a frame sees it: the wide map over everything that casts, and
/// the near one ahead of the camera once the wide one's texels are coarse.
#[derive(Clone, Copy)]
pub struct Lights {
    pub wide: Light,
    pub near: Option<Light>,
    /// How many of a map's texels a shaded point moves along its normal.
    pub normal_offset: f64,
}

/// What a host adds to the forest's sun.
#[derive(Default)]
pub(super) struct HostShade {
    /// The space the host's own casters move in, which the wide map holds
    /// beside the trees. Fixed, so a moving caster never moves the map.
    pub(super) field: Option<Bounds>,
    pub(super) joined: Option<Joined>,
}

/// The joined maps, wide then near, and the pass that writes them.
pub(super) struct Joined {
    pub(super) maps: [wgpu::Texture; 2],
    views: [wgpu::TextureView; 2],
    groups: [wgpu::BindGroup; 2],
    pipeline: wgpu::RenderPipeline,
}

impl Joined {
    /// Joins `trees`, wide then near, with the host's maps of the same size.
    pub(super) fn new(gpu: &Gpu, trees: [&Shadow; 2], host: [&wgpu::Texture; 2]) -> Self {
        let pipeline = pipeline(gpu);
        let maps = ["joined wide shadow", "joined near shadow"].map(|label| map(gpu, label));
        let views = maps.each_ref().map(|m| m.create_view(&Default::default()));
        let layout = pipeline.get_bind_group_layout(0);
        let groups = [0, 1].map(|i| {
            let theirs = host[i].create_view(&Default::default());
            let entry = |binding, view| wgpu::BindGroupEntry {
                binding,
                resource: wgpu::BindingResource::TextureView(view),
            };
            gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("shade join"),
                layout: &layout,
                entries: &[entry(0, trees[i].drawn()), entry(1, &theirs)],
            })
        });
        Self {
            maps,
            views,
            groups,
            pipeline,
        }
    }

    pub(super) fn view(&self, cascade: usize) -> &wgpu::TextureView {
        &self.views[cascade]
    }

    /// Joins the first `cascades` maps; a dormant near map is not read.
    pub(super) fn record(&self, encoder: &mut wgpu::CommandEncoder, cascades: usize) {
        for (view, group) in self.views.iter().zip(&self.groups).take(cascades) {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("shade join"),
                color_attachments: &[],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, group, &[]);
            pass.draw(0..3, 0..1);
        }
    }
}

/// How a host's map must be made, and how the joined ones are.
pub(crate) fn descriptor(label: &str) -> wgpu::TextureDescriptor<'_> {
    wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d {
            width: RESOLUTION,
            height: RESOLUTION,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: DEPTH_FORMAT,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    }
}

fn map(gpu: &Gpu, label: &str) -> wgpu::Texture {
    gpu.device.create_texture(&descriptor(label))
}

fn pipeline(gpu: &Gpu) -> wgpu::RenderPipeline {
    let module = crate::shaders::module(gpu, "shade join", crate::shaders::shade_join());
    gpu.device
        .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("shade join"),
            layout: None,
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("join_vertex"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("join"),
                compilation_options: Default::default(),
                targets: &[],
            }),
            primitive: Default::default(),
            depth_stencil: Some(wgpu::DepthStencilState {
                format: DEPTH_FORMAT,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::Always),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: Default::default(),
            multiview_mask: None,
            cache: None,
        })
}
