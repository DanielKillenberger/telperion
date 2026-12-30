//! Per-`(bucket, page)` GPU state and uniform packing for `ForestFoliageSelector`.

use bytemuck::{Pod, Zeroable};

use super::pipeline::{build_slot_groups, FoliageSelectPipelines, SlotBindKey, SlotComputeGroups};
use crate::{
    buffer::{self, Held, Owned},
    device::{Gpu, Result},
    forest::{arena::ElementBucket, batch::ForestBatch},
    select::MAX_LEVELS,
};

pub(super) const PACKED_LEAF_BYTES: u64 = 20;
/// One level's draw as the shaders read it (`DrawSlot`).
pub(crate) const DRAW_SLOT_BYTES: u64 = 48;
pub(crate) const DRAW_ARG_STRIDE: u64 = 20;
/// What the forest works out once a picture for a drawn leaf (`LeafRecord`).
pub(super) const RECORD_BYTES: u64 = 68;
/// Behind the draws of the levels, the dispatch that makes their records.
const RECORD_ARGS: u64 = (MAX_LEVELS as u64) * DRAW_ARG_STRIDE;
const DRAW_ARGS_BYTES: u64 = RECORD_ARGS + 12;
const LEVEL_COUNTS_BYTES: u64 = (MAX_LEVELS as u64) * 4;

/// Uniform config read by `forest_foliage_select.wgsl` (16-byte aligned).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
pub(super) struct FoliageSelectConfig {
    pub eye: [f32; 4],
    pub forward: [f32; 4],
    pub planes: [[f32; 4]; 6],
    pub sphere: [f32; 4],
    pub deviations: [[f32; 4]; 4],
    pub level_index_counts: [[u32; 4]; 4],
    pub level_first_indices: [[u32; 4]; 4],
    pub counts_a: [u32; 4], // candidate_count, job_count, levels, row_groups
    pub counts_b: [u32; 4], // max_output, max_trees, slot_words, flags
    pub morph_split: [f32; 4], // geomorph_lo, geomorph_hi, split_lo, split_hi
    pub counts_c: [u32; 4], // vertex_count, disjoint_mask, total_levels, records
    pub section: [f32; 4],
    pub face: [f32; 4],
}

/// Job `level_flags` bit: the finest level its pass draws of the tree.
pub(super) const JOB_FLAG_FINEST: u32 = 8;
/// Where in `level_flags`, and in how many steps, lies how far the finest
/// groups may split into their leaves.
pub(super) const JOB_LEAVES_SHIFT: u32 = 4;
pub(super) const JOB_LEAVES_STEPS: f32 = 4095.0;

/// One tree hierarchy level's candidate range inside a `(bucket, page)` slot (`36` bytes).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Pod, Zeroable)]
pub(super) struct FoliageSelectJob {
    pub node_base: u32,
    pub out_offset: u32,
    pub count: u32,
    pub tree_id: u32,
    pub parent_base: u32,
    /// How wide the level's groups count for being split, in metres.
    pub size: f32,
    pub level_flags: u32,
    pub comp_scale_bits: u32,
    /// The share of its size on screen that a leaf's shape is chosen for.
    pub share: f32,
}

/// GPU buffers and cached bind groups for one `(bucket, page)` foliage slot.
pub(crate) struct FoliageSelectSlot {
    config: Owned,
    jobs: Option<Held>,
    jobs_gen: u64,
    level_counts: Owned,
    starts: Owned,
    draw_args: Owned,
    compute_groups: Option<SlotComputeGroups>,
    draw_group: Option<(u64, u64, wgpu::BindGroup)>,
    /// What its records are made through, where its pass makes any.
    record_group: Option<wgpu::BindGroup>,
    pub(super) candidate_count: u32,
    pub(super) levels: u32,
    pub(super) max_draw_level: u32,
    pub(super) row_groups: u32,
    pub(super) groups_total: u32,
    pub(super) slot_align: u32,
}

impl FoliageSelectSlot {
    pub(super) fn new(gpu: &Gpu, slot_align: u64) -> Self {
        let config = Owned::create(
            gpu,
            &wgpu::BufferDescriptor {
                label: Some("forest foliage select config"),
                size: size_of::<FoliageSelectConfig>() as u64,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            },
        );
        let level_counts = Owned::create(
            gpu,
            &wgpu::BufferDescriptor {
                label: Some("forest foliage level counts"),
                size: LEVEL_COUNTS_BYTES,
                usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            },
        );
        let starts = Owned::create(
            gpu,
            &wgpu::BufferDescriptor {
                label: Some("forest foliage starts"),
                size: (MAX_LEVELS as u64) * slot_align,
                usage: wgpu::BufferUsages::STORAGE
                    | wgpu::BufferUsages::UNIFORM
                    | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            },
        );
        let draw_args = Owned::create(
            gpu,
            &wgpu::BufferDescriptor {
                label: Some("forest foliage draw args"),
                size: DRAW_ARGS_BYTES,
                usage: wgpu::BufferUsages::STORAGE
                    | wgpu::BufferUsages::INDIRECT
                    | wgpu::BufferUsages::COPY_SRC
                    | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            },
        );
        Self {
            config,
            jobs: None,
            jobs_gen: 0,
            level_counts,
            starts,
            draw_args,
            compute_groups: None,
            draw_group: None,
            record_group: None,
            candidate_count: 0,
            levels: 1,
            max_draw_level: 0,
            row_groups: 0,
            groups_total: 0,
            slot_align: slot_align as u32,
        }
    }

    pub(super) fn mark_idle(&mut self) {
        self.candidate_count = 0;
        self.groups_total = 0;
    }

    pub(crate) fn active(&self) -> bool {
        self.candidate_count > 0 && self.draw_group.is_some()
    }

    pub(crate) fn draw_group(&self) -> Option<&wgpu::BindGroup> {
        self.draw_group.as_ref().map(|(_, _, g)| g)
    }

    pub(crate) fn draw_args(&self) -> &wgpu::Buffer {
        &self.draw_args
    }

    pub(crate) fn max_draw_level(&self) -> u32 {
        self.max_draw_level
    }

    #[cfg(test)]
    pub(crate) fn level_count(&self) -> usize {
        self.levels as usize
    }

    pub(crate) fn slot_align(&self) -> u32 {
        self.slot_align
    }

    pub(crate) fn candidate_count(&self) -> u32 {
        self.candidate_count
    }

    pub(super) fn bytes(&self) -> u64 {
        self.config.size()
            + self.jobs.as_ref().map_or(0, |h| h.buffer().size())
            + self.level_counts.size()
            + self.starts.size()
            + self.draw_args.size()
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn prepare(
        &mut self,
        gpu: &Gpu,
        pipelines: &FoliageSelectPipelines,
        batch: &ForestBatch,
        bucket: &ElementBucket,
        page_buf: &wgpu::Buffer,
        clusters_buf: &wgpu::Buffer,
        page_gen: u64,
        trees_buf: &wgpu::Buffer,
        trees_gen: u64,
        scratch_meta: &wgpu::Buffer,
        scratch_groups: &wgpu::Buffer,
        scratch_gen: u64,
        global_cursor: &wgpu::Buffer,
        out_packed: &wgpu::Buffer,
        records: (&wgpu::Buffer, u32),
        out_gen: u64,
        jobs: &[FoliageSelectJob],
        candidate_count: u32,
        max_draw_level: u32,
        mut cfg: FoliageSelectConfig,
        storage_hard_limit: u64,
    ) -> Result<()> {
        let (Some(morph_buf), Some((_, _, sheets_buf, _))) =
            (bucket.morph_buffer(), bucket.buffers())
        else {
            self.mark_idle();
            return Ok(());
        };
        if jobs.is_empty() || candidate_count == 0 {
            self.mark_idle();
            return Ok(());
        }
        let prev_cap = self.jobs.as_ref().map(|h| h.region().capacity());
        buffer::write_clamped(
            gpu,
            &mut self.jobs,
            "forest foliage select jobs",
            wgpu::BufferUsages::STORAGE,
            bytemuck::cast_slice(jobs),
            storage_hard_limit,
        )?;
        if self.jobs.as_ref().map(|h| h.region().capacity()) != prev_cap {
            self.jobs_gen = self.jobs_gen.wrapping_add(1);
        }

        let total_levels = bucket.levels.len().min(MAX_LEVELS);
        let n_levels = (max_draw_level as usize + 1).clamp(1, total_levels);
        cfg.sphere = bucket.sphere;
        cfg.face[0] = bucket.face;
        cfg.deviations = [[0.0; 4]; 4];
        cfg.level_index_counts = [[0; 4]; 4];
        cfg.level_first_indices = [[0; 4]; 4];
        for (l, level) in bucket.levels.iter().take(total_levels).enumerate() {
            cfg.deviations[l >> 2][l & 3] = level.deviation;
            if l < n_levels {
                cfg.level_index_counts[l >> 2][l & 3] = level.indices.len() as u32;
                cfg.level_first_indices[l >> 2][l & 3] = level.indices.start;
            }
        }
        // The first six indices are the first of the envelope's three
        // planes. Only a direct view turns it. Keep all planes in the mirror.
        if cfg.counts_b[3] & super::FLAG_FORCE_COARSEST == 0 {
            if let Some(section) = bucket.section {
                cfg.section = section;
                cfg.level_index_counts[0][0] = 6;
                if n_levels > 1 {
                    // The disjoint transition ends with the same three
                    // planes. Keep the same one in both draws.
                    cfg.level_index_counts[0][1] -= 12;
                }
            }
        }
        let groups_total = candidate_count.div_ceil(256).max(1);
        let row_groups = groups_total.min(gpu.device.limits().max_compute_workgroups_per_dimension);
        cfg.counts_a = [
            candidate_count,
            jobs.len() as u32,
            n_levels as u32,
            row_groups,
        ];
        cfg.counts_b[2] = self.slot_align / 4;
        cfg.counts_c = [
            bucket.vertex_count,
            bucket.disjoint_mask,
            total_levels as u32,
            records.1,
        ];
        gpu.queue
            .write_buffer(&self.config, 0, bytemuck::bytes_of(&cfg));

        let bind_key: SlotBindKey = (page_gen, trees_gen, self.jobs_gen, scratch_gen, out_gen);
        if self
            .compute_groups
            .as_ref()
            .is_none_or(|g| g.key != bind_key)
        {
            self.compute_groups = Some(build_slot_groups(
                gpu,
                pipelines,
                bind_key,
                &self.config,
                page_buf,
                clusters_buf,
                trees_buf,
                self.jobs.as_ref().unwrap().buffer(),
                scratch_meta,
                scratch_groups,
                &self.level_counts,
                global_cursor,
                &self.starts,
                &self.draw_args,
                out_packed,
            ));
        }
        if self
            .draw_group
            .as_ref()
            .is_none_or(|(pg, og, _)| *pg != page_gen || *og != out_gen)
        {
            let group = batch.create_foliage_draw_group(
                gpu,
                page_buf,
                out_packed,
                &self.starts,
                morph_buf,
                clusters_buf,
                sheets_buf,
                records.0,
            );
            self.record_group = (records.1 > 0).then(|| {
                pipelines.record_group(
                    gpu,
                    [page_buf, out_packed, &self.starts, clusters_buf, records.0],
                )
            });
            self.draw_group = Some((page_gen, out_gen, group));
        }
        self.candidate_count = candidate_count;
        self.levels = n_levels as u32;
        self.max_draw_level = max_draw_level.min(n_levels.saturating_sub(1) as u32);
        self.row_groups = row_groups;
        self.groups_total = groups_total;
        Ok(())
    }

    /// Works out the records of its drawn leaves, the count by the card itself.
    pub(super) fn record(&self, pass: &mut wgpu::ComputePass<'_>) {
        if let Some(group) = self.record_group.as_ref().filter(|_| self.active()) {
            pass.set_bind_group(3, group, &[]);
            pass.dispatch_workgroups_indirect(&self.draw_args, RECORD_ARGS);
        }
    }

    pub(super) fn dispatch(
        &self,
        pipelines: &FoliageSelectPipelines,
        pass: &mut wgpu::ComputePass<'_>,
    ) {
        if self.candidate_count == 0 {
            return;
        }
        let Some(groups) = &self.compute_groups else {
            return;
        };
        let rx = self.row_groups;
        let ry = self.groups_total.div_ceil(rx.max(1)).max(1);
        for (pipeline, group, x, y) in [
            (&pipelines.classify, &groups.classify, rx, ry),
            (&pipelines.prefix, &groups.prefix, self.levels.max(1), 1),
            (&pipelines.finalize, &groups.finalize, 1, 1),
            (&pipelines.scatter, &groups.scatter, rx, ry),
        ] {
            pass.set_pipeline(pipeline);
            pass.set_bind_group(0, group, &[]);
            pass.dispatch_workgroups(x, y, 1);
        }
    }
}
