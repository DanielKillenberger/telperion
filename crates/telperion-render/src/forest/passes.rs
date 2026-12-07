//! Shared-pass GPU recording for `ForestRenderer`: surfacing, selection,
//! shared shadow map, and multisampled vegetation passes.
use crate::{
    curve,
    forest::{
        renderer::{ForestRenderer, ForestStats},
        tree::WoodCaster,
        ForestTier,
    },
    pass::{pass, Target},
    shadow::{self, Light},
    view::View,
    Camera, Timed,
};

impl ForestRenderer {
    pub(super) fn draw_with(
        &mut self,
        camera: &Camera,
        viewport: (u32, u32),
        target: Target<'_>,
        timed: Option<Timed<'_>>,
    ) -> ForestStats {
        self.recover_from_error();
        let scopes = self.gpu.scopes();
        let (vegetation_writes, selection_writes, shadow_writes, surfacing_writes) = match timed {
            Some(t) => (
                Some(t.vegetation),
                Some(t.selection),
                Some(t.shadow),
                Some(t.surfacing),
            ),
            None => (None, None, None, None),
        };

        let world_row = *self.scene.row();
        if world_row.wind_strength > 0.0 {
            for tree in &mut self.trees {
                tree.ensure_wind_maps(&self.gpu);
            }
        }

        // 1. Classify every tree and apply its tier foliage prefix.
        let mut stats = ForestStats::default();
        let mut tiers = Vec::with_capacity(self.trees.len());
        let mut casters = Vec::with_capacity(self.trees.len());
        for tree in &mut self.trees {
            let tier = self.policy.classify(tree.world_bounds, camera, viewport);
            tree.last_tier = tier;
            tree.foliage.set_prefix(self.policy.prefix_for(tier));
            match tier {
                ForestTier::Hero => stats.hero_trees += 1,
                ForestTier::Mid => stats.mid_trees += 1,
                ForestTier::Far => stats.far_trees += 1,
                ForestTier::Culled => stats.culled_trees += 1,
            }
            tiers.push(tier);
            casters.push(tree.world_bounds);
        }

        // 2. Fit shared world light and Hero curve budgets before planning shadows.
        let world_light = shadow::light(&world_row, &casters);
        let stride = world_row.caster_stride as u32;
        let fitted_heroes = self.fit_heroes(camera, viewport, &world_light, &tiers);
        let map = self.plan_shadow(&world_row, world_light, stride, &tiers);

        let mut encoder = self.gpu.encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("forest frame"),
        });

        // 3. Selection pass (ONE compute pass across all visible trees).
        self.record_selection(&mut encoder, camera, viewport, &tiers, selection_writes);

        // 4. Shadow phase: Hero `Side::Sun` surfacing, then shared 2048×2048 depth pass.
        let (mut sun_writes, mut shadow_writes) = (None, shadow_writes);
        let sun_surface = map && !fitted_heroes.is_empty();
        if let (true, Some(w)) = (sun_surface, shadow_writes.as_mut()) {
            sun_writes = Some(wgpu::ComputePassTimestampWrites {
                query_set: w.query_set,
                beginning_of_pass_write_index: w.beginning_of_pass_write_index.take(),
                end_of_pass_write_index: None,
            });
        }
        if sun_surface {
            self.record_surfacing(&mut encoder, &fitted_heroes, curve::Side::Sun, sun_writes);
        }
        self.record_shadow(
            &mut encoder,
            &world_row,
            &world_light,
            stride,
            &tiers,
            map,
            shadow_writes,
        );

        // 5. Camera surfacing pass (ONE compute pass across visible Hero trees, reusing `shared`).
        self.record_surfacing(
            &mut encoder,
            &fitted_heroes,
            curve::Side::Camera,
            surfacing_writes,
        );

        // 6. Vegetation pass (ONE multisampled pass: sky + ground once, then visible trees).
        self.record_vegetation(
            &mut encoder,
            camera,
            viewport,
            target,
            &world_row,
            &world_light,
            &tiers,
            vegetation_writes,
            &mut stats,
        );

        self.gpu.submit([encoder.finish()]);
        for &i in &fitted_heroes {
            if let Some(hero) = self.trees[i].wood_hero.as_mut() {
                hero.submitted();
            }
        }
        self.gpu.watch(scopes, self.frame_failed.clone());
        stats
    }

    fn fit_heroes(
        &mut self,
        camera: &Camera,
        viewport: (u32, u32),
        world_light: &Light,
        tiers: &[ForestTier],
    ) -> Vec<usize> {
        let mut fitted = Vec::new();
        let mut sun_remade_any = false;
        for (i, (tree, &tier)) in self.trees.iter_mut().zip(tiers).enumerate() {
            if tier != ForestTier::Hero {
                continue;
            }
            let Some(hero) = tree.wood_hero.as_mut() else {
                continue;
            };
            let local_camera = tree.placement.local_camera(camera);
            let local_light = tree.placement.local_light(world_light);
            if let Some(sun_remade) = hero.fit(&self.gpu, &local_camera, viewport, &local_light) {
                sun_remade_any |= sun_remade;
                fitted.push(i);
            }
        }
        if sun_remade_any {
            self.invalidate_shadow();
        }
        fitted
    }

    fn record_surfacing(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        heroes: &[usize],
        side: curve::Side,
        timestamps: Option<wgpu::ComputePassTimestampWrites<'_>>,
    ) {
        let mut ready = Vec::with_capacity(heroes.len());
        for &i in heroes {
            if let Some(hero) = self.trees[i].wood_hero.as_ref() {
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
                    if let Some(hero) = self.trees[i].wood_hero.as_ref() {
                        hero.surface_into_pass(&self.gpu, &mut pass, side);
                    }
                }
            }
            for &i in &ready {
                if let Some(hero) = self.trees[i].wood_hero.as_mut() {
                    hero.finish_surface(encoder, side);
                }
            }
        }
    }

    fn record_selection(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        camera: &Camera,
        viewport: (u32, u32),
        tiers: &[ForestTier],
        timestamps: Option<wgpu::ComputePassTimestampWrites<'_>>,
    ) {
        let mut selected: Vec<(usize, bool, u32)> = Vec::new();
        for (i, (tree, &tier)) in self.trees.iter_mut().zip(tiers).enumerate() {
            if tier == ForestTier::Culled {
                continue;
            }
            let local_camera = tree.placement.local_camera(camera);
            if let Some(active) = tree.foliage.prepare_dispatch(
                &self.gpu,
                encoder,
                &local_camera,
                viewport,
                View::Whole,
            ) {
                selected.push((i, false, active));
            }
            if matches!(tier, ForestTier::Hero | ForestTier::Mid) {
                if let Some(organ) = tree.organ.as_mut() {
                    if let Some(active) = organ.prepare_dispatch(
                        &self.gpu,
                        encoder,
                        &local_camera,
                        viewport,
                        View::Whole,
                    ) {
                        selected.push((i, true, active));
                    }
                }
            }
        }
        if !selected.is_empty() || timestamps.is_some() {
            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                label: Some("forest selection"),
                timestamp_writes: timestamps,
            });
            for &(i, is_organ, active) in &selected {
                if is_organ {
                    if let Some(organ) = self.trees[i].organ.as_ref() {
                        organ.dispatch_into_pass(&self.gpu, &mut pass, active);
                    }
                } else {
                    self.trees[i]
                        .foliage
                        .dispatch_into_pass(&self.gpu, &mut pass, active);
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn record_shadow(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        world_row: &crate::SceneRow,
        world_light: &Light,
        stride: u32,
        tiers: &[ForestTier],
        map: bool,
        timestamps: Option<wgpu::RenderPassTimestampWrites<'_>>,
    ) {
        if map {
            for tree in &self.trees {
                tree.write_light_uniform(&self.gpu, world_row, world_light, stride);
            }
        }
        if map || timestamps.is_some() {
            let mut pass = self.shadow.begin(encoder, map, timestamps);
            if map {
                for (tree, &tier) in self.trees.iter().zip(tiers) {
                    pass.set_bind_group(0, &tree.light_group, &[]);
                    let wind_group = tree.wind_gpu.group();
                    match tree.shadow_wood_kind(tier) {
                        WoodCaster::Hero => {
                            if let Some(hero) = tree.wood_hero.as_ref() {
                                self.curve_draw
                                    .draw_shadow(&mut pass, hero, wind_group, false);
                            }
                        }
                        WoodCaster::Mid | WoodCaster::Far => {
                            if let Some(wood) = tree.shadow_wood(tier) {
                                self.curve_draw
                                    .draw_static_shadow(&mut pass, wood, wind_group);
                            }
                        }
                        WoodCaster::None => {}
                    }
                    tree.foliage.draw_shadow(&mut pass, stride, wind_group);
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn record_vegetation(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        camera: &Camera,
        viewport: (u32, u32),
        target: Target<'_>,
        world_row: &crate::SceneRow,
        world_light: &Light,
        tiers: &[ForestTier],
        timestamps: Option<wgpu::RenderPassTimestampWrites<'_>>,
        stats: &mut ForestStats,
    ) {
        self.scene
            .set_frame(&self.gpu, camera, viewport, world_light, View::Whole);
        for (tree, &tier) in self.trees.iter().zip(tiers) {
            if tier == ForestTier::Culled {
                continue;
            }
            let draw_organ = matches!(tier, ForestTier::Hero | ForestTier::Mid);
            tree.write_scene_uniforms(
                &self.gpu,
                world_row,
                camera,
                viewport,
                world_light,
                draw_organ,
            );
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
        let room = self.scene.draw(&mut pass, View::Whole, false);
        stats.draw_calls += room.draw_calls;
        stats.triangles = stats.triangles.saturating_add(room.triangles);

        for (tree, &tier) in self.trees.iter().zip(tiers) {
            if tier == ForestTier::Culled {
                continue;
            }
            pass.set_bind_group(0, &tree.scene_group, &[]);
            self.shadow.bind(&mut pass);
            let wind_group = tree.wind_gpu.group();
            let wood_stats = match tier {
                ForestTier::Hero => tree
                    .wood_hero
                    .as_ref()
                    .map(|h| {
                        self.curve_draw
                            .draw(&mut pass, h, tree.smooth_bark, wind_group)
                    })
                    .unwrap_or_default(),
                ForestTier::Mid | ForestTier::Far => tree
                    .static_wood(tier)
                    .map(|w| {
                        self.curve_draw
                            .draw_static(&mut pass, w, tree.smooth_bark, wind_group)
                    })
                    .unwrap_or_default(),
                ForestTier::Culled => unreachable!(),
            };
            stats.draw_calls += wood_stats.draw_calls;
            stats.triangles = stats.triangles.saturating_add(wood_stats.triangles);

            self.shadow.bind(&mut pass);
            let foliage_stats = tree.foliage.draw(&mut pass, View::Whole, wind_group);
            let active_leaves = tree.foliage.active_instances();
            stats.draw_calls += foliage_stats.draw_calls;
            stats.foliage_instances = stats.foliage_instances.saturating_add(active_leaves);
            stats.triangles = stats.triangles.saturating_add(
                tree.foliage
                    .finest_triangles()
                    .saturating_mul(active_leaves),
            );

            if matches!(tier, ForestTier::Hero | ForestTier::Mid) {
                if let (Some(organ), Some(organ_group)) =
                    (tree.organ.as_ref(), tree.organ_group.as_ref())
                {
                    pass.set_bind_group(0, organ_group, &[]);
                    self.shadow.bind(&mut pass);
                    let organ_stats = organ.draw(&mut pass, View::Whole, wind_group);
                    let active_organs = organ.active_instances();
                    stats.draw_calls += organ_stats.draw_calls;
                    stats.foliage_instances = stats.foliage_instances.saturating_add(active_organs);
                    stats.triangles = stats
                        .triangles
                        .saturating_add(organ.finest_triangles().saturating_mul(active_organs));
                }
            }
        }
    }
}
