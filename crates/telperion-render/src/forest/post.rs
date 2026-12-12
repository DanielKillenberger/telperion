//! The forest's optional cinema grade (fn-393): the vegetation pass drawn
//! into an offscreen picture, its brightest light extracted at a quarter of
//! the frame's size and blurred by two separable Gaussian passes, then laid
//! back over the picture into the caller's target with a gentle filmic
//! grade. Off by default; while off, nothing is allocated and the frame is
//! drawn straight into the target exactly as before.
use crate::{
    buffer::Owned,
    device::Gpu,
    forest::ForestRenderer,
    pass::{Surface, Target},
    shaders,
};

const BLOOM_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
/// The soft knee the glow starts from, in toned linear light.
const THRESHOLD: f32 = 0.68;
const KNEE: f32 = 0.22;
/// How strongly the glow is laid back over the picture.
const STRENGTH: f32 = 0.18;
/// How far the corners darken.
const VIGNETTE: f32 = 0.085;

/// The grade's four pipelines and what they bind, compiled once.
pub(crate) struct PostPipelines {
    layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    extract: wgpu::RenderPipeline,
    blur: wgpu::RenderPipeline,
    composite: wgpu::RenderPipeline,
}

impl PostPipelines {
    pub(crate) fn new(gpu: &Gpu, format: wgpu::TextureFormat) -> Self {
        let module = shaders::module(gpu, "forest post", shaders::forest_post());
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
                label: Some("forest post"),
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
                label: Some("forest post"),
                bind_group_layouts: &[Some(&layout)],
                immediate_size: 0,
            });
        let make = |fragment: &str, format: wgpu::TextureFormat, label: &'static str| {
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
                        targets: &[Some(format.into())],
                    }),
                    primitive: Default::default(),
                    depth_stencil: None,
                    multisample: Default::default(),
                    multiview_mask: None,
                    cache: None,
                })
        };
        let sampler = gpu.device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("forest post"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        Self {
            extract: make("extract", BLOOM_FORMAT, "forest post extract"),
            blur: make("blur", BLOOM_FORMAT, "forest post blur"),
            composite: make("composite", format, "forest post composite"),
            layout,
            sampler,
        }
    }
}

fn texture(gpu: &Gpu, label: &str, format: wgpu::TextureFormat, size: (u32, u32)) -> wgpu::Texture {
    gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d {
            width: size.0,
            height: size.1,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    })
}

/// The quarter size the glow is gathered at.
pub(crate) fn bloom_size((w, h): (u32, u32)) -> (u32, u32) {
    ((w / 4).max(1), (h / 4).max(1))
}

/// The offscreen picture and the two glow textures for one frame size,
/// with the four passes' groups bound over them.
pub(crate) struct CinemaPost {
    size: (u32, u32),
    format: wgpu::TextureFormat,
    _textures: [wgpu::Texture; 3],
    scene_view: wgpu::TextureView,
    bloom_a: wgpu::TextureView,
    bloom_b: wgpu::TextureView,
    params: [Owned; 4],
    groups: [wgpu::BindGroup; 4],
}

impl CinemaPost {
    fn new(
        gpu: &Gpu,
        pipelines: &PostPipelines,
        format: wgpu::TextureFormat,
        size: (u32, u32),
    ) -> Self {
        let small = bloom_size(size);
        let textures = [
            texture(gpu, "forest post picture", format, size),
            texture(gpu, "forest post glow a", BLOOM_FORMAT, small),
            texture(gpu, "forest post glow b", BLOOM_FORMAT, small),
        ];
        let [scene_view, bloom_a, bloom_b] = textures
            .each_ref()
            .map(|t| t.create_view(&Default::default()));
        let inverse = |(w, h): (u32, u32)| [1.0 / w as f32, 1.0 / h as f32];
        let grade = [THRESHOLD, KNEE, STRENGTH, VIGNETTE];
        let texels = [
            (inverse(size), [0.0, 0.0]),
            (inverse(small), [1.0, 0.0]),
            (inverse(small), [0.0, 1.0]),
            (inverse(size), [0.0, 0.0]),
        ];
        let params = texels.map(|(texel, dir)| {
            let words = [texel[0], texel[1], dir[0], dir[1]];
            let data: [f32; 8] = [words, grade].concat().try_into().expect("eight words");
            let buffer = Owned::create(
                gpu,
                &wgpu::BufferDescriptor {
                    label: Some("forest post params"),
                    size: 32,
                    usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                },
            );
            gpu.queue
                .write_buffer(&buffer, 0, bytemuck::cast_slice(&data));
            buffer
        });
        let sources = [
            (&scene_view, &scene_view),
            (&bloom_a, &bloom_a),
            (&bloom_b, &bloom_b),
            (&scene_view, &bloom_a),
        ];
        let groups = std::array::from_fn(|i| {
            let (first, second) = sources[i];
            gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("forest post"),
                layout: &pipelines.layout,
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
                        resource: wgpu::BindingResource::Sampler(&pipelines.sampler),
                    },
                    wgpu::BindGroupEntry {
                        binding: 3,
                        resource: params[i].as_entire_binding(),
                    },
                ],
            })
        });
        Self {
            size,
            format,
            _textures: textures,
            scene_view,
            bloom_a,
            bloom_b,
            params,
            groups,
        }
    }

    /// Where the vegetation pass draws while the grade is on: resolved
    /// into the offscreen picture, or drawn straight into it at one sample.
    pub(crate) fn inner<'a>(&'a self, target: Target<'a>, samples: u32) -> Target<'a> {
        if samples > 1 {
            Target {
                colour: target.colour,
                depth: target.depth,
                resolve: Some(&self.scene_view),
            }
        } else {
            Target {
                colour: &self.scene_view,
                depth: target.depth,
                resolve: None,
            }
        }
    }

    /// Records the four passes: extract, blur across, blur down, and the
    /// graded composite into `out`, closing the frame's vegetation timestamp
    /// interval on the final composite when provided.
    pub(crate) fn record(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        pipelines: &PostPipelines,
        out: &wgpu::TextureView,
        mut end_timestamps: Option<wgpu::RenderPassTimestampWrites<'_>>,
    ) {
        let steps = [
            ("forest post extract", &self.bloom_a, &pipelines.extract),
            ("forest post blur across", &self.bloom_b, &pipelines.blur),
            ("forest post blur down", &self.bloom_a, &pipelines.blur),
            ("forest post composite", out, &pipelines.composite),
        ];
        let last = steps.len() - 1;
        for (i, ((label, view, pipeline), group)) in steps.into_iter().zip(&self.groups).enumerate()
        {
            let timestamp_writes = if i == last {
                end_timestamps.take()
            } else {
                None
            };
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
            pass.set_bind_group(0, group, &[]);
            pass.draw(0..3, 0..1);
        }
    }

    /// Bytes the grade holds on the device.
    pub(crate) fn bytes(&self) -> u64 {
        let texel = u64::from(self.format.block_copy_size(None).unwrap_or(4));
        let small = bloom_size(self.size);
        let picture = u64::from(self.size.0) * u64::from(self.size.1) * texel;
        let glow = 2 * u64::from(small.0) * u64::from(small.1) * 8;
        picture + glow + self.params.iter().map(|p| p.size()).sum::<u64>()
    }
}

impl ForestRenderer {
    /// Turns the cinema grade on or off; off by default. Turning it off
    /// lets its textures go.
    pub fn set_cinema_grade(&mut self, enabled: bool) {
        self.cinema_grade = enabled;
        if !enabled {
            self.post = None;
        }
    }

    /// Whether frames are drawn through the cinema grade.
    pub fn cinema_grade(&self) -> bool {
        self.cinema_grade
    }

    /// Stands the grade up for a frame of `viewport` into `target`, sized
    /// to it; false when the grade is off or the target has no single-sample
    /// picture to composite into.
    pub(super) fn ready_post(&mut self, viewport: (u32, u32), target: &Target<'_>) -> bool {
        let surface: Surface = self.surface();
        if !self.cinema_grade || (surface.samples > 1 && target.resolve.is_none()) {
            return false;
        }
        let size = (viewport.0.max(1), viewport.1.max(1));
        let pipelines = self
            .post_pipelines
            .get_or_insert_with(|| PostPipelines::new(&self.gpu, surface.format));
        if self.post.as_ref().is_none_or(|p| p.size != size) {
            self.post = Some(CinemaPost::new(&self.gpu, pipelines, surface.format, size));
        }
        true
    }

    /// The grade's bytes on the device, nought while it is off.
    pub(super) fn post_bytes(&self) -> u64 {
        self.post.as_ref().map_or(0, CinemaPost::bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::bloom_size;

    #[test]
    fn the_glow_is_gathered_at_a_quarter_and_never_at_nothing() {
        assert_eq!(bloom_size((1920, 1080)), (480, 270));
        assert_eq!(bloom_size((3, 2)), (1, 1));
        assert_eq!(bloom_size((0, 0)), (1, 1));
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
#[test]
fn graded_landscape_clears_terrain_and_mirror_together() {
    use crate::landscape::{landscape_camera_at, landscape_scene_row, landscape_terrain};
    let Ok(gpu) = pollster::block_on(Gpu::request(None)) else {
        return;
    };
    let mut forest = ForestRenderer::new(gpu, crate::STILL_FORMAT);
    forest.set_scene(landscape_scene_row());
    forest.set_cinema_grade(true);
    let camera = landscape_camera_at(17.5);
    let flat = forest.render(&camera, 160, 90).unwrap();
    forest.set_terrain(Some(&landscape_terrain(&[]))).unwrap();
    let valley = forest.render(&camera, 160, 90).unwrap();
    assert!(forest.reflection.as_ref().unwrap().active());
    assert_ne!(flat.rgba, valley.rgba);
    forest.set_terrain(None).unwrap();
    assert!(!forest.reflection.as_ref().unwrap().active());
    assert_eq!(forest.gpu_bytes().terrain, 0);
    let restored = forest.render(&camera, 160, 90).unwrap();
    assert_eq!(flat.rgba, restored.rgba);
}
