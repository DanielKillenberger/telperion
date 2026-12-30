//! Shared GPU view-evaluated forest foliage selector (`ForestFoliageSelector`)
//! and reusable per-pass state (`FoliagePassState`) for steady, fading, and
//! mirrored vegetation draws.

mod feedback;
mod pass;
mod pipeline;
mod slot;
#[cfg(test)]
mod tests;

#[cfg(test)]
pub(super) use pass::{coarsest, drawn_pages};
pub(crate) use pass::{filled, FoliagePassState};
pub(crate) use pipeline::FoliageSelectPipelines;
use slot::{FoliageSelectConfig, PACKED_LEAF_BYTES};
pub(crate) use slot::{FoliageSelectSlot, DRAW_ARG_STRIDE, DRAW_SLOT_BYTES};

use crate::{
    device::{Gpu, RenderError, Result},
    forest::{
        arena::{
            ElementBucket, FoliageArena, CLUSTER_SPLIT_HI_PX, CLUSTER_SPLIT_LO_PX, GEOMORPH_HI_PX,
            GEOMORPH_LO_PX,
        },
        batch::ForestBatch,
        gpu_table::ForestGpuTable,
        hero_pool::HeroPool,
        tree::ForestTree,
        ForestTier, TierPolicy,
    },
    pass::aspect_of,
    select::frame::{pixels_per_metre, planes},
    Camera,
};

#[cfg(test)]
thread_local! {
    /// How many times nearer than it is a crown is chosen for, for a test that
    /// asks for every leaf of it.
    pub(crate) static NEARER: std::cell::Cell<f64> = const { std::cell::Cell::new(1.0) };
}
const FLAG_CULLING: u32 = 1;
const FLAG_FORCE_COARSEST: u32 = 2;
const FLAG_STILL_AIR: u32 = 4;
const FLAG_WOODLAND: u32 = 8;

/// Top-level GPU foliage selector owned by `ForestRenderer`: holds compiled
/// compute pipelines and steady + fading pass states.
pub(crate) struct ForestFoliageSelector {
    pub(crate) pipelines: FoliageSelectPipelines,
    pub(crate) steady: FoliagePassState,
    pub(crate) fade: FoliagePassState,
    storage_hard_limit: u64,
}

impl ForestFoliageSelector {
    pub(crate) fn new(
        gpu: &Gpu,
        scene: &wgpu::BindGroupLayout,
        tables: &wgpu::BindGroupLayout,
        samples: u32,
    ) -> Self {
        let limits = gpu.device.limits();
        let storage_hard_limit = limits
            .max_buffer_size
            .min(limits.max_storage_buffer_binding_size)
            & !3;
        Self {
            pipelines: FoliageSelectPipelines::new(gpu, scene, tables),
            steady: FoliagePassState::recorded(gpu, samples),
            fade: FoliagePassState::new(gpu),
            storage_hard_limit,
        }
    }

    pub(crate) fn hard_limit(&self) -> u64 {
        self.storage_hard_limit
    }

    #[cfg(test)]
    pub(crate) fn set_storage_limit_for_test(&mut self, limit: u64) {
        self.storage_hard_limit = limit & !3;
        self.steady.invalidate();
        self.fade.invalidate();
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn prepare(
        &mut self,
        gpu: &Gpu,
        batch: &ForestBatch,
        foliage_arena: &FoliageArena,
        hero_pool: &HeroPool,
        gpu_table: &ForestGpuTable,
        trees: &[ForestTree],
        tiers: &[ForestTier],
        heroes: &[usize],
        fading: &[usize],
        revision: u64,
        camera: &Camera,
        viewport: (u32, u32),
        policy: TierPolicy,
        coarser: f32,
        culling: bool,
    ) -> Result<()> {
        let mut steady_vis: Vec<(usize, f64)> = Vec::new();
        let mut fade_vis: Vec<(usize, f64)> = Vec::new();
        for (i, (tree, &tier)) in trees.iter().zip(tiers).enumerate() {
            if tier == ForestTier::Culled {
                continue;
            }
            let is_fading = fading.contains(&i);
            let centre = (tree.world_bounds.min + tree.world_bounds.max) * 0.5;
            let dist_sq = (centre - camera.position).length_squared();
            if is_fading {
                fade_vis.push((i, dist_sq));
            } else {
                steady_vis.push((i, dist_sq));
            }
        }
        steady_vis.sort_by(|a, b| a.1.total_cmp(&b.1));
        fade_vis.sort_by(|a, b| a.1.total_cmp(&b.1));

        self.steady.prepare(
            gpu,
            &self.pipelines,
            batch,
            foliage_arena,
            hero_pool,
            gpu_table,
            trees,
            &steady_vis,
            heroes,
            fading,
            revision,
            camera,
            viewport,
            policy,
            coarser,
            culling,
            false,
            self.storage_hard_limit,
        )?;
        self.fade.prepare(
            gpu,
            &self.pipelines,
            batch,
            foliage_arena,
            hero_pool,
            gpu_table,
            trees,
            &fade_vis,
            heroes,
            fading,
            revision,
            camera,
            viewport,
            policy,
            coarser,
            culling,
            false,
            self.storage_hard_limit,
        )?;
        Ok(())
    }

    pub(crate) fn dirty(&self) -> bool {
        self.steady.dirty() || self.fade.dirty()
    }

    pub(crate) fn clear_cursors(&self, encoder: &mut wgpu::CommandEncoder) {
        self.steady.clear_cursor(encoder);
        self.fade.clear_cursor(encoder);
    }

    pub(crate) fn dispatch(&self, pass: &mut wgpu::ComputePass<'_>) {
        self.steady.dispatch(&self.pipelines, pass);
        self.fade.dispatch(&self.pipelines, pass);
    }

    /// Whether it draws leaves that have records, which the wind changes from
    /// picture to picture though the same leaves are drawn.
    pub(crate) fn records(&self) -> bool {
        self.steady.records()
    }

    /// Works those records out; `scene` and `tables` are the frame's groups.
    pub(crate) fn record(
        &self,
        pass: &mut wgpu::ComputePass<'_>,
        scene: &wgpu::BindGroup,
        tables: &wgpu::BindGroup,
    ) {
        if self.records() {
            pass.set_pipeline(&self.pipelines.record);
            pass.set_bind_group(0, scene, &[]);
            pass.set_bind_group(1, tables, &[]);
            self.steady.record(pass);
        }
    }

    pub(crate) fn finish(&mut self, encoder: &mut wgpu::CommandEncoder) {
        self.steady.finish(encoder);
        self.fade.finish(encoder);
    }

    pub(crate) fn submitted(&mut self) {
        self.steady.submitted();
        self.fade.submitted();
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn read_drawn_blocking(&mut self, gpu: &Gpu) -> Result<(u32, u32, bool)> {
        let (s_drawn, s_tris, s_grow) = self
            .steady
            .read_drawn_blocking(gpu, self.storage_hard_limit)?;
        let (f_drawn, f_tris, f_grow) = self
            .fade
            .read_drawn_blocking(gpu, self.storage_hard_limit)?;
        Ok((
            s_drawn.saturating_add(f_drawn),
            s_tris.saturating_add(f_tris),
            s_grow || f_grow,
        ))
    }

    pub(crate) fn invalidate(&mut self) {
        self.steady.invalidate();
        self.fade.invalidate();
    }

    pub(crate) fn clear(&mut self) {
        self.steady.clear();
        self.fade.clear();
    }

    pub(crate) fn bytes(&self) -> u64 {
        self.steady.bytes() + self.fade.bytes()
    }
}

fn check_demand_limit(demand: u64, hard_limit: u64) -> Result<()> {
    let bytes = demand.saturating_mul(PACKED_LEAF_BYTES);
    if demand > u64::from(u32::MAX) || bytes > hard_limit {
        return Err(RenderError::Oversize {
            buffer: "forest foliage selected",
            bytes,
            limit: hard_limit,
        });
    }
    Ok(())
}

fn frame_config(
    camera: &Camera,
    viewport: (u32, u32),
    culling: bool,
    force_coarsest: bool,
) -> FoliageSelectConfig {
    let aspect = aspect_of(viewport);
    let view_proj = camera.view_projection(aspect);
    let raw_fwd = camera.target - camera.position;
    let forward = if raw_fwd.length_squared() > 1e-12 {
        raw_fwd.normalized()
    } else {
        telperion_core::math::Vec3::new(0.0, 0.0, -1.0)
    };
    let ppm = pixels_per_metre(f64::from(viewport.1.max(1)), camera.field_of_view);
    #[cfg(test)]
    let ppm = ppm * NEARER.get();
    let flags = u32::from(culling) * FLAG_CULLING | u32::from(force_coarsest) * FLAG_FORCE_COARSEST;
    FoliageSelectConfig {
        eye: [
            camera.position.x as f32,
            camera.position.y as f32,
            camera.position.z as f32,
            (camera.near as f32).max(1e-4),
        ],
        forward: [
            forward.x as f32,
            forward.y as f32,
            forward.z as f32,
            ppm as f32,
        ],
        planes: planes(&view_proj),
        sphere: [0.0; 4],
        deviations: [[0.0; 4]; 4],
        level_index_counts: [[0; 4]; 4],
        level_first_indices: [[0; 4]; 4],
        counts_a: [0; 4],
        counts_b: [0, 1, 0, flags],
        morph_split: [
            GEOMORPH_LO_PX,
            GEOMORPH_HI_PX,
            CLUSTER_SPLIT_LO_PX,
            CLUSTER_SPLIT_HI_PX,
        ],
        counts_c: [0; 4],
        section: [0.; 4],
        face: [0.; 4],
    }
}

/// Conservative upper bound on the finest `ElementBucket` level any leaf of
/// `tree` can select from `camera`, skipping unreachable indirect draws on
/// distant buckets while never clipping a reachable level.
fn max_reachable_level(
    bucket: &ElementBucket,
    max_leaf_scale: f32,
    max_pixels: f32,
    force_coarsest: bool,
) -> u32 {
    let n = bucket.levels.len();
    if force_coarsest || n <= 1 {
        return 0;
    }
    let max_scale_px = max_leaf_scale.max(0.01) * max_pixels;
    let mut finest = 0usize;
    for (l, level) in bucket.levels.iter().enumerate() {
        finest = l;
        if level.deviation * max_scale_px < GEOMORPH_LO_PX {
            break;
        }
    }
    finest as u32
}
