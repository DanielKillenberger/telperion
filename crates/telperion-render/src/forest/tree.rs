//! Compact per-tree forest record referencing shared `WoodArena`, `FoliageArena`,
//! `ForestGpuTable`, and lazy `HeroSource` recipes, plus Hero-slot uniform and
//! hierarchical wind helpers.
use telperion_core::{
    material::MaterialParams, mesh::TreeMesh, supernatural::Reflection, surface::Bounds, Family,
};

use crate::{
    device::{Gpu, RenderError, Result},
    forest::{
        arena::{FoliageArena, FoliageSpan, WoodArena, WoodSpan},
        gpu_table::{FarWindState, ForestGpuTable, ForestMaterialGpu, ForestTreeGpu},
        hero_pool::{HeroSlot, HeroSource},
        ForestTier, TreePlacement,
    },
    scene::{BandShares, FrameInput, SceneRow},
    shadow::Light,
    view::View,
    Camera,
};

/// Horizontal wind convection speed (m/s) for inter-tree gust phase lag.
const GUST_WAVE_SPEED: f64 = 8.0;
/// Shadow-map texel width (m) at or above which `< 3 cm` twigs are sub-texel,
/// so Hero trees cast static `Mid` wood shadows and wider foliage strides.
pub(crate) const WIDE_SHADOW_TEXEL_M: f64 = 0.02;

pub(crate) fn shadow_foliage_stride(tier: ForestTier, stride: u32, wide_shadow: bool) -> u32 {
    if !wide_shadow {
        return stride.max(1);
    }
    match tier {
        ForestTier::Hero | ForestTier::Culled => stride.max(4),
        ForestTier::Mid => stride.max(2),
        ForestTier::Far => stride.max(1),
    }
}

/// Effective wood geometry cast into the shared shadow map for a tree on a frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub(crate) enum WoodCaster {
    None = 0,
    Hero = 1,
    HeroMid = 2,
    Mid = 3,
    Far = 4,
}

/// Lightweight per-tree metadata and arena spans (~1 KB CPU, zero per-tree GPU allocations).
pub(crate) struct ForestTree {
    pub(crate) placement: TreePlacement,
    #[allow(dead_code)]
    pub(crate) local_bounds: Bounds,
    pub(crate) world_bounds: Bounds,
    pub(crate) material: MaterialParams,
    pub(crate) reflection: Reflection,
    pub(crate) stalk: [f32; 4],
    pub(crate) colouring: f64,
    pub(crate) section_roundness: f64,
    pub(crate) smooth_bark: bool,
    pub(crate) band_shares: BandShares,
    pub(crate) crown: Option<Bounds>,
    pub(crate) leaf_reference: telperion_core::foliage::Reference,
    pub(crate) leaf_radius: f32,
    pub(crate) motion: telperion_core::motion::MotionRig,
    pub(crate) material_id: u32,
    pub(crate) wood_mid: Option<WoodSpan>,
    pub(crate) wood_far: Option<WoodSpan>,
    pub(crate) foliage: Option<FoliageSpan>,
    pub(crate) far_wind: FarWindState,
    pub(crate) hero_source: HeroSource,
    pub(crate) last_tier: ForestTier,
    pub(crate) active_prefix: f32,
    /// 1080p-normalized projected height from the last classification
    /// (`0` when culled), which the hysteresis, glide and streaming read.
    pub(crate) norm_px: f64,
    /// How far the Hero crown has glided from the share `Mid` handed it
    /// (`0`) to its full leaves (`1`); zero whenever the tree is not Hero.
    pub(crate) hero_blend: f32,
    /// True while a demoting Hero holds its slot to finish its downward glide
    /// to `Mid` without snapping.
    pub(crate) hero_retiring: bool,
    /// Screen-door fade-in progress for newly streamed trees (`0 -> 1`); `1`
    /// for trees placed before the first frame.
    pub(crate) spawn_blend: f32,
}

impl AsMut<FarWindState> for ForestTree {
    fn as_mut(&mut self) -> &mut FarWindState {
        &mut self.far_wind
    }
}

impl ForestTree {
    /// Packs `mesh` into the shared arenas and GPU table and returns a compact record.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn pack(
        gpu: &Gpu,
        tree_id: u32,
        mesh: &TreeMesh,
        family: &Family,
        placement: TreePlacement,
        initial_prefix: f32,
        hero_source: HeroSource,
        wood_arena: &mut WoodArena,
        foliage_arena: &mut FoliageArena,
        gpu_table: &mut ForestGpuTable,
    ) -> Result<Self> {
        if !placement.is_finite() {
            return Err(RenderError::InvalidInput(format!(
                "tree placement must have finite position and yaw, got {placement:?}"
            )));
        }
        crate::submit::fits(&gpu.device.limits(), mesh)?;

        let local_bounds = mesh.bounds;
        let world_bounds = placement.world_bounds(local_bounds);
        let material = family.drawn_material();
        let reflection = family.supernatural.reflection();
        let bloom = &family.applied().bloom;
        let stalk = [
            bloom.rachis,
            bloom.droop,
            0.5 * bloom.stamen_width,
            bloom.pedicel,
        ]
        .map(|v| v as f32);
        let smooth_bark = crate::wood::smooth_bark(&material);
        let section_roundness = mesh.foliage.element.section_roundness;
        let leaf_radius = crate::select::frame::sphere(&mesh.foliage.element)[3];
        let band_shares = BandShares::of(&mesh.foliage.element);
        let crown = crate::submit::crown_of(&mesh.foliage);
        let leaf_reference = mesh.foliage.instances.reference;

        let mat_gpu = ForestMaterialGpu::from_params(
            &material,
            &reflection,
            &band_shares,
            section_roundness,
            1.0,
        );
        let material_id = gpu_table.intern_material(mat_gpu)?;
        let (wood_mid, wood_far) = wood_arena.push_tree(tree_id, &mesh.curve)?;
        let foliage_span = foliage_arena.push_foliage(&mesh.foliage)?;
        let foliage = (foliage_span.resident_count > 0).then_some(foliage_span);

        let active_prefix = foliage.map_or(1.0, |s| {
            let floor = s.resident_count.min(24).max(1);
            let count = ((s.total_count as f32 * initial_prefix).ceil() as u32)
                .clamp(floor, s.resident_count);
            (count as f32 / s.total_count.max(1) as f32).clamp(1e-4, 1.0)
        });
        let phase = (tree_id as f32 * 0.618_034).fract();
        let far_wind = FarWindState::new(placement, mesh.motion, local_bounds);
        let mut gpu_row = ForestTreeGpu::new(
            placement,
            material_id,
            local_bounds,
            leaf_reference,
            leaf_radius,
            active_prefix,
            crown,
            phase,
        );
        gpu_row.wind_sway = far_wind.wind_sway();
        let pushed_id = gpu_table.push_tree(gpu_row)?;
        debug_assert_eq!(pushed_id, tree_id);

        Ok(Self {
            placement,
            local_bounds,
            world_bounds,
            material,
            reflection,
            stalk,
            colouring: 1.0,
            section_roundness,
            smooth_bark,
            band_shares,
            crown,
            leaf_reference,
            leaf_radius,
            motion: mesh.motion,
            material_id,
            wood_mid,
            wood_far,
            foliage,
            far_wind,
            hero_source,
            last_tier: ForestTier::Culled,
            active_prefix,
            norm_px: 0.0,
            hero_blend: 0.0,
            hero_retiring: false,
            spawn_blend: 1.0,
        })
    }

    /// Wood span drawn in the batched vegetation pass for `tier`.
    pub(crate) fn veg_wood_span(&self, tier: ForestTier) -> Option<WoodSpan> {
        match tier {
            ForestTier::Far => self.wood_far.or(self.wood_mid),
            _ => self.wood_mid.or(self.wood_far),
        }
    }

    /// Wood span drawn in the batched shadow pass for `tier`.
    pub(crate) fn shadow_wood_span(&self, tier: ForestTier) -> Option<WoodSpan> {
        match tier {
            ForestTier::Far | ForestTier::Culled => self.wood_far.or(self.wood_mid),
            ForestTier::Hero | ForestTier::Mid => self.wood_mid.or(self.wood_far),
        }
    }

    pub(crate) fn shadow_wood_kind(
        &self,
        hero_slot: Option<&HeroSlot>,
        tier: ForestTier,
        wide_shadow: bool,
    ) -> WoodCaster {
        if tier == ForestTier::Hero {
            if let Some(slot) = hero_slot {
                let has_hero = slot.wood_hero.as_ref().is_some_and(|h| h.sun.is_some());
                let has_hero_mid = slot.wood_mid_shadow.is_some();
                return match (wide_shadow, has_hero, has_hero_mid) {
                    (true, _, true) => WoodCaster::HeroMid,
                    (true, true, false) => WoodCaster::Hero,
                    (false, true, _) => WoodCaster::Hero,
                    (false, false, true) => WoodCaster::HeroMid,
                    _ => WoodCaster::None,
                };
            }
        }
        let (has_mid, has_far) = (self.wood_mid.is_some(), self.wood_far.is_some());
        match (tier, has_mid, has_far) {
            (ForestTier::Hero | ForestTier::Mid, true, _) => WoodCaster::Mid,
            (ForestTier::Hero | ForestTier::Mid, false, true) => WoodCaster::Far,
            (ForestTier::Far | ForestTier::Culled, _, true) => WoodCaster::Far,
            (ForestTier::Far | ForestTier::Culled, true, false) => WoodCaster::Mid,
            _ => WoodCaster::None,
        }
    }

    /// Active resident placement count for `target_prefix` (`0` when no foliage),
    /// keeping a floor of at least `resident_count.min(24)` so distant trees never vanish.
    pub(crate) fn active_foliage_count(&self, target_prefix: f32) -> (u32, f32) {
        let Some(span) = self.foliage else {
            return (0, 1.0);
        };
        let floor = span.resident_count.min(24).max(1);
        let count = ((span.total_count as f32 * target_prefix).ceil() as u32)
            .clamp(floor, span.resident_count);
        let share = (count as f32 / span.total_count.max(1) as f32).clamp(1e-4, 1.0);
        (count, share)
    }

    pub(crate) fn update_hero_wind(
        &self,
        slot: &mut HeroSlot,
        gpu: &Gpu,
        world_row: &SceneRow,
        seconds: f32,
        wind_revision: u64,
    ) -> bool {
        let strength = world_row.wind_strength as f32;
        if strength > 0.0 {
            slot.ensure_wind_maps(gpu);
            let world_rad = world_row.wind_direction.to_radians();
            let lag = ((self.placement.position.x * world_rad.cos()
                + self.placement.position.z * world_rad.sin())
                / GUST_WAVE_SPEED) as f32;
            let local_row = self.placement.local_scene_row(world_row);
            let local_dir_rad = local_row.wind_direction.to_radians() as f32;
            slot.wind_time = seconds - lag;
            slot.wind.advance_lagged(
                seconds,
                lag,
                strength,
                local_dir_rad,
                world_row.wind_gust as f32,
            );
            slot.wind_gpu.upload(gpu, slot.wind.poses());
            slot.wind_revision = wind_revision;
            true
        } else {
            slot.wind_time = seconds;
            slot.wind_revision = wind_revision;
            reset_hero_wind(slot, gpu)
        }
    }

    pub(crate) fn write_hero_light_uniform(
        &self,
        slot: &HeroSlot,
        gpu: &Gpu,
        world_row: &SceneRow,
        world_light: &Light,
        stride: u32,
    ) {
        self.write_hero_light_into(
            &slot.light_uniform,
            slot,
            gpu,
            world_row,
            world_light,
            stride,
        );
    }

    pub(crate) fn write_hero_near_light_uniform(
        &self,
        slot: &HeroSlot,
        gpu: &Gpu,
        world_row: &SceneRow,
        near_light: &Light,
        stride: u32,
    ) {
        self.write_hero_light_into(
            &slot.near_light_uniform,
            slot,
            gpu,
            world_row,
            near_light,
            stride,
        );
    }

    fn write_hero_light_into(
        &self,
        buffer: &wgpu::Buffer,
        slot: &HeroSlot,
        gpu: &Gpu,
        world_row: &SceneRow,
        world_light: &Light,
        stride: u32,
    ) {
        let local_light = self.placement.local_light(world_light);
        let local_row = self.placement.local_scene_row(world_row);
        let local_wind =
            crate::scene::wind_uniforms(&local_row, self.motion, slot.wind_time, View::Whole);
        let (_, shadow_prefix) = slot.foliage.shadow_prefix();
        let effective_stride = slot.foliage.effective_caster_stride(stride);
        crate::shadow::write_light(
            gpu,
            buffer,
            &local_light,
            effective_stride,
            shadow_prefix,
            slot.foliage.caster_shape,
            self.leaf_reference,
            local_wind,
        );
    }

    pub(crate) fn write_hero_scene_uniforms(
        &self,
        slot: &HeroSlot,
        gpu: &Gpu,
        world_row: &SceneRow,
        world_camera: &Camera,
        viewport: (u32, u32),
        world_light: &Light,
    ) {
        let local_camera = self.placement.local_camera(world_camera);
        let local_light = self.placement.local_light(world_light);
        let local_row = self.placement.local_scene_row(world_row);
        let input = FrameInput {
            row: &local_row,
            material: &self.material,
            reflection: &self.reflection,
            stalk: self.stalk,
            colouring: self.colouring,
            mask: false,
            section_roundness: self.section_roundness,
            leaf_radius: self.leaf_radius,
            band_shares: &self.band_shares,
            crown: self.crown,
            leaf_reference: self.leaf_reference,
            motion: self.motion,
            wind_time: slot.wind_time,
            foliage_prefix: slot.foliage.prefix_share(),
            scatter: 0.0,
            hero_fade: if self.hero_blend < 0.999 {
                self.hero_blend.max(0.001)
            } else {
                0.0
            },
        };
        let organ_target = slot
            .organ_uniform
            .as_ref()
            .zip(slot.organ_reference)
            .map(|(buf, (reference, radius))| (&**buf, reference, radius));
        crate::scene::write_tree_uniforms(
            gpu,
            &slot.scene_uniform,
            organ_target,
            &input,
            &local_camera,
            viewport,
            &local_light,
            View::Whole,
        );
    }
}

pub(crate) fn reset_hero_wind(slot: &mut HeroSlot, gpu: &Gpu) -> bool {
    if slot.wind.reset() {
        slot.wind_gpu.upload(gpu, slot.wind.poses());
        true
    } else {
        false
    }
}
