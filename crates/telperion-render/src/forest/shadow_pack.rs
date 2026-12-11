//! Shadow cache planning (`ShadowPlan`) and batched shadow packing buffers for
//! `ForestRenderer`.
use std::collections::BTreeMap;

use crate::{
    buffer::Owned,
    device::{Gpu, Result},
    forest::{
        arena::{FoliageArena, FoliageSpan, WoodArena, DETAIL_PAGE_FLAG},
        batch::{
            coprime_golden_step, ForestBatch, ForestLightUniform, PackFoliageJob, PackWoodJob,
            WoodPackBuffer,
        },
        hero_pool::HeroPool,
        pack_cache::FoliageBatchSlot,
        tree::{active_foliage_count_for, ForestTree, WoodCaster, WIDE_SHADOW_TEXEL_M},
        ForestTier, TierPolicy,
    },
    scene::SceneRow,
    shadow::Light,
};

const TARGET_WIDE_SHADOW_INSTANCES: u32 = 340_000;

#[derive(Debug, Clone, Copy, PartialEq)]
struct ShadowKey {
    revision: u64,
    wind_revision: u64,
    light: Light,
    caster_stride: u32,
    batch_shadow_stride: u32,
    policy: TierPolicy,
    caster_hash: u64,
    wind: Option<[u32; 4]>,
}

#[derive(Clone, PartialEq, Eq)]
struct ShdPackKey {
    revision: u64,
    wide_shadow: bool,
    batch_shadow_stride: u32,
    caster_hash: u64,
}

/// Shadow cache invalidation state and batched shadow pack buffers.
pub(super) struct ShadowState {
    key: Option<ShadowKey>,
    reused: bool,
    pub(super) wood_packs: Vec<WoodPackBuffer>,
    pub(super) foliage_packs: BTreeMap<(u32, u32), FoliageBatchSlot>,
    pub(super) bucket_lights: Vec<(Owned, wgpu::BindGroup)>,
    pub(super) detail_bucket_lights: Vec<(Owned, wgpu::BindGroup)>,
    pack_key: Option<ShdPackKey>,
    pub(super) dirty: bool,
}

impl ShadowState {
    pub(super) fn new() -> Self {
        Self {
            key: None,
            reused: false,
            wood_packs: Vec::new(),
            foliage_packs: BTreeMap::new(),
            bucket_lights: Vec::new(),
            detail_bucket_lights: Vec::new(),
            pack_key: None,
            dirty: false,
        }
    }

    pub(super) fn clear(&mut self) {
        self.key = None;
        self.reused = false;
        self.wood_packs.clear();
        self.foliage_packs.clear();
        self.bucket_lights.clear();
        self.detail_bucket_lights.clear();
        self.pack_key = None;
        self.dirty = false;
    }

    pub(super) fn invalidate(&mut self) {
        self.key = None;
        self.pack_key = None;
    }

    pub(super) fn cached(&self) -> bool {
        self.reused
    }

    pub(super) fn wood_bytes(&self) -> u64 {
        self.wood_packs.iter().map(WoodPackBuffer::bytes).sum()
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

    pub(super) fn compute_stride(
        trees: &[ForestTree],
        hero_pool: &HeroPool,
        stride: u32,
        wide_shadow: bool,
    ) -> u32 {
        if !wide_shadow {
            return stride.max(1);
        }
        let _ = hero_pool;
        let mut total_leaves = 0u32;
        for tree in trees {
            let active = tree.foliage.map_or(0, |span| span.resident_count);
            total_leaves = total_leaves.saturating_add(active);
        }
        let auto_stride = total_leaves
            .div_ceil(TARGET_WIDE_SHADOW_INSTANCES)
            .clamp(2, 16);
        stride.max(auto_stride)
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
        light: Light,
        stride: u32,
        batch_shadow_stride: u32,
        tiers: &[ForestTier],
    ) -> (bool, u64) {
        let wide_shadow = light.texel_size >= WIDE_SHADOW_TEXEL_M;
        // On a wide valley cascade (>= 2 cm/texel, typically ~30 cm/texel),
        // Cascade 0 handles all nearby 60 Hz swaying shadows; Cascade 1 keeps
        // calm rest-pose distant shadows so they never 4 Hz snap or force
        // per-frame full-valley shadow rebuilds.
        let wind = (!wide_shadow && world_row.wind_strength > 0.0).then_some([
            (world_row.wind_direction as f32).to_bits(),
            (world_row.wind_strength as f32).to_bits(),
            (world_row.wind_gust as f32).to_bits(),
            wind_time.to_bits(),
        ]);
        let caster_hash = caster_state_hash(
            trees,
            hero_pool,
            tiers,
            stride,
            batch_shadow_stride,
            wide_shadow,
        );
        let key = ShadowKey {
            revision,
            wind_revision: if wide_shadow { 0 } else { wind_revision },
            light,
            caster_stride: stride,
            batch_shadow_stride,
            policy,
            caster_hash,
            wind,
        };
        let map = self.key.as_ref() != Some(&key);
        self.reused = !map;
        self.key = Some(key);
        (map, caster_hash)
    }

    /// Prepares batched shadow pack jobs and per-bucket shadow light uniforms.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn prepare_packs(
        &mut self,
        gpu: &Gpu,
        batch: &ForestBatch,
        wood_arena: &WoodArena,
        foliage_arena: &FoliageArena,
        dummy_leaf_limbs: &wgpu::Buffer,
        trees: &[ForestTree],
        tiers: &[ForestTier],
        hero_pool: &HeroPool,
        revision: u64,
        light: &Light,
        wind_strength: f32,
        wide_shadow: bool,
        batch_shadow_stride: u32,
        caster_hash: u64,
    ) -> Result<()> {
        let num_buckets = foliage_arena.buckets().len();
        while self.bucket_lights.len() < num_buckets {
            self.bucket_lights
                .push(batch.create_shadow_light_buffer(gpu, "forest shadow bucket light"));
        }
        while self.detail_bucket_lights.len() < num_buckets {
            self.detail_bucket_lights
                .push(batch.create_shadow_light_buffer(gpu, "forest shadow detail bucket light"));
        }
        for (b, bucket) in foliage_arena.buckets().iter().enumerate() {
            let uniform = ForestLightUniform {
                matrix: light.view_projection,
                caster: [batch_shadow_stride as f32, wind_strength, 16.0, 0.0],
                centre: bucket.caster_shape,
            };
            ForestBatch::write_shadow_light(gpu, &self.bucket_lights[b].0, &uniform);
            let detail_uniform = ForestLightUniform {
                matrix: light.view_projection,
                caster: [batch_shadow_stride as f32, wind_strength, 16.0, 1.0],
                centre: bucket.caster_shape,
            };
            ForestBatch::write_shadow_light(gpu, &self.detail_bucket_lights[b].0, &detail_uniform);
        }

        let key = ShdPackKey {
            revision: revision ^ hero_pool.detail_revision(),
            wide_shadow,
            batch_shadow_stride,
            caster_hash,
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

        for (i, (tree, &tier)) in trees.iter().zip(tiers).enumerate() {
            let hero_slot = (tier == ForestTier::Hero)
                .then(|| hero_pool.get(i))
                .flatten();
            if tree.shadow_wood_kind(hero_slot, tier, wide_shadow) == WoodCaster::Far {
                if let Some(span) = tree.shadow_wood_span(tier) {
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
            let active_span = if let Some((span, _)) = hero_pool.detail_foliage_span(i) {
                Some((span, span.page | DETAIL_PAGE_FLAG, true))
            } else {
                tree.foliage.map(|span| (span, span.page, false))
            };
            if let Some((span, page_key, is_detail)) = active_span {
                let (active, base_count) = shadow_active_counts(tree, span, is_detail, wide_shadow);
                let base_active = active.min(base_count);
                let base_out = base_active.div_ceil(batch_shadow_stride).min(base_count);
                if base_out > 0 {
                    let entry = fol_jobs
                        .entry((span.bucket, page_key))
                        .or_insert_with(|| (Vec::new(), 0));
                    entry.0.push(PackFoliageJob {
                        placement_base: span.first_placement,
                        out_offset: entry.1,
                        count: base_out,
                        tree_id: i as u32,
                        stride: batch_shadow_stride,
                        resident_count: base_count,
                        perm_step: coprime_golden_step(base_count),
                        _pad2: 0,
                    });
                    entry.1 = entry.1.saturating_add(base_out);
                }
                let extra_avail = span.resident_count.saturating_sub(base_count);
                let extra_active = active.saturating_sub(base_count).min(extra_avail);
                let extra_out = extra_active.div_ceil(batch_shadow_stride).min(extra_avail);
                if extra_out > 0 {
                    let entry = fol_jobs
                        .entry((span.bucket, page_key))
                        .or_insert_with(|| (Vec::new(), 0));
                    entry.0.push(PackFoliageJob {
                        placement_base: span.first_placement + base_count,
                        out_offset: entry.1,
                        count: extra_out,
                        tree_id: i as u32,
                        stride: batch_shadow_stride,
                        resident_count: extra_avail,
                        perm_step: coprime_golden_step(extra_avail),
                        _pad2: 0,
                    });
                    entry.1 = entry.1.saturating_add(extra_out);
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

fn caster_state_hash(
    trees: &[ForestTree],
    hero_pool: &HeroPool,
    tiers: &[ForestTier],
    _stride: u32,
    batch_shadow_stride: u32,
    wide_shadow: bool,
) -> u64 {
    const OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
    const PRIME: u64 = 0x0100_0000_01b3;
    let mut hash = OFFSET_BASIS;
    let mut mix = |word: u64| {
        hash ^= word;
        hash = hash.wrapping_mul(PRIME);
    };
    mix(trees.len() as u64);
    mix(hero_pool.detail_revision());
    mix(u64::from(batch_shadow_stride));
    if wide_shadow {
        // Wide valley shadows are camera-invariant: every tree casts its fixed
        // base_shadow_prefix and wood_far regardless of camera frustum or LOD.
        return hash;
    }
    for (i, (tree, &tier)) in trees.iter().zip(tiers).enumerate() {
        let hero_slot = (tier == ForestTier::Hero)
            .then(|| hero_pool.get(i))
            .flatten();
        let wood_kind = tree.shadow_wood_kind(hero_slot, tier, wide_shadow);
        mix(wood_kind as u64);
        if wood_kind == WoodCaster::HeroDetail {
            mix(u64::from((tree.detail_blend * 255.0).round() as u32));
        }
        mix(u64::from(tree.material_id));
        if let Some((span, _)) = hero_pool.detail_foliage_span(i) {
            let (active, base_count) = shadow_active_counts(tree, span, true, wide_shadow);
            let total = span.total_count.max(1);
            let quantized_share = (active as f32 / total as f32).clamp(1e-4, 1.0);
            let wind_blend = tree.wind_blend();
            let base_out = active.min(base_count).div_ceil(batch_shadow_stride);
            let extra_out = active
                .saturating_sub(base_count)
                .div_ceil(batch_shadow_stride);
            mix(1);
            mix(u64::from(base_out));
            mix(u64::from(extra_out));
            mix(u64::from(quantized_share.to_bits()));
            mix(u64::from(batch_shadow_stride));
            mix(u64::from((wind_blend * 255.0).round() as u32));
        } else {
            let (active, _) = tree.active_foliage_count(tree.active_prefix);
            let total = tree.foliage.map_or(1, |s| s.total_count.max(1));
            let quantized_share = (active as f32 / total as f32).clamp(1e-4, 1.0);
            mix(0);
            mix(u64::from(active.div_ceil(batch_shadow_stride)));
            mix(u64::from(quantized_share.to_bits()));
            mix(u64::from(batch_shadow_stride));
        }
    }
    hash
}

fn shadow_active_counts(
    tree: &ForestTree,
    span: FoliageSpan,
    is_detail: bool,
    wide_shadow: bool,
) -> (u32, u32) {
    let base_count = if is_detail {
        tree.foliage
            .map_or(span.resident_count, |b| b.resident_count)
            .min(span.resident_count)
    } else {
        span.resident_count
    };
    let target_prefix = if wide_shadow {
        tree.base_shadow_prefix()
    } else {
        tree.active_prefix
    };
    let mut active = active_foliage_count_for(span, target_prefix).0;
    if is_detail {
        if wide_shadow {
            active = active.min(base_count);
        } else {
            let extra = span.resident_count.saturating_sub(base_count);
            let allowed_extra = ((extra as f32) * tree.detail_blend.clamp(0.0, 1.0)).round() as u32;
            active = active.min(base_count.saturating_add(allowed_extra));
        }
    }
    (active, base_count)
}
