//! Shared-pass frame orchestration for `ForestRenderer`: single-pass frustum &
//! tier classification, LRU Hero promotion, arena/table sync, and pass dispatch.
mod record;

use telperion_core::surface::Bounds;

use crate::{
    curve,
    forest::{
        batch::{ForestBatch, ForestLightUniform},
        renderer::{ForestRenderer, ForestStats},
        shadow_pack::ShadowState,
        tree::{reset_hero_wind, WoodCaster, WIDE_SHADOW_TEXEL_M},
        ForestTier,
    },
    pass::Target,
    shadow::{self, Light},
    Camera, Timed,
};

pub(super) struct FrameContext<'a> {
    pub(super) camera: &'a Camera,
    pub(super) viewport: (u32, u32),
    pub(super) row: &'a crate::SceneRow,
    pub(super) light: Light,
    pub(super) wide_shadow: bool,
    pub(super) stride: u32,
    pub(super) heroes: &'a [usize],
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
        self.frame_index = self.frame_index.wrapping_add(1);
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

        // 1. Classify all trees once with shared frustum planes & ppm, capping Hero count.
        let (mut tiers, prefixes, mut casters, mut heroes, mut stats) =
            self.classify_forest(camera, viewport);
        if let Some(terrain) = self.terrain.as_ref() {
            casters.push(terrain.caster_bounds());
        }

        // 2. Promote active Hero trees into the LRU HeroPool and sync Hero wind state.
        self.promote_and_sync_heroes(&world_row, &mut tiers, &mut heroes, &mut stats);

        // 3. Fit shared world light, finalize active prefixes, and sync arenas & GPU table.
        let light = shadow::light(&world_row, &casters);
        let wide_shadow = light.texel_size >= WIDE_SHADOW_TEXEL_M;
        let stride = world_row.caster_stride as u32;
        self.sync_prefixes_and_gpu(&tiers, &prefixes, wide_shadow);

        // 4. Fit Hero CurveGpu budgets, plan shadow caching, and prepare compute pack jobs.
        let fitted_heroes = self.fit_heroes(camera, viewport, &light, wide_shadow, &heroes);
        let batch_shadow_stride =
            ShadowState::compute_stride(&self.trees, &tiers, stride, wide_shadow);
        let (map, caster_hash) = self.shadow_state.plan(
            &self.trees,
            &self.hero_pool,
            self.policy,
            self.revision,
            self.wind_revision,
            self.wind_time,
            &world_row,
            light,
            stride,
            batch_shadow_stride,
            &tiers,
        );

        if let Err(err) = self.batch_state.prepare_veg_packs(
            &self.gpu,
            &self.batch,
            &self.wood_arena,
            &self.foliage_arena,
            &self.trees,
            &tiers,
            &heroes,
            self.revision,
            camera,
            viewport,
            self.policy,
        ) {
            *self.frame_failed.lock().unwrap_or_else(|e| e.into_inner()) = Some(err.to_string());
        }
        if map {
            let wood_light = ForestLightUniform {
                matrix: light.view_projection,
                caster: [1.0, world_row.wind_strength as f32, 16.0, 0.0],
                centre: [0.0; 4],
            };
            ForestBatch::write_shadow_light(&self.gpu, &self.batch_light_uniform, &wood_light);
            if let Err(err) = self.shadow_state.prepare_packs(
                &self.gpu,
                &self.batch,
                &self.wood_arena,
                &self.foliage_arena,
                &self.trees,
                &tiers,
                &self.hero_pool,
                self.revision,
                &light,
                world_row.wind_strength as f32,
                wide_shadow,
                batch_shadow_stride,
                caster_hash,
            ) {
                *self.frame_failed.lock().unwrap_or_else(|e| e.into_inner()) =
                    Some(err.to_string());
            }
        }

        let ctx = FrameContext {
            camera,
            viewport,
            row: &world_row,
            light,
            wide_shadow,
            stride,
            heroes: &heroes,
        };

        let mut encoder = self.gpu.encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("forest frame"),
        });

        // 5. ONE compute pass for Hero foliage selection + batched wood/foliage packing.
        self.record_selection_and_pack(&mut encoder, camera, viewport, &heroes, map, sel_w);

        // 6. Shadow phase: Hero `Side::Sun` surfacing (tight maps only), then shared 2048×2048 depth pass.
        let sun_heroes: Vec<usize> = fitted_heroes
            .iter()
            .copied()
            .filter(|&i| {
                map && self.trees[i].shadow_wood_kind(
                    self.hero_pool.get(i),
                    ForestTier::Hero,
                    wide_shadow,
                ) == WoodCaster::Hero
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

        // 7. Camera surfacing pass (skip Hero trees whose `shared` camera curve is still current).
        let camera_heroes: Vec<usize> = fitted_heroes
            .iter()
            .copied()
            .filter(|&i| {
                let local_cam = self.trees[i].placement.local_camera(camera);
                sun_heroes.contains(&i)
                    || !self
                        .hero_pool
                        .get(i)
                        .and_then(|s| s.wood_hero.as_ref())
                        .is_some_and(|h| h.camera_is_current(&local_cam, viewport))
            })
            .collect();
        self.record_surfacing(&mut encoder, &camera_heroes, curve::Side::Camera, srf_w);

        // 8. Vegetation pass (ONE multisampled pass: sky+ground, Heroes, batched wood & foliage).
        self.record_vegetation(&mut encoder, &ctx, target, veg_w, &mut stats);

        self.gpu.submit([encoder.finish()]);
        for &i in &fitted_heroes {
            if let Some(hero) = self.hero_pool.get_mut(i).and_then(|s| s.wood_hero.as_mut()) {
                hero.submitted();
            }
        }
        self.gpu.watch(scopes, self.frame_failed.clone());
        stats
    }

    #[allow(clippy::type_complexity)]
    fn classify_forest(
        &mut self,
        camera: &Camera,
        viewport: (u32, u32),
    ) -> (
        Vec<ForestTier>,
        Vec<Option<f32>>,
        Vec<Bounds>,
        Vec<usize>,
        ForestStats,
    ) {
        let aspect = crate::pass::aspect_of(viewport);
        let planes = crate::select::frame::planes(&camera.view_projection(aspect));
        let ppm = crate::select::frame::pixels_per_metre(
            f64::from(viewport.1.max(1)),
            camera.field_of_view,
        );
        let n = self.trees.len();
        let mut tiers = Vec::with_capacity(n);
        let mut prefixes = Vec::with_capacity(n);
        let mut casters = Vec::with_capacity(n);
        let mut hero_candidates: Vec<(usize, f64)> = Vec::new();

        for (i, tree) in self.trees.iter().enumerate() {
            let (tier, prefix, dist_sq) =
                self.policy
                    .classify_planes(tree.world_bounds, camera, viewport, &planes, ppm);
            if tier == ForestTier::Hero {
                hero_candidates.push((i, dist_sq));
            }
            tiers.push(tier);
            prefixes.push(prefix);
            casters.push(tree.world_bounds);
        }

        hero_candidates.sort_by(|a, b| a.1.total_cmp(&b.1));
        let cap = self.policy.max_heroes;
        let heroes: Vec<usize> = hero_candidates.iter().take(cap).map(|&(i, _)| i).collect();
        let mid_prefix = Some(self.policy.mid_prefix.clamp(1e-4, 1.0));
        for &(i, _) in hero_candidates.iter().skip(cap) {
            tiers[i] = ForestTier::Mid;
            prefixes[i] = mid_prefix;
        }

        let mut stats = ForestStats::default();
        for (tree, &tier) in self.trees.iter_mut().zip(&tiers) {
            tree.last_tier = tier;
            match tier {
                ForestTier::Hero => stats.hero_trees += 1,
                ForestTier::Mid => stats.mid_trees += 1,
                ForestTier::Far => stats.far_trees += 1,
                ForestTier::Culled => stats.culled_trees += 1,
            }
        }
        (tiers, prefixes, casters, heroes, stats)
    }

    fn promote_and_sync_heroes(
        &mut self,
        world_row: &crate::SceneRow,
        tiers: &mut [ForestTier],
        heroes: &mut Vec<usize>,
        stats: &mut ForestStats,
    ) {
        if !heroes.is_empty() {
            let trees = &self.trees;
            let promoted = self.hero_pool.ensure_heroes(
                &self.gpu,
                &self.scene,
                &self.shadow,
                &self.foliage_pipelines,
                &self.wind_layout,
                heroes,
                |id| trees.get(id).map(|t| (&t.hero_source, t.stalk)),
            );
            if let Err(err) = promoted {
                *self.frame_failed.lock().unwrap_or_else(|e| e.into_inner()) =
                    Some(err.to_string());
                for &id in heroes.iter() {
                    if self.hero_pool.get(id).is_none() {
                        tiers[id] = ForestTier::Mid;
                        self.trees[id].last_tier = ForestTier::Mid;
                        stats.hero_trees = stats.hero_trees.saturating_sub(1);
                        stats.mid_trees += 1;
                    }
                }
                heroes.retain(|&id| self.hero_pool.get(id).is_some());
            }
        }
        let windy = world_row.wind_strength > 0.0;
        for &id in heroes.iter() {
            if let Some(slot) = self.hero_pool.get_mut(id) {
                slot.foliage.set_prefix(None);
                if windy {
                    slot.ensure_wind_maps(&self.gpu);
                    if slot.wind_revision != self.wind_revision
                        || (slot.wind_time == 0.0 && self.wind_time != 0.0)
                    {
                        self.trees[id].update_hero_wind(
                            slot,
                            &self.gpu,
                            world_row,
                            self.wind_time,
                            self.wind_revision,
                        );
                    }
                } else {
                    reset_hero_wind(slot, &self.gpu);
                }
            }
        }
    }

    fn sync_prefixes_and_gpu(
        &mut self,
        tiers: &[ForestTier],
        prefixes: &[Option<f32>],
        wide_shadow: bool,
    ) {
        let mut any_prefix_changed = false;
        let gpu_trees = self.gpu_table.trees();
        for (i, (tree, &tier)) in self.trees.iter_mut().zip(tiers).enumerate() {
            let next_prefix = match tier {
                ForestTier::Hero => 1.0,
                ForestTier::Mid | ForestTier::Far => {
                    let target = prefixes[i].unwrap_or(self.policy.far_prefix);
                    tree.active_foliage_count(target).1
                }
                ForestTier::Culled => {
                    let target = if wide_shadow {
                        self.policy.horizon_prefix
                    } else {
                        tree.foliage.map_or(1.0, |s| s.resident_share)
                    };
                    tree.active_foliage_count(target).1
                }
            };
            tree.active_prefix = next_prefix;
            if (gpu_trees[i].box_ext_prefix[3] - next_prefix).abs() > 1e-6 {
                any_prefix_changed = true;
            }
        }
        if any_prefix_changed {
            let gpu_trees_mut = self.gpu_table.trees_mut();
            for (tree, row) in self.trees.iter().zip(gpu_trees_mut.iter_mut()) {
                row.box_ext_prefix[3] = tree.active_prefix;
            }
        }
        self.wood_arena.sync(&self.gpu);
        self.foliage_arena.sync(&self.gpu);
        self.gpu_table.sync(&self.gpu);
        self.batch_state
            .sync_table_groups(&self.gpu, &self.batch, &self.gpu_table);
    }

    fn fit_heroes(
        &mut self,
        camera: &Camera,
        viewport: (u32, u32),
        world_light: &Light,
        wide_shadow: bool,
        heroes: &[usize],
    ) -> Vec<usize> {
        let mut fitted = Vec::with_capacity(heroes.len());
        let mut sun_remade_any = false;
        for &i in heroes {
            let local_camera = self.trees[i].placement.local_camera(camera);
            let local_light = self.trees[i].placement.local_light(world_light);
            let Some(sun_remade) = self
                .hero_pool
                .get_mut(i)
                .and_then(|s| s.wood_hero.as_mut())
                .and_then(|h| {
                    h.fit_sides(
                        &self.gpu,
                        &local_camera,
                        viewport,
                        &local_light,
                        !wide_shadow,
                    )
                })
            else {
                continue;
            };
            if sun_remade
                && self.trees[i].shadow_wood_kind(
                    self.hero_pool.get(i),
                    ForestTier::Hero,
                    wide_shadow,
                ) == WoodCaster::Hero
            {
                sun_remade_any = true;
            }
            fitted.push(i);
        }
        if sun_remade_any {
            self.shadow_state.invalidate_map();
        }
        fitted
    }
}
