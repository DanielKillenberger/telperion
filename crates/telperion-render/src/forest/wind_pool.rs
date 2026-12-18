//! Shared GPU hierarchical wind limb pose pool (`ForestWindPool`) for
//! close-up detailed forest trees, evaluated directly inside `forest_wood.wgsl`,
//! `forest_foliage.wgsl`, and `forest_shadow.wgsl` via `wind.wgsl`.

use crate::{
    buffer::{Owned, Region},
    device::{Gpu, RenderError, Result},
    wind::{Limb, LimbPose, TwigPose},
};

const LIMB_BYTES: u64 = size_of::<Limb>() as u64;

use crate::wind::WindSolver;
use telperion_core::motion::MotionLimb;

/// The full and streamed curves can omit different runs. Match their
/// resting collars and directions once, inheriting the nearest matched
/// ancestor in each tree's own parent-first ordering.
#[derive(Default)]
pub(super) struct JointMap {
    to_mid: Vec<u32>,
    to_hero: Vec<u32>,
}

impl JointMap {
    pub fn new(compact: &[MotionLimb], wind: &WindSolver) -> Self {
        let mut pivots = std::collections::HashMap::new();
        for (i, joint) in compact.iter().enumerate() {
            pivots
                .entry(joint.pivot.map(f32::to_bits))
                .or_insert_with(Vec::new)
                .push(i);
        }
        let mut to_mid = vec![0; wind.poses().len()];
        let mut to_hero = vec![u32::MAX; compact.len()];
        for i in 0..wind.limb_count() {
            let info = wind.limb_info(i as u32).unwrap();
            let candidates = pivots.get(&info.pivot.map(f32::to_bits));
            let score = |&&j: &&usize| {
                (0..3)
                    .map(|k| {
                        let tip = info.pivot[k] + info.dir[k] * info.length;
                        (tip - compact[j].tip[k]).powi(2)
                    })
                    .sum::<f32>()
            };
            if let Some(&j) =
                candidates.and_then(|ids| ids.iter().min_by(|a, b| score(a).total_cmp(&score(b))))
            {
                to_mid[i] = j as u32;
                to_hero[j] = i as u32;
            } else if info.parent != u32::MAX {
                to_mid[i] = to_mid[info.parent as usize];
            }
        }
        for (i, joint) in compact.iter().enumerate() {
            if to_hero[i] == u32::MAX {
                to_hero[i] = to_hero.get(joint.parent as usize).copied().unwrap_or(0);
            }
        }
        Self { to_mid, to_hero }
    }
}

/// Compact motion persists through prewarming and capacity overflow.
pub(super) fn mid_weight(px: f64, horizon: f64, mid: f64) -> f32 {
    let x = ((px - horizon) / (mid - horizon).max(1.)).clamp(0., 1.) as f32;
    x * x * (3. - 2. * x)
}

pub(super) struct HeroWind<'a> {
    pub id: usize,
    pub poses: &'a [LimbPose],
    pub twigs: &'a [TwigPose],
    pub compact: &'a [MotionLimb],
    pub map: &'a JointMap,
    pub weight: f32,
    pub base_curve: bool,
}

/// One GPU buffer for animated Hero poses and static Mid joints.
pub(crate) struct ForestWindPool {
    cpu_limbs: Vec<Limb>,
    limbs: Owned,
    organ_group: wgpu::BindGroup,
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
        Self {
            cpu_limbs: vec![Limb::IDENTITY],
            organ_group: organ_group(gpu, &limbs),
            limbs,
            generation: 1,
            hard_limit,
        }
    }

    /// Packs every active `(tree_id, poses, twigs)` entry contiguously into the
    /// shared GPU limb buffer and returns `(tree_id, limb_base, limb_count)` offsets.
    pub(crate) fn sync_poses<'a>(
        &mut self,
        gpu: &Gpu,
        entries: &[HeroWind<'_>],
        mid: impl Iterator<Item = (usize, &'a [telperion_core::motion::MotionLimb])>,
    ) -> Result<Vec<(usize, u32, u32)>> {
        self.cpu_limbs.clear();
        let mut ranges = Vec::with_capacity(entries.len());
        for &HeroWind {
            id: tree_id,
            poses,
            twigs,
            compact,
            map,
            weight,
            base_curve,
        } in entries
        {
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
            let next_bytes = (self.cpu_limbs.len() as u64 + (poses.len() + compact.len()) as u64)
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
            let page = if base_curve { -1. } else { 1. };
            for (row, &owner) in self.cpu_limbs[base as usize..].iter_mut().zip(&map.to_mid) {
                row.set_mid(owner, page * compact.len() as f32);
            }
            self.cpu_limbs
                .extend(compact.iter().zip(&map.to_hero).map(|(j, &owner)| {
                    let mut row = Limb::joint(j, compact.len());
                    row.set_caster_owner(owner);
                    row
                }));
            let joints = &mut self.cpu_limbs[base as usize + poses.len()..];
            Limb::set_mid_weight(joints, weight);
            ranges.push((tree_id, base, count));
        }
        for (id, joints) in mid {
            let base = self.cpu_limbs.len();
            let bytes = (base + joints.len()) as u64 * LIMB_BYTES;
            if bytes > self.hard_limit {
                return Err(RenderError::Oversize {
                    buffer: "forest wind limbs",
                    bytes,
                    limit: self.hard_limit,
                });
            }
            self.cpu_limbs
                .extend(joints.iter().map(|j| Limb::joint(j, joints.len())));
            ranges.push((id, base as u32, joints.len() as u32));
        }
        if self.cpu_limbs.is_empty() {
            return Ok(ranges);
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
            self.organ_group = organ_group(gpu, &self.limbs);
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

    pub fn organ_group(&self) -> &wgpu::BindGroup {
        &self.organ_group
    }

    pub(crate) fn limbs_buffer(&self) -> &wgpu::Buffer {
        &self.limbs
    }

    pub(crate) fn generation(&self) -> u64 {
        self.generation
    }

    pub(crate) fn bytes(&self) -> u64 {
        self.limbs.size()
    }
}

fn organ_group(gpu: &Gpu, limbs: &Owned) -> wgpu::BindGroup {
    crate::wind::make_group(gpu, &crate::wind::WindGpu::make_layout(gpu), limbs)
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
    fn landscape_mid_joints_persist_above_prewarm_and_hero_capacity() {
        for (px, expected) in [(40., 0.), (95., 0.5), (150., 1.), (220., 1.), (900., 1.)] {
            assert_eq!(mid_weight(px, 40., 150.), expected);
        }
    }

    #[test]
    fn wind_pool_packs_poses_contiguously_and_refuses_oversize() {
        let Ok(gpu) = pollster::block_on(Gpu::request(None)) else {
            return;
        };
        let mut pool = ForestWindPool::new(&gpu);
        let p0 = [LimbPose::IDENTITY; 3];
        let p1 = [LimbPose::IDENTITY; 5];
        let twigs = [TwigPose::default(); 5];
        let entries = [
            HeroWind {
                id: 4,
                poses: &p0,
                twigs: &twigs[..3],
                compact: &[],
                map: &JointMap::default(),
                weight: 0.,
                base_curve: false,
            },
            HeroWind {
                id: 9,
                poses: &p1,
                twigs: &twigs,
                compact: &[],
                map: &JointMap::default(),
                weight: 0.,
                base_curve: false,
            },
        ];
        let ranges = pool.sync_poses(&gpu, &entries, std::iter::empty()).unwrap();
        assert_eq!(ranges, vec![(4, 0, 3), (9, 3, 5)]);
        assert!(pool.bytes() >= 8 * LIMB_BYTES);

        pool.hard_limit = 4 * LIMB_BYTES;
        let err = pool
            .sync_poses(&gpu, &entries, std::iter::empty())
            .unwrap_err();
        assert!(matches!(
            err,
            RenderError::Oversize {
                buffer: "forest wind limbs",
                ..
            }
        ));
    }
}
