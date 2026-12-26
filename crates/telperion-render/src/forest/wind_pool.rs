//! Shared GPU hierarchical wind limb pose pool (`ForestWindPool`) for
//! close-up detailed forest trees, evaluated directly inside `forest_wood.wgsl`,
//! `forest_foliage.wgsl`, and `forest_shadow.wgsl` via `wind.wgsl`.

use crate::{
    buffer::{self, Held, Owned, Region},
    device::{Gpu, RenderError, Result},
    forest::{arena::enlarged, gpu_table::ForestGpuTable},
    wind::{grid::Grid, Limb, LimbPose, TwigPose},
};

pub(super) const LIMB_BYTES: u64 = size_of::<Limb>() as u64;
/// Copied out of when a larger one takes its place.
const LIMBS_USAGE: wgpu::BufferUsages = wgpu::BufferUsages::STORAGE
    .union(wgpu::BufferUsages::COPY_DST)
    .union(wgpu::BufferUsages::COPY_SRC);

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

/// One GPU buffer for static Mid joints (persistent prefix) and animated Hero
/// poses (appended dynamic tail). Keeping static Mid joints resident avoids
/// rebuilding and uploading tens of megabytes of unchanging joints every frame.
pub(crate) struct ForestWindPool {
    /// Static Mid joints on the card, which the page keeps no copy of.
    static_len: usize,
    mid_slots: Vec<Option<(u32, u32)>>,
    dynamic_limbs: Vec<Limb>,
    uploaded_dynamic: Vec<u8>,
    uploaded_dynamic_offset: u64,
    mid_jobs: Vec<[u32; 4]>,
    uploaded_jobs: Vec<u8>,
    jobs_buf: Option<Held>,
    jobs_gen: u64,
    mid_pipeline: wgpu::ComputePipeline,
    mid_group: Option<((u64, u64, u64), wgpu::BindGroup)>,
    limbs: Owned,
    /// What the organ pass reads for rides: here every limb names itself.
    rides: Owned,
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
        let rides = create_rides_buffer(gpu);
        let module =
            crate::shaders::module(gpu, "forest mid wind", crate::shaders::forest_mid_wind());
        let mid_pipeline = gpu
            .device
            .create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                label: Some("forest mid wind"),
                layout: None,
                module: &module,
                entry_point: Some("eval_mid_joints"),
                compilation_options: Default::default(),
                cache: None,
            });
        Self {
            static_len: 0,
            mid_slots: Vec::new(),
            dynamic_limbs: Vec::new(),
            uploaded_dynamic: Vec::new(),
            uploaded_dynamic_offset: u64::MAX,
            mid_jobs: Vec::new(),
            uploaded_jobs: Vec::new(),
            jobs_buf: None,
            jobs_gen: 0,
            mid_pipeline,
            mid_group: None,
            organ_group: organ_group(gpu, &limbs, &rides),
            limbs,
            rides,
            generation: 1,
            hard_limit,
        }
    }

    /// Drops every tree's joints.
    fn invalidate_mid(&mut self) {
        self.static_len = 0;
        self.mid_slots.clear();
        self.uploaded_dynamic.clear();
        self.uploaded_dynamic_offset = u64::MAX;
        self.mid_jobs.clear();
        self.uploaded_jobs.clear();
    }

    /// Drops tree `id`'s joints, which its next state replaces.
    pub(crate) fn forget_mid(&mut self, id: usize) {
        if let Some(slot) = self.mid_slots.get_mut(id) {
            *slot = None;
        }
    }

    /// Where tree `id`'s `count` joints stand on the card, if they do.
    fn resident(&self, id: usize, count: usize) -> Option<u32> {
        let (base, held) = self.mid_slots.get(id).copied().flatten()?;
        (held as usize == count).then_some(base)
    }

    fn seat_mid(&mut self, id: usize, slot: (u32, u32)) {
        if self.mid_slots.len() <= id {
            self.mid_slots.resize(id + 1, None);
        }
        self.mid_slots[id] = Some(slot);
    }

    /// Moves the joints of the trees `mid` names together and forgets all
    /// others: the bytes to copy into the buffer that comes next.
    fn close_up(&mut self, mid: &[(usize, f32, &[MotionLimb])]) -> Vec<(u64, u64, u64)> {
        let staying: Vec<_> = mid
            .iter()
            .filter_map(|(id, _, joints)| {
                let from = self.resident(*id, joints.len())?;
                Some((*id, from, joints.len() as u32))
            })
            .collect();
        self.mid_slots.clear();
        self.static_len = 0;
        let mut runs = Vec::with_capacity(staying.len());
        for (id, from, count) in staying {
            let to = self.static_len as u32;
            self.seat_mid(id, (to, count));
            self.static_len += count as usize;
            runs.push([from, to, count].map(|n| u64::from(n) * LIMB_BYTES).into());
        }
        runs
    }

    /// Packs every active `(tree_id, poses, twigs)` entry and ensures every
    /// active static Mid tree is resident in the shared GPU limb buffer,
    /// returning `(tree_id, limb_base, limb_count)` offsets.
    pub(crate) fn sync_poses<'a>(
        &mut self,
        gpu: &Gpu,
        entries: &[HeroWind<'_>],
        mid: impl Iterator<Item = (usize, f32, &'a [MotionLimb])>,
    ) -> Result<Vec<(usize, u32, u32)>> {
        let mid: Vec<(usize, f32, &'a [MotionLimb])> = mid.collect();
        let active: usize = mid.iter().map(|(_, _, joints)| joints.len()).sum();
        let missing: usize = mid
            .iter()
            .filter(|(id, _, joints)| self.resident(*id, joints.len()).is_none())
            .map(|(_, _, joints)| joints.len())
            .sum();
        let dynamic_count: usize = entries
            .iter()
            .filter(|e| !e.poses.is_empty())
            .map(|e| e.poses.len() + e.compact.len())
            .sum();

        // Culled trees' joints go before the buffer grows, so that camera pans
        // across a large valley never accumulate all trees forever.
        let appended = self.static_len.saturating_add(missing);
        let room = self.limbs.size() / LIMB_BYTES;
        let repack = appended.saturating_add(dynamic_count) as u64 > room && active < appended;
        let next_static_len = if repack { active } else { appended };
        let total_limbs = next_static_len.saturating_add(dynamic_count);
        let total_bytes = (total_limbs as u64)
            .checked_mul(LIMB_BYTES)
            .unwrap_or(u64::MAX);
        if total_limbs > u32::MAX as usize || total_bytes > self.hard_limit {
            return Err(RenderError::Oversize {
                buffer: "forest wind limbs",
                bytes: total_bytes,
                limit: self.hard_limit,
            });
        }
        let runs = if repack {
            self.close_up(&mid)
        } else {
            vec![(0, 0, self.static_len as u64 * LIMB_BYTES)]
        };
        let kept = self.static_len;

        let mut ranges = Vec::with_capacity(mid.len() + entries.len());
        let mut added: Vec<Limb> = Vec::with_capacity(missing);
        self.mid_jobs.clear();
        self.mid_jobs.push([0; 4]); // Header: [count, 0, 0, 0]
        for (id, weight, joints) in mid {
            let count = joints.len() as u32;
            let base = self.resident(id, joints.len()).unwrap_or_else(|| {
                let base = (kept + added.len()) as u32;
                added.extend(joints.iter().map(|j| Limb::joint(j, joints.len())));
                self.seat_mid(id, (base, count));
                base
            });
            ranges.push((id, base, count));
            if weight > 0.0 && count > 0 {
                self.mid_jobs
                    .push([base, count, id as u32, weight.to_bits()]);
            }
        }

        self.static_len = next_static_len;

        self.dynamic_limbs.clear();
        self.dynamic_limbs.reserve(dynamic_count);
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
            let local_base = self.dynamic_limbs.len();
            let base = (next_static_len + local_base) as u32;
            let count = poses.len() as u32;
            self.dynamic_limbs.extend(Limb::pair(poses, twigs));
            let page = if base_curve { -1. } else { 1. };
            for (row, &owner) in self.dynamic_limbs[local_base..].iter_mut().zip(&map.to_mid) {
                row.set_mid(owner, page * compact.len() as f32);
            }
            let compact_base = base + count;
            self.dynamic_limbs
                .extend(compact.iter().zip(&map.to_hero).map(|(j, &owner)| {
                    let mut row = Limb::joint(j, compact.len());
                    row.set_caster_owner(owner);
                    row
                }));
            let joints = &mut self.dynamic_limbs[local_base + poses.len()..];
            Limb::set_mid_weight(joints, weight);
            if weight > 0.0 && !compact.is_empty() {
                self.mid_jobs.push([
                    compact_base,
                    compact.len() as u32,
                    tree_id as u32,
                    weight.to_bits(),
                ]);
            }
            ranges.push((tree_id, base, count));
        }

        let job_count = (self.mid_jobs.len() - 1) as u32;
        self.mid_jobs[0][0] = job_count;
        if job_count == 0 {
            self.mid_jobs.clear();
        }

        if total_limbs == 0 {
            return Ok(ranges);
        }

        let needed = total_bytes.max(LIMB_BYTES).div_ceil(4) * 4;
        let outgrown = needed > self.limbs.size();
        let reallocated = outgrown || repack;
        if reallocated {
            let size = if outgrown {
                Region::capacity_for(needed)
                    .min(self.hard_limit)
                    .max(needed)
            } else {
                self.limbs.size()
            };
            let label = "forest wind limbs";
            self.limbs = enlarged(gpu, &self.limbs, label, LIMBS_USAGE, size, &runs);
            self.organ_group = organ_group(gpu, &self.limbs, &self.rides);
            self.generation = self.generation.wrapping_add(1);
        }

        let static_wrote = reallocated || !added.is_empty();
        if !added.is_empty() {
            #[cfg(test)]
            crate::trace::moved(size_of_val(&added[..]));
            let offset = kept as u64 * LIMB_BYTES;
            gpu.queue
                .write_buffer(&self.limbs, offset, bytemuck::cast_slice(&added));
        }

        let dyn_offset = next_static_len as u64 * LIMB_BYTES;
        let dyn_bytes: &[u8] = bytemuck::cast_slice(&self.dynamic_limbs);
        // Any static write or empty dynamic frame invalidates the cached dynamic
        // tail so a later compaction restoring the same offset cannot skip uploading.
        if static_wrote || dyn_bytes.is_empty() {
            self.uploaded_dynamic.clear();
            self.uploaded_dynamic_offset = u64::MAX;
        }
        if !dyn_bytes.is_empty()
            && (self.uploaded_dynamic_offset != dyn_offset
                || self.uploaded_dynamic.as_slice() != dyn_bytes)
        {
            gpu.queue.write_buffer(&self.limbs, dyn_offset, dyn_bytes);
            self.uploaded_dynamic.clear();
            self.uploaded_dynamic.extend_from_slice(dyn_bytes);
            self.uploaded_dynamic_offset = dyn_offset;
        }
        Ok(ranges)
    }

    /// Evaluates every active Mid joint chain once on the GPU right after
    /// `wind_grid` so all vertex passes read composed `(base_world, base_quat)` in O(1).
    pub(crate) fn dispatch_mid_wind(
        &mut self,
        gpu: &Gpu,
        encoder: &mut wgpu::CommandEncoder,
        gpu_table: &ForestGpuTable,
        grid: &Grid,
        wind_running: bool,
    ) -> Result<()> {
        if !wind_running || self.mid_jobs.len() <= 1 {
            return Ok(());
        }
        let Some(trees_buf) = gpu_table.trees_buffer() else {
            return Ok(());
        };
        let jobs_bytes: &[u8] = bytemuck::cast_slice(&self.mid_jobs);
        let prev_cap = self.jobs_buf.as_ref().map(|h| h.region().capacity());
        if self.jobs_buf.is_none() || self.uploaded_jobs.as_slice() != jobs_bytes {
            buffer::write_clamped(
                gpu,
                &mut self.jobs_buf,
                "forest mid wind jobs",
                wgpu::BufferUsages::STORAGE,
                jobs_bytes,
                self.hard_limit,
            )?;
            self.uploaded_jobs.clear();
            self.uploaded_jobs.extend_from_slice(jobs_bytes);
            if self.jobs_buf.as_ref().map(|h| h.region().capacity()) != prev_cap {
                self.jobs_gen = self.jobs_gen.wrapping_add(1);
            }
        }
        let Some(jobs_buf) = self.jobs_buf.as_ref().map(Held::buffer) else {
            return Ok(());
        };
        let key = (gpu_table.generations().0, self.jobs_gen, self.generation);
        if self.mid_group.as_ref().is_none_or(|(k, _)| *k != key) {
            let [domain, field, sampler] = grid.bindings.entries();
            let group = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("forest mid wind"),
                layout: &self.mid_pipeline.get_bind_group_layout(0),
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: trees_buf.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: jobs_buf.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: self.limbs.as_entire_binding(),
                    },
                    domain,
                    field,
                    sampler,
                ],
            });
            self.mid_group = Some((key, group));
        }
        let job_count = self.mid_jobs[0][0];
        let groups = job_count.div_ceil(64);
        let Some((_, group)) = self.mid_group.as_ref() else {
            return Ok(());
        };
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("forest mid wind"),
            timestamp_writes: None,
        });
        pass.set_pipeline(&self.mid_pipeline);
        pass.set_bind_group(0, group, &[]);
        pass.dispatch_workgroups(groups, 1, 1);
        Ok(())
    }

    pub(crate) fn clear(&mut self, gpu: &Gpu) {
        self.invalidate_mid();
        self.mid_group = None;
        self.dynamic_limbs.clear();
        self.dynamic_limbs.push(Limb::IDENTITY);
        let bytes: &[u8] = bytemuck::cast_slice(&self.dynamic_limbs);
        if bytes.len() as u64 <= self.limbs.size() {
            gpu.queue.write_buffer(&self.limbs, 0, bytes);
        }
        self.dynamic_limbs.clear();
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
            + self.rides.size()
            + self.jobs_buf.as_ref().map_or(0, |h| h.buffer().size())
    }
}

fn organ_group(gpu: &Gpu, limbs: &Owned, rides: &Owned) -> wgpu::BindGroup {
    let layout = crate::wind::WindGpu::make_layout(gpu);
    crate::wind::make_group(gpu, &layout, limbs, rides)
}

fn create_rides_buffer(gpu: &Gpu) -> Owned {
    let rides = crate::wind::RIDES_ITSELF;
    let bytes: &[u8] = bytemuck::cast_slice(&rides);
    let buf = Owned::create(
        gpu,
        &wgpu::BufferDescriptor {
            label: Some("forest wind rides"),
            size: bytes.len() as u64,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        },
    );
    gpu.queue.write_buffer(&buf, 0, bytes);
    buf
}

fn create_limbs_buffer(gpu: &Gpu, initial: &[Limb]) -> Owned {
    let bytes: &[u8] = bytemuck::cast_slice(initial);
    let size = (bytes.len() as u64).max(LIMB_BYTES).div_ceil(4) * 4;
    let buf = Owned::create(
        gpu,
        &wgpu::BufferDescriptor {
            label: Some("forest wind limbs"),
            size,
            usage: LIMBS_USAGE,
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

    #[test]
    fn static_mid_limbs_stay_resident_at_stable_offsets_across_frames() {
        let Ok(gpu) = pollster::block_on(Gpu::request(None)) else {
            return;
        };
        let mut pool = ForestWindPool::new(&gpu);
        let joint = telperion_core::motion::MotionLimb {
            pivot: [0.0, 0.0, 0.0],
            tip: [0.0, 2.0, 0.0],
            parent: u32::MAX,
            run: 0,
            radius: 0.2,
            compliance: 0.1,
            frequency: 1.0,
            phase: 0.0,
        };
        let mid_a = [joint; 4];
        let mid_b = [joint; 3];
        let p0 = [LimbPose::IDENTITY; 2];
        let twigs = [TwigPose::default(); 2];
        let hero = [HeroWind {
            id: 0,
            poses: &p0,
            twigs: &twigs,
            compact: &[],
            map: &JointMap::default(),
            weight: 0.0,
            base_curve: false,
        }];
        let r1 = pool
            .sync_poses(
                &gpu,
                &hero,
                [(10, 0.5, mid_a.as_slice()), (11, 0.5, mid_b.as_slice())].into_iter(),
            )
            .unwrap();
        assert_eq!(r1, vec![(10, 0, 4), (11, 4, 3), (0, 7, 2)]);
        // Subsequent frame with only tree 11 visible keeps tree 11 at its exact
        // resident offset and places Hero poses right after the static prefix.
        let r2 = pool
            .sync_poses(&gpu, &hero, [(11, 0.5, mid_b.as_slice())].into_iter())
            .unwrap();
        assert_eq!(r2, vec![(11, 4, 3), (0, 7, 2)]);
        // Adding a new tree when inactive slots would force buffer growth compacts
        // away the inactive tree instead of growing the GPU buffer unboundedly.
        let size_before = pool.bytes();
        let mid_c = [joint; 5];
        let r_compact = pool
            .sync_poses(&gpu, &hero, [(12, 0.5, mid_c.as_slice())].into_iter())
            .unwrap();
        assert_eq!(r_compact, vec![(12, 0, 5), (0, 5, 2)]);
        assert_eq!(pool.bytes(), size_before);
        // Invalidate resets static slots cleanly.
        pool.invalidate_mid();
        let r3 = pool
            .sync_poses(&gpu, &hero, [(11, 0.5, mid_b.as_slice())].into_iter())
            .unwrap();
        assert_eq!(r3, vec![(11, 0, 3), (0, 3, 2)]);
    }

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn closing_up_moves_the_joints_that_stay_on_the_card() {
        let Ok(gpu) = pollster::block_on(Gpu::request(None)) else {
            return;
        };
        let mut pool = ForestWindPool::new(&gpu);
        let tree = |id: usize, count: usize| -> Vec<MotionLimb> {
            let joint = |i| MotionLimb {
                pivot: [id as f32, i as f32, 0.0],
                tip: [id as f32, i as f32 + 1.0, 0.0],
                parent: u32::MAX,
                run: 0,
                radius: 0.2,
                compliance: 0.1,
                frequency: 1.0,
                phase: 0.0,
            };
            (0..count).map(joint).collect()
        };
        let trees = [tree(0, 40), tree(1, 30), tree(2, 50)];
        let of = |ids: &'static [usize]| ids.iter().map(|&i| (i, 0.5, &trees[i][..]));
        pool.sync_poses(&gpu, &[], of(&[0, 1, 2])).unwrap();
        let room = (pool.bytes() / LIMB_BYTES) as usize;
        let next = tree(4, room - 80 + 1);

        crate::trace::take_moved();
        let mid = of(&[1, 2]).chain([(4, 0.5, &next[..])]);
        let ranges = pool.sync_poses(&gpu, &[], mid).unwrap();
        let count = next.len() as u32;
        assert_eq!(ranges, [(1, 0, 30), (2, 30, 50), (4, 80, count)]);
        assert_eq!(crate::trace::take_moved(), u64::from(count) * LIMB_BYTES);

        let bytes = u64::from(80 + count) * LIMB_BYTES;
        let read = buffer::read_first(&gpu, pool.limbs_buffer(), bytes).unwrap();
        let rows = |joints: &[MotionLimb]| -> Vec<Limb> {
            joints
                .iter()
                .map(|j| Limb::joint(j, joints.len()))
                .collect()
        };
        let whole = [&trees[1][..], &trees[2], &next].map(rows).concat();
        assert!(read == bytemuck::cast_slice::<_, u8>(&whole));
    }

    #[test]
    fn dynamic_tail_reuploads_after_static_overwrite_and_compaction() {
        let Ok(gpu) = pollster::block_on(Gpu::request(None)) else {
            return;
        };
        let mut pool = ForestWindPool::new(&gpu);
        let joint = telperion_core::motion::MotionLimb {
            pivot: [0.0, 1.5, 0.0],
            tip: [0.0, 3.5, 0.0],
            parent: u32::MAX,
            run: 0,
            radius: 0.2,
            compliance: 0.1,
            frequency: 1.0,
            phase: 0.0,
        };
        let mid_a = [joint; 4];
        let mid_b = [joint; 3];
        let mid_c = [joint; 4];
        let mut hero_pose = LimbPose::IDENTITY;
        hero_pose.base_world = [1.25, 2.5, -3.75, 0.5];
        let poses = [hero_pose; 2];
        let twigs = [TwigPose::default(); 2];
        let hero = [HeroWind {
            id: 0,
            poses: &poses,
            twigs: &twigs,
            compact: &[],
            map: &JointMap::default(),
            weight: 0.0,
            base_curve: false,
        }];

        // Frame 1: static [0..4) + Hero dynamic [4..6).
        let r1 = pool
            .sync_poses(&gpu, &hero, [(10, 0.5, mid_a.as_slice())].into_iter())
            .unwrap();
        assert_eq!(r1, vec![(10, 0, 4), (0, 4, 2)]);
        let cap_before = pool.bytes();

        // Frame 2: Hero disappears, new Mid tree 11 appends into [4..7), overwriting [4..6).
        let r2 = pool
            .sync_poses(
                &gpu,
                &[],
                [(10, 0.5, mid_a.as_slice()), (11, 0.5, mid_b.as_slice())].into_iter(),
            )
            .unwrap();
        assert_eq!(r2, vec![(10, 0, 4), (11, 4, 3)]);
        assert_eq!(pool.bytes(), cap_before);

        // Frame 3: Compaction drops trees 10 & 11, placing tree 12 in [0..4) and
        // identical Hero bytes back at [4..6) — must NOT skip re-uploading Hero!
        let r3 = pool
            .sync_poses(&gpu, &hero, [(12, 0.5, mid_c.as_slice())].into_iter())
            .unwrap();
        assert_eq!(r3, vec![(12, 0, 4), (0, 4, 2)]);

        // Read back GPU slots [4..6) and confirm Hero pose bytes (not static joints).
        let staging = gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("wind_pool readback"),
            size: 6 * LIMB_BYTES,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut encoder = gpu.encoder(&Default::default());
        encoder.copy_buffer_to_buffer(pool.limbs_buffer(), 0, &staging, 0, 6 * LIMB_BYTES);
        gpu.submit([encoder.finish()]);
        let slice = staging.slice(..);
        let (tx, rx) = std::sync::mpsc::channel();
        slice.map_async(wgpu::MapMode::Read, move |r| {
            let _ = tx.send(r);
        });
        let _ = gpu.device.poll(wgpu::PollType::wait_indefinitely());
        rx.recv().unwrap().unwrap();
        let raw = slice.get_mapped_range().expect("mapped readback buffer");
        let gpu_limbs: &[Limb] = bytemuck::cast_slice(&raw);
        let expected_hero: Vec<Limb> = Limb::pair(&poses, &twigs).collect();
        assert_eq!(
            bytemuck::bytes_of(&gpu_limbs[4]),
            bytemuck::bytes_of(&expected_hero[0]),
            "Hero slot [4] must be re-uploaded after static overwrite + compaction"
        );
        assert_eq!(
            bytemuck::bytes_of(&gpu_limbs[5]),
            bytemuck::bytes_of(&expected_hero[1]),
            "Hero slot [5] must be re-uploaded after static overwrite + compaction"
        );
    }
}
