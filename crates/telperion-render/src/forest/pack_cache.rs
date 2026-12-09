//! Cached table bind groups and vegetation compute pack buffers for `ForestRenderer`.
use std::collections::BTreeMap;

use crate::{
    device::{Gpu, Result},
    forest::{
        arena::{FoliageArena, WoodArena},
        batch::{FoliagePackBuffer, ForestBatch, PackFoliageJob, PackWoodJob, WoodPackBuffer},
        gpu_table::ForestGpuTable,
        tree::ForestTree,
        ForestTier, TierPolicy,
    },
    Camera,
};

#[derive(Clone, PartialEq)]
struct VegPackKey {
    revision: u64,
    camera: Camera,
    viewport: (u32, u32),
    policy: TierPolicy,
    heroes: Vec<usize>,
    fading: Vec<usize>,
}

pub(super) struct FoliageBatchSlot {
    pub(super) pack: FoliagePackBuffer,
    batch_group: Option<(u64, u64, wgpu::BindGroup)>,
}

impl FoliageBatchSlot {
    pub(super) fn new(gpu: &Gpu) -> Self {
        Self {
            pack: FoliagePackBuffer::new(gpu),
            batch_group: None,
        }
    }

    pub(super) fn sync_group(
        &mut self,
        gpu: &Gpu,
        batch: &ForestBatch,
        page_buf: &wgpu::Buffer,
        page_gen: u64,
    ) {
        let Some(packed_buf) = self.pack.packed_buffer() else {
            return;
        };
        let packed_gen = self.pack.packed_generation();
        let needs_rebuild = match &self.batch_group {
            Some((pg, kg, _)) => *pg != page_gen || *kg != packed_gen,
            None => true,
        };
        if needs_rebuild {
            let group = batch.create_foliage_batch_group(gpu, page_buf, packed_buf);
            self.batch_group = Some((page_gen, packed_gen, group));
        }
    }

    pub(super) fn group(&self) -> Option<&wgpu::BindGroup> {
        self.batch_group.as_ref().map(|(_, _, g)| g)
    }
}

/// Reusable GPU pack buffers and generation-tracked bind groups for vegetation passes.
pub(super) struct BatchState {
    table_group: Option<(u64, u64, wgpu::BindGroup)>,
    shadow_trees_group: Option<(u64, wgpu::BindGroup)>,
    pub(super) veg_wood_packs: Vec<WoodPackBuffer>,
    pub(super) veg_foliage_packs: BTreeMap<(u32, u32), FoliageBatchSlot>,
    /// Separate pack buffers solely for the 1-2 trees currently crossfading or
    /// fading in, keeping full hardware Early-Z on all steady Mid/Far trees.
    pub(super) fade_wood_packs: Vec<WoodPackBuffer>,
    pub(super) fade_foliage_packs: BTreeMap<(u32, u32), FoliageBatchSlot>,
    veg_pack_key: Option<VegPackKey>,
    pub(super) veg_dirty: bool,
}

impl BatchState {
    pub(super) fn new() -> Self {
        Self {
            table_group: None,
            shadow_trees_group: None,
            veg_wood_packs: Vec::new(),
            veg_foliage_packs: BTreeMap::new(),
            fade_wood_packs: Vec::new(),
            fade_foliage_packs: BTreeMap::new(),
            veg_pack_key: None,
            veg_dirty: false,
        }
    }

    pub(super) fn clear(&mut self) {
        self.table_group = None;
        self.shadow_trees_group = None;
        self.veg_wood_packs.clear();
        self.veg_foliage_packs.clear();
        self.fade_wood_packs.clear();
        self.fade_foliage_packs.clear();
        self.veg_pack_key = None;
        self.veg_dirty = false;
    }

    pub(super) fn invalidate(&mut self) {
        self.veg_pack_key = None;
    }

    pub(super) fn wood_bytes(&self) -> u64 {
        self.veg_wood_packs
            .iter()
            .chain(&self.fade_wood_packs)
            .map(WoodPackBuffer::bytes)
            .sum()
    }

    pub(super) fn foliage_bytes(&self) -> u64 {
        self.veg_foliage_packs
            .values()
            .chain(self.fade_foliage_packs.values())
            .map(|s| s.pack.bytes())
            .sum()
    }

    pub(super) fn sync_table_groups(
        &mut self,
        gpu: &Gpu,
        batch: &ForestBatch,
        gpu_table: &ForestGpuTable,
    ) {
        let (Some(trees_buf), Some(mats_buf)) =
            (gpu_table.trees_buffer(), gpu_table.materials_buffer())
        else {
            return;
        };
        let (t_gen, m_gen) = gpu_table.generations();
        if self
            .table_group
            .as_ref()
            .is_none_or(|(tg, mg, _)| *tg != t_gen || *mg != m_gen)
        {
            self.table_group = Some((
                t_gen,
                m_gen,
                batch.create_table_group(gpu, trees_buf, mats_buf),
            ));
        }
        if self
            .shadow_trees_group
            .as_ref()
            .is_none_or(|(tg, _)| *tg != t_gen)
        {
            self.shadow_trees_group =
                Some((t_gen, batch.create_shadow_trees_group(gpu, trees_buf)));
        }
    }

    pub(super) fn table_group(&self) -> Option<&wgpu::BindGroup> {
        self.table_group.as_ref().map(|(_, _, g)| g)
    }

    pub(super) fn shadow_trees_group(&self) -> Option<&wgpu::BindGroup> {
        self.shadow_trees_group.as_ref().map(|(_, g)| g)
    }

    /// Prepares batched vegetation pack jobs: steady Mid/Far trees into the
    /// zero-discard `veg_*` packs, and the 1-2 fading trees into `fade_*` packs
    /// so Early-Z stays active on the rest of the forest.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn prepare_veg_packs(
        &mut self,
        gpu: &Gpu,
        batch: &ForestBatch,
        wood_arena: &WoodArena,
        foliage_arena: &FoliageArena,
        trees: &[ForestTree],
        tiers: &[ForestTier],
        heroes: &[usize],
        fading: &[usize],
        revision: u64,
        camera: &Camera,
        viewport: (u32, u32),
        policy: TierPolicy,
    ) -> Result<()> {
        let key = VegPackKey {
            revision,
            camera: *camera,
            viewport,
            policy,
            heroes: heroes.to_vec(),
            fading: fading.to_vec(),
        };
        if self.veg_pack_key.as_ref() == Some(&key) {
            self.veg_dirty = false;
            return Ok(());
        }

        let num_wood_pages = wood_arena.pages().len();
        while self.veg_wood_packs.len() < num_wood_pages {
            self.veg_wood_packs.push(WoodPackBuffer::new(gpu));
        }
        while self.fade_wood_packs.len() < num_wood_pages {
            self.fade_wood_packs.push(WoodPackBuffer::new(gpu));
        }
        let mut wood_jobs: Vec<(Vec<PackWoodJob>, u32)> = vec![(Vec::new(), 0); num_wood_pages];
        let mut fol_jobs: BTreeMap<(u32, u32), (Vec<PackFoliageJob>, u32)> = BTreeMap::new();
        let mut fade_wood_jobs: Vec<(Vec<PackWoodJob>, u32)> =
            vec![(Vec::new(), 0); num_wood_pages];
        let mut fade_fol_jobs: BTreeMap<(u32, u32), (Vec<PackFoliageJob>, u32)> = BTreeMap::new();

        // Pack visible trees front-to-back, routing fading trees to `fade_*`.
        let mut visible: Vec<(usize, bool, f64)> = trees
            .iter()
            .zip(tiers)
            .enumerate()
            .filter_map(|(i, (tree, &tier))| {
                let is_fading = fading.contains(&i);
                let include = matches!(tier, ForestTier::Mid | ForestTier::Far)
                    || (tier == ForestTier::Hero && is_fading);
                include.then(|| {
                    let centre = (tree.world_bounds.min + tree.world_bounds.max) * 0.5;
                    (i, is_fading, (centre - camera.position).length_squared())
                })
            })
            .collect();
        visible.sort_by(|a, b| a.2.total_cmp(&b.2));

        for (i, is_fading, _) in visible {
            let tree = &trees[i];
            let tier = tiers[i];
            let (w_jobs, f_jobs) = if is_fading {
                (&mut fade_wood_jobs, &mut fade_fol_jobs)
            } else {
                (&mut wood_jobs, &mut fol_jobs)
            };
            if let Some(span) = tree.veg_wood_span(tier) {
                if let Some((jobs, out_offset)) = w_jobs.get_mut(span.page as usize) {
                    jobs.push(PackWoodJob {
                        first_index: span.first_index,
                        out_offset: *out_offset,
                        index_count: span.index_count,
                        base_vertex: span.base_vertex,
                    });
                    *out_offset = out_offset.saturating_add(span.index_count);
                }
            }
            if let Some(span) = tree.foliage {
                let count = tree.active_foliage_count(tree.active_prefix).0;
                if count > 0 {
                    let entry = f_jobs
                        .entry((span.bucket, span.page))
                        .or_insert_with(|| (Vec::new(), 0));
                    entry.0.push(PackFoliageJob {
                        placement_base: span.first_placement,
                        out_offset: entry.1,
                        count,
                        tree_id: i as u32,
                        stride: 1,
                        ..Default::default()
                    });
                    entry.1 = entry.1.saturating_add(count);
                }
            }
        }

        for (p, (jobs, total)) in wood_jobs.iter().enumerate() {
            self.veg_wood_packs[p].prepare(gpu, jobs, *total)?;
        }
        for (p, (jobs, total)) in fade_wood_jobs.iter().enumerate() {
            self.fade_wood_packs[p].prepare(gpu, jobs, *total)?;
        }
        for (packs, jobs_map) in [
            (&mut self.veg_foliage_packs, &fol_jobs),
            (&mut self.fade_foliage_packs, &fade_fol_jobs),
        ] {
            for (&bp, slot) in packs.iter_mut() {
                if !jobs_map.contains_key(&bp) {
                    slot.pack.prepare(gpu, &[], 0)?;
                }
            }
            for (bp, (jobs, total)) in jobs_map {
                let slot = packs
                    .entry(*bp)
                    .or_insert_with(|| FoliageBatchSlot::new(gpu));
                slot.pack.prepare(gpu, jobs, *total)?;
                if let Some(page) = foliage_arena.page(bp.1) {
                    if let Some(page_buf) = page.buffer() {
                        slot.sync_group(gpu, batch, page_buf, page.generation());
                    }
                }
            }
        }
        self.veg_pack_key = Some(key);
        self.veg_dirty = true;
        Ok(())
    }

    pub(super) fn dispatch_veg_packs(
        &self,
        gpu: &Gpu,
        pass: &mut wgpu::ComputePass<'_>,
        batch: &ForestBatch,
        wood_arena: &WoodArena,
    ) {
        if !self.veg_dirty {
            return;
        }
        for packs in [&self.veg_wood_packs, &self.fade_wood_packs] {
            for (p, pack) in packs.iter().enumerate() {
                if pack.index_count() == 0 {
                    continue;
                }
                if let Some(src) = wood_arena.page(p as u32).and_then(|pg| pg.indices_buffer()) {
                    batch.dispatch_pack_wood(gpu, pass, src, pack);
                }
            }
        }
        for slot in self
            .veg_foliage_packs
            .values()
            .chain(self.fade_foliage_packs.values())
        {
            if slot.pack.instance_count() > 0 {
                batch.dispatch_pack_foliage(gpu, pass, &slot.pack);
            }
        }
    }
}
