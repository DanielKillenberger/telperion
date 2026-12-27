//! One immutable set of bindings per renderer, shared by its light and eye.
use crate::{
    device::Gpu,
    later::{Later, Module},
    scene::SceneRow,
};
use telperion_core::surface::Bounds;
use wgpu::*;

const SIZE: u32 = 128;

#[derive(Clone)]
pub(crate) struct Bindings {
    params: Buffer,
    view: TextureView,
    sampler: Sampler,
}

impl Bindings {
    pub fn layout() -> [BindGroupLayoutEntry; 3] {
        let entry = |binding, ty| BindGroupLayoutEntry {
            binding,
            ty,
            visibility: ShaderStages::VERTEX_FRAGMENT | ShaderStages::COMPUTE,
            count: None,
        };
        [
            entry(
                4,
                BindingType::Buffer {
                    ty: BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
            ),
            entry(
                5,
                BindingType::Texture {
                    sample_type: TextureSampleType::Float { filterable: true },
                    view_dimension: TextureViewDimension::D2,
                    multisampled: false,
                },
            ),
            entry(6, BindingType::Sampler(SamplerBindingType::Filtering)),
        ]
    }

    pub fn entries(&self) -> [BindGroupEntry<'_>; 3] {
        [
            BindGroupEntry {
                binding: 4,
                resource: self.params.as_entire_binding(),
            },
            BindGroupEntry {
                binding: 5,
                resource: BindingResource::TextureView(&self.view),
            },
            BindGroupEntry {
                binding: 6,
                resource: BindingResource::Sampler(&self.sampler),
            },
        ]
    }
}

pub(crate) struct Grid {
    pub bindings: Bindings,
    pub(crate) pipeline: Later<ComputePipeline>,
    group: BindGroup,
    disabled: bool,
    active: bool,
    sources: [[f32; 5]; 8],
    next: usize,
}

impl Grid {
    pub fn new(gpu: &Gpu) -> Self {
        let d = &gpu.device;
        let label = Some("wind grid");
        let texture = d.create_texture(&TextureDescriptor {
            label,
            size: Extent3d {
                width: SIZE,
                height: SIZE,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: TextureFormat::Rgba16Float,
            usage: TextureUsages::STORAGE_BINDING
                | TextureUsages::TEXTURE_BINDING
                | TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let view = texture.create_view(&Default::default());
        let sampler = d.create_sampler(&SamplerDescriptor {
            label,
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            ..Default::default()
        });
        let params = d.create_buffer(&BufferDescriptor {
            label,
            size: 160,
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let entry = |binding, ty| BindGroupLayoutEntry {
            binding,
            visibility: ShaderStages::COMPUTE,
            ty,
            count: None,
        };
        let layout = d.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label,
            entries: &[
                entry(
                    0,
                    BindingType::Buffer {
                        ty: BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                ),
                entry(
                    1,
                    BindingType::StorageTexture {
                        access: StorageTextureAccess::WriteOnly,
                        format: TextureFormat::Rgba16Float,
                        view_dimension: TextureViewDimension::D2,
                    },
                ),
            ],
        });
        let groups = d.create_pipeline_layout(&PipelineLayoutDescriptor {
            label,
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let module = Module::new(gpu, "wind grid", || {
            telperion_materials::wgsl!("../shaders/wind_grid.wgsl").into()
        });
        let pipeline = Later::compute(
            gpu,
            "wind grid",
            Box::new(move |told| {
                told(&ComputePipelineDescriptor {
                    label,
                    layout: Some(&groups),
                    module: &module,
                    entry_point: Some("update"),
                    compilation_options: Default::default(),
                    cache: None,
                })
            }),
        );
        let group = d.create_bind_group(&BindGroupDescriptor {
            label,
            layout: &layout,
            entries: &[
                BindGroupEntry {
                    binding: 0,
                    resource: params.as_entire_binding(),
                },
                BindGroupEntry {
                    binding: 1,
                    resource: BindingResource::TextureView(&view),
                },
            ],
        });
        Self {
            bindings: Bindings {
                params,
                view,
                sampler,
            },
            pipeline,
            group,
            disabled: false,
            active: false,
            sources: [[0.; 5]; 8],
            next: 0,
        }
    }

    pub fn enabled(&self) -> bool {
        !self.disabled
    }

    pub fn sleep(&mut self, gpu: &Gpu) -> bool {
        let changed = std::mem::take(&mut self.active);
        if changed {
            gpu.queue.write_buffer(&self.bindings.params, 0, &[0; 16]);
        }
        changed
    }

    pub fn enable(&mut self, enabled: bool) {
        self.disabled = !enabled;
        if !enabled {
            self.sources.fill([0.; 5]);
        }
    }

    pub fn pulse(&mut self, x: f32, z: f32, radius: f32, strength: f32, t: f32) {
        if ![x, z, radius, strength, t].iter().all(|v| v.is_finite())
            || radius <= 0.
            || strength <= 0.
        {
            return;
        }
        self.enable(true);
        self.sources[self.next] = [x, z, radius, strength.min(8.), t];
        self.next = (self.next + 1) % self.sources.len();
    }

    pub fn pulsing(&self, t: f32) -> bool {
        self.enabled()
            && self
                .sources
                .iter()
                .any(|s| s[3] > 0. && (0.0..3.0).contains(&(t - s[4])))
    }

    pub fn running(&self, row: &SceneRow, t: f32) -> bool {
        (self.enabled() && row.wind_strength > 0.) || self.pulsing(t)
    }

    /// Returns true on a dispatch or on the single transition back to calm.
    pub fn record(
        &mut self,
        gpu: &Gpu,
        encoder: &mut CommandEncoder,
        row: &SceneRow,
        t: f32,
        bounds: Option<Bounds>,
    ) -> bool {
        let mut data = [[0f32; 4]; 10];
        if !self.running(row, t) {
            return self.sleep(gpu);
        }
        self.active = true;
        let (x, z, width) = bounds.map_or((0., 0., 64.), |b| {
            let c = (b.min + b.max) * 0.5;
            let size = b.max - b.min;
            (
                c.x as f32,
                c.z as f32,
                (size.x.max(size.z) as f32 * 1.05).max(32.),
            )
        });
        let (dz, dx) = (row.wind_direction.to_radians() as f32).sin_cos();
        data[0] = [x, z, width.recip(), t];
        data[1] = [dx, dz, row.wind_strength as f32, row.wind_gust as f32];
        for (dst, &[x, z, r, s, start]) in data[2..].iter_mut().zip(&self.sources) {
            let age = (t - start).clamp(0., 3.);
            let amp = s * (age * 6.).min(1.) * (1. - age / 3.).powi(2);
            *dst = [x + dx * age * 8., z + dz * age * 8., r, amp];
        }
        gpu.queue
            .write_buffer(&self.bindings.params, 0, bytemuck::cast_slice(&data));
        self.dispatch(encoder, None);
        true
    }

    fn dispatch(
        &self,
        encoder: &mut CommandEncoder,
        timestamp_writes: Option<ComputePassTimestampWrites<'_>>,
    ) {
        let mut pass = encoder.begin_compute_pass(&ComputePassDescriptor {
            label: Some("wind grid"),
            timestamp_writes,
        });
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.group, &[]);
        pass.dispatch_workgroups(SIZE / 8, SIZE / 8, 1);
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    #[test]
    fn calm_pulse_expires_and_disables() {
        let Ok(gpu) = pollster::block_on(Gpu::request(None)) else {
            return;
        };
        let mut grid = Grid::new(&gpu);
        let row = SceneRow::default();
        let mut encoder = gpu.encoder(&CommandEncoderDescriptor::default());
        assert!(!grid.record(&gpu, &mut encoder, &row, 0., None));
        grid.pulse(0., 0., 12., 1., 1.);
        assert!(grid.record(&gpu, &mut encoder, &row, 1.5, None));
        gpu.submit([encoder.finish()]);
        let mut encoder = gpu.encoder(&CommandEncoderDescriptor::default());
        assert!(grid.record(&gpu, &mut encoder, &row, 4., None));
        assert!(!grid.record(&gpu, &mut encoder, &row, 4.1, None));
        grid.enable(false);
        assert!(!grid.running(
            &SceneRow {
                wind_strength: 1.,
                ..row
            },
            5.
        ));
    }

    #[test]
    fn fronts_and_blast_travel_eight_metres_per_second() {
        let Ok(gpu) = pollster::block_on(Gpu::request(None)) else {
            return;
        };
        let mut grid = Grid::new(&gpu);
        let mut held = None;
        let stride = SIZE * 8;
        crate::buffer::reserve(
            &gpu,
            &mut held,
            "wind readback",
            BufferUsages::COPY_SRC | BufferUsages::COPY_DST,
            u64::from(stride * SIZE),
        );
        let held = held.unwrap();
        let mut sample = |t: f32, strength: f64, blast: bool| {
            if blast {
                grid.pulse(-12., 0., 5., 1., 0.);
            }
            let row = SceneRow {
                wind_direction: 0.,
                wind_strength: strength,
                ..Default::default()
            };
            let mut encoder = gpu.encoder(&Default::default());
            assert!(grid.record(&gpu, &mut encoder, &row, t, None));
            encoder.copy_texture_to_buffer(
                grid.bindings.view.texture().as_image_copy(),
                TexelCopyBufferInfo {
                    buffer: held.buffer(),
                    layout: TexelCopyBufferLayout {
                        offset: 0,
                        bytes_per_row: Some(stride),
                        rows_per_image: Some(SIZE),
                    },
                },
                Extent3d {
                    width: SIZE,
                    height: SIZE,
                    depth_or_array_layers: 1,
                },
            );
            gpu.submit([encoder.finish()]);
            let data = crate::buffer::read(&gpu, &held).unwrap();
            // Nonnegative binary16 magnitudes retain their order as u16s.
            data.chunks_exact(8)
                .map(|p| u16::from_le_bytes([p[4], p[5]]))
                .collect::<Vec<_>>()
        };
        let first = sample(0., 1., false);
        let second = sample(1., 1., false);
        assert_ne!(first, second);
        for (a, b) in first.chunks_exact(128).zip(second.chunks_exact(128)) {
            assert_eq!(a[..112], b[16..]);
        }
        let peak = |v: Vec<u16>| v.iter().enumerate().max_by_key(|(_, n)| *n).unwrap().0 % 128;
        let a = peak(sample(0.25, 0., true));
        let b = peak(sample(1.25, 0., false));
        assert_eq!(b, a + 16);
    }

    #[test]
    #[ignore = "GPU timestamp measurement"]
    fn grid_cost() {
        let gpu = pollster::block_on(Gpu::request(None)).unwrap();
        let mut grid = Grid::new(&gpu);
        let session = crate::timing::Session::new(&gpu).unwrap();
        let mut encoder = gpu.encoder(&CommandEncoderDescriptor::default());
        for i in 0..8 {
            grid.pulse(i as f32, 0., 8., 2., 0.);
        }
        grid.record(
            &gpu,
            &mut encoder,
            &SceneRow {
                wind_strength: 1.,
                ..Default::default()
            },
            1.,
            None,
        );
        gpu.submit([encoder.finish()]);
        let mut samples = Vec::new();
        for i in 0..128 {
            let mut encoder = gpu.encoder(&CommandEncoderDescriptor::default());
            grid.dispatch(&mut encoder, Some(session.timed().selection));
            gpu.submit([encoder.finish()]);
            session.resolve(&gpu);
            let ms = session.read_ms(&gpu).unwrap()[1];
            if i >= 8 {
                samples.push(ms);
            }
        }
        samples.sort_by(f64::total_cmp);
        println!(
            "{} 128² wind grid median {:.5} ms p95 {:.5} ms max {:.5} ms",
            gpu.adapter.name, samples[59], samples[113], samples[119]
        );
        assert!(samples[0] > 0. && samples[113] <= 0.15);
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod alignment;
