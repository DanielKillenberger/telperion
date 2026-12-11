//! GPU job descriptors, reusable compute packing buffers, and compute dispatch
//! helpers for `ForestBatch`.

use bytemuck::{Pod, Zeroable};

use super::ForestBatch;
use crate::{
    buffer::{self, Held, Owned},
    device::{Gpu, Result},
};

/// Maximum byte size of a buffer bound as a storage buffer under `limits`.
pub(crate) fn storage_hard_limit(limits: &wgpu::Limits) -> u64 {
    limits
        .max_storage_buffer_binding_size
        .min(limits.max_buffer_size)
}

/// One tree's workgroup job for `pack_foliage` (`32` bytes).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Pod, Zeroable)]
pub(crate) struct PackFoliageJob {
    pub placement_base: u32,
    pub out_offset: u32,
    pub count: u32,
    pub tree_id: u32,
    pub stride: u32,
    pub resident_count: u32,
    pub _pad1: u32,
    pub _pad2: u32,
}

/// One tree's workgroup job for `pack_wood` (`16` bytes).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Pod, Zeroable)]
pub(crate) struct PackWoodJob {
    pub first_index: u32,
    pub out_offset: u32,
    pub index_count: u32,
    pub base_vertex: u32,
}

/// Light uniform block read by `forest_shadow.wgsl` (`96` bytes).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Pod, Zeroable)]
pub(crate) struct ForestLightUniform {
    pub matrix: [f32; 16],
    /// `(stride, wind_strength, max_scale, 0.0)`
    pub caster: [f32; 4],
    /// `(surface_centre.xyz, first_connector_vertex)`
    pub centre: [f32; 4],
}

/// Reusable GPU buffers for one `pack_foliage` dispatch sequence.
pub(crate) struct FoliagePackBuffer {
    params: Owned,
    jobs: Option<Held>,
    packed: Option<Held>,
    packed_gen: u64,
    job_count: u32,
    instance_count: u32,
}

impl FoliagePackBuffer {
    pub(crate) fn new(gpu: &Gpu) -> Self {
        Self {
            params: make_params_buffer(gpu, "forest pack foliage params"),
            jobs: None,
            packed: None,
            packed_gen: 0,
            job_count: 0,
            instance_count: 0,
        }
    }

    pub(crate) fn prepare(
        &mut self,
        gpu: &Gpu,
        jobs: &[PackFoliageJob],
        total_instances: u32,
    ) -> Result<()> {
        self.job_count = 0;
        self.instance_count = 0;
        if jobs.is_empty() || total_instances == 0 {
            return Ok(());
        }
        let hard_limit = storage_hard_limit(&gpu.device.limits());
        let prev_cap = self.packed.as_ref().map(|h| h.region().capacity());
        buffer::write_clamped(
            gpu,
            &mut self.jobs,
            "forest pack foliage jobs",
            wgpu::BufferUsages::STORAGE,
            bytemuck::cast_slice(jobs),
            hard_limit,
        )?;
        buffer::reserve_clamped(
            gpu,
            &mut self.packed,
            "forest packed foliage",
            wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
            u64::from(total_instances) * 8,
            hard_limit,
        )?;
        if self.packed.as_ref().map(|h| h.region().capacity()) != prev_cap {
            self.packed_gen = self.packed_gen.wrapping_add(1);
        }
        let job_count = jobs.len() as u32;
        gpu.queue
            .write_buffer(&self.params, 0, bytemuck::cast_slice(&[job_count, 0, 0, 0]));
        self.job_count = job_count;
        self.instance_count = total_instances;
        Ok(())
    }

    pub(crate) fn packed_buffer(&self) -> Option<&wgpu::Buffer> {
        self.packed.as_ref().map(Held::buffer)
    }

    pub(crate) fn packed_generation(&self) -> u64 {
        self.packed_gen
    }

    pub(crate) fn instance_count(&self) -> u32 {
        self.instance_count
    }

    pub(crate) fn bytes(&self) -> u64 {
        self.params.size()
            + self.jobs.as_ref().map_or(0, |h| h.buffer().size())
            + self.packed.as_ref().map_or(0, |h| h.buffer().size())
    }
}

/// Reusable GPU buffers for one `pack_wood` dispatch sequence.
pub(crate) struct WoodPackBuffer {
    params: Owned,
    jobs: Option<Held>,
    indices: Option<Held>,
    job_count: u32,
    index_count: u32,
}

impl WoodPackBuffer {
    pub(crate) fn new(gpu: &Gpu) -> Self {
        Self {
            params: make_params_buffer(gpu, "forest pack wood params"),
            jobs: None,
            indices: None,
            job_count: 0,
            index_count: 0,
        }
    }

    pub(crate) fn prepare(
        &mut self,
        gpu: &Gpu,
        jobs: &[PackWoodJob],
        total_indices: u32,
    ) -> Result<()> {
        self.job_count = 0;
        self.index_count = 0;
        if jobs.is_empty() || total_indices == 0 {
            return Ok(());
        }
        let hard_limit = storage_hard_limit(&gpu.device.limits());
        buffer::write_clamped(
            gpu,
            &mut self.jobs,
            "forest pack wood jobs",
            wgpu::BufferUsages::STORAGE,
            bytemuck::cast_slice(jobs),
            hard_limit,
        )?;
        buffer::reserve_clamped(
            gpu,
            &mut self.indices,
            "forest packed wood indices",
            wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_SRC,
            u64::from(total_indices) * 4,
            hard_limit,
        )?;
        let job_count = jobs.len() as u32;
        gpu.queue
            .write_buffer(&self.params, 0, bytemuck::cast_slice(&[job_count, 0, 0, 0]));
        self.job_count = job_count;
        self.index_count = total_indices;
        Ok(())
    }

    pub(crate) fn indices_buffer(&self) -> Option<&wgpu::Buffer> {
        self.indices.as_ref().map(Held::buffer)
    }

    pub(crate) fn index_count(&self) -> u32 {
        self.index_count
    }

    pub(crate) fn bytes(&self) -> u64 {
        self.params.size()
            + self.jobs.as_ref().map_or(0, |h| h.buffer().size())
            + self.indices.as_ref().map_or(0, |h| h.buffer().size())
    }
}

impl ForestBatch {
    pub(crate) fn dispatch_pack_foliage(
        &self,
        gpu: &Gpu,
        pass: &mut wgpu::ComputePass<'_>,
        buf: &FoliagePackBuffer,
    ) {
        if buf.job_count == 0 || buf.instance_count == 0 {
            return;
        }
        let (Some(jobs), Some(packed)) = (&buf.jobs, &buf.packed) else {
            return;
        };
        let group = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("forest pack foliage"),
            layout: &self.pack_foliage_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: buf.params.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: jobs.buffer().as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: packed.buffer().as_entire_binding(),
                },
            ],
        });
        let (x, y) = dispatch_grid(
            buf.job_count,
            gpu.device.limits().max_compute_workgroups_per_dimension,
        );
        pass.set_pipeline(&self.pack_foliage);
        pass.set_bind_group(0, &group, &[]);
        pass.dispatch_workgroups(x, y, 1);
    }

    pub(crate) fn dispatch_pack_wood(
        &self,
        gpu: &Gpu,
        pass: &mut wgpu::ComputePass<'_>,
        src_indices: &wgpu::Buffer,
        buf: &WoodPackBuffer,
    ) {
        if buf.job_count == 0 || buf.index_count == 0 {
            return;
        }
        let (Some(jobs), Some(out)) = (&buf.jobs, &buf.indices) else {
            return;
        };
        let group = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("forest pack wood"),
            layout: &self.pack_wood_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: buf.params.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 4,
                    resource: jobs.buffer().as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 5,
                    resource: src_indices.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 6,
                    resource: out.buffer().as_entire_binding(),
                },
            ],
        });
        let (x, y) = dispatch_grid(
            buf.job_count,
            gpu.device.limits().max_compute_workgroups_per_dimension,
        );
        pass.set_pipeline(&self.pack_wood);
        pass.set_bind_group(0, &group, &[]);
        pass.dispatch_workgroups(x, y, 1);
    }
}

fn make_params_buffer(gpu: &Gpu, label: &str) -> Owned {
    Owned::create(
        gpu,
        &wgpu::BufferDescriptor {
            label: Some(label),
            size: size_of::<[u32; 4]>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        },
    )
}

fn dispatch_grid(groups: u32, max_dim: u32) -> (u32, u32) {
    (groups.min(max_dim), groups.div_ceil(max_dim).max(1))
}

pub(super) fn storage_entry(
    binding: u32,
    visibility: wgpu::ShaderStages,
    read_only: bool,
) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility,
        ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Storage { read_only },
            has_dynamic_offset: false,
            min_binding_size: None,
        },
        count: None,
    }
}

pub(super) fn uniform_entry(
    binding: u32,
    visibility: wgpu::ShaderStages,
) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility,
        ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Uniform,
            has_dynamic_offset: false,
            min_binding_size: None,
        },
        count: None,
    }
}

#[cfg(test)]
mod limit_tests {
    use super::*;
    use crate::{buffer::Region, forest::arena::clamped_alloc_size};

    #[test]
    fn near_limit_pack_and_arena_allocations_clamp_headroom_to_hard_limit() {
        const MIB: u64 = 1024 * 1024;
        let limits = wgpu::Limits {
            max_buffer_size: 256 * MIB,
            max_storage_buffer_binding_size: 128 * MIB,
            ..wgpu::Limits::default()
        };
        let hard = storage_hard_limit(&limits);
        assert_eq!(hard, 128 * MIB);

        // Unclamped 25% headroom on 120 MiB would overflow 128 MiB to 150 MiB.
        assert_eq!(Region::capacity_for(120 * MIB), 150 * MIB);

        // Clamped allocation strictly caps headroom to <= 128 MiB.
        let clamped = Region::capacity_for_clamped(120 * MIB, hard).expect("120 MiB fits 128 MiB");
        assert!(clamped >= 120 * MIB && clamped <= hard);
        assert_eq!(clamped, hard);

        // Growing an existing Region near the limit also clamps instead of overflowing.
        let mut region = Region::new_clamped(64 * MIB, hard).expect("64 MiB fits");
        assert_eq!(region.capacity(), 80 * MIB);
        assert_eq!(region.fit_clamped(120 * MIB, hard), Some(false));
        assert_eq!(region.capacity(), hard);
        assert_eq!(region.used(), 120 * MIB);

        // Arena sync_slice sizing also clamps growth headroom strictly to hard_limit.
        assert_eq!(clamped_alloc_size(120 * MIB, hard, true), hard);
        assert_eq!(clamped_alloc_size(120 * MIB, hard, false), 120 * MIB);

        // Vertex-only limit can exceed storage binding limit up to max_buffer_size.
        let vertex_hard = limits.max_buffer_size;
        assert_eq!(clamped_alloc_size(220 * MIB, vertex_hard, true), 256 * MIB);

        // Payloads exceeding hard_limit are refused cleanly instead of allocating oversize.
        assert_eq!(Region::capacity_for_clamped(128 * MIB + 4, hard), None);
        assert_eq!(region.fit_clamped(128 * MIB + 4, hard), None);
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use crate::{
        forest::csm::ForestShadow, pass::Surface, scene::Scene, shadow::Shadow, STILL_FORMAT,
    };

    #[test]
    fn batched_forest_pipelines_compile_and_pack_compute_outputs_cleanly() {
        let Ok(gpu) = pollster::block_on(Gpu::request(None)) else {
            return;
        };
        let surface = Surface {
            format: STILL_FORMAT,
            samples: 1,
        };
        let shadow = Shadow::new(&gpu);
        let csm = ForestShadow::new(&gpu, &shadow);
        let scene = Scene::new(&gpu, surface, &shadow);
        let batch = ForestBatch::new(&gpu, scene.layout(), csm.layout(), surface);

        let mut f_buf = FoliagePackBuffer::new(&gpu);
        let f_jobs = [
            PackFoliageJob {
                placement_base: 10,
                out_offset: 0,
                count: 3,
                tree_id: 2,
                stride: 2,
                ..Default::default()
            },
            PackFoliageJob {
                placement_base: 100,
                out_offset: 3,
                count: 2,
                tree_id: 7,
                stride: 1,
                ..Default::default()
            },
        ];
        f_buf.prepare(&gpu, &f_jobs, 5).expect("foliage prepare");

        let src_data: [u32; 6] = [0, 1, 2, 1, 3, 2];
        let mut src_held = None;
        buffer::write(
            &gpu,
            &mut src_held,
            "pack wood test src",
            wgpu::BufferUsages::STORAGE,
            bytemuck::cast_slice(&src_data),
        );
        let mut w_buf = WoodPackBuffer::new(&gpu);
        let w_jobs = [
            PackWoodJob {
                first_index: 0,
                out_offset: 0,
                index_count: 3,
                base_vertex: 100,
            },
            PackWoodJob {
                first_index: 3,
                out_offset: 3,
                index_count: 3,
                base_vertex: 200,
            },
        ];
        w_buf.prepare(&gpu, &w_jobs, 6).expect("wood prepare");

        let mut enc = gpu.encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("pack test"),
        });
        {
            let mut pass = enc.begin_compute_pass(&wgpu::ComputePassDescriptor::default());
            batch.dispatch_pack_foliage(&gpu, &mut pass, &f_buf);
            batch.dispatch_pack_wood(&gpu, &mut pass, src_held.as_ref().unwrap().buffer(), &w_buf);
        }
        gpu.submit([enc.finish()]);

        let f_raw =
            crate::buffer::read(&gpu, f_buf.packed.as_ref().unwrap()).expect("foliage readback");
        let pairs: &[[u32; 2]] = bytemuck::cast_slice(&f_raw);
        assert_eq!(pairs, &[[10, 2], [12, 2], [14, 2], [100, 7], [101, 7]]);

        let w_raw =
            crate::buffer::read(&gpu, w_buf.indices.as_ref().unwrap()).expect("wood readback");
        let indices: &[u32] = bytemuck::cast_slice(&w_raw);
        assert_eq!(indices, &[100, 101, 102, 201, 203, 202]);
    }
}
