//! 2-Cascade shadow render pass recording for `ForestRenderer` (Cascade 1 wide
//! forest map + Cascade 0 texel-snapped near map).
use crate::{
    forest::{
        arena::DETAIL_PAGE_FLAG, passes::FrameContext, renderer::ForestRenderer, tree::WoodCaster,
        ForestTier,
    },
    shadow::Light,
};

impl ForestRenderer {
    pub(super) fn record_shadow(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        ctx: &FrameContext<'_>,
        map: bool,
        near_map: bool,
        mut timestamps: Option<wgpu::RenderPassTimestampWrites<'_>>,
    ) {
        let wide_timestamps = if near_map && map {
            timestamps
                .as_mut()
                .map(|w| wgpu::RenderPassTimestampWrites {
                    query_set: w.query_set,
                    beginning_of_pass_write_index: w.beginning_of_pass_write_index.take(),
                    end_of_pass_write_index: None,
                })
        } else if !near_map {
            timestamps.take()
        } else {
            None
        };
        if map || wide_timestamps.is_some() {
            self.record_wide_shadow(encoder, ctx, map, !near_map, wide_timestamps);
        }
        if near_map {
            if let Some(near_light) = ctx.near_light {
                self.record_near_shadow(encoder, ctx, &near_light, timestamps);
            }
        }
    }

    fn record_wide_shadow(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        ctx: &FrameContext<'_>,
        map: bool,
        draw_stones: bool,
        timestamps: Option<wgpu::RenderPassTimestampWrites<'_>>,
    ) {
        if map {
            for &i in ctx.heroes {
                if let Some(slot) = self.hero_pool.get(i) {
                    self.trees[i].write_hero_light_uniform(slot, &self.gpu, ctx.row, &ctx.light);
                }
            }
        }
        if !map && timestamps.is_none() {
            return;
        }
        let mut pass = self.shadow.begin(encoder, map, timestamps);
        if !map {
            return;
        }
        if let Some((terrain, pipelines)) = self.terrain_parts() {
            terrain.draw_shadow(pipelines, &mut pass, &self.batch_light_group);
        }
        if draw_stones {
            if let Some((growth, pipelines)) = self.undergrowth_parts() {
                growth.draw_caster(pipelines, &mut pass, &self.batch_light_group);
            }
        }
        for &i in ctx.heroes {
            let Some(slot) = self.hero_pool.get(i) else {
                continue;
            };
            if matches!(
                self.trees[i].shadow_wood_kind(Some(slot), ForestTier::Hero, ctx.wide_shadow),
                WoodCaster::HeroMid | WoodCaster::HeroDetail
            ) {
                if let Some(wood) = slot.wood_mid_shadow.as_ref() {
                    pass.set_bind_group(0, &slot.light_group, &[]);
                    self.curve_draw
                        .draw_static_shadow(&mut pass, wood, slot.wind_gpu.group());
                }
            }
        }

        if let Some(shadow_trees_group) = self.batch_state.shadow_trees_group() {
            if !ctx.wide_shadow {
                for (verts, indices, args) in self.curve_arena.detail_draw_targets() {
                    self.batch.draw_shadow_wood_indirect(
                        &mut pass,
                        &self.batch_light_group,
                        shadow_trees_group,
                        verts,
                        indices,
                        args,
                    );
                }
            }
            for (p, pack) in self.shadow_state.wood_packs.iter().enumerate() {
                let count = pack.index_count();
                if count == 0 {
                    continue;
                }
                if let (Some(verts), Some(indices)) = (
                    self.wood_arena
                        .page(p as u32)
                        .and_then(|pg| pg.vertices_buffer()),
                    pack.indices_buffer(),
                ) {
                    self.batch.draw_shadow_wood(
                        &mut pass,
                        &self.batch_light_group,
                        shadow_trees_group,
                        verts,
                        indices,
                        count,
                    );
                }
            }
            for (&(bucket_id, page_key), slot) in &self.shadow_state.foliage_packs {
                let count = slot.pack.instance_count();
                if count == 0 {
                    continue;
                }
                let lights = if (page_key & DETAIL_PAGE_FLAG) != 0 {
                    &self.shadow_state.detail_bucket_lights
                } else {
                    &self.shadow_state.bucket_lights
                };
                if let (Some(bucket), Some(batch_group), Some((_, light_group))) = (
                    self.foliage_arena.bucket(bucket_id),
                    slot.group(),
                    lights.get(bucket_id as usize),
                ) {
                    self.batch.draw_shadow_foliage(
                        &mut pass,
                        light_group,
                        shadow_trees_group,
                        batch_group,
                        bucket,
                        count,
                    );
                }
            }
        }
    }

    fn record_near_shadow(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        ctx: &FrameContext<'_>,
        near_light: &Light,
        timestamps: Option<wgpu::RenderPassTimestampWrites<'_>>,
    ) {
        for &i in &self.near_shadow_state.near_heroes {
            if let Some(slot) = self.hero_pool.get(i) {
                self.trees[i].write_hero_near_light_uniform(slot, &self.gpu, ctx.row, near_light);
            }
        }
        let mut pass = self.csm.begin_near(encoder, true, timestamps);
        if let Some((terrain, pipelines)) = self.terrain_parts() {
            terrain.draw_shadow(
                pipelines,
                &mut pass,
                &self.near_shadow_state.batch_light_group,
            );
        }
        // The floor's stones throw crisp contact shadows near the eye.
        if let Some((growth, pipelines)) = self.undergrowth_parts() {
            growth.draw_caster(
                pipelines,
                &mut pass,
                &self.near_shadow_state.batch_light_group,
            );
        }
        for &i in &self.near_shadow_state.near_heroes {
            let Some(slot) = self.hero_pool.get(i) else {
                continue;
            };
            if let Some(wood) = slot.wood_mid_shadow.as_ref() {
                pass.set_bind_group(0, &slot.near_light_group, &[]);
                self.curve_draw
                    .draw_static_shadow(&mut pass, wood, slot.wind_gpu.group());
            }
        }
        if let Some(shadow_trees_group) = self.batch_state.shadow_trees_group() {
            for (verts, indices, args) in self.curve_arena.detail_draw_targets() {
                self.batch.draw_shadow_wood_indirect(
                    &mut pass,
                    &self.near_shadow_state.batch_light_group,
                    shadow_trees_group,
                    verts,
                    indices,
                    args,
                );
            }
            for (p, pack) in self.near_shadow_state.wood_packs.iter().enumerate() {
                let count = pack.index_count();
                if count == 0 {
                    continue;
                }
                if let (Some(verts), Some(indices)) = (
                    self.wood_arena
                        .page(p as u32)
                        .and_then(|pg| pg.vertices_buffer()),
                    pack.indices_buffer(),
                ) {
                    self.batch.draw_shadow_wood(
                        &mut pass,
                        &self.near_shadow_state.batch_light_group,
                        shadow_trees_group,
                        verts,
                        indices,
                        count,
                    );
                }
            }
            for (&(bucket_id, page_key), slot) in &self.near_shadow_state.foliage_packs {
                let count = slot.pack.instance_count();
                if count == 0 {
                    continue;
                }
                let lights = if (page_key & DETAIL_PAGE_FLAG) != 0 {
                    &self.near_shadow_state.detail_bucket_lights
                } else {
                    &self.near_shadow_state.bucket_lights
                };
                if let (Some(bucket), Some(batch_group), Some((_, light_group))) = (
                    self.foliage_arena.bucket(bucket_id),
                    slot.group(),
                    lights.get(bucket_id as usize),
                ) {
                    self.batch.draw_shadow_foliage(
                        &mut pass,
                        light_group,
                        shadow_trees_group,
                        batch_group,
                        bucket,
                        count,
                    );
                }
            }
        }
    }
}
