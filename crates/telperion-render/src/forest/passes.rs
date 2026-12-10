//! Shared-pass frame orchestration for `ForestRenderer`: single-pass frustum &
//! tier classification, LRU Hero promotion, arena/table sync, and pass dispatch.
mod record;
mod shadow;

use telperion_core::surface::Bounds;

#[cfg(not(target_arch = "wasm32"))]
use crate::device::{RenderError, Result};
use crate::{
    curve,
    forest::{
        batch::{ForestBatch, ForestLightUniform},
        csm::{bounds_overlap, fit_near_light, intersects_near_frustum, NEAR_HALF_EXTENT_M},
        renderer::{union_bounds, ForestRenderer, ForestStats},
        shadow_pack::ShadowState,
        tree::{reset_hero_wind, WoodCaster, WIDE_SHADOW_TEXEL_M},
        ForestTier,
    },
    pass::Target,
    shadow::Light,
    Camera, SceneRow, Timed,
};

pub(super) struct FrameContext<'a> {
    pub(super) camera: &'a Camera,
    pub(super) viewport: (u32, u32),
    pub(super) row: &'a SceneRow,
    pub(super) light: Light,
    pub(super) near_light: Option<Light>,
    pub(super) wide_shadow: bool,
    pub(super) stride: u32,
    pub(super) heroes: &'a [usize],
}

#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
struct RetrySnapshot {
    tiers: Vec<ForestTier>,
    fading: Vec<usize>,
    row: SceneRow,
    light: Light,
    near_light: Option<Light>,
    wide_shadow: bool,
    stride: u32,
    heroes: Vec<usize>,
    graded: bool,
    pre_veg_stats: ForestStats,
}

impl ForestRenderer {
    pub(super) fn draw_with(
        &mut self,
        camera: &Camera,
        viewport: (u32, u32),
        target: Target<'_>,
        timed: Option<Timed<'_>>,
    ) -> ForestStats {
        self.draw_core(camera, viewport, target, timed).0
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn draw_blocking(
        &mut self,
        camera: &Camera,
        viewport: (u32, u32),
        target: Target<'_>,
    ) -> Result<(ForestStats, u32)> {
        let (mut stats, snap) = self.draw_core(camera, viewport, target, None);
        self.check_draw_errors()?;
        let (curve_tris, curve_redraw) =
            self.curve_arena.read_drawn_triangles_blocking(&self.gpu)?;
        let (fol_inst, fol_tris, foliage_redraw) =
            self.foliage_selector.read_drawn_blocking(&self.gpu)?;
        let hard_limit = self.foliage_selector.hard_limit();
        let (mirror_tris, mirror_redraw) =
            if let Some(mirror) = self.reflection.as_mut().filter(|m| m.active()) {
                let (_, m_tris, m_redraw) =
                    mirror.foliage.read_drawn_blocking(&self.gpu, hard_limit)?;
                (m_tris, m_redraw)
            } else {
                (0, false)
            };
        self.check_draw_errors()?;
        if !curve_redraw && !foliage_redraw && !mirror_redraw {
            let (est_inst, est_tris) = self.last_drawn_foliage;
            stats.foliage_instances = stats
                .foliage_instances
                .saturating_sub(est_inst)
                .saturating_add(fol_inst);
            stats.triangles = stats
                .triangles
                .saturating_sub(est_tris)
                .saturating_add(fol_tris)
                .saturating_sub(self.last_drawn_mirror_tris)
                .saturating_add(mirror_tris);
            self.last_stats = stats;
            return Ok((stats, curve_tris));
        }
        let curve_tris =
            self.retry_dynamic_frame(camera, viewport, target, &snap, &mut stats, mirror_redraw)?;
        self.last_stats = stats;
        Ok((stats, curve_tris))
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn check_draw_errors(&mut self) -> Result<()> {
        if let Some(err) = self.last_curve_error.take() {
            return Err(self.gpu.lost().unwrap_or(err));
        }
        if let Some(err) = self.last_foliage_error.take() {
            return Err(self.gpu.lost().unwrap_or(err));
        }
        if let Some(detail) = self.frame_error() {
            return Err(self.gpu.lost().unwrap_or(RenderError::DeviceRefused {
                requirement: "the forest frame".into(),
                detail,
            }));
        }
        Ok(())
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn retry_dynamic_frame(
        &mut self,
        camera: &Camera,
        viewport: (u32, u32),
        target: Target<'_>,
        snap: &RetrySnapshot,
        stats: &mut ForestStats,
        retry_mirror: bool,
    ) -> Result<u32> {
        let scopes = self.gpu.scopes();
        if let Err(err) = self.foliage_selector.prepare(
            &self.gpu,
            &self.batch,
            &self.foliage_arena,
            &self.gpu_table,
            &self.trees,
            &snap.tiers,
            &snap.heroes,
            &snap.fading,
            self.revision,
            camera,
            viewport,
            self.policy,
            true,
        ) {
            self.gpu.watch(scopes, self.frame_failed.clone());
            *self.frame_failed.lock().unwrap_or_else(|e| e.into_inner()) = Some(err.to_string());
            return Err(self.gpu.lost().unwrap_or(err));
        }
        if let Err(err) = self.curve_arena.prepare(
            &self.gpu,
            &self.gpu_table,
            &self.trees,
            &snap.tiers,
            &snap.fading,
            self.revision,
            camera,
            viewport,
            true,
        ) {
            self.gpu.watch(scopes, self.frame_failed.clone());
            *self.frame_failed.lock().unwrap_or_else(|e| e.into_inner()) = Some(err.to_string());
            return Err(self.gpu.lost().unwrap_or(err));
        }
        if retry_mirror {
            let mirror_plan = self.classify_mirror(camera, viewport);
            self.prepare_mirror(viewport, mirror_plan.as_ref());
            if let Some(detail) = self.frame_error() {
                self.gpu.watch(scopes, self.frame_failed.clone());
                return Err(self.gpu.lost().unwrap_or(RenderError::DeviceRefused {
                    requirement: "the reflection foliage buffer".into(),
                    detail,
                }));
            }
        }
        *stats = snap.pre_veg_stats;
        let mut encoder = self.gpu.encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("forest dynamic retry"),
        });
        self.foliage_selector.clear_cursors(&mut encoder);
        if retry_mirror {
            if let Some(mirror) = self.reflection.as_ref().filter(|m| m.active()) {
                mirror.foliage.clear_cursor(&mut encoder);
            }
        }
        let mirror_dirty = retry_mirror
            && self
                .reflection
                .as_ref()
                .is_some_and(|m| m.active() && m.foliage.dirty());
        if self.curve_arena.dirty() || self.foliage_selector.dirty() || mirror_dirty {
            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                label: Some("forest dynamic retry"),
                timestamp_writes: None,
            });
            self.foliage_selector.dispatch(&mut pass);
            self.curve_arena.dispatch(&mut pass);
            if mirror_dirty {
                if let Some(mirror) = self.reflection.as_ref().filter(|m| m.active()) {
                    mirror
                        .foliage
                        .dispatch(&self.foliage_selector.pipelines, &mut pass);
                }
            }
        }
        self.foliage_selector.finish(&mut encoder);
        if retry_mirror {
            if let Some(mirror) = self.reflection.as_mut().filter(|m| m.active()) {
                mirror.foliage.finish(&mut encoder);
            }
        }
        self.curve_arena.finish(&mut encoder);
        let ctx = FrameContext {
            camera,
            viewport,
            row: &snap.row,
            light: snap.light,
            near_light: snap.near_light,
            wide_shadow: snap.wide_shadow,
            stride: snap.stride,
            heroes: &snap.heroes,
        };
        let (curve_drawn, fol_est_inst, fol_est_tris, mirror_est_tris) =
            self.record_present(&mut encoder, &ctx, target, snap.graded, None, stats);
        self.last_drawn_curve_tris = curve_drawn;
        self.last_drawn_foliage = (fol_est_inst, fol_est_tris);
        self.last_drawn_mirror_tris = mirror_est_tris;
        self.gpu.submit([encoder.finish()]);
        self.foliage_selector.submitted();
        if retry_mirror {
            if let Some(mirror) = self.reflection.as_mut().filter(|m| m.active()) {
                mirror.foliage.submitted();
            }
        }
        self.curve_arena.submitted();
        self.gpu.watch(scopes, self.frame_failed.clone());
        let (curve_tris, curve_still) =
            self.curve_arena.read_drawn_triangles_blocking(&self.gpu)?;
        let (fol_inst, fol_tris, fol_still) =
            self.foliage_selector.read_drawn_blocking(&self.gpu)?;
        let hard_limit = self.foliage_selector.hard_limit();
        let (mirror_tris, mirror_still) = if let Some(mirror) =
            self.reflection.as_mut().filter(|m| m.active())
        {
            let (_, m_tris, m_still) = mirror.foliage.read_drawn_blocking(&self.gpu, hard_limit)?;
            (m_tris, m_still)
        } else {
            (0, false)
        };
        self.check_draw_errors()?;
        if curve_still || fol_still || mirror_still {
            return Err(RenderError::DeviceRefused {
                requirement: "forest dynamic output capacity".into(),
                detail: "output buffer capacity still overflowed after retry".into(),
            });
        }
        stats.foliage_instances = stats
            .foliage_instances
            .saturating_sub(fol_est_inst)
            .saturating_add(fol_inst);
        stats.triangles = stats
            .triangles
            .saturating_sub(fol_est_tris)
            .saturating_add(fol_tris)
            .saturating_sub(mirror_est_tris)
            .saturating_add(mirror_tris);
        Ok(curve_tris)
    }

    fn record_present(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        ctx: &FrameContext<'_>,
        target: Target<'_>,
        graded: bool,
        mut veg_w: Option<wgpu::RenderPassTimestampWrites<'_>>,
        stats: &mut ForestStats,
    ) -> (u32, u32, u32, u32) {
        match (graded, self.post.as_ref(), self.post_pipelines.as_ref()) {
            (true, Some(post), Some(pipelines)) => {
                let inner = post.inner(target, self.surface().samples);
                let veg_start = veg_w.as_mut().map(|w| wgpu::RenderPassTimestampWrites {
                    query_set: w.query_set,
                    beginning_of_pass_write_index: w.beginning_of_pass_write_index.take(),
                    end_of_pass_write_index: None,
                });
                let drawn = self.record_vegetation(encoder, ctx, inner, veg_start, stats);
                post.record(
                    encoder,
                    pipelines,
                    target.resolve.unwrap_or(target.colour),
                    veg_w,
                );
                drawn
            }
            _ => self.record_vegetation(encoder, ctx, target, veg_w, stats),
        }
    }

    fn draw_core(
        &mut self,
        camera: &Camera,
        viewport: (u32, u32),
        target: Target<'_>,
        timed: Option<Timed<'_>>,
    ) -> (ForestStats, RetrySnapshot) {
        self.recover_from_error();
        self.last_curve_error = None;
        self.last_foliage_error = None;
        self.frame_index = self.frame_index.wrapping_add(1);
        let graded = self.ready_post(viewport, &target);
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
        let (mut tiers, mut prefixes, mut casters, mut heroes, mut stats) =
            self.classify_forest(camera, viewport);
        if let Some(terrain) = self.terrain.as_ref() {
            casters.push(terrain.caster_bounds());
        }

        // 2. Upload streamed Hero meshes within the frame's budget (drawing the
        // rest as Mid), promote active Hero trees into the LRU HeroPool, and
        // sync Hero wind state.
        self.stage_streaming_heroes(&mut tiers, &mut prefixes, &mut heroes, &mut stats);
        self.promote_and_sync_heroes(&world_row, &mut tiers, &mut heroes, &mut stats);

        // 3. Fit shared world light + optional texel-snapped near cascade, classify
        // the creek's mirror against the mirrored eye, finalize active prefixes,
        // and sync arenas & GPU table.
        let light = crate::shadow::light(&world_row, &casters);
        let wide_shadow = light.texel_size >= WIDE_SHADOW_TEXEL_M;
        let stride = world_row.caster_stride as u32;
        let has_stones = self
            .undergrowth
            .as_ref()
            .is_some_and(|growth| growth.has_stones());
        let near = if wide_shadow && (!self.trees.is_empty() || has_stones) {
            let forest_bounds = match (self.bounds, self.terrain.as_ref().map(|t| t.bounds)) {
                (Some(tb), Some(gb)) => union_bounds(tb, gb),
                (Some(tb), None) => tb,
                (None, Some(gb)) => gb,
                (None, None) => Bounds {
                    min: telperion_core::math::Vec3::ZERO,
                    max: telperion_core::math::Vec3::new(1.0, 1.0, 1.0),
                },
            };
            Some(fit_near_light(
                &world_row,
                camera,
                forest_bounds,
                NEAR_HALF_EXTENT_M,
            ))
        } else {
            None
        };
        let mirror_plan = self.classify_mirror(camera, viewport);
        let fading = self.sync_prefixes_and_gpu(
            &tiers,
            &prefixes,
            mirror_plan
                .as_ref()
                .map(|m| (m.tiers.as_slice(), m.prefixes.as_slice())),
            wide_shadow,
            near,
        );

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
        let (near_map, near_light) = if let Some((nl, nb)) = near {
            let (nmap, near_hash, near_batched) = self.near_shadow_state.plan(
                &self.trees,
                &self.hero_pool,
                self.policy,
                self.revision,
                self.wind_revision,
                self.wind_time,
                &world_row,
                nl,
                nb,
                &tiers,
                &heroes,
            );
            if nmap {
                if let Err(err) = self.near_shadow_state.prepare_packs(
                    &self.gpu,
                    &self.batch,
                    &self.wood_arena,
                    &self.foliage_arena,
                    &self.trees,
                    &near_batched,
                    self.revision,
                    &nl,
                    world_row.wind_strength as f32,
                    near_hash,
                ) {
                    *self.frame_failed.lock().unwrap_or_else(|e| e.into_inner()) =
                        Some(err.to_string());
                }
            }
            (nmap, Some(nl))
        } else {
            self.near_shadow_state.mark_dormant();
            (false, None)
        };

        if let Err(err) = self.foliage_selector.prepare(
            &self.gpu,
            &self.batch,
            &self.foliage_arena,
            &self.gpu_table,
            &self.trees,
            &tiers,
            &heroes,
            &fading,
            self.revision,
            camera,
            viewport,
            self.policy,
            true,
        ) {
            *self.frame_failed.lock().unwrap_or_else(|e| e.into_inner()) = Some(err.to_string());
            self.last_foliage_error = Some(err);
        }
        if let Err(err) = self.curve_arena.prepare(
            &self.gpu,
            &self.gpu_table,
            &self.trees,
            &tiers,
            &fading,
            self.revision,
            camera,
            viewport,
            true,
        ) {
            *self.frame_failed.lock().unwrap_or_else(|e| e.into_inner()) = Some(err.to_string());
            self.last_curve_error = Some(err);
        }
        self.prepare_mirror(viewport, mirror_plan.as_ref());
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
            near_light,
            wide_shadow,
            stride,
            heroes: &heroes,
        };

        let mut encoder = self.gpu.encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("forest frame"),
        });

        // 5. ONE compute pass for Hero foliage selection + batched wood/foliage packing.
        self.record_selection_and_pack(
            &mut encoder,
            camera,
            viewport,
            &heroes,
            map,
            near_map,
            sel_w,
        );

        // 6. Shadow phase: Hero `Side::Sun` surfacing (tight maps only), then 2-cascade depth passes.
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
        self.record_shadow(&mut encoder, &ctx, map, near_map, shd_w);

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

        // 8. Vegetation pass (ONE multisampled pass: sky+ground, Heroes, batched
        // wood & foliage, undergrowth), into the target or, under the cinema
        // grade, into its offscreen picture followed by the grade's passes.
        let pre_veg_stats = stats;
        let (curve_drawn, fol_inst, fol_tris, mirror_tris) =
            self.record_present(&mut encoder, &ctx, target, graded, veg_w, &mut stats);
        self.last_drawn_curve_tris = curve_drawn;
        self.last_drawn_foliage = (fol_inst, fol_tris);
        self.last_drawn_mirror_tris = mirror_tris;
        self.last_stats = stats;

        self.gpu.submit([encoder.finish()]);
        self.foliage_selector.submitted();
        if let Some(mirror) = self.reflection.as_mut().filter(|m| m.active()) {
            mirror.foliage.submitted();
        }
        self.curve_arena.submitted();
        for &i in &fitted_heroes {
            if let Some(hero) = self.hero_pool.get_mut(i).and_then(|s| s.wood_hero.as_mut()) {
                hero.submitted();
            }
        }
        self.gpu.watch(scopes, self.frame_failed.clone());
        let snapshot = RetrySnapshot {
            tiers,
            fading,
            row: world_row,
            light,
            near_light,
            wide_shadow,
            stride,
            heroes,
            graded,
            pre_veg_stats,
        };
        (stats, snapshot)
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

        let mut norms = Vec::with_capacity(n);
        let rank_hold = if self.policy.forced.is_none() && self.policy.hero_hold < 1.0 {
            self.policy.hero_hold * self.policy.hero_hold
        } else {
            1.0
        };
        for (i, tree) in self.trees.iter().enumerate() {
            let c = self.policy.classify_with(
                tree.world_bounds,
                camera,
                viewport,
                &planes,
                ppm,
                tree.last_tier,
            );
            let mut tier = c.tier;
            let mut prefix = c.prefix;
            // Defer Hero promotion while a newly streamed tree is still fading
            // in so the Mid <-> Hero crossfade never cancels an unfinished
            // spawn fade (or draws a full Hero beside a partially faded Mid).
            if tier == ForestTier::Hero && self.policy.forced.is_none() && tree.spawn_blend < 0.999
            {
                tier = ForestTier::Mid;
                prefix = Some(self.policy.mid_prefix_at(c.norm_px));
            }
            if tier == ForestTier::Hero {
                // Incumbent Heroes keep a distance-rank advantage matching `hero_hold`,
                // preventing single-frame rank-swap snaps at the `max_heroes` boundary.
                let rank_dist_sq = if tree.last_tier == ForestTier::Hero {
                    c.dist_sq * rank_hold
                } else {
                    c.dist_sq
                };
                hero_candidates.push((i, rank_dist_sq));
            }
            tiers.push(tier);
            prefixes.push(prefix);
            norms.push(c.norm_px);
            casters.push(tree.world_bounds);
        }

        hero_candidates.sort_by(|a, b| a.1.total_cmp(&b.1));
        let cap = self.policy.max_heroes;
        let mut heroes: Vec<usize> = hero_candidates.iter().take(cap).map(|&(i, _)| i).collect();
        for &(i, _) in hero_candidates.iter().skip(cap) {
            tiers[i] = ForestTier::Mid;
            prefixes[i] = Some(self.policy.mid_prefix_at(norms[i]));
        }

        // Preserve any resident Hero that was displaced past `cap` or fell
        // below `hero_hold` while still blended above `Mid`, holding its slot
        // inside `cap` until `glide_hero` ramps its crown down to zero.
        let mut retiring = Vec::new();
        if self.policy.forced.is_none()
            && self.policy.hero_ramp > 0.0
            && self.policy.hero_ramp_rate > 0.0
            && cap > 0
        {
            for (i, tree) in self.trees.iter().enumerate() {
                if tree.last_tier == ForestTier::Hero
                    && tree.hero_blend > 1e-4
                    && tiers[i] != ForestTier::Culled
                    && self.hero_pool.get(i).is_some()
                    && !heroes.contains(&i)
                {
                    retiring.push(i);
                }
            }
            if !retiring.is_empty() {
                let mut kept: Vec<usize> = heroes
                    .iter()
                    .copied()
                    .filter(|&i| self.trees[i].last_tier == ForestTier::Hero)
                    .collect();
                let newcomers: Vec<usize> = heroes
                    .iter()
                    .copied()
                    .filter(|&i| self.trees[i].last_tier != ForestTier::Hero)
                    .collect();
                for &i in &retiring {
                    if kept.len() < cap {
                        kept.push(i);
                        tiers[i] = ForestTier::Hero;
                        prefixes[i] = None;
                    }
                }
                for i in newcomers {
                    if kept.len() < cap {
                        kept.push(i);
                    } else {
                        tiers[i] = ForestTier::Mid;
                        prefixes[i] = Some(self.policy.mid_prefix_at(norms[i]));
                    }
                }
                heroes = kept;
            }
        }

        let mut stats = ForestStats::default();
        for (i, ((tree, &tier), &norm_px)) in
            self.trees.iter_mut().zip(&tiers).zip(&norms).enumerate()
        {
            tree.last_tier = tier;
            tree.norm_px = norm_px;
            if tier == ForestTier::Hero {
                tree.hero_retiring = retiring.contains(&i);
                tree.spawn_blend = 1.0;
            } else {
                tree.hero_blend = 0.0;
                tree.hero_wind_blend = 0.0;
                tree.hero_retiring = false;
            }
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
                // A streamed tree is never resolved here: its slot was
                // built from a submitted mesh in `stage_streaming_heroes`.
                |id| {
                    trees
                        .get(id)
                        .filter(|t| !t.hero_source.is_streaming())
                        .map(|t| (&t.hero_source, t.stalk))
                },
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
            let prefix = self.glide_hero(id, windy);
            if let Some(slot) = self.hero_pool.get_mut(id) {
                slot.foliage.set_prefix(prefix);
                slot.requested_prefix = prefix;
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
        mirror: Option<(&[ForestTier], &[Option<f32>])>,
        wide_shadow: bool,
        near: Option<(Light, Bounds)>,
    ) -> Vec<usize> {
        let mut any_row_changed = false;
        let mut any_prefix_changed = false;
        let mut fading = Vec::new();
        let gpu_trees = self.gpu_table.trees();
        let mut next_fades = Vec::with_capacity(self.trees.len());
        for (i, (tree, &tier)) in self.trees.iter_mut().zip(tiers).enumerate() {
            if tree.spawn_blend < 1.0 {
                tree.spawn_blend = (tree.spawn_blend + 0.08).min(1.0);
            }
            let next_prefix = match tier {
                // Hero trees draw their own full foliage pass outside the
                // batched table; during crossfade the batched Mid half must
                // match `mid_prefix_at(norm_px)`, while steady Heroes keep
                // `mid_prefix` aligned for the creek's planar mirror.
                ForestTier::Hero => {
                    let (_, _, in_bayer) = tree.hero_transition_weights();
                    let target = if in_bayer {
                        self.policy.mid_prefix_at(tree.norm_px)
                    } else {
                        mirror
                            .and_then(|(mt, mp)| {
                                matches!(mt.get(i), Some(ForestTier::Mid | ForestTier::Far))
                                    .then(|| mp[i].unwrap_or(self.policy.mid_prefix))
                            })
                            .unwrap_or(self.policy.mid_prefix)
                    };
                    tree.active_foliage_count(target).1
                }
                ForestTier::Mid | ForestTier::Far => {
                    let target = prefixes[i].unwrap_or(self.policy.far_prefix);
                    tree.active_foliage_count(target).1
                }
                ForestTier::Culled => {
                    let mirror_target = mirror.and_then(|(mt, mp)| {
                        matches!(mt.get(i), Some(ForestTier::Mid | ForestTier::Far))
                            .then(|| mp[i].unwrap_or(self.policy.far_prefix))
                    });
                    let target = if let Some(mirror_prefix) = mirror_target {
                        mirror_prefix
                    } else {
                        let in_near = near.is_some_and(|(nl, nb)| {
                            bounds_overlap(tree.world_bounds, nb)
                                && intersects_near_frustum(tree.world_bounds, &nl)
                        });
                        if wide_shadow && !in_near {
                            self.policy.horizon_prefix
                        } else {
                            tree.foliage.map_or(1.0, |s| s.resident_share)
                        }
                    };
                    tree.active_foliage_count(target).1
                }
            };
            tree.active_prefix = next_prefix;
            let fade = if tier == ForestTier::Hero {
                let (bayer, _, in_bayer) = tree.hero_transition_weights();
                if in_bayer {
                    fading.push(i);
                    bayer
                } else {
                    0.0
                }
            } else if tier != ForestTier::Culled && tree.spawn_blend < 0.999 {
                fading.push(i);
                -(1.0 - tree.spawn_blend).clamp(0.001, 0.999)
            } else {
                0.0
            };
            next_fades.push(fade);
            let prefix_changed = (gpu_trees[i].box_ext_prefix[3] - next_prefix).abs() > 1e-6;
            if prefix_changed {
                any_prefix_changed = true;
                any_row_changed = true;
            } else if (gpu_trees[i].pos_yaw[3] - fade).abs() > 1e-6 {
                any_row_changed = true;
            }
        }
        if any_row_changed {
            let gpu_trees_mut = self.gpu_table.trees_mut();
            for ((tree, &fade), row) in self
                .trees
                .iter()
                .zip(&next_fades)
                .zip(gpu_trees_mut.iter_mut())
            {
                row.box_ext_prefix[3] = tree.active_prefix;
                row.pos_yaw[3] = fade;
            }
        }
        if any_prefix_changed {
            if let Some(mirror) = self.reflection.as_mut() {
                mirror.foliage.invalidate();
            }
        }
        self.wood_arena.sync(&self.gpu);
        self.curve_arena.sync(&self.gpu);
        self.foliage_arena.sync(&self.gpu);
        self.gpu_table.sync(&self.gpu);
        self.batch_state
            .sync_table_groups(&self.gpu, &self.batch, &self.gpu_table);
        fading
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
