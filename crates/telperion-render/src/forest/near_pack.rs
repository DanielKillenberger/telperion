//! Near-cascade (Cascade 0) shadow cache planning and batched pack buffers for
//! `ForestRenderer`. Packs only trees intersecting the texel-snapped near
//! frustum at `wood_far` and `stride = 1` resident foliage.
use std::collections::BTreeMap;

use telperion_core::surface::Bounds;

use crate::{
    buffer::Owned,
    device::{Gpu, Result},
    forest::{
        arena::{FoliageArena, WoodArena, DETAIL_PAGE_FLAG},
        batch::{
            coprime_golden_step, ForestBatch, ForestLightUniform, PackFoliageJob, PackWoodJob,
            WoodPackBuffer,
        },
        csm::{bounds_overlap, intersects_near_frustum, NEAR_HALF_EXTENT_M},
        hero_pool::HeroPool,
        pack_cache::FoliageBatchSlot,
        tree::{active_foliage_count_for, ForestTree},
        TierPolicy,
    },
    scene::SceneRow,
    shadow::Light,
};

const TARGET_NEAR_SHADOW_INSTANCES: u32 = 240_000;

#[derive(Debug, Clone, Copy, PartialEq)]
struct NearShadowKey {
    revision: u64,
    wind_revision: u64,
    light: Light,
    policy: TierPolicy,
    caster_hash: u64,
    wind: Option<[u32; 4]>,
}

#[derive(Clone, PartialEq, Eq)]
struct NearPackKey {
    revision: u64,
    caster_hash: u64,
}

/// Cache state and pack buffers dedicated to Cascade 0 (near shadow map).
pub(super) struct NearShadowState {
    key: Option<NearShadowKey>,
    reused: bool,
    pub(super) wood_packs: Vec<WoodPackBuffer>,
    pub(super) foliage_packs: BTreeMap<(u32, u32), FoliageBatchSlot>,
    pub(super) bucket_lights: Vec<(Owned, wgpu::BindGroup)>,
    pub(super) detail_bucket_lights: Vec<(Owned, wgpu::BindGroup)>,
    pub(super) batch_light_uniform: Owned,
    pub(super) batch_light_group: wgpu::BindGroup,
    pack_key: Option<NearPackKey>,
    pub(super) dirty: bool,
    pub(super) near_heroes: Vec<usize>,
}

impl NearShadowState {
    pub(super) fn new(gpu: &Gpu, batch: &ForestBatch) -> Self {
        let (batch_light_uniform, batch_light_group) =
            batch.create_shadow_light_buffer(gpu, "forest near shadow wood light");
        Self {
            key: None,
            reused: true,
            wood_packs: Vec::new(),
            foliage_packs: BTreeMap::new(),
            bucket_lights: Vec::new(),
            detail_bucket_lights: Vec::new(),
            batch_light_uniform,
            batch_light_group,
            pack_key: None,
            dirty: false,
            near_heroes: Vec::new(),
        }
    }

    pub(super) fn clear(&mut self) {
        self.key = None;
        self.reused = true;
        self.wood_packs.clear();
        self.foliage_packs.clear();
        self.bucket_lights.clear();
        self.detail_bucket_lights.clear();
        self.pack_key = None;
        self.dirty = false;
        self.near_heroes.clear();
    }

    pub(super) fn invalidate(&mut self) {
        self.key = None;
        self.pack_key = None;
    }

    pub(super) fn mark_dormant(&mut self) {
        self.key = None;
        self.reused = true;
        self.dirty = false;
        self.near_heroes.clear();
    }

    pub(super) fn cached(&self) -> bool {
        self.reused
    }

    pub(super) fn wood_bytes(&self) -> u64 {
        let packs: u64 = self.wood_packs.iter().map(WoodPackBuffer::bytes).sum();
        packs + self.batch_light_uniform.size()
    }

    pub(super) fn foliage_bytes(&self) -> u64 {
        let packs: u64 = self.foliage_packs.values().map(|s| s.pack.bytes()).sum();
        let lights: u64 = self
            .bucket_lights
            .iter()
            .chain(self.detail_bucket_lights.iter())
            .map(|(b, _)| b.size())
            .sum();
        packs + lights
    }

    /// Computes a fixed, camera-invariant shadow leaf stride for the near
    /// cascade from the whole forest's base foliage density so moving the
    /// camera or promoting Heroes never snaps `near_stride` mid-flight.
    pub(super) fn compute_stride(trees: &[ForestTree], forest_bounds: Bounds) -> u32 {
        let total_base: u64 = trees
            .iter()
            .filter_map(|t| t.foliage)
            .map(|s| u64::from(s.resident_count))
            .sum();
        let dx = (forest_bounds.max.x - forest_bounds.min.x).max(1.0);
        let dz = (forest_bounds.max.z - forest_bounds.min.z).max(1.0);
        let near_area = (2.0 * NEAR_HALF_EXTENT_M).powi(2);
        let share = (near_area / (dx * dz)).clamp(0.05, 1.0);
        let est_near = ((total_base as f64) * share * 1.25).ceil() as u64;
        (est_near.min(u64::from(u32::MAX)) as u32)
            .div_ceil(TARGET_NEAR_SHADOW_INSTANCES)
            .clamp(1, 8)
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn plan(
        &mut self,
        trees: &[ForestTree],
        hero_pool: &HeroPool,
        policy: TierPolicy,
        revision: u64,
        wind_revision: u64,
        wind_time: f32,
        world_row: &SceneRow,
        near_light: Light,
        near_caster_bounds: Bounds,
        near_stride: u32,
    ) -> (bool, u64, Vec<usize>) {
        let wind = (world_row.wind_strength > 0.0).then_some([
            (world_row.wind_direction as f32).to_bits(),
            (world_row.wind_strength as f32).to_bits(),
            (world_row.wind_gust as f32).to_bits(),
            wind_time.to_bits(),
        ]);

        let mut near_heroes = Vec::new();
        let mut near_batched = Vec::new();
        for (i, tree) in trees.iter().enumerate() {
            if !bounds_overlap(tree.world_bounds, near_caster_bounds)
                || !intersects_near_frustum(tree.world_bounds, &near_light)
            {
                continue;
            }
            if hero_pool
                .get(i)
                .is_some_and(|slot| slot.wood_mid_shadow.is_some())
            {
                near_heroes.push(i);
            } else {
                near_batched.push(i);
            }
        }

        let caster_hash =
            near_caster_hash(trees, hero_pool, &near_heroes, &near_batched, near_stride);
        let key = NearShadowKey {
            revision,
            wind_revision,
            light: near_light,
            policy,
            caster_hash,
            wind,
        };
        let map = self.key.as_ref() != Some(&key);
        self.reused = !map;
        self.key = Some(key);
        self.near_heroes = near_heroes;
        (map, caster_hash, near_batched)
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn prepare_packs(
        &mut self,
        gpu: &Gpu,
        batch: &ForestBatch,
        wood_arena: &WoodArena,
        foliage_arena: &FoliageArena,
        hero_pool: &HeroPool,
        dummy_leaf_limbs: &wgpu::Buffer,
        trees: &[ForestTree],
        near_batched: &[usize],
        revision: u64,
        near_light: &Light,
        wind_strength: f32,
        near_stride: u32,
        caster_hash: u64,
    ) -> Result<()> {
        let wood_light = ForestLightUniform {
            matrix: near_light.view_projection,
            caster: [1.0, wind_strength, 16.0, 0.0],
            centre: [0.0; 4],
        };
        ForestBatch::write_shadow_light(gpu, &self.batch_light_uniform, &wood_light);

        let num_buckets = foliage_arena.buckets().len();
        while self.bucket_lights.len() < num_buckets {
            self.bucket_lights
                .push(batch.create_shadow_light_buffer(gpu, "forest near shadow bucket light"));
        }
        while self.detail_bucket_lights.len() < num_buckets {
            self.detail_bucket_lights.push(
                batch.create_shadow_light_buffer(gpu, "forest near shadow detail bucket light"),
            );
        }
        for (b, bucket) in foliage_arena.buckets().iter().enumerate() {
            let uniform = ForestLightUniform {
                matrix: near_light.view_projection,
                caster: [near_stride as f32, wind_strength, 16.0, 0.0],
                centre: bucket.caster_shape,
            };
            ForestBatch::write_shadow_light(gpu, &self.bucket_lights[b].0, &uniform);
            let detail_uniform = ForestLightUniform {
                matrix: near_light.view_projection,
                caster: [near_stride as f32, wind_strength, 16.0, 1.0],
                centre: bucket.caster_shape,
            };
            ForestBatch::write_shadow_light(gpu, &self.detail_bucket_lights[b].0, &detail_uniform);
        }

        let key = NearPackKey {
            revision: revision ^ hero_pool.detail_revision(),
            caster_hash: caster_hash ^ u64::from(near_stride),
        };
        if self.pack_key.as_ref() == Some(&key) {
            self.dirty = false;
            return Ok(());
        }

        let num_wood_pages = wood_arena.pages().len();
        while self.wood_packs.len() < num_wood_pages {
            self.wood_packs.push(WoodPackBuffer::new(gpu));
        }
        let mut wood_jobs: Vec<(Vec<PackWoodJob>, u32)> = vec![(Vec::new(), 0); num_wood_pages];
        let mut fol_jobs: BTreeMap<(u32, u32), (Vec<PackFoliageJob>, u32)> = BTreeMap::new();

        for &i in near_batched {
            let tree = &trees[i];
            if let Some(span) = tree.wood_far {
                if let Some((jobs, out_offset)) = wood_jobs.get_mut(span.page as usize) {
                    jobs.push(PackWoodJob {
                        first_index: span.first_index,
                        out_offset: *out_offset,
                        index_count: span.index_count,
                        base_vertex: span.base_vertex,
                    });
                    *out_offset = out_offset.saturating_add(span.index_count);
                }
            }
        }
        for &i in near_batched.iter().chain(self.near_heroes.iter()) {
            let tree = &trees[i];
            let active_span = if let Some((span, _)) = hero_pool.detail_foliage_span(i) {
                Some((span, span.page | DETAIL_PAGE_FLAG, true))
            } else {
                tree.foliage.map(|span| (span, span.page, false))
            };
            if let Some((span, page_key, is_detail)) = active_span {
                let base_count = if is_detail {
                    tree.foliage
                        .map_or(span.resident_count, |b| b.resident_count)
                        .min(span.resident_count)
                } else {
                    span.resident_count
                };
                let active = active_foliage_count_for(span, tree.base_shadow_prefix())
                    .0
                    .min(base_count);
                let count = active.div_ceil(near_stride).min(base_count);
                if count > 0 {
                    let entry = fol_jobs
                        .entry((span.bucket, page_key))
                        .or_insert_with(|| (Vec::new(), 0));
                    entry.0.push(PackFoliageJob {
                        placement_base: span.first_placement,
                        out_offset: entry.1,
                        count,
                        tree_id: i as u32,
                        stride: near_stride,
                        resident_count: base_count,
                        perm_step: coprime_golden_step(base_count),
                        _pad2: 0,
                    });
                    entry.1 = entry.1.saturating_add(count);
                }
            }
        }

        for (p, (jobs, total)) in wood_jobs.iter().enumerate() {
            self.wood_packs[p].prepare(gpu, jobs, *total)?;
        }
        for (&bp, slot) in &mut self.foliage_packs {
            if !fol_jobs.contains_key(&bp) {
                slot.pack.prepare(gpu, &[], 0)?;
            }
        }
        for (bp, (jobs, total)) in &fol_jobs {
            let slot = self
                .foliage_packs
                .entry(*bp)
                .or_insert_with(|| FoliageBatchSlot::new(gpu));
            slot.pack.prepare(gpu, jobs, *total)?;
            let is_detail = (bp.1 & DETAIL_PAGE_FLAG) != 0;
            let raw_page = bp.1 & !DETAIL_PAGE_FLAG;
            if is_detail {
                if let Some(dpage) = hero_pool.detail_foliage_page(raw_page) {
                    if let (Some(pb), Some(lb)) = (dpage.placements_buffer(), dpage.limbs_buffer())
                    {
                        slot.sync_group(gpu, batch, pb, dpage.generation(), lb);
                    }
                }
            } else if let Some(page) = foliage_arena.page(raw_page) {
                if let Some(page_buf) = page.buffer() {
                    slot.sync_group(gpu, batch, page_buf, page.generation(), dummy_leaf_limbs);
                }
            }
        }
        self.pack_key = Some(key);
        self.dirty = true;
        Ok(())
    }

    pub(super) fn dispatch_packs(
        &self,
        gpu: &Gpu,
        pass: &mut wgpu::ComputePass<'_>,
        batch: &ForestBatch,
        wood_arena: &WoodArena,
    ) {
        if !self.dirty {
            return;
        }
        for (p, pack) in self.wood_packs.iter().enumerate() {
            if let Some(src) = wood_arena.page(p as u32).and_then(|pg| pg.indices_buffer()) {
                batch.dispatch_pack_wood(gpu, pass, src, pack);
            }
        }
        for slot in self.foliage_packs.values() {
            batch.dispatch_pack_foliage(gpu, pass, &slot.pack);
        }
    }
}

fn near_caster_hash(
    trees: &[ForestTree],
    hero_pool: &HeroPool,
    near_heroes: &[usize],
    near_batched: &[usize],
    near_stride: u32,
) -> u64 {
    const OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
    const PRIME: u64 = 0x0100_0000_01b3;
    let mut hash = OFFSET_BASIS;
    let mut mix = |word: u64| {
        hash ^= word;
        hash = hash.wrapping_mul(PRIME);
    };
    mix(hero_pool.detail_revision());
    mix(u64::from(near_stride));
    mix(near_heroes.len() as u64);
    for &i in near_heroes {
        mix(i as u64);
        mix(u64::from((trees[i].wind_blend() * 255.0).round() as u32));
    }
    mix(near_batched.len() as u64);
    for &i in near_batched {
        mix(i as u64);
        mix(u64::from(trees[i].wood_far.is_some()));
    }
    hash
}
