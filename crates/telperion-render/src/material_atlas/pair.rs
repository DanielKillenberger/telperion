//! The two arrays of one surface. Each dispatch sees just its output
//! subresources, so moving a material to another layer cannot reseed it.
use super::Gpu;
use wgpu::util::DeviceExt;

const EDGE: u32 = 512;
const MIPS: u32 = EDGE.ilog2() + 1;
pub(super) const PAIR_BYTES: u64 = 8 * (4 * EDGE as u64 * EDGE as u64 - 1) / 3;

pub(super) struct Pair {
    textures: [wgpu::Texture; 2],
    pub views: [wgpu::TextureView; 2],
}

impl Pair {
    pub fn new(gpu: &Gpu, layers: u32) -> Self {
        let textures = std::array::from_fn(|_| {
            gpu.device.create_texture(&wgpu::TextureDescriptor {
                label: Some("material atlas"),
                size: wgpu::Extent3d {
                    width: EDGE,
                    height: EDGE,
                    depth_or_array_layers: layers,
                },
                mip_level_count: MIPS,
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

    pub fn layers(&self) -> u32 {
        self.textures[0].depth_or_array_layers()
    }

    pub fn bake(
        &self,
        gpu: &Gpu,
        pipeline: &wgpu::ComputePipeline,
        layer: u32,
        inputs: &[f32; 12],
    ) {
        let uniform = gpu
            .device
            .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("material bake inputs"),
                contents: bytemuck::bytes_of(inputs),
                usage: wgpu::BufferUsages::UNIFORM,
            });
        let layout = pipeline.get_bind_group_layout(0);
        let mut encoder = gpu.encoder(&Default::default());
        for mip in 0..MIPS {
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
            let n = (EDGE >> mip).div_ceil(8);
            pass.dispatch_workgroups(n, n, 1);
        }
        gpu.submit([encoder.finish()]);
    }
}
