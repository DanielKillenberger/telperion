//! Cached table bind groups and shadow-pass foliage pack slots for `ForestRenderer`.
use crate::{
    device::Gpu,
    forest::{
        batch::{FoliagePackBuffer, ForestBatch},
        gpu_table::ForestGpuTable,
        wind_pool::ForestWindPool,
    },
};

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
        leaf_limbs: &wgpu::Buffer,
        sky_vis: &wgpu::Buffer,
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
            let group =
                batch.create_foliage_batch_group(gpu, page_buf, packed_buf, leaf_limbs, sky_vis);
            self.batch_group = Some((page_gen, packed_gen, group));
        }
    }

    pub(super) fn group(&self) -> Option<&wgpu::BindGroup> {
        self.batch_group.as_ref().map(|(_, _, g)| g)
    }
}

/// Generation-tracked GPU table bind groups shared across vegetation and shadow passes.
pub(super) struct BatchState {
    table_group: Option<(u64, u64, u64, wgpu::BindGroup)>,
    shadow_trees_group: Option<(u64, u64, wgpu::BindGroup)>,
}

impl BatchState {
    pub(super) fn new() -> Self {
        Self {
            table_group: None,
            shadow_trees_group: None,
        }
    }

    pub(super) fn clear(&mut self) {
        self.table_group = None;
        self.shadow_trees_group = None;
    }

    pub(super) fn sync_table_groups(
        &mut self,
        gpu: &Gpu,
        batch: &ForestBatch,
        gpu_table: &ForestGpuTable,
        wind_pool: &ForestWindPool,
    ) {
        let (Some(trees_buf), Some(mats_buf)) =
            (gpu_table.trees_buffer(), gpu_table.materials_buffer())
        else {
            return;
        };
        let (t_gen, m_gen) = gpu_table.generations();
        let w_gen = wind_pool.generation();
        let limbs_buf = wind_pool.limbs_buffer();
        if self
            .table_group
            .as_ref()
            .is_none_or(|(tg, mg, wg, _)| *tg != t_gen || *mg != m_gen || *wg != w_gen)
        {
            self.table_group = Some((
                t_gen,
                m_gen,
                w_gen,
                batch.create_table_group(gpu, trees_buf, mats_buf, limbs_buf),
            ));
        }
        if self
            .shadow_trees_group
            .as_ref()
            .is_none_or(|(tg, wg, _)| *tg != t_gen || *wg != w_gen)
        {
            self.shadow_trees_group = Some((
                t_gen,
                w_gen,
                batch.create_shadow_trees_group(gpu, trees_buf, limbs_buf),
            ));
        }
    }

    pub(super) fn table_group(&self) -> Option<&wgpu::BindGroup> {
        self.table_group.as_ref().map(|(_, _, _, g)| g)
    }

    #[allow(dead_code)]
    pub(super) fn shadow_trees_group(&self) -> Option<&wgpu::BindGroup> {
        self.shadow_trees_group.as_ref().map(|(_, _, g)| g)
    }
}
