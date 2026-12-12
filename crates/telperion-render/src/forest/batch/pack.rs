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
    pub perm_step: u32,
    pub _pad2: u32,
}

/// Returns a step `s` with `gcd(s, n) == 1` near `n / phi`, defining a single
/// prefix-stable, duplicate-free low-discrepancy bijection
/// `i -> (i * s) % n` over `0..n` for all `1..=n`.
pub(crate) fn coprime_golden_step(n: u32) -> u32 {
    if n <= 2 {
        return 1;
    }
    let target = ((f64::from(n) * 0.618_033_988_749_894_9).round() as u32).clamp(1, n - 1);
    if gcd_u32(target, n) == 1 {
        return target;
    }
    for delta in 1..n {
        if let Some(hi) = target.checked_add(delta) {
            if hi < n && gcd_u32(hi, n) == 1 {
                return hi;
            }
        }
        if let Some(lo) = target.checked_sub(delta) {
            if lo >= 1 && gcd_u32(lo, n) == 1 {
                return lo;
            }
        }
    }
    1
}

fn gcd_u32(mut a: u32, mut b: u32) -> u32 {
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a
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

    #[test]
    fn coprime_golden_step_is_duplicate_free_and_prefix_stable_across_full_range() {
        fn mul_mod_u32(a_in: u32, b_in: u32, m: u32) -> u32 {
            if m <= 1 {
                return 0;
            }
            let add_mod = |x: u32, y: u32| -> u32 {
                let rem = m - x;
                if y >= rem {
                    y - rem
                } else {
                    x + y
                }
            };
            let mut a = a_in % m;
            let mut b = b_in % m;
            let mut res = 0u32;
            while a > 0 {
                if (a & 1) != 0 {
                    res = add_mod(res, b);
                }
                b = add_mod(b, b);
                a >>= 1;
            }
            res
        }

        for avail in [1u32, 2, 3, 7, 24, 30, 100, 1024, 4096] {
            let step = coprime_golden_step(avail);
            assert!(step >= 1 && (avail <= 2 || step < avail));
            assert_eq!(
                gcd_u32(step, avail),
                1,
                "step={step} not coprime to {avail}"
            );

            let mut seen = vec![false; avail as usize];
            let mut full = Vec::with_capacity(avail as usize);
            for i in 0..avail {
                let idx = mul_mod_u32(i, step, avail);
                assert!(
                    !seen[idx as usize],
                    "duplicate index {idx} at i={i} for avail={avail}"
                );
                seen[idx as usize] = true;
                full.push(idx);
            }
            assert!(
                seen.iter().all(|&s| s),
                "bijection missed an index for avail={avail}"
            );
            // Prefix stability: every prefix 0..k uses the exact same ordering as 0..avail.
            for k in [1, avail / 2, (avail * 4 / 5).max(1), avail] {
                let prefix: Vec<u32> = (0..k).map(|i| mul_mod_u32(i, step, avail)).collect();
                assert_eq!(&prefix[..], &full[..k as usize]);
            }
        }
        // Large u32 overflow check (must match u64 reference).
        let big_m = 200_000_003u32;
        let big_step = coprime_golden_step(big_m);
        for i in [0u32, 1, 99_999, 199_999_999] {
            let got = mul_mod_u32(i, big_step, big_m);
            let want = ((u64::from(i) * u64::from(big_step)) % u64::from(big_m)) as u32;
            assert_eq!(got, want);
        }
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
        let atlas = crate::material_atlas::MaterialAtlas::new(&gpu);
        let shadow = Shadow::new(&gpu, &atlas);
        let csm = ForestShadow::new(&gpu, &shadow, &atlas);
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
