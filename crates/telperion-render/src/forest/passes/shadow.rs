//! 2-Cascade shadow render pass recording for `ForestRenderer` (Cascade 1 wide
//! forest map + Cascade 0 texel-snapped near map).
use crate::{
    forest::{
        passes::FrameContext,
        renderer::ForestRenderer,
        tree::{shadow_foliage_stride, WoodCaster},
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
            let hero_stride = shadow_foliage_stride(ForestTier::Hero, ctx.stride, ctx.wide_shadow);
            for &i in ctx.heroes {
                if let Some(slot) = self.hero_pool.get(i) {
                    self.trees[i].write_hero_light_uniform(
                        slot,
                        &self.gpu,
                        ctx.row,
                        &ctx.light,
                        hero_stride,
                    );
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
        let hero_stride = shadow_foliage_stride(ForestTier::Hero, ctx.stride, ctx.wide_shadow);
        for &i in ctx.heroes {
            let Some(slot) = self.hero_pool.get(i) else {
                continue;
            };
            pass.set_bind_group(0, &slot.light_group, &[]);
            let wind = slot.wind_gpu.group();
            match self.trees[i].shadow_wood_kind(Some(slot), ForestTier::Hero, ctx.wide_shadow) {
                WoodCaster::Hero => {
                    if let Some(hero) = slot.wood_hero.as_ref() {
                        self.curve_draw.draw_shadow(&mut pass, hero, wind, false);
                    }
                }
                WoodCaster::HeroMid => {
                    if let Some(wood) = slot.wood_mid_shadow.as_ref() {
                        self.curve_draw.draw_static_shadow(&mut pass, wood, wind);
                    }
                }
                WoodCaster::Mid | WoodCaster::Far | WoodCaster::None => {}
            }
            slot.foliage.draw_shadow(&mut pass, hero_stride, wind);
        }

        if let Some(shadow_trees_group) = self.batch_state.shadow_trees_group() {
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
            for (&(bucket_id, _), slot) in &self.shadow_state.foliage_packs {
                let count = slot.pack.instance_count();
                if count == 0 {
                    continue;
                }
                if let (Some(bucket), Some(batch_group), Some((_, light_group))) = (
                    self.foliage_arena.bucket(bucket_id),
                    slot.group(),
                    self.shadow_state.bucket_lights.get(bucket_id as usize),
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
        const HERO_NEAR_STRIDE: u32 = 4;
        for &i in &self.near_shadow_state.near_heroes {
            if let Some(slot) = self.hero_pool.get(i) {
                self.trees[i].write_hero_near_light_uniform(
                    slot,
                    &self.gpu,
                    ctx.row,
                    near_light,
                    HERO_NEAR_STRIDE,
                );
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
            pass.set_bind_group(0, &slot.near_light_group, &[]);
            let wind = slot.wind_gpu.group();
            if let Some(wood) = slot.wood_mid_shadow.as_ref() {
                self.curve_draw.draw_static_shadow(&mut pass, wood, wind);
            }
            slot.foliage.draw_shadow(&mut pass, HERO_NEAR_STRIDE, wind);
        }
        if let Some(shadow_trees_group) = self.batch_state.shadow_trees_group() {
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
            for (&(bucket_id, _), slot) in &self.near_shadow_state.foliage_packs {
                let count = slot.pack.instance_count();
                if count == 0 {
                    continue;
                }
                if let (Some(bucket), Some(batch_group), Some((_, light_group))) = (
                    self.foliage_arena.bucket(bucket_id),
                    slot.group(),
                    self.near_shadow_state.bucket_lights.get(bucket_id as usize),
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
