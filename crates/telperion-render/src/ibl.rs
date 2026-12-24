//! The sky as light: one small cube map of the scene row's sky and the
//! ground under it, which every lit surface reads its fill from in place of
//! a two-colour hemisphere (`ibl_diffuse`, `ibl_specular` in the prelude).
//! Level nought is the scene a mirror sees; each level after it is the
//! scene gathered through a rougher surface's lobe, and the last is diffuse
//! light. Four compute dispatches write it (`shaders/sky_ibl.wgsl`), and
//! only when the sun, the sky or the ground under them changed.
use std::sync::Mutex;

use crate::{
    device::Gpu,
    later::{Later, Module},
    shaders,
};

/// The edge of one face of the sharpest level, in texels.
pub(crate) const FACE: u32 = 64;
/// The levels: a mirror's, two rougher, and the diffuse one.
pub(crate) const LEVELS: u32 = 4;
const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
/// The level each one after the first is gathered from. The diffuse level
/// reads the first rough one, not the one before it, so it is not gathered
/// through two wide lobes.
const SOURCES: [u32; LEVELS as usize] = [0, 0, 1, 1];

/// Everything of a frame's uniform block the baked scene depends on: the
/// sky's two colours, the ground's, the sun and where it stands, and the
/// air's glow and valley sky. A frame whose key matches the last bake's
/// reads the cube as it is.
pub(crate) type Key = [[f32; 4]; 6];

/// The cube, what a lit pass samples it with, and the passes that write it.
pub(crate) struct Ibl {
    view: wgpu::TextureView,
    sampler: wgpu::Sampler,
    sky: Later<wgpu::ComputePipeline>,
    gather: Later<wgpu::ComputePipeline>,
    frame: wgpu::BindGroup,
    levels: [wgpu::BindGroup; LEVELS as usize],
    /// What the cube was last baked from, and how many times it has been.
    baked: Mutex<(Option<Key>, u32)>,
    #[cfg(test)]
    texture: wgpu::Texture,
}

impl Ibl {
    /// Where a lit pass finds the cube and its sampler in the frame's group,
    /// after the uniform block.
    pub(crate) fn layout_entries() -> [wgpu::BindGroupLayoutEntry; 2] {
        [
            wgpu::BindGroupLayoutEntry {
                binding: 1,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    view_dimension: wgpu::TextureViewDimension::Cube,
                    multisampled: false,
                },
                count: None,
            },
            wgpu::BindGroupLayoutEntry {
                binding: 2,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                count: None,
            },
        ]
    }

    /// The cube and its sampler, as the frame's group binds them.
    pub(crate) fn entries(&self) -> [wgpu::BindGroupEntry<'_>; 2] {
        [
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::TextureView(&self.view),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: wgpu::BindingResource::Sampler(&self.sampler),
            },
        ]
    }

    /// A cube baked from the frame block in `uniforms`, which the bake reads
    /// the row from as every lit pass does.
    pub(crate) fn new(gpu: &Gpu, uniforms: &wgpu::Buffer) -> Self {
        let texture = gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("sky light"),
            size: wgpu::Extent3d {
                width: FACE,
                height: FACE,
                depth_or_array_layers: 6,
            },
            mip_level_count: LEVELS,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: FORMAT,
            usage: wgpu::TextureUsages::STORAGE_BINDING
                | wgpu::TextureUsages::TEXTURE_BINDING
                | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let cube = |level: Option<u32>| {
            texture.create_view(&wgpu::TextureViewDescriptor {
                label: Some("sky light"),
                dimension: Some(wgpu::TextureViewDimension::Cube),
                base_mip_level: level.unwrap_or(0),
                mip_level_count: level.map(|_| 1),
                ..Default::default()
            })
        };
        let sampler = gpu.device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("sky light"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Linear,
            ..Default::default()
        });

        let entry = |binding, ty| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::COMPUTE,
            ty,
            count: None,
        };
        let frame_layout = gpu
            .device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("sky light frame"),
                entries: &[entry(
                    0,
                    wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                )],
            });
        let target = entry(
            0,
            wgpu::BindingType::StorageTexture {
                access: wgpu::StorageTextureAccess::WriteOnly,
                format: FORMAT,
                view_dimension: wgpu::TextureViewDimension::D2Array,
            },
        );
        let [source, filter] = Self::layout_entries();
        let gathered = [
            target,
            wgpu::BindGroupLayoutEntry {
                visibility: wgpu::ShaderStages::COMPUTE,
                ..source
            },
            wgpu::BindGroupLayoutEntry {
                visibility: wgpu::ShaderStages::COMPUTE,
                ..filter
            },
        ];
        // The sky's own level reads no cube, so its group holds the target
        // alone and no level is bound to be read while it is written.
        let level_layouts = [&gathered[..1], &gathered[..]].map(|entries| {
            gpu.device
                .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                    label: Some("sky light level"),
                    entries,
                })
        });
        let module = Module::new(gpu, "sky light", shaders::sky_ibl);
        let pipeline = |entry_point: &'static str, level: &wgpu::BindGroupLayout| {
            let layout = gpu
                .device
                .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                    label: Some("sky light"),
                    bind_group_layouts: &[Some(&frame_layout), Some(level)],
                    immediate_size: 0,
                });
            let module = module.clone();
            Later::compute(
                gpu,
                "sky light",
                Box::new(move |told| {
                    told(&wgpu::ComputePipelineDescriptor {
                        label: Some("sky light"),
                        layout: Some(&layout),
                        module: &module,
                        entry_point: Some(entry_point),
                        compilation_options: Default::default(),
                        cache: None,
                    })
                }),
            )
        };
        let frame = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("sky light frame"),
            layout: &frame_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniforms.as_entire_binding(),
            }],
        });
        let levels = std::array::from_fn(|level| {
            let written = texture.create_view(&wgpu::TextureViewDescriptor {
                label: Some("sky light level"),
                dimension: Some(wgpu::TextureViewDimension::D2Array),
                base_mip_level: level as u32,
                mip_level_count: Some(1),
                ..Default::default()
            });
            let read = cube(Some(SOURCES[level]));
            let entries = [
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&written),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&read),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(&sampler),
                },
            ];
            let (layout, entries) = match level {
                0 => (&level_layouts[0], &entries[..1]),
                _ => (&level_layouts[1], &entries[..]),
            };
            gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("sky light level"),
                layout,
                entries,
            })
        });
        Self {
            view: cube(None),
            sampler,
            sky: pipeline("sky", &level_layouts[0]),
            gather: pipeline("gather", &level_layouts[1]),
            frame,
            levels,
            baked: Mutex::default(),
            #[cfg(test)]
            texture,
        }
    }

    #[cfg(any(test, target_arch = "wasm32"))]
    pub(crate) fn programs(&self) -> [&dyn crate::later::Needed; 2] {
        [&self.sky, &self.gather]
    }

    /// Bakes the cube again when `key` is not what it was last baked from.
    /// The frame block the bake reads must already be written for this
    /// frame; the bake is submitted ahead of the frame that samples it.
    pub(crate) fn refresh(&self, gpu: &Gpu, key: Key) {
        let mut baked = self.baked.lock().unwrap_or_else(|e| e.into_inner());
        if baked.0 == Some(key) {
            return;
        }
        let mut encoder = gpu.encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("sky light"),
        });
        self.record(&mut encoder, None);
        gpu.submit([encoder.finish()]);
        *baked = (Some(key), baked.1 + 1);
    }

    /// One compute pass, a dispatch a level, sharpest first.
    fn record(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        timestamp_writes: Option<wgpu::ComputePassTimestampWrites<'_>>,
    ) {
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("sky light"),
            timestamp_writes,
        });
        pass.set_bind_group(0, &self.frame, &[]);
        for (level, group) in self.levels.iter().enumerate() {
            pass.set_pipeline(if level == 0 { &self.sky } else { &self.gather });
            pass.set_bind_group(1, group, &[]);
            let groups = (FACE >> level).div_ceil(8);
            pass.dispatch_workgroups(groups, groups, 6);
        }
    }

    /// How many times the cube has been baked.
    #[cfg(test)]
    pub(crate) fn bakes(&self) -> u32 {
        self.baked.lock().unwrap_or_else(|e| e.into_inner()).1
    }
}

#[cfg(test)]
mod tests;
