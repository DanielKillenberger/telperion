//! Compute and render pass recording helpers for `ForestRenderer`: Hero curve
//! surfacing, combined selection + batched packing, shared shadow map, and ONE
//! multisampled vegetation pass.
use crate::{
    curve,
    forest::{
        csm::{contained_in_near_cascade, NearCascadeUniform},
        passes::FrameContext,
        renderer::{ForestRenderer, ForestStats},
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

    #[allow(clippy::too_many_arguments)]
    pub(super) fn record_selection_and_pack(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        camera: &Camera,
        viewport: (u32, u32),
        heroes: &[usize],
        map: bool,
        near_map: bool,
        timestamps: Option<wgpu::ComputePassTimestampWrites<'_>>,
    ) {
        let mut selected: Vec<(usize, bool, u32)> = Vec::new();
        for &i in heroes {
            let local_camera = self.trees[i].placement.local_camera(camera);
            let Some(slot) = self.hero_pool.get_mut(i) else {
                continue;
            };
            // The requested prefix is part of the key, so a gliding crown
            // is selected again as its share rises (R4).
            let sel_key = (local_camera, viewport, slot.requested_prefix);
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
        let has_mirror = self
            .reflection
            .as_ref()
            .is_some_and(|m| m.active() && (m.foliage.dirty() || m.wood_dirty));
        let has_packs = self.foliage_selector.dirty()
            || self.curve_arena.dirty()
            || (map && self.shadow_state.dirty)
            || (near_map && self.near_shadow_state.dirty)
            || has_mirror;
        self.foliage_selector.clear_cursors(encoder);
        if let Some(mirror) = self.reflection.as_ref().filter(|m| m.active()) {
            mirror.foliage.clear_cursor(encoder);
        }
        if !selected.is_empty() || has_packs || timestamps.is_some() {
            {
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
                self.foliage_selector.dispatch(&mut pass);
                self.curve_arena.dispatch(&mut pass);
                if map {
                    self.shadow_state.dispatch_packs(
                        &self.gpu,
                        &mut pass,
                        &self.batch,
                        &self.wood_arena,
                    );
                }
                if near_map {
                    self.near_shadow_state.dispatch_packs(
                        &self.gpu,
                        &mut pass,
                        &self.batch,
                        &self.wood_arena,
                    );
                }
                if let Some(mirror) = self.reflection.as_ref().filter(|m| m.active()) {
                    mirror
                        .foliage
                        .dispatch(&self.foliage_selector.pipelines, &mut pass);
                    if mirror.wood_dirty {
                        for (p, pack) in mirror.wood_packs.iter().enumerate() {
                            if pack.index_count() == 0 {
                                continue;
                            }
                            if let Some(src) = self
                                .wood_arena
                                .page(p as u32)
                                .and_then(|pg| pg.indices_buffer())
                            {
                                self.batch
                                    .dispatch_pack_wood(&self.gpu, &mut pass, src, pack);
                            }
                        }
                    }
                }
            }
        }
        self.foliage_selector.finish(encoder);
        if let Some(mirror) = self.reflection.as_mut().filter(|m| m.active()) {
            mirror.foliage.finish(encoder);
        }
        self.curve_arena.finish(encoder);
    }

    pub(super) fn record_vegetation(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        ctx: &FrameContext<'_>,
        target: Target<'_>,
        mut timestamps: Option<wgpu::RenderPassTimestampWrites<'_>>,
        stats: &mut ForestStats,
    ) -> (u32, u32, u32, u32) {
        let mut veg_row = *ctx.row;
        if ctx.wide_shadow {
            // On wide forest shadow maps (texel >= 2 cm), use a tight 4-tap
            // rotated PCF kernel (1.0 texel) so wide valley shadows stay smooth
            // and solid without blocky single-tap edges.
            veg_row.shadow_filter_texels = 1.0;
        }
        let near_uniform = match ctx.near_light {
            Some(ref nl) => NearCascadeUniform::active(nl, ctx.row),
            None => NearCascadeUniform::dormant(),
        };
        self.csm.write_uniform(&self.gpu, &near_uniform);
        self.scene.set_frame_with_row(
            &self.gpu,
            &veg_row,
            ctx.camera,
            ctx.viewport,
            &ctx.light,
            View::Whole,
        );
        let hero_use_near: Vec<bool> = ctx
            .heroes
            .iter()
            .map(|&i| {
                ctx.near_light
                    .is_some_and(|nl| contained_in_near_cascade(self.trees[i].world_bounds, &nl))
            })
            .collect();
        for (&i, &use_near) in ctx.heroes.iter().zip(&hero_use_near) {
            if let Some(slot) = self.hero_pool.get(i) {
                let (hero_row, hero_light) = match (use_near, ctx.near_light) {
                    (true, Some(nl)) => {
                        let mut r = veg_row;
                        r.shadow_filter_texels = 1.0;
                        (r, nl)
                    }
                    _ => (veg_row, ctx.light),
                };
                self.trees[i].write_hero_scene_uniforms(
                    slot,
                    &self.gpu,
                    &hero_row,
                    ctx.camera,
                    ctx.viewport,
                    &hero_light,
                );
            }
        }

        // The creek's mirror is drawn first, in its own pass, which opens the
        // vegetation timing so the mirror's cost is counted with the frame's.
        let mut mirror_tris = 0u32;
        if self.reflection.as_ref().is_some_and(|m| m.active()) {
            let opening = timestamps
                .as_mut()
                .map(|w| wgpu::RenderPassTimestampWrites {
                    query_set: w.query_set,
                    beginning_of_pass_write_index: w.beginning_of_pass_write_index.take(),
                    end_of_pass_write_index: None,
                });
            mirror_tris = self.record_reflection(encoder, ctx, &veg_row, opening, stats);
        }

        let timestamps = timestamps.filter(|w| {
            w.beginning_of_pass_write_index.is_some() || w.end_of_pass_write_index.is_some()
        });
        let mut pass = pass(
            encoder,
            "forest vegetation",
            target,
            Some(self.scene.background(View::Whole)),
            timestamps,
        );
        self.scene.bind(&mut pass);
        self.shadow.bind(&mut pass);
        // Sculpted ground replaces the flat disc under the valley's clouded
        // sky; it is drawn after the trees so the depth they wrote keeps it
        // from shading what they cover.
        let valley = self.valley_parts();
        let room = match valley {
            Some((_, _, mirror)) => mirror.sky().draw(&mut pass, false),
            None => self.scene.draw(&mut pass, View::Whole, false),
        };
        stats.draw_calls += room.draw_calls;
        stats.triangles = stats.triangles.saturating_add(room.triangles);

        // Active Hero trees (already sorted front-to-back).
        for (&i, &use_near) in ctx.heroes.iter().zip(&hero_use_near) {
            let tree = &self.trees[i];
            if tree.hero_blend <= 0.001 {
                // On the opening/closing frame of a crossfade, Mid covers 100% of pixels.
                continue;
            }
            let Some(slot) = self.hero_pool.get(i) else {
                continue;
            };
            let (_, _, crossfade) = tree.hero_transition_weights();
            let bind_hero_shadow = |pass: &mut wgpu::RenderPass<'_>| {
                if use_near {
                    self.csm.bind_near_hero(pass);
                } else {
                    self.shadow.bind(pass);
                }
            };
            pass.set_bind_group(0, &slot.scene_group, &[]);
            bind_hero_shadow(&mut pass);
            let wind = slot.wind_gpu.group();
            let wood_stats = slot
                .wood_hero
                .as_ref()
                .map(|h| {
                    self.curve_draw
                        .draw_with_fade(&mut pass, h, tree.smooth_bark, wind, crossfade)
                })
                .unwrap_or_default();
            stats.draw_calls += wood_stats.draw_calls;
            stats.triangles = stats.triangles.saturating_add(wood_stats.triangles);

            bind_hero_shadow(&mut pass);
            draw_foliage_into(&slot.foliage, &mut pass, wind, crossfade, stats);
            if let (Some(organ), Some(group)) = (slot.organ.as_ref(), slot.organ_group.as_ref()) {
                pass.set_bind_group(0, group, &[]);
                bind_hero_shadow(&mut pass);
                draw_foliage_into(organ, &mut pass, wind, crossfade, stats);
            }
        }

        // Steady batched Mid/Far wood & foliage (zero-discard, full Early-Z),
        // followed by a tiny separate fade pass ONLY for the 1-2 fading trees.
        let mut curve_tris = 0u32;
        let mut foliage_inst = 0u32;
        let mut foliage_tris = 0u32;
        if let Some(table_group) = self.batch_state.table_group() {
            let scene_group = self.scene.bind_group();
            let shadow_group = self.csm.group();
            for (fol_pass, crossfade) in [
                (&self.foliage_selector.steady, false),
                (&self.foliage_selector.fade, true),
            ] {
                for (verts, indices, indirect_args, tris) in
                    self.curve_arena.draw_targets(crossfade)
                {
                    let drawn = self.batch.draw_wood_indirect(
                        &mut pass,
                        scene_group,
                        table_group,
                        shadow_group,
                        verts,
                        indices,
                        indirect_args,
                        tris,
                        crossfade,
                    );
                    stats.draw_calls += drawn.draw_calls;
                    stats.triangles = stats.triangles.saturating_add(drawn.triangles);
                    curve_tris = curve_tris.saturating_add(drawn.triangles);
                }
                let mut fallback_tris = 0u32;
                for (&(bucket_id, _), slot) in &fol_pass.slots {
                    if !slot.active() {
                        continue;
                    }
                    if let Some(bucket) = self.foliage_arena.bucket(bucket_id) {
                        let drawn = self.batch.draw_foliage_indirect(
                            &mut pass,
                            scene_group,
                            table_group,
                            shadow_group,
                            bucket,
                            slot,
                            crossfade,
                        );
                        stats.draw_calls += drawn.draw_calls;
                        fallback_tris = fallback_tris.saturating_add(drawn.triangles);
                    }
                }
                let (emitted_inst, emitted_tris) = fol_pass.reported_counts(fallback_tris);
                stats.foliage_instances = stats.foliage_instances.saturating_add(emitted_inst);
                stats.triangles = stats.triangles.saturating_add(emitted_tris);
                foliage_inst = foliage_inst.saturating_add(emitted_inst);
                foliage_tris = foliage_tris.saturating_add(emitted_tris);
            }
        }

        // The floor's undergrowth stands on the ground and in front of it,
        // so the ground after it shades only where none covers it.
        if let Some((growth, pipelines)) = self.undergrowth_parts() {
            growth.draw(
                pipelines,
                &mut pass,
                self.scene.bind_group(),
                self.csm.group(),
                stats,
            );
        }

        if let Some((terrain, pipelines, mirror)) = valley {
            self.scene.bind(&mut pass);
            pass.set_bind_group(2, self.csm.group(), &[]);
            pass.set_bind_group(3, mirror.group(), &[]);
            terrain.draw(pipelines, &mut pass);
            stats.draw_calls += 1;
            stats.triangles = stats.triangles.saturating_add(terrain.triangles());
        }
        (curve_tris, foliage_inst, foliage_tris, mirror_tris)
    }
}

fn draw_foliage_into(
    foliage: &crate::foliage::Foliage,
    pass: &mut wgpu::RenderPass<'_>,
    wind_group: &wgpu::BindGroup,
    crossfade: bool,
    stats: &mut ForestStats,
) {
    let drawn = foliage.draw_with_fade(pass, View::Whole, wind_group, crossfade);
    let active = foliage.active_instances();
    stats.draw_calls += drawn.draw_calls;
    stats.foliage_instances = stats.foliage_instances.saturating_add(active);
    stats.triangles = stats
        .triangles
        .saturating_add(foliage.finest_triangles().saturating_mul(active));
}
