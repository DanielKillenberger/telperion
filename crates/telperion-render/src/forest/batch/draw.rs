//! Batched vegetation and shadow draw helpers for `ForestBatch`.

use super::ForestBatch;
use crate::{
    forest::{
        arena::ElementBucket,
        foliage_select::{FoliageSelectSlot, DRAW_ARG_STRIDE},
    },
    FrameStats,
};

/// The rounds that shade leaves, in the order they are drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Round {
    /// Placed and shaded at once.
    Whole,
    /// Shaded where the depth, written before, is their own.
    Seen,
    /// Of a tree on its way in or out.
    Fade,
}

/// From this many triangles on, placing a shape a second time costs the card
/// more than shading what others hide of it: 28.3 against 26.0 ms for a wood
/// seen from its ground. At 140 and 500 it cost the same, at 60 it was 28.0.
const HEAVY: usize = 300;

/// Whether a level's leaves are placed and shaded at once. So are flowers: few
/// are drawn, and most of what is drawn of one is seen.
fn in_one_round(bucket: &ElementBucket, level: usize) -> bool {
    bucket.blossom || bucket.levels[level].indices.len() / 3 >= HEAVY
}

impl ForestBatch {
    /// Draws one GPU-tessellated wood page depth-only for the SSAO prepass.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn draw_wood_depth_indirect(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        scene_group: &wgpu::BindGroup,
        table_group: &wgpu::BindGroup,
        shadow_group: &wgpu::BindGroup,
        wood_vertices: &wgpu::Buffer,
        wood_indices: &wgpu::Buffer,
        indirect_args: &wgpu::Buffer,
        crossfade: bool,
    ) {
        pass.set_bind_group(0, scene_group, &[]);
        pass.set_bind_group(1, table_group, &[]);
        pass.set_bind_group(2, shadow_group, &[]);
        pass.set_vertex_buffer(0, wood_vertices.slice(..));
        pass.set_index_buffer(wood_indices.slice(..), wgpu::IndexFormat::Uint32);
        pass.set_pipeline(if crossfade {
            &self.wood_depth_fade
        } else {
            &self.wood_depth
        });
        pass.draw_indexed_indirect(indirect_args, 0);
    }

    /// Draws one GPU-tessellated wood page through an indirect argument buffer.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn draw_wood_indirect(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        scene_group: &wgpu::BindGroup,
        table_group: &wgpu::BindGroup,
        shadow_group: &wgpu::BindGroup,
        wood_vertices: &wgpu::Buffer,
        wood_indices: &wgpu::Buffer,
        indirect_args: &wgpu::Buffer,
        triangles: u32,
        shedding: bool,
        crossfade: bool,
    ) -> FrameStats {
        pass.set_bind_group(0, scene_group, &[]);
        pass.set_bind_group(1, table_group, &[]);
        pass.set_bind_group(2, shadow_group, &[]);
        pass.set_vertex_buffer(0, wood_vertices.slice(..));
        pass.set_index_buffer(wood_indices.slice(..), wgpu::IndexFormat::Uint32);
        let finish = if shedding {
            &*self.plain.wood_peeling
        } else {
            &self.plain.wood_plain
        };
        pass.set_pipeline(&finish[crossfade as usize]);
        pass.draw_indexed_indirect(indirect_args, 0);
        FrameStats {
            draw_calls: 1,
            triangles,
            instances: 1,
        }
    }

    /// Draws one view-evaluated foliage `(bucket, page)` slot; `groups` are the
    /// scene, the tables and the shadow maps.
    pub(crate) fn draw_foliage_indirect(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        groups: [&wgpu::BindGroup; 3],
        bucket: &ElementBucket,
        slot: &FoliageSelectSlot,
        felt: bool,
        round: Round,
    ) -> FrameStats {
        let pipeline = &self.plain.blades.select(bucket, felt)[round as usize];
        self.draw_levels(pass, pipeline, groups, bucket, slot, |level| match round {
            Round::Whole => in_one_round(bucket, level),
            Round::Seen => !in_one_round(bucket, level),
            Round::Fade => true,
        })
    }

    /// Writes where the leaves of one slot are that `Round::Seen` then shades.
    pub(crate) fn draw_foliage_depth(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        groups: [&wgpu::BindGroup; 3],
        bucket: &ElementBucket,
        slot: &FoliageSelectSlot,
    ) -> FrameStats {
        self.draw_levels(
            pass,
            &self.plain.leaf_depth,
            groups,
            bucket,
            slot,
            |level| !in_one_round(bucket, level),
        )
    }

    /// Draws one slot across those of its reachable `ElementBucket` levels that
    /// `takes` names, via indirect draw arguments.
    fn draw_levels(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        pipeline: &wgpu::RenderPipeline,
        groups: [&wgpu::BindGroup; 3],
        bucket: &ElementBucket,
        slot: &FoliageSelectSlot,
        takes: impl Fn(usize) -> bool,
    ) -> FrameStats {
        if !slot.active() || bucket.levels.is_empty() {
            return FrameStats::default();
        }
        let (Some((pos, nrm, uv, idx)), Some(draw_group)) = (bucket.buffers(), slot.draw_group())
        else {
            return FrameStats::default();
        };
        for (index, group) in (0u32..).zip(groups) {
            pass.set_bind_group(index, group, &[]);
        }
        pass.set_vertex_buffer(0, pos.slice(..));
        pass.set_vertex_buffer(1, nrm.slice(..));
        pass.set_vertex_buffer(2, uv.slice(..));
        pass.set_index_buffer(idx.slice(..), wgpu::IndexFormat::Uint32);
        pass.set_pipeline(pipeline);
        let levels = (slot.max_draw_level() as usize + 1).min(bucket.levels.len());
        let align = slot.slot_align();
        let args = slot.draw_args();
        // Draw finest (nearest) LOD levels first so foreground crowns populate
        // the depth buffer for Early-Z rejection of farther foliage behind them.
        let mut draw_calls = 0;
        for level in (0..levels).rev().filter(|&level| takes(level)) {
            pass.set_bind_group(3, draw_group, &[level as u32 * align]);
            pass.draw_indexed_indirect(args, level as u64 * DRAW_ARG_STRIDE);
            draw_calls += 1;
        }
        // Counted once, by the round that draws the coarsest level.
        let instances = if takes(0) { slot.candidate_count() } else { 0 };
        FrameStats {
            draw_calls,
            triangles: bucket.coarsest_tris.saturating_mul(instances),
            instances,
        }
    }

    /// Draws one packed wood page into the shared shadow map.
    pub(crate) fn draw_shadow_wood(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        light_group: &wgpu::BindGroup,
        table_group: &wgpu::BindGroup,
        wood_vertices: &wgpu::Buffer,
        wood_indices: &wgpu::Buffer,
        draws: &super::WoodDraws,
    ) {
        let index_count = draws.index_count();
        if index_count == 0 {
            return;
        }
        pass.set_pipeline(&self.shadow_wood);
        pass.set_bind_group(0, light_group, &[]);
        pass.set_bind_group(1, table_group, &[]);
        pass.set_vertex_buffer(0, wood_vertices.slice(..));
        pass.set_index_buffer(wood_indices.slice(..), wgpu::IndexFormat::Uint32);
        draws.draw(pass);
    }

    /// Draws one GPU-tessellated detail wood span into a tight/near shadow map.
    pub(crate) fn draw_shadow_wood_indirect(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        light_group: &wgpu::BindGroup,
        table_group: &wgpu::BindGroup,
        wood_vertices: &wgpu::Buffer,
        wood_indices: &wgpu::Buffer,
        indirect_args: &wgpu::Buffer,
    ) {
        pass.set_pipeline(&self.shadow_wood);
        pass.set_bind_group(0, light_group, &[]);
        pass.set_bind_group(1, table_group, &[]);
        pass.set_vertex_buffer(0, wood_vertices.slice(..));
        pass.set_index_buffer(wood_indices.slice(..), wgpu::IndexFormat::Uint32);
        pass.draw_indexed_indirect(indirect_args, 0);
    }

    /// Draws one batched foliage bucket into the shared shadow map.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn draw_shadow_foliage(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        light_group: &wgpu::BindGroup,
        shadow_trees_group: &wgpu::BindGroup,
        batch_group: &wgpu::BindGroup,
        bucket: &ElementBucket,
        cutout: &wgpu::BindGroup,
        instance_count: u32,
    ) {
        if instance_count == 0 || bucket.coarsest_range.is_empty() {
            return;
        }
        let Some((pos, nrm, uv, idx)) = bucket.buffers() else {
            return;
        };
        pass.set_pipeline(&self.shadow_foliage);
        pass.set_bind_group(0, light_group, &[]);
        pass.set_bind_group(1, shadow_trees_group, &[]);
        pass.set_bind_group(2, batch_group, &[]);
        pass.set_bind_group(3, cutout, &[]);
        pass.set_vertex_buffer(0, pos.slice(..));
        pass.set_vertex_buffer(1, nrm.slice(..));
        pass.set_vertex_buffer(2, uv.slice(..));
        pass.set_index_buffer(idx.slice(..), wgpu::IndexFormat::Uint32);
        pass.draw_indexed(bucket.coarsest_range.clone(), 0, 0..instance_count);
    }
}
