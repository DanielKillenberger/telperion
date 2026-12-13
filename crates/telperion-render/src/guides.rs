//! Studio's scene guides on the device (studio-environment-and-pruning): one
//! buffer of triangles drawn last in the vegetation pass, blended over the
//! tree and tested against its depth without writing any. Made when a
//! preview first has something to show and dropped when it has nothing, so
//! an empty scene holds no buffer and draws no call.
use wgpu::util::DeviceExt;

use crate::{
    device::Gpu,
    environment::preview::Vertex,
    pass::{aspect_of, Surface},
    Camera, FrameStats, DEPTH_FORMAT,
};

/// An edge's half-width on the screen, in device pixels.
const HALF_WIDTH: f32 = 1.25;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Uniform {
    view_projection: [f32; 16],
    pixel: [f32; 4],
}

pub(crate) struct Guides {
    pipeline: wgpu::RenderPipeline,
    uniform: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
    vertices: wgpu::Buffer,
    count: u32,
}

impl Guides {
    /// The guides for these triangles; none for none.
    pub fn new(gpu: &Gpu, surface: Surface, vertices: &[Vertex]) -> Option<Self> {
        if vertices.is_empty() {
            return None;
        }
        let device = &gpu.device;
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("guides"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let uniform = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("guides frame"),
            size: std::mem::size_of::<Uniform>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("guides"),
            layout: &layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform.as_entire_binding(),
            }],
        });
        let shader = crate::shaders::module(gpu, "guides", crate::shaders::guide());
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("guides"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let attributes = wgpu::vertex_attr_array![
            0 => Float32x3, 1 => Float32x3, 2 => Float32, 3 => Float32x4
        ];
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("guides"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vertex"),
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<Vertex>() as u64,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &attributes,
                })],
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fragment"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: surface.format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState {
                cull_mode: None,
                ..Default::default()
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: DEPTH_FORMAT,
                depth_write_enabled: Some(false),
                depth_compare: Some(wgpu::CompareFunction::LessEqual),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: wgpu::MultisampleState {
                count: surface.samples,
                ..Default::default()
            },
            multiview_mask: None,
            cache: None,
        });
        let vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("guides"),
            contents: bytemuck::cast_slice(vertices),
            usage: wgpu::BufferUsages::VERTEX,
        });
        Some(Self {
            pipeline,
            uniform,
            bind_group,
            vertices: vertex_buffer,
            count: vertices.len() as u32,
        })
    }

    /// States the camera the next draw is seen from.
    pub fn set_frame(&self, gpu: &Gpu, camera: &Camera, viewport: (u32, u32)) {
        let (width, height) = (viewport.0.max(1) as f32, viewport.1.max(1) as f32);
        let frame = Uniform {
            view_projection: camera.view_projection(aspect_of(viewport)),
            pixel: [2. / width, 2. / height, HALF_WIDTH, 0.],
        };
        gpu.queue
            .write_buffer(&self.uniform, 0, bytemuck::bytes_of(&frame));
    }

    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>) -> FrameStats {
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.bind_group, &[]);
        pass.set_vertex_buffer(0, self.vertices.slice(..));
        pass.draw(0..self.count, 0..1);
        FrameStats {
            draw_calls: 1,
            triangles: self.count / 3,
            instances: 0,
        }
    }
}

impl crate::Renderer {
    /// Replaces the scene guides with these triangles; none lets them go.
    pub(crate) fn set_guides(&mut self, vertices: &[Vertex]) {
        self.guides = Guides::new(&self.gpu, self.surface, vertices);
    }

    /// The guides' draw, last in the vegetation pass. A timed frame leaves
    /// them out: they are the editor's, not the tree's cost.
    pub(crate) fn guides(&self, pass: &mut wgpu::RenderPass<'_>, untimed: bool) -> FrameStats {
        match &self.guides {
            Some(guides) if untimed => guides.draw(pass),
            _ => FrameStats::default(),
        }
    }
}
