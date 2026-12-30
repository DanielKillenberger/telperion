//! Compute and render pass recording helpers for `ForestRenderer`: unified
//! foliage selection + batched packing, unified wood curve tessellation,
//! and ONE multisampled vegetation pass.
use crate::{
    forest::{
        csm::{contained_in_near_cascade, NearCascadeUniform},
        passes::FrameContext,
        renderer::{ForestRenderer, ForestStats},
        undergrowth::PatchView,
    },
    pass::{pass_depth_only, Target},
    view::View,
    Camera,
};

impl ForestRenderer {
    pub(super) fn record_curve_tessellation(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        timestamps: Option<wgpu::ComputePassTimestampWrites<'_>>,
    ) {
        if self.curve_arena.dirty() || timestamps.is_some() {
            self.curve_arena.clear_cursor(encoder);
            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                label: Some("forest wood curve tessellation"),
                timestamp_writes: timestamps,
            });
            self.curve_arena.dispatch(&mut pass);
        }
        self.curve_arena.finish(encoder);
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
        let mut selected_organs: Vec<(usize, u32)> = Vec::new();
        // A cut tree's flowers are not drawn: their own pass has no hinge.
        for &i in heroes.iter().filter(|&&i| !self.felling.cut(i)) {
            let Some(slot) = self.hero_pool.get_mut(i) else {
                continue;
            };
            if let Some(organ) = slot.organ.as_mut() {
                let local_camera = self.trees[i].placement.local_camera(camera);
                if let Some(active) =
                    organ.prepare_dispatch(&self.gpu, encoder, &local_camera, viewport, View::Whole)
                {
                    selected_organs.push((i, active));
                }
            }
        }
        let has_mirror = self
            .reflection
            .as_ref()
            .is_some_and(|m| m.active() && m.foliage.dirty());
        let has_packs = self.foliage_selector.dirty()
            || self.foliage_selector.records()
            || (map && self.shadow_state.dirty)
            || (near_map && self.near_shadow_state.dirty)
            || has_mirror;
        self.foliage_selector.clear_cursors(encoder);
        if let Some(mirror) = self.reflection.as_ref().filter(|m| m.active()) {
            mirror.foliage.clear_cursor(encoder);
        }
        if !selected_organs.is_empty() || has_packs || timestamps.is_some() {
            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                label: Some("forest selection and pack"),
                timestamp_writes: timestamps,
            });
            for &(i, active) in &selected_organs {
                if let Some(organ) = self.hero_pool.get(i).and_then(|s| s.organ.as_ref()) {
                    organ.dispatch_into_pass(&self.gpu, &mut pass, active);
                }
            }
            self.foliage_selector.dispatch(&mut pass);
            if let Some(tables) = self.batch_state.table_group() {
                self.foliage_selector
                    .record(&mut pass, self.scene.bind_group(), tables);
            }
            if map {
                self.shadow_state
                    .dispatch_packs(&self.gpu, &mut pass, &self.batch);
            }
            if near_map {
                self.near_shadow_state
                    .dispatch_packs(&self.gpu, &mut pass, &self.batch);
            }
            if let Some(mirror) = self.reflection.as_ref().filter(|m| m.active()) {
                mirror
                    .foliage
                    .dispatch(&self.foliage_selector.pipelines, &mut pass);
            }
        }
        self.foliage_selector.finish(encoder);
        if let Some(mirror) = self.reflection.as_mut().filter(|m| m.active()) {
            mirror.foliage.finish(encoder);
        }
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
            if let Some(slot) = self.hero_pool.get(i).filter(|s| s.organ.is_some()) {
                let (hero_row, hero_light) = match (use_near, ctx.near_light) {
                    (true, Some(nl)) => {
                        let mut r = veg_row;
                        r.shadow_filter_texels = 1.0;
                        (r, nl)
                    }
                    _ => (veg_row, ctx.light),
                };
                self.trees[i].write_hero_organ_uniforms(
                    slot,
                    &self.gpu,
                    &hero_row,
                    ctx.camera,
                    ctx.viewport,
                    &hero_light,
                    &self.scene,
                    &self.gpu_table.trees()[i],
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

        let mut timestamps = timestamps;
        let mut take_open = || {
            let w = timestamps.as_mut()?;
            let begin = w.beginning_of_pass_write_index.take()?;
            Some(wgpu::RenderPassTimestampWrites {
                query_set: w.query_set,
                beginning_of_pass_write_index: Some(begin),
                end_of_pass_write_index: None,
            })
        };
        let valley = self.valley_parts();

        let woodland = self.scene.bank_side != 0.;
        // Lightweight depth prepass (ground/terrain + wood) followed by half-res
        // GTAO + screen-space sun contact shadows before lit shading.
        {
            let mut depth_p = pass_depth_only(
                encoder,
                "forest depth prepass",
                target.depth,
                wgpu::LoadOp::Clear(1.0),
                take_open(),
            );
            #[cfg(test)]
            self.count(&mut depth_p, "depth");
            let scene_white = self.scene.bind_group_white();
            depth_p.set_bind_group(0, scene_white, &[]);
            self.shadow.bind(&mut depth_p);
            if let Some((terrain, pipelines, mirror)) = valley {
                depth_p.set_bind_group(2, self.csm.group(), &[]);
                depth_p.set_bind_group(3, mirror.group(), &[]);
                terrain.draw_depth(pipelines, &mut depth_p);
                stats.draw_calls += 1;
            } else {
                let pre_floor = self.scene.draw_depth_only(&mut depth_p, false);
                stats.draw_calls += pre_floor.draw_calls;
            }
            if let Some(table_group) = self.batch_state.table_group() {
                let shadow_group = self.csm.group();
                for crossfade in [false, true] {
                    for (verts, indices, indirect_args, _) in
                        self.curve_arena.draw_targets(crossfade)
                    {
                        self.batch.draw_wood_depth_indirect(
                            &mut depth_p,
                            scene_white,
                            table_group,
                            shadow_group,
                            verts,
                            indices,
                            indirect_args,
                            self.gpu_table.exfoliating(),
                            crossfade,
                        );
                        stats.draw_calls += 1;
                    }
                }
            }
            if woodland {
                if let Some((growth, pipelines)) = self.undergrowth_parts() {
                    depth_p.set_bind_group(0, scene_white, &[]);
                    depth_p.set_bind_group(2, self.csm.group(), &[]);
                    growth.draw_depth(pipelines, &mut depth_p, stats);
                }
            }
            #[cfg(test)]
            self.counted(&mut depth_p);
        }
        // Woodland fronds overlap within a few centimetres. Include their
        // actual depth in the trace, without another pass over the leaves.
        if woodland {
            self.record_leaf_depth(encoder, target, stats);
        }
        self.scene.record_ssao(encoder);
        if !woodland {
            self.record_leaf_depth(encoder, target, stats);
        }

        let timestamps = timestamps.filter(|w| {
            w.beginning_of_pass_write_index.is_some() || w.end_of_pass_write_index.is_some()
        });
        let mut pass = crate::pass::pass_load_depth(
            encoder,
            "forest vegetation",
            target,
            Some(self.scene.background(View::Whole)),
            timestamps,
        );
        #[cfg(test)]
        self.count(&mut pass, "lit");
        self.scene.bind(&mut pass);
        self.shadow.bind(&mut pass);
        // Sculpted ground replaces the flat disc under the valley's clouded
        // sky; it is drawn after the trees so the depth they wrote keeps it
        // from shading what they cover.
        let room = match valley {
            Some((_, _, mirror)) => mirror.sky().draw(&mut pass, false),
            None => self.scene.draw(&mut pass, View::Whole, false),
        };
        stats.draw_calls += room.draw_calls;
        stats.triangles = stats.triangles.saturating_add(room.triangles);

        // Optional flowering organs on promoted detail trees (wood and leaves
        // draw through the unified ForestCurveArena + ForestFoliageSelector passes).
        for (&i, &use_near) in ctx.heroes.iter().zip(&hero_use_near) {
            let grown = self.trees[i].detail_blend > 0.0 && !self.felling.cut(i);
            let Some(slot) = self.hero_pool.get(i).filter(|_| grown) else {
                continue;
            };
            if let (Some(organ), Some(group)) = (slot.organ.as_ref(), slot.organ_group.as_ref()) {
                pass.set_bind_group(0, group, &[]);
                if use_near {
                    self.csm.bind_near_hero(&mut pass);
                } else {
                    self.shadow.bind(&mut pass);
                }
                draw_foliage_into(organ, &mut pass, self.wind_pool.organ_group(), false, stats);
            }
        }

        // Steady batched Mid/Far wood & foliage, whose depth is all written,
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
                // Wood has already written its exact depth. Let the fading
                // leaves fill nearer samples before spending bark lighting on
                // the remaining visible wood.
                let mut fallback_tris = 0u32;
                for (&(bucket_id, _), slot) in &fol_pass.slots {
                    if !slot.active() {
                        continue;
                    }
                    if let Some(bucket) = self.foliage_arena.bucket(bucket_id) {
                        let drawn = self.batch.draw_foliage_indirect(
                            &mut pass,
                            [scene_group, table_group, shadow_group],
                            bucket,
                            slot,
                            self.gpu_table.pubescent(),
                            crossfade,
                        );
                        stats.draw_calls += drawn.draw_calls;
                        fallback_tris = fallback_tris.saturating_add(drawn.triangles);
                    }
                }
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
                        self.gpu_table.exfoliating(),
                        crossfade,
                    );
                    stats.draw_calls += drawn.draw_calls;
                    stats.triangles = stats.triangles.saturating_add(drawn.triangles);
                    curve_tris = curve_tris.saturating_add(drawn.triangles);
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
                &PatchView::new(
                    ctx.camera,
                    ctx.viewport,
                    self.scene.pixel_offset == [0.; 2] && ctx.row.wind_strength == 0.,
                ),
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
        #[cfg(test)]
        self.counted(&mut pass);
        (curve_tris, foliage_inst, foliage_tris, mirror_tris)
    }

    /// Writes which samples the leaves cover before any of them is shaded, so
    /// that each is shaded once however many leaves lie behind it. Those drawn
    /// in one round are not among them. Only a woodland floor includes
    /// these leaves in the occlusion buffer.
    fn record_leaf_depth(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        target: Target<'_>,
        stats: &mut ForestStats,
    ) {
        if !self.batch.prepass_leaves() {
            return;
        }
        let Some(tables) = self.batch_state.table_group() else {
            return;
        };
        let load = wgpu::LoadOp::Load;
        let mut pass = pass_depth_only(encoder, "forest leaf depth", target.depth, load, None);
        #[cfg(test)]
        self.count(&mut pass, "leaf depth");
        let groups = [self.scene.bind_group(), tables, self.csm.group()];
        for (&(bucket, _), slot) in &self.foliage_selector.steady.slots {
            if let Some(bucket) = self.foliage_arena.bucket(bucket) {
                let drawn = self
                    .batch
                    .draw_foliage_depth(&mut pass, groups, bucket, slot);
                stats.draw_calls += drawn.draw_calls;
            }
        }
        #[cfg(test)]
        self.counted(&mut pass);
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
