//! The two arrays of one surface. Each dispatch sees just its output
//! subresources, so moving a material to another layer cannot reseed it.
use super::Gpu;
use wgpu::util::DeviceExt;

pub(super) const EDGE: u32 = 1024;
const LEAF_EDGE: u32 = 1024;

pub(super) struct Pair {
    textures: [wgpu::Texture; 2],
    pub views: [wgpu::TextureView; 2],
}

impl Pair {
    pub fn new(gpu: &Gpu, layers: u32) -> Self {
        Self::with_edge(gpu, layers, LEAF_EDGE)
    }

    pub fn with_edge(gpu: &Gpu, layers: u32, edge: u32) -> Self {
        let textures = std::array::from_fn(|_| {
            gpu.device.create_texture(&wgpu::TextureDescriptor {
                label: Some("material atlas"),
                size: wgpu::Extent3d {
                    width: edge,
                    height: edge,
                    depth_or_array_layers: layers,
                },
                mip_level_count: edge.ilog2() + 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba8Unorm,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::STORAGE_BINDING,
                view_formats: &[],
            })
        });
        let views = textures.each_ref().map(|t| {
            t.create_view(&wgpu::TextureViewDescriptor {
                dimension: Some(wgpu::TextureViewDimension::D2Array),
                ..Default::default()
            })
        });
        Self { textures, views }
    }

    pub fn resize(&mut self, gpu: &Gpu, layers: u32) {
        *self = Self::with_edge(gpu, layers, self.textures[0].width());
    }

    pub fn layer_bytes(&self) -> u64 {
        // Two RGBA8 squares, including every power-of-two mip through 1x1.
        let edge = u64::from(self.textures[0].width());
        8 * (4 * edge * edge - 1) / 3
    }

    pub fn layers(&self) -> u32 {
        self.textures[0].depth_or_array_layers()
    }

    pub fn edge(&self) -> u32 {
        self.textures[0].width()
    }

    pub fn mip_count(&self) -> u32 {
        self.textures[0].mip_level_count()
    }

    pub fn mip_views(&self, layer: u32, mip: u32) -> [wgpu::TextureView; 2] {
        self.textures.each_ref().map(|t| {
            t.create_view(&wgpu::TextureViewDescriptor {
                dimension: Some(wgpu::TextureViewDimension::D2),
                base_mip_level: mip,
                mip_level_count: Some(1),
                base_array_layer: layer,
                array_layer_count: Some(1),
                ..Default::default()
            })
        })
    }

    pub fn bake<const N: usize>(
        &self,
        gpu: &Gpu,
        pipeline: &wgpu::ComputePipeline,
        layer: u32,
        inputs: &[f32; N],
    ) {
        let uniform = gpu
            .device
            .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("material bake inputs"),
                contents: bytemuck::cast_slice(inputs),
                usage: wgpu::BufferUsages::UNIFORM,
            });
        let layout = pipeline.get_bind_group_layout(0);
        let mut encoder = gpu.encoder(&Default::default());
        for mip in 0..self.textures[0].mip_level_count() {
            let [a, b] = self.textures.each_ref().map(|t| {
                t.create_view(&wgpu::TextureViewDescriptor {
                    dimension: Some(wgpu::TextureViewDimension::D2),
                    base_mip_level: mip,
                    mip_level_count: Some(1),
                    base_array_layer: layer,
                    array_layer_count: Some(1),
                    ..Default::default()
                })
            });
            let group = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("material bake"),
                layout: &layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: uniform.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::TextureView(&a),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: wgpu::BindingResource::TextureView(&b),
                    },
                ],
            });
            let mut pass = encoder.begin_compute_pass(&Default::default());
            pass.set_pipeline(pipeline);
            pass.set_bind_group(0, &group, &[]);
            let n = (self.textures[0].width() >> mip).div_ceil(8);
            pass.dispatch_workgroups(n, n, 1);
        }
        gpu.submit([encoder.finish()]);
    }
}
