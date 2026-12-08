//! Per-tree GPU resources, static coarse wood tiers, wind solver, and uniform
//! buffers owned by `ForestRenderer`. Shares all shaders and pipelines across
//! the forest so adding trees compiles zero new pipelines.
use telperion_core::{
    material::MaterialParams, mesh::TreeMesh, supernatural::Reflection, surface::Bounds,
};

use crate::{
    buffer::Owned,
    curve::{CurveGpu, StaticWood},
    device::{Gpu, RenderError, Result},
    foliage::{Foliage, FoliagePipelines},
    forest::{ForestTier, TreePlacement},
    scene::{BandShares, FrameInput, Scene, SceneRow},
    select::Level,
    shadow::{Light, Shadow},
    view::View,
    wind::{WindGpu, WindSolver},
    Camera,
};

/// Cutoff radii and tessellation error tolerances (metres) for static wood tiers.
const MID_MIN_RADIUS: f64 = 0.03;
const MID_ERROR_M: f64 = 0.02;
const FAR_MIN_RADIUS: f64 = 0.06;
const FAR_ERROR_M: f64 = 0.04;
/// Horizontal wind convection speed (m/s) for inter-tree gust phase lag.
const GUST_WAVE_SPEED: f64 = 8.0;
/// Shadow-map texel width (m) at or above which `< 3 cm` twigs are sub-texel,
/// so Hero trees cast static `Mid` wood shadows and wider foliage strides.
pub(crate) const WIDE_SHADOW_TEXEL_M: f64 = 0.02;

pub(crate) fn shadow_foliage_stride(tier: ForestTier, stride: u32, wide_shadow: bool) -> u32 {
    if !wide_shadow {
        return stride;
    }
    match tier {
        ForestTier::Hero | ForestTier::Culled => stride.max(4),
        ForestTier::Mid => stride.max(2),
        ForestTier::Far => stride,
    }
}

/// Effective wood geometry cast into the shared shadow map for a tree on a frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub(crate) enum WoodCaster {
    None = 0,
    Hero = 1,
    Mid = 2,
    Far = 3,
}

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
    pub(crate) organ_reference: Option<(telperion_core::foliage::Reference, f32)>,
    pub(crate) motion: telperion_core::motion::MotionRig,
    pub(crate) wood_hero: Option<CurveGpu>,
    pub(crate) wood_mid: Option<StaticWood>,
    pub(crate) wood_far: Option<StaticWood>,
    pub(crate) foliage: Foliage,
    pub(crate) organ: Option<Foliage>,
    pub(crate) wind: WindSolver,
    pub(crate) wind_gpu: WindGpu,
    pub(crate) wind_time: f32,
    pub(crate) scene_uniform: Owned,
    pub(crate) scene_group: wgpu::BindGroup,
    pub(crate) organ_uniform: Option<Owned>,
    pub(crate) organ_group: Option<wgpu::BindGroup>,
    pub(crate) light_uniform: Owned,
    pub(crate) light_group: wgpu::BindGroup,
    pub(crate) last_tier: ForestTier,
    pub(crate) last_selection: Option<(Camera, (u32, u32), Option<f32>)>,
}

impl ForestTree {
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn new(
        gpu: &Gpu,
        scene: &Scene,
        shadow: &Shadow,
        foliage_pipelines: &FoliagePipelines,
        wind_layout: &wgpu::BindGroupLayout,
        mesh: &TreeMesh,
        family: &telperion_core::Family,
        placement: TreePlacement,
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

        let mut wind = WindSolver::default();
        wind.set_tree(
            &mesh.curve,
            mesh.motion,
            mesh.bounds,
            Some(&mesh.foliage.instances),
            mesh.organ.as_ref().map(|o| &o.instances),
        );
        let run_to_limb = wind.run_to_limb();

        let wood_hero =
            (!mesh.curve.clusters.is_empty()).then(|| CurveGpu::new(gpu, &mesh.curve, run_to_limb));
        let wood_mid = build_static_wood(
            gpu,
            &mesh.curve,
            run_to_limb,
            MID_MIN_RADIUS,
            MID_ERROR_M,
            true,
        )?;
        let wood_far = build_static_wood(
            gpu,
            &mesh.curve,
            run_to_limb,
            FAR_MIN_RADIUS,
            FAR_ERROR_M,
            false,
        )?;

        let mut foliage = Foliage::with_pipelines(gpu, foliage_pipelines, false);
        foliage.submit(gpu, &mesh.foliage, Level::Chosen);

        let (organ, organ_reference, organ_uniform, organ_group) =
            match mesh.organ.as_ref().filter(|o| !o.instances.is_empty()) {
                Some(organ_mesh) => {
                    let mut organ = Foliage::with_pipelines(gpu, foliage_pipelines, true);
                    organ.set_stalk(stalk[0], stalk[3], stalk[1]);
                    organ.submit(gpu, organ_mesh, Level::Chosen);
                    let radius =
                        crate::select::frame::sphere(&crate::card::carded(&organ_mesh.element))[3];
                    let (buf, group) = scene.create_uniform_buffer(gpu, "forest organ uniforms");
                    (
                        Some(organ),
                        Some((organ_mesh.instances.reference, radius)),
                        Some(buf),
                        Some(group),
                    )
                }
                None => (None, None, None, None),
            };

        let wind_gpu = WindGpu::with_layout(gpu, wind_layout.clone());
        let (scene_uniform, scene_group) = scene.create_uniform_buffer(gpu, "forest tree uniforms");
        let (light_uniform, light_group) =
            shadow.create_light_buffer(gpu, "forest tree light uniforms");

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
            organ_reference,
            motion: mesh.motion,
            wood_hero,
            wood_mid,
            wood_far,
            foliage,
            organ,
            wind,
            wind_gpu,
            wind_time: 0.0,
            scene_uniform,
            scene_group,
            organ_uniform,
            organ_group,
            light_uniform,
            light_group,
            last_tier: ForestTier::Hero,
            last_selection: None,
        })
    }

    pub(crate) fn static_wood(&self, tier: ForestTier) -> Option<&StaticWood> {
        match tier {
            ForestTier::Far => self.wood_far.as_ref().or(self.wood_mid.as_ref()),
            _ => self.wood_mid.as_ref(),
        }
    }

    pub(crate) fn shadow_wood_kind(&self, tier: ForestTier, wide_shadow: bool) -> WoodCaster {
        let has_hero = self.wood_hero.as_ref().is_some_and(|h| h.sun.is_some());
        let (has_mid, has_far) = (self.wood_mid.is_some(), self.wood_far.is_some());
        match (tier, wide_shadow, has_hero, has_mid, has_far) {
            (ForestTier::Hero, true, _, true, _) => WoodCaster::Mid,
            (ForestTier::Hero, _, true, _, _) => WoodCaster::Hero,
            (ForestTier::Hero | ForestTier::Mid, _, _, true, _) => WoodCaster::Mid,
            (ForestTier::Hero | ForestTier::Mid, _, _, false, true) => WoodCaster::Far,
            (ForestTier::Far | ForestTier::Culled, _, _, _, true) => WoodCaster::Far,
            (ForestTier::Far | ForestTier::Culled, _, _, true, false) => WoodCaster::Mid,
            _ => WoodCaster::None,
        }
    }

    pub(crate) fn shadow_wood(&self, tier: ForestTier) -> Option<&StaticWood> {
        match tier {
            ForestTier::Far | ForestTier::Culled => {
                self.wood_far.as_ref().or(self.wood_mid.as_ref())
            }
            ForestTier::Hero | ForestTier::Mid => self.wood_mid.as_ref().or(self.wood_far.as_ref()),
        }
    }

    pub(crate) fn ensure_wind_maps(&mut self, gpu: &Gpu) {
        let (foliage_map, organ_map) = self.wind.take_lazy_maps();
        if let Some(limbs) = foliage_map {
            self.foliage.set_limbs(gpu, &limbs);
        }
        if let (Some(limbs), Some(organ)) = (organ_map, self.organ.as_mut()) {
            organ.set_limbs(gpu, &limbs);
        }
    }

    pub(crate) fn update_wind(&mut self, gpu: &Gpu, world_row: &SceneRow, seconds: f32) -> bool {
        let strength = world_row.wind_strength as f32;
        if strength > 0.0 {
            self.ensure_wind_maps(gpu);
            let world_rad = world_row.wind_direction.to_radians();
            let lag = ((self.placement.position.x * world_rad.cos()
                + self.placement.position.z * world_rad.sin())
                / GUST_WAVE_SPEED) as f32;
            let local_row = self.placement.local_scene_row(world_row);
            let local_dir_rad = local_row.wind_direction.to_radians() as f32;
            self.wind_time = seconds - lag;
            self.wind.advance_lagged(
                seconds,
                lag,
                strength,
                local_dir_rad,
                world_row.wind_gust as f32,
            );
            self.wind_gpu.upload(gpu, self.wind.poses());
            true
        } else {
            self.wind_time = seconds;
            self.reset_wind(gpu)
        }
    }

    pub(crate) fn reset_wind(&mut self, gpu: &Gpu) -> bool {
        if self.wind.reset() {
            self.wind_gpu.upload(gpu, self.wind.poses());
            true
        } else {
            false
        }
    }

    pub(crate) fn write_light_uniform(
        &self,
        gpu: &Gpu,
        world_row: &SceneRow,
        world_light: &Light,
        stride: u32,
    ) {
        let local_light = self.placement.local_light(world_light);
        let local_row = self.placement.local_scene_row(world_row);
        let local_wind =
            crate::scene::wind_uniforms(&local_row, self.motion, self.wind_time, View::Whole);
        let (_, shadow_prefix) = self.foliage.shadow_prefix();
        let effective_stride = self.foliage.effective_caster_stride(stride);
        crate::shadow::write_light(
            gpu,
            &self.light_uniform,
            &local_light,
            effective_stride,
            shadow_prefix,
            self.foliage.caster_shape,
            self.leaf_reference,
            local_wind,
        );
    }

    pub(crate) fn write_scene_uniforms(
        &self,
        gpu: &Gpu,
        world_row: &SceneRow,
        world_camera: &Camera,
        viewport: (u32, u32),
        world_light: &Light,
        tier: ForestTier,
    ) {
        let local_camera = self.placement.local_camera(world_camera);
        let local_light = self.placement.local_light(world_light);
        let mut local_row = self.placement.local_scene_row(world_row);
        if matches!(tier, ForestTier::Mid | ForestTier::Far) {
            local_row.shadow_filter_texels = local_row.shadow_filter_texels.min(1.0);
        }
        let draw_organ = matches!(tier, ForestTier::Hero | ForestTier::Mid);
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
            wind_time: self.wind_time,
            foliage_prefix: self.foliage.prefix_share(),
        };
        let organ_target = draw_organ
            .then(|| {
                self.organ_uniform
                    .as_ref()
                    .zip(self.organ_reference)
                    .map(|(buf, (reference, radius))| (&**buf, reference, radius))
            })
            .flatten();
        crate::scene::write_tree_uniforms(
            gpu,
            &self.scene_uniform,
            organ_target,
            &input,
            &local_camera,
            viewport,
            &local_light,
            View::Whole,
        );
    }
}

fn build_static_wood(
    gpu: &Gpu,
    curve: &telperion_core::surface::Curve,
    run_to_limb: &[u32],
    min_radius: f64,
    error_m: f64,
    fallback_to_full: bool,
) -> Result<Option<StaticWood>> {
    if curve.clusters.is_empty() {
        return Ok(None);
    }
    let coarse = curve.coarse_prefix(min_radius, error_m)?;
    if let Some(wood) = StaticWood::from_coarse(gpu, &coarse, run_to_limb)? {
        return Ok(Some(wood));
    }
    if fallback_to_full && min_radius > 0.0 {
        let full = curve.coarse_prefix(0.0, error_m)?;
        return StaticWood::from_coarse(gpu, &full, run_to_limb);
    }
    Ok(None)
}
