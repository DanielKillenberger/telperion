//! The mirror's frame: what it packs and the one pass that draws it.
use super::{mirrored, wants_mirror};
use crate::{
    forest::{
        passes::FrameContext,
        renderer::{ForestRenderer, ForestStats},
        ForestTier,
    },
    pass::{pass, Target},
    view::View,
    Camera, SceneRow,
};

/// What the creek's mirror sees this frame: the mirrored eye, its half-size
/// viewport, and every tree's batched tier and foliage prefix under that view.
pub(in crate::forest) struct MirrorPlan {
    pub(in crate::forest) camera: Camera,
    pub(in crate::forest) size: (u32, u32),
    pub(in crate::forest) tiers: Vec<ForestTier>,
    pub(in crate::forest) prefixes: Vec<Option<f32>>,
}

impl ForestRenderer {
    /// Classifies every tree against the mirrored camera so crowns overhanging
    /// above the main frustum still reflect in the water below.
    pub(in crate::forest) fn classify_mirror(
        &self,
        camera: &Camera,
        viewport: (u32, u32),
    ) -> Option<MirrorPlan> {
        if self.terrain.is_none() || self.reflection.is_none() || !wants_mirror(camera) {
            return None;
        }
        let mirror_cam = mirrored(camera);
        let mut mw = (viewport.0 / 2).max(1);
        let mut mh = (viewport.1 / 2).max(1);
        if mw > 960 || mh > 540 {
            let scale = (960.0 / f64::from(mw)).min(540.0 / f64::from(mh));
            mw = ((f64::from(mw) * scale).round() as u32).max(1);
            mh = ((f64::from(mh) * scale).round() as u32).max(1);
        }
        let size = (mw, mh);
        let aspect = crate::pass::aspect_of(size);
        let planes = crate::select::frame::planes(&mirror_cam.view_projection(aspect));
        let ppm = crate::select::frame::pixels_per_metre(
            f64::from(size.1.max(1)),
            mirror_cam.field_of_view,
        );
        // Water ripples soften mirrored crowns: use 35% of the normal prefix
        // for trees not drawn from the shared batched table in the main view
        // (steady Heroes and main-view-culled trees overhanging the creek);
        // main-view-visible Mid/Far trees reuse their shared `gpu_table` prefix
        // so `scale_inv` always matches the packed leaf count.
        let mirror_scale = 0.35_f32;
        let mid_prefix = Some((self.policy.mid_prefix * mirror_scale).clamp(1e-4, 1.0));
        let n = self.trees.len();
        let mut tiers = Vec::with_capacity(n);
        let mut prefixes = Vec::with_capacity(n);
        for tree in &self.trees {
            let (tier, prefix, dist_sq) =
                self.policy
                    .classify_planes(tree.world_bounds, &mirror_cam, size, &planes, ppm);
            if dist_sq > 220.0 * 220.0 {
                tiers.push(ForestTier::Culled);
                prefixes.push(None);
                continue;
            }
            match tier {
                ForestTier::Hero => {
                    tiers.push(ForestTier::Mid);
                    prefixes.push(mid_prefix);
                }
                other => {
                    tiers.push(other);
                    prefixes.push(prefix.map(|p| (p * mirror_scale).clamp(1e-4, 1.0)));
                }
            }
        }
        Some(MirrorPlan {
            camera: mirror_cam,
            size,
            tiers,
            prefixes,
        })
    }

    /// Stands the mirror up or down for this frame and packs what the mirrored
    /// camera sees, every visible tree batched from the same arenas.
    pub(in crate::forest) fn prepare_mirror(
        &mut self,
        viewport: (u32, u32),
        plan: Option<&MirrorPlan>,
    ) {
        let Some(mirror) = self.reflection.as_mut() else {
            return;
        };
        mirror.ready(&self.gpu, viewport, plan.is_some());
        let Some(plan) = plan else {
            mirror.wood_dirty = false;
            return;
        };
        let mut visible: Vec<(usize, f64)> = self
            .trees
            .iter()
            .zip(&plan.tiers)
            .enumerate()
            .filter_map(|(i, (tree, &tier))| {
                matches!(tier, ForestTier::Mid | ForestTier::Far).then(|| {
                    let centre = (tree.world_bounds.min + tree.world_bounds.max) * 0.5;
                    (i, (centre - plan.camera.position).length_squared())
                })
            })
            .collect();
        visible.sort_by(|a, b| a.1.total_cmp(&b.1));
        let hard_limit = self.foliage_selector.hard_limit();
        if let Err(err) = mirror.foliage.prepare(
            &self.gpu,
            &self.foliage_selector.pipelines,
            &self.batch,
            &self.foliage_arena,
            &self.hero_pool,
            self.wind_pool.dummy_leaf_limbs(),
            &self.gpu_table,
            &self.trees,
            &visible,
            &[],
            &[],
            self.revision,
            &plan.camera,
            plan.size,
            self.policy,
            true,
            true,
            hard_limit,
        ) {
            *self.frame_failed.lock().unwrap_or_else(|e| e.into_inner()) = Some(err.to_string());
            return;
        }
        let wood_visible: Vec<usize> = self
            .trees
            .iter()
            .zip(&plan.tiers)
            .enumerate()
            .filter_map(|(i, (tree, &tier))| {
                (matches!(tier, ForestTier::Mid | ForestTier::Far) && tree.wood_far.is_some())
                    .then_some(i)
            })
            .collect();
        let next_wood_key = (self.revision, wood_visible);
        mirror.wood_dirty = mirror.wood_key.as_ref() != Some(&next_wood_key);
        if mirror.wood_dirty {
            let num_wood_pages = self.wood_arena.pages().len();
            while mirror.wood_packs.len() < num_wood_pages {
                mirror
                    .wood_packs
                    .push(crate::forest::batch::WoodPackBuffer::new(&self.gpu));
            }
            let mut wood_jobs: Vec<(Vec<crate::forest::batch::PackWoodJob>, u32)> =
                vec![(Vec::new(), 0); num_wood_pages];
            for &i in &next_wood_key.1 {
                if let Some(span) = self.trees[i].wood_far {
                    if let Some((jobs, out_offset)) = wood_jobs.get_mut(span.page as usize) {
                        jobs.push(crate::forest::batch::PackWoodJob {
                            first_index: span.first_index,
                            out_offset: *out_offset,
                            index_count: span.index_count,
                            base_vertex: span.base_vertex,
                        });
                        *out_offset = out_offset.saturating_add(span.index_count);
                    }
                }
            }
            for (p, (jobs, total)) in wood_jobs.iter().enumerate() {
                if let Err(err) = mirror.wood_packs[p].prepare(&self.gpu, jobs, *total) {
                    *self.frame_failed.lock().unwrap_or_else(|e| e.into_inner()) =
                        Some(err.to_string());
                    return;
                }
            }
            mirror.wood_key = Some(next_wood_key);
        }
    }

    /// Records the mirror's one pass: the sky from below, the packed trees,
    /// then the ground above the water's plane.
    pub(in crate::forest) fn record_reflection(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        ctx: &FrameContext<'_>,
        row: &SceneRow,
        timestamps: Option<wgpu::RenderPassTimestampWrites<'_>>,
        stats: &mut ForestStats,
    ) -> u32 {
        let Some((terrain, pipelines, mirror)) = self.valley_parts() else {
            return 0;
        };
        let Some(target) = mirror.target.as_ref().filter(|_| mirror.active) else {
            return 0;
        };
        let camera = mirrored(ctx.camera);
        self.scene.write_frame_into(
            &self.gpu,
            &mirror.scene_uniform,
            row,
            &camera,
            target.size,
            &ctx.light,
        );
        let mut pass = pass(
            encoder,
            "forest reflection",
            Target {
                colour: &target.colour,
                depth: &target.depth,
                resolve: None,
            },
            Some(self.scene.background(View::Whole)),
            timestamps,
        );
        let scene_group = &mirror.scene_group;
        let shadow_group = self.csm.group();
        pass.set_bind_group(0, scene_group, &[]);
        stats.draw_calls += mirror.sky.draw(&mut pass, true).draw_calls;
        let mut mirror_foliage_tris = 0u32;
        if let Some(table_group) = self.batch_state.table_group() {
            for (p, pack) in mirror.wood_packs.iter().enumerate() {
                let (Some(vertices), Some(indices)) = (
                    self.wood_arena
                        .page(p as u32)
                        .and_then(|page| page.vertices_buffer()),
                    pack.indices_buffer(),
                ) else {
                    continue;
                };
                let drawn = mirror.pipelines.draw_wood(
                    &mut pass,
                    [scene_group, table_group, shadow_group],
                    vertices,
                    indices,
                    pack.index_count(),
                );
                stats.draw_calls += drawn.draw_calls;
                stats.triangles = stats.triangles.saturating_add(drawn.triangles);
            }
            let mut fallback_tris = 0u32;
            for (&(bucket_id, _), slot) in &mirror.foliage.slots {
                if !slot.active() {
                    continue;
                }
                let Some(bucket) = self.foliage_arena.bucket(bucket_id) else {
                    continue;
                };
                let drawn = mirror.pipelines.draw_foliage_indirect(
                    &mut pass,
                    [scene_group, table_group, shadow_group],
                    bucket,
                    slot,
                );
                stats.draw_calls += drawn.draw_calls;
                fallback_tris = fallback_tris.saturating_add(drawn.triangles);
            }
            let (_, emitted_tris) = mirror.foliage.reported_counts(fallback_tris);
            stats.triangles = stats.triangles.saturating_add(emitted_tris);
            mirror_foliage_tris = emitted_tris;
        }
        // The bank's reeds and stones stand in the creek beside the trees.
        if let Some((growth, growth_pipelines)) = self.undergrowth_parts() {
            growth.draw_mirror(
                growth_pipelines,
                &mut pass,
                scene_group,
                shadow_group,
                stats,
            );
        }
        pass.set_bind_group(0, scene_group, &[]);
        pass.set_bind_group(2, shadow_group, &[]);
        pass.set_bind_group(3, &mirror.fallback_group, &[]);
        terrain.draw_mirror(pipelines, &mut pass);
        stats.draw_calls += 1;
        stats.triangles = stats.triangles.saturating_add(terrain.triangles());
        mirror_foliage_tris
    }
}
