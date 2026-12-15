//! Shared GPU hierarchical wind limb pose pool (`ForestWindPool`) for
//! close-up detailed forest trees, evaluated directly inside `forest_wood.wgsl`,
//! `forest_foliage.wgsl`, and `forest_shadow.wgsl` via `wind.wgsl`.

use crate::{
    buffer::{Owned, Region},
    device::{Gpu, RenderError, Result},
    wind::{Limb, LimbPose, TwigPose},
};

const LIMB_BYTES: u64 = size_of::<Limb>() as u64;

/// Contiguous GPU storage buffer of active detail-tree `LimbPose` arrays plus
/// a 4-byte zero `dummy_leaf_limbs` buffer for base `FoliagePage` bindings.
pub(crate) struct ForestWindPool {
    cpu_limbs: Vec<Limb>,
    limbs: Owned,
    dummy_leaf_limbs: Owned,
    generation: u64,
    hard_limit: u64,
}

impl ForestWindPool {
    pub(crate) fn new(gpu: &Gpu) -> Self {
        let hard_limit = gpu
            .device
            .limits()
            .max_buffer_size
            .min(gpu.device.limits().max_storage_buffer_binding_size)
            & !3;
        let limbs = create_limbs_buffer(gpu, &[Limb::IDENTITY]);
        let dummy_leaf_limbs = Owned::create(
            gpu,
            &wgpu::BufferDescriptor {
                label: Some("forest dummy leaf limbs"),
                size: 16,
                usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            },
        );
        gpu.queue
            .write_buffer(&dummy_leaf_limbs, 0, bytemuck::cast_slice(&[0u32; 4]));
        Self {
            cpu_limbs: vec![Limb::IDENTITY],
            limbs,
            dummy_leaf_limbs,
            generation: 1,
            hard_limit,
        }
    }

    /// Packs every active `(tree_id, poses, twigs)` entry contiguously into the
    /// shared GPU limb buffer and returns `(tree_id, limb_base, limb_count)` offsets.
    pub(crate) fn sync_poses(
        &mut self,
        gpu: &Gpu,
        entries: &[(usize, &[LimbPose], &[TwigPose])],
    ) -> Result<Vec<(usize, u32, u32)>> {
        self.cpu_limbs.clear();
        let mut ranges = Vec::with_capacity(entries.len());
        for &(tree_id, poses, twigs) in entries {
            if poses.is_empty() {
                continue;
            }
            let base = u32::try_from(self.cpu_limbs.len()).map_err(|_| RenderError::Oversize {
                buffer: "forest wind limbs",
                bytes: (self.cpu_limbs.len() as u64).saturating_mul(LIMB_BYTES),
                limit: self.hard_limit,
            })?;
            let count = u32::try_from(poses.len()).map_err(|_| RenderError::Oversize {
                buffer: "forest wind limbs",
                bytes: (poses.len() as u64).saturating_mul(LIMB_BYTES),
                limit: self.hard_limit,
            })?;
            let next_bytes = (self.cpu_limbs.len() as u64 + poses.len() as u64)
                .checked_mul(LIMB_BYTES)
                .unwrap_or(u64::MAX);
            if next_bytes > self.hard_limit {
                return Err(RenderError::Oversize {
                    buffer: "forest wind limbs",
                    bytes: next_bytes,
                    limit: self.hard_limit,
                });
            }
            self.cpu_limbs.extend(Limb::pair(poses, twigs));
            ranges.push((tree_id, base, count));
        }
        if self.cpu_limbs.is_empty() {
            self.cpu_limbs.push(Limb::IDENTITY);
        }
        let bytes: &[u8] = bytemuck::cast_slice(&self.cpu_limbs);
        let needed = (bytes.len() as u64).max(LIMB_BYTES).div_ceil(4) * 4;
        if needed > self.limbs.size() {
            let alloc = Region::capacity_for(needed)
                .min(self.hard_limit)
                .max(needed);
            self.limbs = Owned::create(
                gpu,
                &wgpu::BufferDescriptor {
                    label: Some("forest wind limbs"),
                    size: alloc,
                    usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                },
            );
            self.generation = self.generation.wrapping_add(1);
        }
        gpu.queue.write_buffer(&self.limbs, 0, bytes);
        Ok(ranges)
    }

    pub(crate) fn clear(&mut self, gpu: &Gpu) {
        self.cpu_limbs.clear();
        self.cpu_limbs.push(Limb::IDENTITY);
        let bytes: &[u8] = bytemuck::cast_slice(&self.cpu_limbs);
        if bytes.len() as u64 <= self.limbs.size() {
            gpu.queue.write_buffer(&self.limbs, 0, bytes);
        }
    }

    pub(crate) fn limbs_buffer(&self) -> &wgpu::Buffer {
        &self.limbs
    }

    pub(crate) fn dummy_leaf_limbs(&self) -> &wgpu::Buffer {
        &self.dummy_leaf_limbs
    }

    pub(crate) fn generation(&self) -> u64 {
        self.generation
    }

    pub(crate) fn bytes(&self) -> u64 {
        self.limbs.size() + self.dummy_leaf_limbs.size()
    }
}

fn create_limbs_buffer(gpu: &Gpu, initial: &[Limb]) -> Owned {
    let bytes: &[u8] = bytemuck::cast_slice(initial);
    let size = (bytes.len() as u64).max(LIMB_BYTES).div_ceil(4) * 4;
    let buf = Owned::create(
        gpu,
        &wgpu::BufferDescriptor {
            label: Some("forest wind limbs"),
            size,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        },
    );
    gpu.queue.write_buffer(&buf, 0, bytes);
    buf
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wind_pool_packs_poses_contiguously_and_refuses_oversize() {
        let Ok(gpu) = pollster::block_on(Gpu::request(None)) else {
            return;
        };
        let mut pool = ForestWindPool::new(&gpu);
        let p0 = [LimbPose::IDENTITY; 3];
        let p1 = [LimbPose::IDENTITY; 5];
        let twigs = [TwigPose::default(); 5];
        let entries = [(4, &p0[..], &twigs[..3]), (9, &p1[..], &twigs[..])];
        let ranges = pool.sync_poses(&gpu, &entries).unwrap();
        assert_eq!(ranges, vec![(4, 0, 3), (9, 3, 5)]);
        assert!(pool.bytes() >= 8 * LIMB_BYTES);

        pool.hard_limit = 4 * LIMB_BYTES;
        let err = pool.sync_poses(&gpu, &entries).unwrap_err();
        assert!(matches!(
            err,
            RenderError::Oversize {
                buffer: "forest wind limbs",
                ..
            }
        ));
    }
}
