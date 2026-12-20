//! A local volume over the lit picture. Blend in place so the existing resolve
//! and bloom see scattered light, while the final pass retains per-sample depth.
use super::{glow_size, open, Hdr, FORMAT};
use crate::{buffer::Owned, device::Gpu, scene::Scene, shaders, shadow::Shadow};
use std::sync::OnceLock;

pub(super) struct Veil {
    march: wgpu::ComputePipeline,
    apply: wgpu::RenderPipeline,
    inactive: OnceLock<Owned>,
}

pub(super) struct Bindings {
    march: wgpu::BindGroup,
    apply: wgpu::BindGroup,
}

impl Veil {
    fn new(gpu: &Gpu, samples: u32) -> Self {
        let module = shaders::module(gpu, "volumetric sunlight", shaders::veil());
        let ms = samples > 1;
        let march = gpu
            .device
            .create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                label: Some("sunbeam march"),
                layout: None,
                module: &module,
                entry_point: Some(if ms { "march_samples" } else { "march_single" }),
                compilation_options: Default::default(),
                cache: None,
            });
        let apply = gpu
            .device
            .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("bilateral sunlight"),
                layout: None,
                vertex: wgpu::VertexState {
                    module: &module,
                    entry_point: Some("veil_vertex"),
                    compilation_options: Default::default(),
                    buffers: &[],
                },
                fragment: Some(wgpu::FragmentState {
                    module: &module,
                    entry_point: Some(if ms { "apply_samples" } else { "apply_single" }),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format: FORMAT,
                        blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                        write_mask: wgpu::ColorWrites::COLOR,
                    })],
                }),
                primitive: Default::default(),
                depth_stencil: None,
                multisample: wgpu::MultisampleState {
                    count: samples,
                    ..Default::default()
                },
                multiview_mask: None,
                cache: None,
            });
        Self {
            march,
            apply,
            inactive: OnceLock::new(),
        }
    }
}

impl Hdr {
    /// Each picture belongs to a fixed scene and sun. Bind once per target
    /// generation, including when two crowns share the first frame's picture.
    pub(crate) fn scatter(
        &self,
        gpu: &Gpu,
        encoder: &mut wgpu::CommandEncoder,
        scene: &Scene,
        sun: &Shadow,
        near: Option<(&Shadow, &wgpu::Buffer)>,
    ) {
        let targets = self.targets.as_ref().expect("ready before scatter");
        let fog = scene.row().volumetric_fog;
        if targets.grade.exact || fog <= 0.0 || !fog.is_finite() {
            return;
        }
        let veil = self
            .veil
            .get_or_init(|| Veil::new(gpu, self.output.samples));
        let (width, height) = glow_size(targets.size);
        let groups = targets.veil.get_or_init(|| {
            let texture = gpu
                .device
                .create_texture(&wgpu::TextureDescriptor {
                    label: Some("sunlit air"),
                    size: wgpu::Extent3d {
                        width,
                        height,
                        depth_or_array_layers: 1,
                    },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format: FORMAT,
                    usage: wgpu::TextureUsages::TEXTURE_BINDING
                        | wgpu::TextureUsages::STORAGE_BINDING,
                    view_formats: &[],
                })
                .create_view(&Default::default());
            // WebGPU initialises the unused near matrix and active flag to zero.
            let (close, cascade) = near.unwrap_or_else(|| {
                let dormant = veil.inactive.get_or_init(|| {
                    Owned::create(
                        gpu,
                        &wgpu::BufferDescriptor {
                            label: Some("inactive cascade"),
                            size: 80,
                            usage: wgpu::BufferUsages::UNIFORM,
                            mapped_at_creation: false,
                        },
                    )
                });
                (sun, dormant)
            });
            let frame = || wgpu::BindGroupEntry {
                binding: 0,
                resource: scene.uniforms.as_entire_binding(),
            };
            let depth = || view(if self.output.samples > 1 { 5 } else { 4 }, &targets.depth);
            let march = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("sunbeam march"),
                layout: &veil.march.get_bind_group_layout(0),
                entries: &[
                    frame(),
                    depth(),
                    view(6, sun.view()),
                    view(7, close.view()),
                    wgpu::BindGroupEntry {
                        binding: 8,
                        resource: cascade.as_entire_binding(),
                    },
                    view(9, &texture),
                    wgpu::BindGroupEntry {
                        binding: 11,
                        resource: wgpu::BindingResource::Sampler(sun.sampler()),
                    },
                ],
            });
            let apply = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("bilateral sunlight"),
                layout: &veil.apply.get_bind_group_layout(0),
                entries: &[frame(), depth(), view(10, &texture)],
            });
            Bindings { march, apply }
        });
        {
            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                label: Some("sunbeam march"),
                timestamp_writes: None,
            });
            pass.set_pipeline(&veil.march);
            pass.set_bind_group(0, &groups.march, &[]);
            pass.dispatch_workgroups(width.div_ceil(8), height.div_ceil(8), 1);
        }
        let (colour, resolve) = match &targets.samples {
            Some(samples) => {
                self.resolved_for_glow
                    .store(true, std::sync::atomic::Ordering::Relaxed);
                (samples, Some(&targets.picture))
            }
            None => (&targets.picture, None),
        };
        let mut pass = open(
            encoder,
            "bilateral sunlight",
            colour,
            None,
            wgpu::LoadOp::Load,
            resolve,
            wgpu::StoreOp::Store,
            None,
        );
        pass.set_pipeline(&veil.apply);
        pass.set_bind_group(0, &groups.apply, &[]);
        pass.draw(0..3, 0..1);
    }
}

fn view(binding: u32, texture: &wgpu::TextureView) -> wgpu::BindGroupEntry<'_> {
    wgpu::BindGroupEntry {
        binding,
        resource: wgpu::BindingResource::TextureView(texture),
    }
}
