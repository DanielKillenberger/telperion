//! Shared-pass frame orchestration for `ForestRenderer`: single-pass frustum &
//! tier classification, LRU Hero promotion, arena/table sync, and pass dispatch.
mod record;
mod shadow;

use telperion_core::surface::Bounds;

#[cfg(not(target_arch = "wasm32"))]
use crate::{
    device::{RenderError, Result},
    pass::Target,
};
use crate::{
    forest::{
        csm::{
            bounds_overlap, fit_near_light, intersects_near_frustum, NearViews, NEAR_HALF_EXTENT_M,
        },
        hero_pool::Placing,
        renderer::{union_bounds, ForestRenderer, ForestStats},
        shadow_pack::ShadowFootprint,
        slot_edge,
        tree::{active_foliage_count_for, WIDE_SHADOW_TEXEL_M},
        ForestTier,
    },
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
    heroes: Vec<usize>,
    pre_veg_stats: ForestStats,
}

impl ForestRenderer {
    pub(crate) fn draw_with<'a>(
        &mut self,
        camera: &Camera,
        viewport: (u32, u32),
        target: impl Into<crate::hdr::Output<'a>>,
        timed: Option<Timed<'_>>,
    ) -> ForestStats {
        self.draw_core(camera, viewport, target.into(), timed, false)
            .0
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn draw_blocking(
        &mut self,
        camera: &Camera,
        viewport: (u32, u32),
        target: Target<'_>,
    ) -> Result<(ForestStats, u32)> {
        let (mut stats, snap) = self.draw_core(camera, viewport, target.into(), None, true);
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
        if let Some(err) = self.last_detail_error.take() {
            return Err(self.gpu.lost().unwrap_or(err));
        }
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
        let (lod, size) = self.lod.selection(camera, viewport);
        let scopes = self.gpu.scopes();
        if let Err(err) = self.foliage_selector.prepare(
            &self.gpu,
            &self.batch,
            &self.foliage_arena,
            &self.hero_pool,
            &self.gpu_table,
            &self.trees,
            &snap.tiers,
            &snap.heroes,
            &snap.fading,
            self.revision,
            &lod,
            size,
            self.policy,
            self.coarser,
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
            &self.hero_pool,
            self.revision,
            &lod,
            size,
            false,
            snap.wide_shadow,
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
        self.curve_arena.clear_cursor(&mut encoder);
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
        let records = self.foliage_selector.records();
        if self.curve_arena.dirty() || self.foliage_selector.dirty() || records || mirror_dirty {
            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                label: Some("forest dynamic retry"),
                timestamp_writes: None,
            });
            self.foliage_selector.dispatch(&mut pass);
            if let Some(tables) = self.batch_state.table_group() {
                self.foliage_selector
                    .record(&mut pass, self.scene.bind_group(), tables);
            }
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
        // A retry can replace truncated curve output. Refresh only the
        // cascade that consumed it before presenting the repaired frame.
        let ctx = FrameContext {
            camera,
            viewport,
            row: &snap.row,
            light: snap.light,
            near_light: snap.near_light,
            wide_shadow: snap.wide_shadow,
            heroes: &snap.heroes,
        };
        self.record_shadow(
            &mut encoder,
            &ctx,
            self.shadow_state.detail_light.is_some(),
            snap.near_light.is_some() && self.near_shadow_state.detail_light.is_some(),
            None,
        );
        let (curve_drawn, fol_est_inst, fol_est_tris, mirror_est_tris) =
            self.record_present(&mut encoder, &ctx, target.into(), None, stats);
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

    /// The vegetation into the float picture, then the picture out through
    /// the post pass into `target`; a timed frame's vegetation pair opens
    /// on the first pass and closes on the composite.
    fn record_present(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        ctx: &FrameContext<'_>,
        target: crate::hdr::Output<'_>,
        mut veg_w: Option<wgpu::RenderPassTimestampWrites<'_>>,
        stats: &mut ForestStats,
    ) -> (u32, u32, u32, u32) {
        let veg_start = veg_w.as_mut().map(|w| wgpu::RenderPassTimestampWrites {
            query_set: w.query_set,
            beginning_of_pass_write_index: w.beginning_of_pass_write_index.take(),
            end_of_pass_write_index: None,
        });
        let scene = self.hdr.scene();
        let drawn = self.record_vegetation(encoder, ctx, scene, veg_start, stats);
        self.hdr.scatter(
            &self.gpu,
            encoder,
            &self.scene,
            &self.shadow,
            Some((&self.csm.near, &self.csm.uniform)),
        );
        self.hdr.present(encoder, target, false, veg_w);
        drawn
    }

    fn draw_core(
        &mut self,
        camera: &Camera,
        viewport: (u32, u32),
        target: crate::hdr::Output<'_>,
        timed: Option<Timed<'_>>,
        still: bool,
    ) -> (ForestStats, RetrySnapshot) {
        self.recover_from_error();
        self.last_curve_error = None;
        self.last_foliage_error = None;
        self.last_detail_error = None;
        self.frame_index = self.frame_index.wrapping_add(1);
        let scopes = self.gpu.scopes();
        self.atlas.bake(&self.gpu);
        // A denser raster changes shading samples, never the tree selection.
        let display = viewport;
        let viewport = self.hdr.backing_size(display);
        self.hdr.ready(&self.gpu, viewport, self.grade());
        let (depth, depth_gen) = self.hdr.depth_source();
        self.scene.ready_ssao(&self.gpu, viewport, depth, depth_gen);
        let (veg_w, sel_w, shd_w, srf_w) = match timed {
            Some(t) => (
                Some(t.vegetation),
                Some(t.selection),
                Some(t.shadow),
                Some(t.surfacing),
            ),
            None => (None, None, None, None),
        };

        let world_row = *self.scene.row();

        let (lod, size) = self.lod.frame(camera, display);
        // 1. Classify all trees once with shared frustum planes & ppm, capping Hero count.
        let (mut tiers, mut prefixes, mut casters, mut heroes, mut stats) =
            self.classify_forest(&lod, size);
        if let Some(terrain) = self.terrain.as_ref() {
            casters.push(terrain.caster_bounds());
        }

        // 2. Write streamed Hero details within the frame's budget (drawing the
        // rest as Mid), promote active Hero trees into the LRU HeroPool, and
        // sync Hero wind state.
        self.stage_streaming_heroes(&mut tiers, &mut prefixes, &mut heroes, &mut stats);
        self.promote_and_sync_heroes(&world_row, &mut tiers, &mut heroes, &mut stats);

        // 3. Fit shared world light + optional texel-snapped near cascade, classify
        // the creek's mirror against the mirrored eye, finalize active prefixes,
        // and sync arenas & GPU table.
        let light = crate::shadow::light(&world_row, &casters);
        let wide_shadow = light.texel_size >= WIDE_SHADOW_TEXEL_M;
        let has_stones = self
            .undergrowth
            .as_ref()
            .is_some_and(|growth| growth.has_casters());
        let forest_bounds = match (self.bounds, self.terrain.as_ref().map(|t| t.bounds)) {
            (Some(tb), Some(gb)) => union_bounds(tb, gb),
            (Some(tb), None) => tb,
            (None, Some(gb)) => gb,
            (None, None) => Bounds {
                min: telperion_core::math::Vec3::ZERO,
                max: telperion_core::math::Vec3::new(1.0, 1.0, 1.0),
            },
        };
        let contact_posed = self.hero_pool.slots().any(|s| s.wind.contact_moved());
        let grid_pulsing = self.shadow.grid.pulsing(self.wind_time);
        // Match the three ways a leaf can move in forest_leaf.wgsl. A tree
        // pushed by contact can carry a live pose even at zero wind strength.
        self.gpu_table.woodland = self.scene.bank_side != 0.;
        self.gpu_table.still_air = self.gpu_table.woodland
            && world_row.wind_strength == 0.
            && !grid_pulsing
            && !contact_posed;
        let has_near = wide_shadow && (!self.trees.is_empty() || has_stones);
        let stable = self.gpu_table.still_air && has_near;
        let near = if stable {
            Some(super::csm::fit_near_grid(
                &world_row,
                camera,
                forest_bounds,
                NEAR_HALF_EXTENT_M,
                256,
            ))
        } else if has_near {
            Some(fit_near_light(
                &world_row,
                camera,
                forest_bounds,
                NEAR_HALF_EXTENT_M,
            ))
        } else {
            None
        };
        let mirror_plan = self.classify_mirror(camera, display);
        let view = |camera: &Camera, size| {
            crate::select::frame::planes(&camera.view_projection(crate::pass::aspect_of(size)))
        };
        let seen = view(camera, viewport);
        let near_views = NearViews {
            planes: std::iter::once(seen)
                .chain(mirror_plan.as_ref().map(|m| view(&m.camera, m.size)))
                .collect(),
            low: forest_bounds.min.y,
        };
        let fading = self.sync_prefixes_and_gpu(
            &tiers,
            &prefixes,
            mirror_plan
                .as_ref()
                .map(|m| (m.tiers.as_slice(), m.prefixes.as_slice())),
            wide_shadow,
            near,
            ShadowFootprint {
                camera,
                planes: seen,
                stable,
                ppm: crate::select::frame::pixels_per_metre(1080.0, camera.field_of_view),
                world_texel: light.texel_size,
                near_texel: near.map(|(nl, _)| nl.texel_size),
                stride: world_row.caster_stride,
            },
        );

        // 4. Both cascades use the same resident wood and leaf ranks.
        let fruit: Vec<_> = heroes
            .iter()
            .copied()
            .filter(|&i| {
                !self.felling.cut(i)
                    && self
                        .hero_pool
                        .get(i)
                        .and_then(|s| s.organ.as_ref())
                        .is_some_and(|o| o.casts_fruit())
            })
            .collect();
        let prepare = |state: &mut super::shadow_pack::ShadowState,
                       buffer: &crate::buffer::Owned,
                       light: Light,
                       is_near: bool| {
            // Both maps can use the whole resident crowns in still air.
            // Their footprint on the near map still uses its finer texels.
            let base_only = wide_shadow && (!is_near || stable);
            let map = state.plan(
                &self.trees,
                &self.gpu_table,
                &fruit,
                self.revision,
                self.wind_revision,
                self.wind_time,
                &world_row,
                contact_posed,
                grid_pulsing,
                light,
                base_only,
                is_near.then_some(&near_views),
            );
            if map {
                if let Err(err) = state.prepare_packs(
                    &self.gpu,
                    &self.batch,
                    &self.wood_arena,
                    &self.foliage_arena,
                    &self.trees,
                    &self.hero_pool,
                    buffer,
                    base_only,
                    is_near,
                ) {
                    *self.frame_failed.lock().unwrap_or_else(|e| e.into_inner()) =
                        Some(err.to_string());
                }
            }
            map
        };
        let map = prepare(
            &mut self.shadow_state,
            &self.batch_light_uniform,
            light,
            false,
        );
        let near_light = near.map(|(nl, _)| nl);
        let near_map = if let Some(nl) = near_light {
            prepare(
                &mut self.near_shadow_state.state,
                &self.near_shadow_state.batch_light_uniform,
                nl,
                true,
            )
        } else {
            self.near_shadow_state.mark_dormant();
            false
        };

        if let Err(err) = self.foliage_selector.prepare(
            &self.gpu,
            &self.batch,
            &self.foliage_arena,
            &self.hero_pool,
            &self.gpu_table,
            &self.trees,
            &tiers,
            &heroes,
            &fading,
            self.revision,
            &lod,
            size,
            self.policy,
            self.coarser,
            true,
        ) {
            *self.frame_failed.lock().unwrap_or_else(|e| e.into_inner()) = Some(err.to_string());
            self.last_foliage_error = Some(err);
        }
        // A still, a forced tier and a frozen eye show just what they name.
        let may_stand = !still && !self.lod.frozen && self.policy.forced.is_none();
        if let Err(err) = self.curve_arena.prepare(
            &self.gpu,
            &self.gpu_table,
            &self.trees,
            &tiers,
            &fading,
            &self.hero_pool,
            self.revision,
            &lod,
            size,
            may_stand,
            wide_shadow,
        ) {
            *self.frame_failed.lock().unwrap_or_else(|e| e.into_inner()) = Some(err.to_string());
            self.last_curve_error = Some(err);
        }
        self.prepare_mirror(viewport, mirror_plan.as_ref());
        let ctx = FrameContext {
            camera,
            viewport,
            row: &world_row,
            light,
            near_light,
            wide_shadow,
            heroes: &heroes,
        };

        let mut encoder = self.gpu.encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("forest frame"),
        });

        self.shadow.grid.record(
            &self.gpu,
            &mut encoder,
            &world_row,
            self.wind_time,
            Some(forest_bounds),
        );
        if let Err(err) = self.wind_pool.dispatch_mid_wind(
            &self.gpu,
            &mut encoder,
            &self.gpu_table,
            &self.shadow.grid,
            self.shadow.grid.running(&world_row, self.wind_time),
        ) {
            *self.frame_failed.lock().unwrap_or_else(|e| e.into_inner()) = Some(err.to_string());
        }
        // 5. Compute passes: unified foliage selection + shadow/mirror packing (`sel_w`),
        // then unified wood curve tessellation (`srf_w`).
        self.record_selection_and_pack(&mut encoder, &lod, size, &heroes, map, near_map, sel_w);
        self.record_curve_tessellation(&mut encoder, srf_w);

        // 6. Shadow phase: 2-cascade depth passes.
        self.record_shadow(&mut encoder, &ctx, map, near_map, shd_w);

        // 7. Vegetation pass (ONE multisampled pass: sky+ground, unified wood & foliage,
        // optional flowering organs, undergrowth).
        let pre_veg_stats = stats;
        let (curve_drawn, fol_inst, fol_tris, mirror_tris) =
            self.record_present(&mut encoder, &ctx, target, veg_w, &mut stats);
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
        self.gpu.watch(scopes, self.frame_failed.clone());
        let snapshot = RetrySnapshot {
            tiers,
            fading,
            row: world_row,
            light,
            near_light,
            wide_shadow,
            heroes,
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
        let glides = self.policy.forced.is_none()
            && self.policy.hero_ramp > 0.0
            && self.policy.hero_ramp_rate > 0.0;
        let hold = match self.policy.forced {
            Some(_) => 1.0,
            // Detail is already gone where a glide's slots change hands.
            None if glides => self.policy.hero_hold.max(slot_edge::HOLD),
            None => self.policy.hero_hold.min(1.0),
        };
        let rank_hold = hold * hold;
        let asks_from = self.policy.hero_px * super::streaming::PREWARM_UPLOAD;
        let mut asking = Vec::new();
        let mut distances = Vec::with_capacity(n);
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
            // A tree a falling one can reach is drawn in detail, so its
            // limbs take the blow (`felling`).
            let pressed = self.under_fall(i);
            let distance = if pressed { 0.0 } else { c.dist_sq.sqrt() };
            // Only a tree that may take a slot asks for one: a streamed tree
            // does so sooner than one drawn from its mesh or its recipe.
            let asks = pressed
                || tier == ForestTier::Hero
                || (tree.hero_source.is_streaming() && c.norm_px >= asks_from);
            if glides && tier != ForestTier::Culled && asks {
                asking.push(distance);
            }
            distances.push(distance);
            if pressed
                && matches!(tier, ForestTier::Mid | ForestTier::Far)
                && self.policy.forced.is_none()
                && !tree.hero_source.is_streaming()
            {
                tier = ForestTier::Hero;
                prefix = None;
            }
            // Promote prewarmed/resident streamed detail trees as soon as they
            // cross the prewarm line (with hero_hold hysteresis) instead of
            // holding them behind the 380 px cliff, while honoring forced tiers
            // and spawn fades.
            if tier != ForestTier::Culled
                && tier != ForestTier::Hero
                && self.policy.forced.is_none()
                && tree.spawn_blend >= 0.999
                && tree.hero_source.is_streaming()
                && (self.hero_pool.get(i).is_some() || self.awaits_detail(i))
            {
                let prewarm_enter = self.policy.hero_px * super::streaming::PREWARM_UPLOAD;
                let threshold = if tree.last_tier == ForestTier::Hero {
                    prewarm_enter * self.policy.hero_hold
                } else {
                    prewarm_enter
                };
                // Without a glide the detail would come in at once, so it
                // waits for the line every other tree is drawn near from.
                let glides = self.policy.hero_ramp > 0.0;
                if pressed || (glides && c.norm_px >= threshold) {
                    tier = ForestTier::Hero;
                    prefix = None;
                }
            }
            // Defer Hero promotion while a newly streamed tree is still fading
            // in so the Mid <-> Hero crossfade never cancels an unfinished
            // spawn fade (or draws a full Hero beside a partially faded Mid).
            if tier == ForestTier::Hero && self.policy.forced.is_none() && tree.spawn_blend < 0.999
            {
                tier = ForestTier::Mid;
                prefix = Some(self.policy.coarse_prefix_at(c.norm_px));
            }
            if tier == ForestTier::Hero {
                // Incumbent Heroes keep a distance-rank advantage matching `hero_hold`,
                // preventing single-frame rank-swap snaps at the `max_heroes` boundary.
                let rank_dist_sq = if pressed {
                    0.0
                } else if tree.last_tier == ForestTier::Hero {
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
        let rate = self.policy.hero_ramp_rate;
        self.slot_edge.follow(asking, cap, rate);
        for (tree, distance) in self.trees.iter_mut().zip(distances) {
            tree.slot_share = self.slot_edge.share(distance);
        }
        let mut heroes: Vec<usize> = hero_candidates.iter().take(cap).map(|&(i, _)| i).collect();
        for &(i, _) in hero_candidates.iter().skip(cap) {
            tiers[i] = ForestTier::Mid;
            prefixes[i] = Some(self.policy.coarse_prefix_at(norms[i]));
        }

        // Preserve any resident detail Hero that was displaced past `cap` or fell
        // below `hero_hold` while still blended above `Mid`, holding its slot
        // inside `cap` until `glide_hero` ramps its detail/wind/foliage back to `Mid`.
        let mut retiring = Vec::new();
        if glides && cap > 0 {
            for (i, tree) in self.trees.iter().enumerate() {
                if tree.last_tier == ForestTier::Hero
                    && (tree.hero_blend > 1e-4
                        || tree.detail_blend > 1e-4
                        || tree.hero_wind_blend > 1e-4)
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
                        prefixes[i] = Some(self.policy.coarse_prefix_at(norms[i]));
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
                // A prewarmed sapling can leave full packing below the Hero
                // threshold. Its resident page still draws during the glide.
                tree.detail_blend = if tier != ForestTier::Culled
                    && tree.detail_blend > 0.0
                    && tree.hero_source.is_streaming()
                    && self.policy.forced.is_none()
                    && self.policy.hero_ramp_rate > 0.0
                    && self.hero_pool.get(i).is_some()
                {
                    (tree.detail_blend - self.policy.hero_ramp_rate).max(0.0)
                } else {
                    0.0
                };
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
            let mut with = Placing {
                gpu: &self.gpu,
                scene: &self.scene,
                pipelines: &self.foliage_pipelines,
                arena: &mut self.foliage_arena,
            };
            let promoted = self.hero_pool.ensure_heroes(
                &mut with,
                heroes,
                // A streamed tree is never resolved here: its slot was
                // placed from a submitted detail in `stage_streaming_heroes`.
                |id| {
                    trees
                        .get(id)
                        .filter(|t| !t.hero_source.is_streaming())
                        .map(|t| (&t.hero_source, t.stalk))
                },
            );
            if let Err(err) = promoted {
                self.refuse_detail(err);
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
            self.glide_hero(id, windy);
            if let Some(slot) = self.hero_pool.get_mut(id) {
                if windy || slot.wind.touched() || !self.contacts.is_empty() {
                    if slot.wind_revision != self.wind_revision
                        || (slot.wind.time == 0.0 && self.wind_time != 0.0)
                    {
                        self.trees[id].update_hero_wind(
                            slot,
                            world_row,
                            self.wind_time,
                            self.wind_revision,
                            self.felling.pressing(id, &self.contacts),
                        );
                    }
                } else {
                    slot.wind.calm();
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
        footprint: ShadowFootprint<'_>,
    ) -> Vec<usize> {
        let mut limb_ranges = vec![(0u32, 0u32); self.trees.len()];
        // A limb range opens a tree's sway in the shaders: in calm, only a
        // tree a contact has moved carries one.
        let windy = self.scene.row().wind_strength > 0.0;
        let field = self.shadow.grid.running(self.scene.row(), self.wind_time);
        let influence = |tree: &super::tree::ForestTree| {
            if !field {
                return 0.;
            }
            super::wind_pool::mid_weight(tree.norm_px, self.policy.horizon_px, self.policy.mid_px)
        };
        let wind_entries: Vec<_> = self
            .hero_pool
            .slots()
            .filter_map(|slot| {
                let id = slot.tree_id;
                let tree = self.trees.get(id)?;
                let weight = influence(tree);
                let swaying =
                    (windy || field || slot.wind.contact_moved()) && tree.hero_wind_blend > 0.;
                if !swaying && weight == 0. {
                    return None;
                }
                let compact = &tree.mid_limbs;
                Some(super::wind_pool::HeroWind {
                    id,
                    poses: slot.wind.poses(),
                    twigs: slot.wind.twigs(),
                    compact,
                    map: tree.joint_map.get_or_init(|| {
                        super::wind_pool::JointMap::new(compact, slot.wind.limbs())
                    }),
                    weight,
                    base_curve: tree.spawn_blend + 0.08 < 0.999
                        || (tree.hero_source.is_streaming()
                            && tiers[id] != ForestTier::Hero
                            && tree.detail_blend == 0.),
                })
            })
            .collect();
        // Base trees keep their compact chain even when the Hero pool
        // is full. A resident page carries both arrays through the glide.
        let pulsing = self.shadow.grid.pulsing(self.wind_time);
        let mut mid_blend = vec![0.; self.trees.len()];
        let mid = self.trees.iter().enumerate().filter_map(|(id, tree)| {
            let weight = influence(tree);
            if weight == 0. || self.hero_pool.get(id).is_some() || tree.mid_limbs.is_empty() {
                return None;
            }
            // Wide cascade stays still under steady ambient wind, so culled trees
            // outside the main view, planar mirror, and near cascade need no GPU
            // Mid wind limbs until they enter an animated pass or a gust pulse fires.
            let animated = !wide_shadow
                || pulsing
                || tiers[id] != ForestTier::Culled
                || mirror.is_some_and(|(mt, _)| mt[id] != ForestTier::Culled)
                || near.as_ref().is_some_and(|(nl, _)| {
                    super::csm::intersects_near_frustum(tree.world_bounds, nl)
                });
            if !animated {
                return None;
            }
            mid_blend[id] = weight;
            Some((id, weight, tree.mid_limbs.as_slice()))
        });
        match self.wind_pool.sync_poses(&self.gpu, &wind_entries, mid) {
            Ok(ranges) => {
                for (id, base, count) in ranges {
                    if let Some(entry) = limb_ranges.get_mut(id) {
                        *entry = (base, count);
                    }
                }
            }
            Err(err) => self.refuse_detail(err),
        }

        let mut any_row_changed = false;
        let mut any_prefix_changed = false;
        let mut fading = Vec::new();
        let mut next_rows = Vec::with_capacity(self.trees.len());
        let mut blossom_casters = Vec::new();
        let gpu_trees = self.gpu_table.trees();
        for (i, (tree, &tier)) in self.trees.iter_mut().zip(tiers).enumerate() {
            if tree.spawn_blend < 1.0 {
                tree.spawn_blend = (tree.spawn_blend + 0.08).min(1.0);
            }
            let detail_fol = self.hero_pool.detail_foliage_span(i);
            let active_ref = detail_fol.map_or(tree.leaf_reference, |(_, r)| r);
            let scales = match (tree.foliage, detail_fol) {
                (_, None) => [1., 0.],
                (None, Some(_)) => [0., 1.],
                _ => super::tree::crown_scales(tree.detail_blend),
            };
            let active_count = |target: f32| -> f32 {
                if scales[1] == 0. {
                    return tree.active_foliage_count(target).1;
                }
                if let Some((span, _)) = detail_fol {
                    let base_count = tree
                        .foliage
                        .map_or(span.resident_count, |b| b.resident_count)
                        .min(span.resident_count);
                    let extra = span.resident_count.saturating_sub(base_count);
                    let allowed = base_count.saturating_add(
                        ((extra as f32) * tree.detail_blend.clamp(0.0, 1.0)).round() as u32,
                    );
                    // Keep the continuous base share through a page handoff.
                    // Rounding it up here changes visible leaves at zero blend.
                    let (_, share) = active_foliage_count_for(span, target);
                    let limit = allowed as f32 / span.total_count.max(1) as f32;
                    share.min(limit.max(1e-4))
                } else {
                    tree.active_foliage_count(target).1
                }
            };
            let next_prefix = match tier {
                ForestTier::Hero => {
                    let coarse = self.policy.coarse_prefix_at(tree.norm_px);
                    let target =
                        coarse + (1.0 - coarse) * super::foliage_select::filled(tree.hero_blend);
                    active_count(target)
                }
                ForestTier::Mid | ForestTier::Far => {
                    let target = prefixes[i].unwrap_or(self.policy.far_prefix);
                    active_count(target)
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
                            1.0
                        }
                    };
                    active_count(target)
                }
            };
            for blossom in &tree.blossoms {
                let casters = footprint.casters(tree, &blossom.span);
                blossom_casters.push((blossom.row, casters));
            }
            let prefix_changed = (tree.active_prefix - next_prefix).abs() > 1e-6;
            tree.active_prefix = next_prefix;
            let fade = if tier != ForestTier::Culled && tree.spawn_blend < 0.999 {
                fading.push(i);
                -(1.0 - tree.spawn_blend).clamp(0.001, 0.999)
            } else {
                0.0
            };
            let (limb_base, limb_count) = limb_ranges[i];
            let wind_meta = [
                limb_base as f32,
                limb_count as f32,
                if mid_blend[i] > 0. {
                    -mid_blend[i]
                } else {
                    tree.hero_wind_blend
                },
                // Full sapling runs are already visible in the base arena.
                // Prewarming must not shrink them away on the detail page.
                if tree.hero_source.full_wood() {
                    1.0
                } else {
                    tree.detail_blend
                },
            ];
            let row = &gpu_trees[i];
            let ref_min = [
                active_ref.min.x as f32,
                active_ref.min.y as f32,
                active_ref.min.z as f32,
            ];
            let ref_ext = [
                active_ref.extent.x as f32,
                active_ref.extent.y as f32,
                active_ref.extent.z as f32,
            ];
            let shadow_meta = footprint.metadata(tree);
            let detail_leaves = detail_fol.map_or(1.0, |(s, _)| s.resident_count as f32);
            let ref_changed = row.box_min_overlap[0..3] != ref_min
                || row.box_ext_prefix[0..3] != ref_ext
                || row.box_ext_prefix[3] != detail_leaves;
            // Keep the low crown flags. The inspection pipeline reads the
            // final tier after residency and budget decisions from bits 2–3.
            let tier_changed = self.scene.diagnostic == crate::DiagnosticMode::LodTier
                && row.crown_min_valid[3] as u32 >> 2 != tier as u32;
            let meta_changed = tier_changed
                || row.wind_meta != wind_meta
                || row.base_min_scale[3] != scales[0]
                || row.base_ext_scale[3] != scales[1]
                || (row.pos_yaw[3] - fade).abs() > 1e-6
                || row.shadow_meta != shadow_meta;
            any_prefix_changed |= prefix_changed;
            any_row_changed |= ref_changed || meta_changed;
            next_rows.push((
                fade,
                active_ref,
                detail_leaves,
                wind_meta,
                shadow_meta,
                scales,
            ));
        }
        if any_row_changed {
            let gpu_trees_mut = self.gpu_table.trees_mut();
            for (((fade, active_ref, leaves, wind_meta, shadow_meta, scales), row), tier) in
                next_rows
                    .into_iter()
                    .zip(gpu_trees_mut.iter_mut())
                    .zip(tiers)
            {
                if self.scene.diagnostic == crate::DiagnosticMode::LodTier {
                    let flags = row.crown_min_valid[3] as u32 & 3;
                    row.crown_min_valid[3] = (flags | ((*tier as u32) << 2)) as f32;
                }
                row.box_min_overlap[0] = active_ref.min.x as f32;
                row.box_min_overlap[1] = active_ref.min.y as f32;
                row.box_min_overlap[2] = active_ref.min.z as f32;
                row.box_ext_prefix[0] = active_ref.extent.x as f32;
                row.box_ext_prefix[1] = active_ref.extent.y as f32;
                row.box_ext_prefix[2] = active_ref.extent.z as f32;
                row.box_ext_prefix[3] = leaves;
                row.pos_yaw[3] = fade;
                row.wind_meta = wind_meta;
                row.shadow_meta = shadow_meta;
                row.base_min_scale[3] = scales[0];
                row.base_ext_scale[3] = scales[1];
            }
        }
        for (row, casters) in blossom_casters {
            self.gpu_table.set_blossom_casters(row, casters);
        }
        if any_prefix_changed {
            if let Some(mirror) = self.reflection.as_mut() {
                mirror.foliage.invalidate();
            }
        }
        self.foliage_arena.sync(&self.gpu);
        self.gpu_table.sync(&self.gpu);
        self.batch_state.sync_table_groups(
            &self.gpu,
            &self.batch,
            &self.gpu_table,
            &self.wind_pool,
        );
        fading
    }
}
