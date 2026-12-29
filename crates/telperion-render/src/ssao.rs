//! Half-resolution Ground-Truth Ambient Occlusion (GTAO) and screen-space sun
//! contact shadows, shared by `Renderer` and `ForestRenderer` (`shaders/ssao.wgsl`).
//!
//! Runs four tiny half-res compute dispatches (`depth -> trace -> blur_h -> blur_v`)
//! against the scene's depth prepass, writing `(gtao, contact_sun, linear_z, 1.0)`
//! into a half-res `Rgba16Float` texture. Lit shaders perform a 4-tap depth-aware
//! bilateral upsample (`screen_occlusion` in `common.wgsl`) so GTAO multiplies
//! strictly indirect/IBL ambient and contact shadows multiply strictly direct sun.
//! When dormant (Clay, `View::Leaf`, reflection mirror), a 1×1 white dummy texture
//! `(1, 1, 0, 0)` is bound with zero shader branches.
use crate::{
    device::Gpu,
    later::{Later, Module},
    shaders,
};

const DEPTH_FORMAT_HALF: wgpu::TextureFormat = wgpu::TextureFormat::R32Float;
const AO_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;

pub(crate) fn half_size((w, h): (u32, u32)) -> (u32, u32) {
    (w.max(1).div_ceil(2), h.max(1).div_ceil(2))
}

struct Targets {
    size: (u32, u32),
    depth_gen: u64,
    half: (u32, u32),
    _depth_half_view: wgpu::TextureView,
    ao_final_view: wgpu::TextureView,
    _ao_tmp_view: wgpu::TextureView,
    depth_group: wgpu::BindGroup,
    trace_group: wgpu::BindGroup,
    blur_h_group: wgpu::BindGroup,
    blur_v_group: wgpu::BindGroup,
}

impl Targets {
    fn new(
        ssao: &Ssao,
        gpu: &Gpu,
        size: (u32, u32),
        depth_view: &wgpu::TextureView,
        depth_gen: u64,
    ) -> Self {
        let half = half_size(size);
        let make_tex = |label: &str, format: wgpu::TextureFormat| {
            gpu.device
                .create_texture(&wgpu::TextureDescriptor {
                    label: Some(label),
                    size: wgpu::Extent3d {
                        width: half.0,
                        height: half.1,
                        depth_or_array_layers: 1,
                    },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format,
                    usage: wgpu::TextureUsages::STORAGE_BINDING
                        | wgpu::TextureUsages::TEXTURE_BINDING,
                    view_formats: &[],
                })
                .create_view(&Default::default())
        };
        let depth_half_view = make_tex("ssao half depth", DEPTH_FORMAT_HALF);
        // Ping-pong blur: trace -> ao_final -> blur_h -> ao_tmp -> blur_v -> ao_final,
        // avoiding a third half-res Rgba16Float texture (3.96 MiB saved at 1080p).
        let ao_final_view = make_tex("ssao raw/final", AO_FORMAT);
        let ao_tmp_view = make_tex("ssao blur tmp", AO_FORMAT);
        let blur_group = |label: &str, src: &wgpu::TextureView, dst: &wgpu::TextureView| {
            gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some(label),
                layout: &ssao.blur_layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: wgpu::BindingResource::TextureView(src),
                    },
                    wgpu::BindGroupEntry {
                        binding: 3,
                        resource: wgpu::BindingResource::TextureView(dst),
                    },
                ],
            })
        };
        let blur_h_group = blur_group("ssao blur h", &ao_final_view, &ao_tmp_view);
        let blur_v_group = blur_group("ssao blur v", &ao_tmp_view, &ao_final_view);
        let depth_binding = if ssao.msaa { 4 } else { 0 };
        let depth_group = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("ssao depth"),
            layout: &ssao.depth_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: depth_binding,
                    resource: wgpu::BindingResource::TextureView(depth_view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&depth_half_view),
                },
            ],
        });
        let trace_group = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("ssao trace"),
            layout: &ssao.trace_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: depth_binding,
                    resource: wgpu::BindingResource::TextureView(depth_view),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::TextureView(&depth_half_view),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::TextureView(&ao_final_view),
                },
            ],
        });
        Self {
            size,
            depth_gen,
            half,
            _depth_half_view: depth_half_view,
            ao_final_view,
            _ao_tmp_view: ao_tmp_view,
            depth_group,
            trace_group,
            blur_h_group,
            blur_v_group,
        }
    }

    fn bytes(&self) -> u64 {
        let pixels = u64::from(self.half.0) * u64::from(self.half.1);
        // 1× R32Float (4 B) + 2× Rgba16Float (8 B)
        pixels * (4 + 2 * 8)
    }
}

pub(crate) struct Ssao {
    msaa: bool,
    frame_group: wgpu::BindGroup,
    depth_layout: wgpu::BindGroupLayout,
    trace_layout: wgpu::BindGroupLayout,
    blur_layout: wgpu::BindGroupLayout,
    depth_pipe: Later<wgpu::ComputePipeline>,
    trace_pipe: Later<wgpu::ComputePipeline>,
    blur_h_pipe: Later<wgpu::ComputePipeline>,
    blur_v_pipe: Later<wgpu::ComputePipeline>,
    white_view: wgpu::TextureView,
    targets: Option<Targets>,
}

impl Ssao {
    /// Binding entry for lit shaders (`@group(0) @binding(3)`).
    pub(crate) fn layout_entry() -> wgpu::BindGroupLayoutEntry {
        wgpu::BindGroupLayoutEntry {
            binding: 3,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Float { filterable: false },
                view_dimension: wgpu::TextureViewDimension::D2,
                multisampled: false,
            },
            count: None,
        }
    }

    /// Creates a 1×1 dormant white dummy texture `(1, 1, 0, 0)` whose `.a == 0`
    /// causes `screen_occlusion` to early-out to `(1.0, 1.0)`.
    pub(crate) fn white_dummy(gpu: &Gpu) -> wgpu::TextureView {
        let tex = gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("ssao dormant white"),
            size: wgpu::Extent3d {
                width: 1,
                height: 1,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: AO_FORMAT,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        // Rgba16Float: [1.0, 1.0, 0.0, 0.0] in IEEE 754 half-float (0x3c00, 0x3c00, 0x0000, 0x0000).
        let one = 0x3c00u16.to_le_bytes();
        let zero = 0x0000u16.to_le_bytes();
        let pixel = [
            one[0], one[1], one[0], one[1], zero[0], zero[1], zero[0], zero[1],
        ];
        gpu.queue.write_texture(
            tex.as_image_copy(),
            &pixel,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(8),
                rows_per_image: Some(1),
            },
            wgpu::Extent3d {
                width: 1,
                height: 1,
                depth_or_array_layers: 1,
            },
        );
        tex.create_view(&Default::default())
    }

    pub(crate) fn new(gpu: &Gpu, uniforms: &wgpu::Buffer, samples: u32) -> Self {
        let msaa = samples > 1;
        let entry = |binding, ty| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::COMPUTE,
            ty,
            count: None,
        };
        let frame_layout = gpu
            .device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("ssao frame"),
                entries: &[entry(
                    0,
                    wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                )],
            });
        let frame_group = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("ssao frame"),
            layout: &frame_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniforms.as_entire_binding(),
            }],
        });

        let depth_binding = if msaa { 4 } else { 0 };
        let depth_src = entry(
            depth_binding,
            wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Depth,
                view_dimension: wgpu::TextureViewDimension::D2,
                multisampled: msaa,
            },
        );
        let depth_dst = entry(
            1,
            wgpu::BindingType::StorageTexture {
                access: wgpu::StorageTextureAccess::WriteOnly,
                format: DEPTH_FORMAT_HALF,
                view_dimension: wgpu::TextureViewDimension::D2,
            },
        );
        let half_read = entry(
            2,
            wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Float { filterable: false },
                view_dimension: wgpu::TextureViewDimension::D2,
                multisampled: false,
            },
        );
        let ao_write = entry(
            3,
            wgpu::BindingType::StorageTexture {
                access: wgpu::StorageTextureAccess::WriteOnly,
                format: AO_FORMAT,
                view_dimension: wgpu::TextureViewDimension::D2,
            },
        );

        let depth_layout = gpu
            .device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("ssao depth"),
                entries: &[depth_src, depth_dst],
            });
        let trace_layout = gpu
            .device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("ssao trace"),
                entries: &[depth_src, half_read, ao_write],
            });
        let blur_layout = gpu
            .device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("ssao blur"),
                entries: &[half_read, ao_write],
            });

        let module = Module::new(gpu, "ssao", shaders::ssao);
        let pipe =
            |label: &'static str, entry_point: &'static str, group1: &wgpu::BindGroupLayout| {
                let layout = gpu
                    .device
                    .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                        label: Some(label),
                        bind_group_layouts: &[Some(&frame_layout), Some(group1)],
                        immediate_size: 0,
                    });
                let module = module.clone();
                Later::compute(
                    gpu,
                    label,
                    Box::new(move |told| {
                        told(&wgpu::ComputePipelineDescriptor {
                            label: Some(label),
                            layout: Some(&layout),
                            module: &module,
                            entry_point: Some(entry_point),
                            compilation_options: Default::default(),
                            cache: None,
                        })
                    }),
                )
            };
        let depth_pipe = pipe(
            "ssao depth",
            if msaa { "depth_msaa" } else { "depth_single" },
            &depth_layout,
        );
        let trace_pipe = pipe(
            "ssao trace",
            if msaa { "trace_msaa" } else { "trace_single" },
            &trace_layout,
        );
        let blur_h_pipe = pipe("ssao blur h", "blur_h", &blur_layout);
        let blur_v_pipe = pipe("ssao blur v", "blur_v", &blur_layout);

        Self {
            msaa,
            frame_group,
            depth_layout,
            trace_layout,
            blur_layout,
            depth_pipe,
            trace_pipe,
            blur_h_pipe,
            blur_v_pipe,
            white_view: Self::white_dummy(gpu),
            targets: None,
        }
    }

    #[cfg(any(test, target_arch = "wasm32"))]
    pub(crate) fn programs(&self) -> [&dyn crate::later::Needed; 4] {
        [
            &self.depth_pipe,
            &self.trace_pipe,
            &self.blur_h_pipe,
            &self.blur_v_pipe,
        ]
    }

    pub(crate) fn white_view(&self) -> &wgpu::TextureView {
        &self.white_view
    }

    /// Ensures half-res targets and cached depth bind groups exist for
    /// `(size, depth_gen)`. Returns `true` when targets were newly allocated
    /// (so callers rebind `final_view()`).
    pub(crate) fn ready(
        &mut self,
        gpu: &Gpu,
        size: (u32, u32),
        depth_view: &wgpu::TextureView,
        depth_gen: u64,
    ) -> bool {
        let size = (size.0.max(1), size.1.max(1));
        if self
            .targets
            .as_ref()
            .is_some_and(|t| t.size == size && t.depth_gen == depth_gen)
        {
            return false;
        }
        self.targets = Some(Targets::new(self, gpu, size, depth_view, depth_gen));
        true
    }

    pub(crate) fn final_view(&self) -> &wgpu::TextureView {
        self.targets
            .as_ref()
            .map_or(&self.white_view, |t| &t.ao_final_view)
    }

    pub(crate) fn forget(&mut self) {
        self.targets = None;
    }

    pub(crate) fn bytes(&self) -> u64 {
        self.targets.as_ref().map_or(0, Targets::bytes)
    }

    /// Records the four half-res compute passes (`depth -> trace -> blur_h -> blur_v`)
    /// using cached bind groups against the HDR pipeline's sampleable depth buffer.
    pub(crate) fn record(&self, encoder: &mut wgpu::CommandEncoder) {
        let Some(targets) = &self.targets else {
            return;
        };
        let gx = targets.half.0.div_ceil(8);
        let gy = targets.half.1.div_ceil(8);
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("ssao"),
            timestamp_writes: None,
        });
        pass.set_bind_group(0, &self.frame_group, &[]);
        pass.set_pipeline(&self.depth_pipe);
        pass.set_bind_group(1, &targets.depth_group, &[]);
        pass.dispatch_workgroups(gx, gy, 1);

        pass.set_pipeline(&self.trace_pipe);
        pass.set_bind_group(1, &targets.trace_group, &[]);
        pass.dispatch_workgroups(gx, gy, 1);

        pass.set_pipeline(&self.blur_h_pipe);
        pass.set_bind_group(1, &targets.blur_h_group, &[]);
        pass.dispatch_workgroups(gx, gy, 1);

        pass.set_pipeline(&self.blur_v_pipe);
        pass.set_bind_group(1, &targets.blur_v_group, &[]);
        pass.dispatch_workgroups(gx, gy, 1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        pass::Target, scene::DEPTH_FORMAT, Camera, ForestRenderer, Renderer, STILL_FORMAT,
    };

    #[test]
    fn half_size_rounds_up_odd_and_never_returns_zero() {
        assert_eq!(half_size((1920, 1080)), (960, 540));
        assert_eq!(half_size((1919, 1079)), (960, 540));
        assert_eq!(half_size((1, 1)), (1, 1));
        assert_eq!(half_size((0, 0)), (1, 1));
    }

    /// External Rust callers may create `Target.depth` with `RENDER_ATTACHMENT`
    /// only (no `TEXTURE_BINDING`), and may draw depth-tested geometry against
    /// `Target.depth` after `Renderer::draw` or `ForestRenderer::draw`. Both
    /// renderers must validate cleanly and populate `Target.depth` with the
    /// scene's depth (occluding behind-ground draws while passing sky draws).
    #[test]
    fn render_attachment_only_caller_depth_validates_and_populates_depth() {
        let Ok(gpu_s) = pollster::block_on(Gpu::request(None)) else {
            return;
        };
        let Ok(gpu_f) = pollster::block_on(Gpu::request(None)) else {
            return;
        };
        let mut studio = Renderer::new(gpu_s, STILL_FORMAT);
        let mut forest = ForestRenderer::new(gpu_f, STILL_FORMAT);
        let ground = crate::forest::TerrainMesh {
            positions: vec![
                [-20.0, 0.0, -20.0],
                [20.0, 0.0, -20.0],
                [20.0, 0.0, 20.0],
                [-20.0, 0.0, 20.0],
            ],
            normals: vec![[0.0, 1.0, 0.0]; 4],
            meta: vec![[0.0, 0.0, 0.0, 0.0]; 4],
            indices: vec![0, 2, 1, 0, 3, 2],
        };
        forest
            .set_terrain(Some(&ground))
            .expect("valid flat terrain");

        let size = (64u32, 64u32);
        let cam = Camera {
            position: telperion_core::math::Vec3::new(0.0, 2.0, 6.0),
            target: telperion_core::math::Vec3::new(0.0, 1.5, 0.0),
            field_of_view: crate::FIELD_OF_VIEW,
            near: 0.1,
            far: 200.0,
        };
        let make_depth_only = |device: &wgpu::Device, samples: u32| {
            device
                .create_texture(&wgpu::TextureDescriptor {
                    label: Some("external render-only depth"),
                    size: wgpu::Extent3d {
                        width: size.0,
                        height: size.1,
                        depth_or_array_layers: 1,
                    },
                    mip_level_count: 1,
                    sample_count: samples,
                    dimension: wgpu::TextureDimension::D2,
                    format: DEPTH_FORMAT,
                    usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                    view_formats: &[],
                })
                .create_view(&Default::default())
        };
        let probe_depth = |gpu: &Gpu,
                           frame: &crate::Frame,
                           depth: &wgpu::TextureView,
                           samples: u32,
                           label: &str| {
            let shader = gpu
                .device
                .create_shader_module(wgpu::ShaderModuleDescriptor {
                    label: Some("caller depth probe"),
                    source: wgpu::ShaderSource::Wgsl(
                        r#"
                        @vertex
                        fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
                            let x = f32((i << 1u) & 2u) * 2.0 - 1.0;
                            let y = 1.0 - f32(i & 2u) * 2.0;
                            return vec4<f32>(x, y, 0.9999, 1.0);
                        }
                        @fragment
                        fn fs() -> @location(0) vec4<f32> {
                            return vec4<f32>(1.0, 0.0, 0.0, 1.0);
                        }
                        "#
                        .into(),
                    ),
                });
            let layout = gpu
                .device
                .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                    label: Some("caller depth probe layout"),
                    bind_group_layouts: &[],
                    immediate_size: 0,
                });
            let pipeline = gpu
                .device
                .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                    label: Some("caller depth probe"),
                    layout: Some(&layout),
                    vertex: wgpu::VertexState {
                        module: &shader,
                        entry_point: Some("vs"),
                        compilation_options: Default::default(),
                        buffers: &[],
                    },
                    fragment: Some(wgpu::FragmentState {
                        module: &shader,
                        entry_point: Some("fs"),
                        compilation_options: Default::default(),
                        targets: &[Some(STILL_FORMAT.into())],
                    }),
                    primitive: Default::default(),
                    depth_stencil: Some(wgpu::DepthStencilState {
                        format: DEPTH_FORMAT,
                        depth_write_enabled: Some(false),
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
                });
            let t = frame.target();
            let mut enc = gpu.encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("caller depth probe"),
            });
            {
                let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("caller depth probe"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: t.colour,
                        depth_slice: None,
                        resolve_target: t.resolve,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                        view: depth,
                        depth_ops: Some(wgpu::Operations {
                            load: wgpu::LoadOp::Load,
                            store: wgpu::StoreOp::Store,
                        }),
                        stencil_ops: None,
                    }),
                    timestamp_writes: None,
                    occlusion_query_set: None,
                    multiview_mask: None,
                });
                pass.set_pipeline(&pipeline);
                pass.draw(0..3, 0..1);
            }
            gpu.submit([enc.finish()]);
            let still = crate::headless::readback(gpu, frame, size.0, size.1, Default::default())
                .expect("readback depth probe");
            let px = |x: u32, y: u32| -> [u8; 4] {
                let i = ((y * size.0 + x) * 4) as usize;
                [
                    still.rgba[i],
                    still.rgba[i + 1],
                    still.rgba[i + 2],
                    still.rgba[i + 3],
                ]
            };
            let sky = px(32, 4);
            let floor = px(32, 60);
            assert!(
                sky[0] > 240 && sky[1] < 10,
                "{label}: sky pixel should pass z=0.9999 depth test, got {sky:?}"
            );
            assert!(
                floor[0] < 10 && floor[1] < 10,
                "{label}: ground pixel should occlude z=0.9999 probe via Target.depth, got {floor:?}"
            );
        };

        let s_frame = crate::Frame::new(&studio, "studio ext depth", size);
        let s_depth = make_depth_only(&studio.gpu().device, studio.samples());
        let s_t = s_frame.target();
        studio.draw(
            &cam,
            size,
            Target {
                colour: s_t.colour,
                depth: &s_depth,
                resolve: s_t.resolve,
            },
        );
        let _ = studio
            .gpu()
            .device
            .poll(wgpu::PollType::wait_indefinitely());
        assert_eq!(studio.frame_error(), None, "studio rejected external depth");
        probe_depth(studio.gpu(), &s_frame, &s_depth, studio.samples(), "studio");

        // A caller can postpone the resolve until after its own geometry.
        // Use a fresh depth attachment so a prior draw cannot mask omission.
        let kept = make_depth_only(&studio.gpu().device, studio.samples());
        studio.draw(
            &cam,
            size,
            Target {
                depth: &kept,
                ..s_t.kept()
            },
        );
        probe_depth(studio.gpu(), &s_frame, &kept, studio.samples(), "kept");

        let f_frame = forest.frame("forest ext depth", size);
        let f_depth = make_depth_only(&forest.gpu().device, forest.samples());
        let f_t = f_frame.target();
        let _ = forest.draw(
            &cam,
            size,
            Target {
                colour: f_t.colour,
                depth: &f_depth,
                resolve: f_t.resolve,
            },
        );
        let _ = forest
            .gpu()
            .device
            .poll(wgpu::PollType::wait_indefinitely());
        assert_eq!(forest.frame_error(), None, "forest rejected external depth");
        probe_depth(forest.gpu(), &f_frame, &f_depth, forest.samples(), "forest");
    }
}
