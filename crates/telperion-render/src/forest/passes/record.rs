//! Compute and render pass recording helpers for `ForestRenderer`: Hero curve
//! surfacing, combined selection + batched packing, shared shadow map, and ONE
//! multisampled vegetation pass.
use crate::{
    curve,
    forest::{
        passes::FrameContext,
        renderer::{ForestRenderer, ForestStats},
        tree::{shadow_foliage_stride, WoodCaster},
        ForestTier,
    },
    pass::{pass, Target},
    view::View,
    Camera,
};

impl ForestRenderer {
    pub(super) fn record_surfacing(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        heroes: &[usize],
        side: curve::Side,
        timestamps: Option<wgpu::ComputePassTimestampWrites<'_>>,
    ) {
        let mut ready = Vec::with_capacity(heroes.len());
        for &i in heroes {
            if let Some(hero) = self.hero_pool.get(i).and_then(|s| s.wood_hero.as_ref()) {
                if hero.prepare_surface(&self.gpu, encoder, side) {
                    ready.push(i);
                }
            }
        }
        if !ready.is_empty() || timestamps.is_some() {
            let label = match side {
                curve::Side::Sun => "forest sun surfacing",
                curve::Side::Camera => "forest surfacing",
            };
            {
                let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                    label: Some(label),
                    timestamp_writes: timestamps,
                });
                for &i in &ready {
                    if let Some(hero) = self.hero_pool.get(i).and_then(|s| s.wood_hero.as_ref()) {
                        hero.surface_into_pass(&self.gpu, &mut pass, side);
                    }
                }
            }
            for &i in &ready {
                if let Some(hero) = self.hero_pool.get_mut(i).and_then(|s| s.wood_hero.as_mut()) {
                    hero.finish_surface(encoder, side);
                }
            }
        }
    }

    pub(super) fn record_selection_and_pack(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        camera: &Camera,
        viewport: (u32, u32),
        heroes: &[usize],
        map: bool,
        timestamps: Option<wgpu::ComputePassTimestampWrites<'_>>,
    ) {
        let mut selected: Vec<(usize, bool, u32)> = Vec::new();
        for &i in heroes {
            let local_camera = self.trees[i].placement.local_camera(camera);
            let sel_key = (local_camera, viewport, None);
            let Some(slot) = self.hero_pool.get_mut(i) else {
                continue;
            };
            if slot.last_selection == Some(sel_key) {
                continue;
            }
            if let Some(active) = slot.foliage.prepare_dispatch(
                &self.gpu,
                encoder,
                &local_camera,
                viewport,
                View::Whole,
            ) {
                selected.push((i, false, active));
            }
            if let Some(organ) = slot.organ.as_mut() {
                if let Some(active) =
                    organ.prepare_dispatch(&self.gpu, encoder, &local_camera, viewport, View::Whole)
                {
                    selected.push((i, true, active));
                }
            }
            slot.last_selection = Some(sel_key);
        }
        let has_packs = self.batch_state.veg_dirty || (map && self.shadow_state.dirty);
        if !selected.is_empty() || has_packs || timestamps.is_some() {
            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                label: Some("forest selection and pack"),
                timestamp_writes: timestamps,
            });
            for &(i, is_organ, active) in &selected {
                if let Some(slot) = self.hero_pool.get(i) {
                    if is_organ {
                        if let Some(organ) = slot.organ.as_ref() {
                            organ.dispatch_into_pass(&self.gpu, &mut pass, active);
                        }
                    } else {
                        slot.foliage
                            .dispatch_into_pass(&self.gpu, &mut pass, active);
                    }
                }
            }
            self.batch_state.dispatch_veg_packs(
                &self.gpu,
                &mut pass,
                &self.batch,
                &self.wood_arena,
            );
            if map {
                self.shadow_state.dispatch_packs(
                    &self.gpu,
                    &mut pass,
                    &self.batch,
                    &self.wood_arena,
                );
            }
        }
    }

    pub(super) fn record_shadow(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        ctx: &FrameContext<'_>,
        map: bool,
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

    pub(super) fn record_vegetation(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        ctx: &FrameContext<'_>,
        target: Target<'_>,
        timestamps: Option<wgpu::RenderPassTimestampWrites<'_>>,
        stats: &mut ForestStats,
    ) {
        let mut veg_row = *ctx.row;
        if ctx.wide_shadow {
            // On wide forest shadow maps (texel >= 2 cm), use hardware 2x2 linear
            // comparison (radius 0) so Hero trees, batched crowns, and ground stay
            // crisp without multi-tap texture stalls.
            veg_row.shadow_filter_texels = 0.0;
        }
        self.scene.set_frame_with_row(
            &self.gpu,
            &veg_row,
            ctx.camera,
            ctx.viewport,
            &ctx.light,
            View::Whole,
        );
        for &i in ctx.heroes {
            if let Some(slot) = self.hero_pool.get(i) {
                self.trees[i].write_hero_scene_uniforms(
                    slot,
                    &self.gpu,
                    &veg_row,
                    ctx.camera,
                    ctx.viewport,
                    &ctx.light,
                );
            }
        }

        let mut pass = pass(
            encoder,
            "forest vegetation",
            target,
            Some(self.scene.background(View::Whole)),
            timestamps,
        );
        self.scene.bind(&mut pass);
        self.shadow.bind(&mut pass);
        // Sculpted ground replaces the flat disc; it is drawn after the trees
        // so the depth they wrote keeps it from shading what they cover.
        let terrain = self.terrain_parts();
        let room = match terrain {
            Some(_) => self.scene.draw_sky(&mut pass),
            None => self.scene.draw(&mut pass, View::Whole, false),
        };
        stats.draw_calls += room.draw_calls;
        stats.triangles = stats.triangles.saturating_add(room.triangles);

        // Active Hero trees (already sorted front-to-back).
        for &i in ctx.heroes {
            let tree = &self.trees[i];
            let Some(slot) = self.hero_pool.get(i) else {
                continue;
            };
            pass.set_bind_group(0, &slot.scene_group, &[]);
            self.shadow.bind(&mut pass);
            let wind = slot.wind_gpu.group();
            let wood_stats = slot
                .wood_hero
                .as_ref()
                .map(|h| self.curve_draw.draw(&mut pass, h, tree.smooth_bark, wind))
                .unwrap_or_default();
            stats.draw_calls += wood_stats.draw_calls;
            stats.triangles = stats.triangles.saturating_add(wood_stats.triangles);

            self.shadow.bind(&mut pass);
            draw_foliage_into(&slot.foliage, &mut pass, wind, stats);
            if let (Some(organ), Some(group)) = (slot.organ.as_ref(), slot.organ_group.as_ref()) {
                pass.set_bind_group(0, group, &[]);
                self.shadow.bind(&mut pass);
                draw_foliage_into(organ, &mut pass, wind, stats);
            }
        }

        // Batched non-Hero wood (single-pass opaque) & foliage (depth-prepassed).
        if let Some(table_group) = self.batch_state.table_group() {
            let scene_group = self.scene.bind_group();
            let shadow_group = self.shadow.sampled();
            for (p, pack) in self.batch_state.veg_wood_packs.iter().enumerate() {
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
                    let drawn = self.batch.draw_wood(
                        &mut pass,
                        scene_group,
                        table_group,
                        shadow_group,
                        verts,
                        indices,
                        count,
                        false,
                    );
                    stats.draw_calls += drawn.draw_calls;
                    stats.triangles = stats.triangles.saturating_add(drawn.triangles);
                }
            }
            for (&(bucket_id, _), slot) in &self.batch_state.veg_foliage_packs {
                let count = slot.pack.instance_count();
                if count == 0 {
                    continue;
                }
                if let (Some(bucket), Some(batch_group)) =
                    (self.foliage_arena.bucket(bucket_id), slot.group())
                {
                    let drawn = self.batch.draw_foliage(
                        &mut pass,
                        scene_group,
                        table_group,
                        shadow_group,
                        batch_group,
                        bucket,
                        count,
                    );
                    stats.draw_calls += drawn.draw_calls;
                    stats.triangles = stats.triangles.saturating_add(drawn.triangles);
                    stats.foliage_instances =
                        stats.foliage_instances.saturating_add(drawn.instances);
                }
            }
        }

        if let Some((terrain, pipelines)) = terrain {
            self.scene.bind(&mut pass);
            self.shadow.bind(&mut pass);
            terrain.draw(pipelines, &mut pass);
            stats.draw_calls += 1;
            stats.triangles = stats.triangles.saturating_add(terrain.triangles());
        }
    }
}

fn draw_foliage_into(
    foliage: &crate::foliage::Foliage,
    pass: &mut wgpu::RenderPass<'_>,
    wind_group: &wgpu::BindGroup,
    stats: &mut ForestStats,
) {
    let drawn = foliage.draw(pass, View::Whole, wind_group);
    let active = foliage.active_instances();
    stats.draw_calls += drawn.draw_calls;
    stats.foliage_instances = stats.foliage_instances.saturating_add(active);
    stats.triangles = stats
        .triangles
        .saturating_add(foliage.finest_triangles().saturating_mul(active));
}
