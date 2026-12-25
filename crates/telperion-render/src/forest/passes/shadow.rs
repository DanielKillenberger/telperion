//! 2-Cascade shadow render pass recording for `ForestRenderer` (Cascade 1 wide
//! forest map + Cascade 0 texel-snapped near map).
use crate::forest::{arena::DETAIL_PAGE_FLAG, renderer::ForestRenderer, shadow_pack::ShadowState};

impl ForestRenderer {
    pub(super) fn record_shadow(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        ctx: &super::FrameContext,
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
            let mut pass = self.shadow.begin(encoder, map, wide_timestamps);
            if map {
                self.draw_casters(
                    &mut pass,
                    &self.shadow_state,
                    &self.batch_light_group,
                    !near_map,
                );
                self.draw_fruit(&mut pass, ctx.heroes, &ctx.light, false, ctx.wide_shadow);
            }
        }
        if near_map {
            let mut pass = self.csm.begin_near(encoder, true, timestamps);
            self.draw_casters(
                &mut pass,
                &self.near_shadow_state,
                &self.near_shadow_state.batch_light_group,
                true,
            );
            if let Some(light) = &ctx.near_light {
                self.draw_fruit(&mut pass, ctx.heroes, light, true, false);
            }
        }
    }

    fn draw_fruit(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        heroes: &[usize],
        light: &crate::SunLight,
        near: bool,
        at_rest: bool,
    ) {
        for &i in heroes.iter().filter(|&&i| !self.felling.cut(i)) {
            let Some(slot) = self.hero_pool.get(i) else {
                continue;
            };
            let (Some(organ), Some(group)) = (&slot.organ, &slot.organ_group) else {
                continue;
            };
            if organ.casts_fruit() {
                let local = self.trees[i].placement.local_light(light);
                pass.set_bind_group(0, group, &[]);
                organ.draw_fruit_shadow(
                    &self.gpu,
                    pass,
                    &local,
                    near,
                    at_rest,
                    self.wind_pool.organ_group(),
                );
            }
        }
    }

    fn draw_casters(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        state: &ShadowState,
        light: &wgpu::BindGroup,
        draw_stones: bool,
    ) {
        if let Some((terrain, pipelines)) = self.terrain_parts() {
            terrain.draw_shadow(pipelines, pass, light);
        }
        if draw_stones {
            if let Some((growth, pipelines)) = self.undergrowth_parts() {
                growth.draw_caster(pipelines, pass, light);
            }
        }
        if let Some(table_group) = self.batch_state.table_group() {
            pass.set_bind_group(2, &self.atlas.carvings.caster, &[]);
            crate::probe::begin(pass, if draw_stones { "near shadow wood" } else { "wide shadow wood" });
            if let Some((_, detail)) = &state.detail_light {
                for (verts, indices, args) in self.curve_arena.detail_draw_targets() {
                    self.batch.draw_shadow_wood_indirect(
                        pass,
                        detail,
                        table_group,
                        verts,
                        indices,
                        args,
                    );
                }
            }
            for (p, pack) in state.wood_packs.iter().enumerate() {
                let count = pack.index_count();
                if count == 0 || crate::probe::off("shadow wood") {
                    continue;
                }
                if let (Some(verts), Some(indices)) = (
                    self.wood_arena
                        .page(p as u32)
                        .and_then(|pg| pg.vertices_buffer()),
                    self.wood_arena
                        .page(p as u32)
                        .and_then(|pg| pg.indices_buffer()),
                ) {
                    self.batch
                        .draw_shadow_wood(pass, light, table_group, verts, indices, pack);
                }
            }
            crate::probe::end(pass);
            crate::probe::begin(pass, if draw_stones { "near shadow leaf" } else { "wide shadow leaf" });
            for (&(bucket_id, page_key), slot) in &state.foliage_packs {
                let count = slot.pack.instance_count();
                if count == 0 || crate::probe::off("shadow leaves") {
                    continue;
                }
                let lights = if (page_key & DETAIL_PAGE_FLAG) != 0 {
                    &state.detail_bucket_lights
                } else {
                    &state.bucket_lights
                };
                if let (Some(bucket), Some(batch_group), Some((_, light_group))) = (
                    self.foliage_arena.bucket(bucket_id),
                    slot.group(),
                    lights.get(bucket_id as usize),
                ) {
                    self.batch.draw_shadow_foliage(
                        pass,
                        light_group,
                        table_group,
                        batch_group,
                        bucket,
                        &self.atlas.cutout,
                        count,
                    );
                }
            }
            crate::probe::end(pass);
        }
    }
}
