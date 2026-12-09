//! Batched vegetation and shadow draw helpers for `ForestBatch`.

use super::ForestBatch;
use crate::{forest::arena::ElementBucket, FrameStats};

impl ForestBatch {
    /// Draws one packed wood page (either prepass + lit or single-pass plain).
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn draw_wood(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        scene_group: &wgpu::BindGroup,
        table_group: &wgpu::BindGroup,
        shadow_group: &wgpu::BindGroup,
        wood_vertices: &wgpu::Buffer,
        packed_indices: &wgpu::Buffer,
        index_count: u32,
        prepass: bool,
        crossfade: bool,
    ) -> FrameStats {
        if index_count == 0 {
            return FrameStats::default();
        }
        pass.set_bind_group(0, scene_group, &[]);
        pass.set_bind_group(1, table_group, &[]);
        pass.set_bind_group(2, shadow_group, &[]);
        pass.set_vertex_buffer(0, wood_vertices.slice(..));
        pass.set_index_buffer(packed_indices.slice(..), wgpu::IndexFormat::Uint32);
        let calls = if prepass {
            let (depth, lit) = if crossfade {
                (&self.wood_depth_fade, &self.wood_lit_fade)
            } else {
                (&self.wood_depth, &self.wood_lit)
            };
            pass.set_pipeline(depth);
            pass.draw_indexed(0..index_count, 0, 0..1);
            pass.set_pipeline(lit);
            pass.draw_indexed(0..index_count, 0, 0..1);
            2
        } else {
            pass.set_pipeline(if crossfade {
                &self.wood_plain_fade
            } else {
                &self.wood_plain
            });
            pass.draw_indexed(0..index_count, 0, 0..1);
            1
        };
        FrameStats {
            draw_calls: calls,
            triangles: index_count / 3,
            instances: 1,
        }
    }

    /// Draws one batched foliage bucket at its coarsest level (`Level 0`).
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn draw_foliage(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        scene_group: &wgpu::BindGroup,
        table_group: &wgpu::BindGroup,
        shadow_group: &wgpu::BindGroup,
        batch_group: &wgpu::BindGroup,
        bucket: &ElementBucket,
        instance_count: u32,
        crossfade: bool,
    ) -> FrameStats {
        if instance_count == 0 || bucket.coarsest_range.is_empty() {
            return FrameStats::default();
        }
        let Some((pos, nrm, uv, idx)) = bucket.buffers() else {
            return FrameStats::default();
        };
        pass.set_bind_group(0, scene_group, &[]);
        pass.set_bind_group(1, table_group, &[]);
        pass.set_bind_group(2, shadow_group, &[]);
        pass.set_bind_group(3, batch_group, &[]);
        pass.set_vertex_buffer(0, pos.slice(..));
        pass.set_vertex_buffer(1, nrm.slice(..));
        pass.set_vertex_buffer(2, uv.slice(..));
        pass.set_index_buffer(idx.slice(..), wgpu::IndexFormat::Uint32);
        pass.set_pipeline(if crossfade {
            &self.foliage_plain_fade
        } else {
            &self.foliage_plain
        });
        pass.draw_indexed(bucket.coarsest_range.clone(), 0, 0..instance_count);
        let calls = 1;
        FrameStats {
            draw_calls: calls,
            triangles: bucket.coarsest_tris.saturating_mul(instance_count),
            instances: instance_count,
        }
    }

    /// Draws one packed wood page into the shared shadow map.
    pub(crate) fn draw_shadow_wood(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        light_group: &wgpu::BindGroup,
        shadow_trees_group: &wgpu::BindGroup,
        wood_vertices: &wgpu::Buffer,
        packed_indices: &wgpu::Buffer,
        index_count: u32,
    ) {
        if index_count == 0 {
            return;
        }
        pass.set_pipeline(&self.shadow_wood);
        pass.set_bind_group(0, light_group, &[]);
        pass.set_bind_group(1, shadow_trees_group, &[]);
        pass.set_vertex_buffer(0, wood_vertices.slice(..));
        pass.set_index_buffer(packed_indices.slice(..), wgpu::IndexFormat::Uint32);
        pass.draw_indexed(0..index_count, 0, 0..1);
    }

    /// Draws one batched foliage bucket into the shared shadow map.
    pub(crate) fn draw_shadow_foliage(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        light_group: &wgpu::BindGroup,
        shadow_trees_group: &wgpu::BindGroup,
        batch_group: &wgpu::BindGroup,
        bucket: &ElementBucket,
        instance_count: u32,
    ) {
        if instance_count == 0 || bucket.coarsest_range.is_empty() {
            return;
        }
        let Some((pos, _, _, idx)) = bucket.buffers() else {
            return;
        };
        pass.set_pipeline(&self.shadow_foliage);
        pass.set_bind_group(0, light_group, &[]);
        pass.set_bind_group(1, shadow_trees_group, &[]);
        pass.set_bind_group(2, batch_group, &[]);
        pass.set_vertex_buffer(0, pos.slice(..));
        pass.set_index_buffer(idx.slice(..), wgpu::IndexFormat::Uint32);
        pass.draw_indexed(bucket.coarsest_range.clone(), 0, 0..instance_count);
    }
}
