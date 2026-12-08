//! Shared-pass GPU recording for `ForestRenderer`: surfacing, selection,
//! shared shadow map, and multisampled vegetation passes.
use crate::{
    curve,
    forest::{
        renderer::{ForestRenderer, ForestStats},
        tree::{shadow_foliage_stride, WoodCaster, WIDE_SHADOW_TEXEL_M},
        ForestTier,
    },
    pass::{pass, Target},
    shadow::{self, Light},
    view::View,
    Camera, Timed,
};

struct FrameContext<'a> {
    camera: &'a Camera,
    viewport: (u32, u32),
    row: &'a crate::SceneRow,
    light: Light,
    wide_shadow: bool,
    stride: u32,
    tiers: &'a [ForestTier],
}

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
        let (veg_w, sel_w, mut shd_w, srf_w) = match timed {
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
        let light = shadow::light(&world_row, &casters);
        let wide_shadow = light.texel_size >= WIDE_SHADOW_TEXEL_M;
        let stride = world_row.caster_stride as u32;
        let fitted_heroes = self.fit_heroes(camera, viewport, &light, wide_shadow, &tiers);
        let map = self.plan_shadow(&world_row, light, stride, &tiers);
        let ctx = FrameContext {
            camera,
            viewport,
            row: &world_row,
            light,
            wide_shadow,
            stride,
            tiers: &tiers,
        };

        let mut encoder = self.gpu.encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("forest frame"),
        });

        // 3. Selection pass (ONE compute pass across all visible trees needing updates).
        self.record_selection(&mut encoder, camera, viewport, &tiers, sel_w);

        // 4. Shadow phase: Hero `Side::Sun` surfacing (tight maps only), then shared 2048×2048 depth pass.
        let sun_heroes: Vec<usize> = fitted_heroes
            .iter()
            .copied()
            .filter(|&i| {
                map && self.trees[i].shadow_wood_kind(ForestTier::Hero, wide_shadow)
                    == WoodCaster::Hero
            })
            .collect();
        let sun_writes = (!sun_heroes.is_empty())
            .then(|| {
                shd_w.as_mut().map(|w| wgpu::ComputePassTimestampWrites {
                    query_set: w.query_set,
                    beginning_of_pass_write_index: w.beginning_of_pass_write_index.take(),
                    end_of_pass_write_index: None,
                })
            })
            .flatten();
        if !sun_heroes.is_empty() {
            self.record_surfacing(&mut encoder, &sun_heroes, curve::Side::Sun, sun_writes);
        }
        self.record_shadow(&mut encoder, &ctx, map, shd_w);

        // 5. Camera surfacing pass (skip Hero trees whose `shared` camera curve is still current).
        let camera_heroes: Vec<usize> = fitted_heroes
            .iter()
            .copied()
            .filter(|&i| {
                let local_cam = self.trees[i].placement.local_camera(camera);
                sun_heroes.contains(&i)
                    || !self.trees[i]
                        .wood_hero
                        .as_ref()
                        .is_some_and(|h| h.camera_is_current(&local_cam, viewport))
            })
            .collect();
        self.record_surfacing(&mut encoder, &camera_heroes, curve::Side::Camera, srf_w);

        // 6. Vegetation pass (ONE multisampled pass: sky + ground once, then visible trees).
        self.record_vegetation(&mut encoder, &ctx, target, veg_w, &mut stats);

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
        wide_shadow: bool,
        tiers: &[ForestTier],
    ) -> Vec<usize> {
        let mut fitted = Vec::new();
        let mut sun_remade_any = false;
        for (i, (tree, &tier)) in self.trees.iter_mut().zip(tiers).enumerate() {
            if tier != ForestTier::Hero {
                continue;
            }
            let local_camera = tree.placement.local_camera(camera);
            let local_light = tree.placement.local_light(world_light);
            let Some(sun_remade) = tree
                .wood_hero
                .as_mut()
                .and_then(|h| h.fit(&self.gpu, &local_camera, viewport, &local_light))
            else {
                continue;
            };
            if sun_remade && tree.shadow_wood_kind(tier, wide_shadow) == WoodCaster::Hero {
                sun_remade_any = true;
            }
            fitted.push(i);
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
            let sel_key = (local_camera, viewport, self.policy.prefix_for(tier));
            if tree.last_selection == Some(sel_key) {
                continue;
            }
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
            tree.last_selection = Some(sel_key);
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

    fn record_shadow(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        ctx: &FrameContext<'_>,
        map: bool,
        timestamps: Option<wgpu::RenderPassTimestampWrites<'_>>,
    ) {
        if map {
            for (tree, &tier) in self.trees.iter().zip(ctx.tiers) {
                let tree_stride = shadow_foliage_stride(tier, ctx.stride, ctx.wide_shadow);
                tree.write_light_uniform(&self.gpu, ctx.row, &ctx.light, tree_stride);
            }
        }
        if !map && timestamps.is_none() {
            return;
        }
        let mut pass = self.shadow.begin(encoder, map, timestamps);
        if !map {
            return;
        }
        for (tree, &tier) in self.trees.iter().zip(ctx.tiers) {
            let tree_stride = shadow_foliage_stride(tier, ctx.stride, ctx.wide_shadow);
            pass.set_bind_group(0, &tree.light_group, &[]);
            let wind = tree.wind_gpu.group();
            match tree.shadow_wood_kind(tier, ctx.wide_shadow) {
                WoodCaster::Hero => {
                    if let Some(hero) = tree.wood_hero.as_ref() {
                        self.curve_draw.draw_shadow(&mut pass, hero, wind, false);
                    }
                }
                WoodCaster::Mid | WoodCaster::Far => {
                    if let Some(wood) = tree.shadow_wood(tier) {
                        self.curve_draw.draw_static_shadow(&mut pass, wood, wind);
                    }
                }
                WoodCaster::None => {}
            }
            tree.foliage.draw_shadow(&mut pass, tree_stride, wind);
        }
    }

    fn record_vegetation(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        ctx: &FrameContext<'_>,
        target: Target<'_>,
        timestamps: Option<wgpu::RenderPassTimestampWrites<'_>>,
        stats: &mut ForestStats,
    ) {
        self.scene
            .set_frame(&self.gpu, ctx.camera, ctx.viewport, &ctx.light, View::Whole);
        let mut visible: Vec<(usize, f64)> = self
            .trees
            .iter()
            .zip(ctx.tiers)
            .enumerate()
            .filter(|(_, (_, tier))| **tier != ForestTier::Culled)
            .map(|(i, (tree, &tier))| {
                tree.write_scene_uniforms(
                    &self.gpu,
                    ctx.row,
                    ctx.camera,
                    ctx.viewport,
                    &ctx.light,
                    tier,
                );
                let centre = (tree.world_bounds.min + tree.world_bounds.max) * 0.5;
                (i, (centre - ctx.camera.position).length_squared())
            })
            .collect();
        visible.sort_by(|a, b| a.1.total_cmp(&b.1));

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

        for &(i, _) in &visible {
            let tree = &self.trees[i];
            let tier = ctx.tiers[i];
            pass.set_bind_group(0, &tree.scene_group, &[]);
            self.shadow.bind(&mut pass);
            let wind = tree.wind_gpu.group();
            let wood_stats = match tier {
                ForestTier::Hero => tree
                    .wood_hero
                    .as_ref()
                    .map(|h| self.curve_draw.draw(&mut pass, h, tree.smooth_bark, wind))
                    .unwrap_or_default(),
                ForestTier::Mid | ForestTier::Far => tree
                    .static_wood(tier)
                    .map(|w| {
                        self.curve_draw
                            .draw_static(&mut pass, w, tree.smooth_bark, wind)
                    })
                    .unwrap_or_default(),
                ForestTier::Culled => unreachable!(),
            };
            stats.draw_calls += wood_stats.draw_calls;
            stats.triangles = stats.triangles.saturating_add(wood_stats.triangles);

            self.shadow.bind(&mut pass);
            draw_foliage_into(&tree.foliage, &mut pass, wind, stats);
            if matches!(tier, ForestTier::Hero | ForestTier::Mid) {
                if let (Some(organ), Some(group)) = (tree.organ.as_ref(), tree.organ_group.as_ref())
                {
                    pass.set_bind_group(0, group, &[]);
                    self.shadow.bind(&mut pass);
                    draw_foliage_into(organ, &mut pass, wind, stats);
                }
            }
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
