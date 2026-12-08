//! Shared-pass multi-tree forest renderer: one GPU, one sky/ground, one
//! shared 2048×2048 shadow map, shared wood/foliage/selection pipelines
//! compiled once, and distance-driven LOD across unique placed trees.
use std::sync::{Arc, Mutex};

use telperion_core::{math::Vec3, mesh::TreeMesh, surface::Bounds};

use crate::{
    curve::CurveDraw,
    device::{Gpu, Result},
    foliage::FoliagePipelines,
    forest::{
        tree::{shadow_foliage_stride, ForestTree, WoodCaster, WIDE_SHADOW_TEXEL_M},
        ForestTier, TierPolicy, TreePlacement,
    },
    pass::{self, Surface, Target, MULTISAMPLE},
    scene::{Scene, SceneRow, DEPTH_FORMAT},
    shadow::{Light, Shadow},
    wind::WindGpu,
    Camera, Timed,
};

#[cfg(not(target_arch = "wasm32"))]
use crate::{device::RenderError, Frame, FrameStats, Still};

/// Per-frame statistics reported by `ForestRenderer::draw` and `draw_timed`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ForestStats {
    pub draw_calls: u32,
    pub triangles: u32,
    pub foliage_instances: u32,
    pub hero_trees: u32,
    pub mid_trees: u32,
    pub far_trees: u32,
    pub culled_trees: u32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct ShadowKey {
    revision: u64,
    wind_revision: u64,
    light: Light,
    caster_stride: u32,
    policy: TierPolicy,
    caster_hash: u64,
    wind: Option<[u32; 4]>,
}

/// Renders a grove of unique placed trees in one shared depth buffer and one
/// shared world shadow map, sharing all shaders and pipelines across every tree.
pub struct ForestRenderer {
    pub(super) gpu: Gpu,
    pub(super) scene: Scene,
    pub(super) shadow: Shadow,
    pub(super) curve_draw: CurveDraw,
    foliage_pipelines: FoliagePipelines,
    wind_layout: wgpu::BindGroupLayout,
    pub(super) trees: Vec<ForestTree>,
    bounds: Option<Bounds>,
    pub(super) policy: TierPolicy,
    pub(super) wind_time: f32,
    wind_revision: u64,
    revision: u64,
    shadow_key: Option<ShadowKey>,
    shadow_reused: bool,
    surface: Surface,
    pub(super) frame_failed: Arc<Mutex<Option<String>>>,
}

impl ForestRenderer {
    /// Creates a forest renderer using the default multisample count (`MULTISAMPLE`).
    pub fn new(gpu: Gpu, colour_format: wgpu::TextureFormat) -> Self {
        Self::with_samples(gpu, colour_format, MULTISAMPLE)
    }

    /// Creates a forest renderer targeting `colour_format` at `samples` (clamped
    /// to 1 when the device does not offer that multisample count).
    pub fn with_samples(gpu: Gpu, colour_format: wgpu::TextureFormat, samples: u32) -> Self {
        let surface = Surface {
            format: colour_format,
            samples: pass::samples(
                gpu.supports_samples(colour_format, samples),
                gpu.supports_samples(DEPTH_FORMAT, samples),
                samples,
            ),
        };
        let shadow = Shadow::new(&gpu);
        let scene = Scene::new(&gpu, surface, &shadow);
        let wind_layout = WindGpu::make_layout(&gpu);
        let wood_plain = crate::shaders::module(&gpu, "wood", crate::shaders::wood(false));
        let wood_smooth = crate::shaders::module(&gpu, "smooth wood", crate::shaders::wood(true));
        let curve_draw = CurveDraw::new(
            &gpu,
            scene.layout(),
            &shadow,
            &wind_layout,
            surface,
            [&wood_plain, &wood_smooth],
        );
        let foliage_pipelines =
            FoliagePipelines::new(&gpu, scene.layout(), &shadow, &wind_layout, surface);
        Self {
            gpu,
            scene,
            shadow,
            curve_draw,
            foliage_pipelines,
            wind_layout,
            trees: Vec::new(),
            bounds: None,
            policy: TierPolicy::default(),
            wind_time: 0.0,
            wind_revision: 0,
            revision: 0,
            shadow_key: None,
            shadow_reused: false,
            surface,
            frame_failed: Arc::default(),
        }
    }

    pub fn gpu(&self) -> &Gpu {
        &self.gpu
    }

    pub fn colour_format(&self) -> wgpu::TextureFormat {
        self.surface.format
    }

    pub fn samples(&self) -> u32 {
        self.surface.samples
    }

    pub(crate) fn surface(&self) -> Surface {
        self.surface
    }

    pub fn frame_error(&self) -> Option<String> {
        self.frame_failed.lock().ok()?.clone()
    }

    pub fn shadow_cached(&self) -> bool {
        self.shadow_reused
    }

    /// Allocates an offscreen `Frame` matching this renderer's format and sample count.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn frame(&self, label: &str, size: (u32, u32)) -> Frame {
        Frame::for_forest(self, label, size)
    }

    /// Adds one unique placed tree to the forest, precomputing static coarse wood
    /// for Mid/Far tiers and uploading GPU buffers without compiling new pipelines.
    pub fn add_tree(
        &mut self,
        mesh: &TreeMesh,
        family: &telperion_core::Family,
        placement: TreePlacement,
    ) -> Result<usize> {
        let mut tree = ForestTree::new(
            &self.gpu,
            &self.scene,
            &self.shadow,
            &self.foliage_pipelines,
            &self.wind_layout,
            mesh,
            family,
            placement,
        )?;
        if self.scene.row().wind_strength > 0.0 {
            tree.update_wind(&self.gpu, self.scene.row(), self.wind_time);
        }
        let world_bounds = tree.world_bounds;
        let index = self.trees.len();
        self.trees.push(tree);
        self.bounds = Some(match self.bounds {
            Some(existing) => union_bounds(existing, world_bounds),
            None => world_bounds,
        });
        self.revision = self.revision.wrapping_add(1);
        self.shadow_key = None;
        Ok(index)
    }

    /// Removes all placed trees and invalidates the cached shadow map.
    pub fn clear(&mut self) {
        self.trees.clear();
        self.bounds = None;
        self.revision = self.revision.wrapping_add(1);
        self.shadow_key = None;
    }

    pub fn len(&self) -> usize {
        self.trees.len()
    }

    pub fn is_empty(&self) -> bool {
        self.trees.is_empty()
    }

    /// Combined world-space bounds across all placed trees (`None` when empty).
    pub fn bounds(&self) -> Option<Bounds> {
        self.bounds
    }

    pub fn set_scene(&mut self, row: SceneRow) {
        self.scene.set_row(row);
        if self.scene.row().wind_strength <= 0.0 {
            let mut reset = false;
            for tree in &mut self.trees {
                if tree.reset_wind(&self.gpu) {
                    reset = true;
                }
            }
            if reset {
                self.wind_revision = self.wind_revision.wrapping_add(1);
            }
        }
    }

    pub fn scene(&self) -> &SceneRow {
        self.scene.row()
    }

    pub fn set_tier_policy(&mut self, policy: TierPolicy) {
        if self.policy != policy {
            self.policy = policy;
            self.shadow_key = None;
            for tree in &mut self.trees {
                tree.last_selection = None;
            }
        }
    }

    pub fn tier_policy(&self) -> TierPolicy {
        self.policy
    }

    /// Advances each tree's wind solver with spatial gust phase lag across the
    /// forest (`t_tree = seconds - (pos.x * cos(rad) + pos.z * sin(rad)) / 8.0`)
    /// when `wind_strength > 0.0`, or resets all solvers when calm.
    pub fn set_wind_time(&mut self, seconds: f32) {
        self.wind_time = seconds;
        self.scene.set_wind_time(seconds);
        let world_row = *self.scene.row();
        let mut updated = false;
        for tree in &mut self.trees {
            if tree.update_wind(&self.gpu, &world_row, seconds) {
                updated = true;
            }
        }
        if updated {
            self.wind_revision = self.wind_revision.wrapping_add(1);
        }
    }

    /// Draws the forest into `target` at `viewport` dimensions.
    pub fn draw(
        &mut self,
        camera: &Camera,
        viewport: (u32, u32),
        target: Target<'_>,
    ) -> ForestStats {
        self.draw_with(camera, viewport, target, None)
    }

    /// Draws the forest while recording GPU timestamp pairs for surfacing,
    /// selection, shadow, and vegetation passes.
    pub fn draw_timed(
        &mut self,
        camera: &Camera,
        viewport: (u32, u32),
        target: Target<'_>,
        timed: Timed<'_>,
    ) -> ForestStats {
        self.draw_with(camera, viewport, target, Some(timed))
    }

    /// Renders one headless still at `(width, height)` and reads it back to the host.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn render(&mut self, camera: &Camera, width: u32, height: u32) -> Result<Still> {
        let frame = self.frame("forest still", (width, height));
        let stats = self.draw(camera, (width, height), frame.target());
        if let Some(detail) = self.frame_error() {
            return Err(self.gpu.lost().unwrap_or(RenderError::DeviceRefused {
                requirement: "the forest frame".into(),
                detail,
            }));
        }
        let mut hero_triangles = 0u32;
        for tree in &self.trees {
            if tree.last_tier == ForestTier::Hero {
                if let Some(target) = tree.wood_hero.as_ref().and_then(|c| c.camera.as_ref()) {
                    let report = target.report(&self.gpu);
                    hero_triangles = hero_triangles
                        .saturating_add(report.tube_triangles)
                        .saturating_add(report.ribbon_triangles);
                }
            }
        }
        let frame_stats = FrameStats {
            draw_calls: stats.draw_calls,
            triangles: stats.triangles.saturating_add(hero_triangles),
            instances: stats.foliage_instances,
        };
        crate::headless::readback(&self.gpu, &frame, width, height, frame_stats)
    }

    pub(super) fn recover_from_error(&mut self) {
        if self.frame_error().is_some() {
            *self.frame_failed.lock().unwrap_or_else(|e| e.into_inner()) = None;
            for tree in &mut self.trees {
                if let Some(hero) = tree.wood_hero.as_mut() {
                    hero.forget();
                }
                tree.last_selection = None;
            }
            self.shadow_key = None;
        }
    }

    pub(super) fn invalidate_shadow(&mut self) {
        self.shadow_key = None;
    }

    pub(super) fn plan_shadow(
        &mut self,
        world_row: &SceneRow,
        light: Light,
        stride: u32,
        tiers: &[ForestTier],
    ) -> bool {
        let wind = (world_row.wind_strength > 0.0).then_some([
            (world_row.wind_direction as f32).to_bits(),
            (world_row.wind_strength as f32).to_bits(),
            (world_row.wind_gust as f32).to_bits(),
            self.wind_time.to_bits(),
        ]);
        let wide_shadow = light.texel_size >= WIDE_SHADOW_TEXEL_M;
        let key = ShadowKey {
            revision: self.revision,
            wind_revision: self.wind_revision,
            light,
            caster_stride: stride,
            policy: self.policy,
            caster_hash: caster_state_hash(&self.trees, tiers, stride, wide_shadow),
            wind,
        };
        let map = self.shadow_key.as_ref() != Some(&key);
        self.shadow_reused = !map;
        self.shadow_key = Some(key);
        map
    }
}

fn caster_state_hash(
    trees: &[ForestTree],
    tiers: &[ForestTier],
    stride: u32,
    wide_shadow: bool,
) -> u64 {
    const OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
    const PRIME: u64 = 0x0100_0000_01b3;
    let mut hash = OFFSET_BASIS;
    let mut mix = |word: u64| {
        hash ^= word;
        hash = hash.wrapping_mul(PRIME);
    };
    mix(trees.len() as u64);
    for (tree, &tier) in trees.iter().zip(tiers) {
        let kind: WoodCaster = tree.shadow_wood_kind(tier, wide_shadow);
        let (shadow_active, shadow_prefix) = tree.foliage.shadow_prefix();
        let tree_stride = shadow_foliage_stride(tier, stride, wide_shadow);
        let effective_stride = tree.foliage.effective_caster_stride(tree_stride);
        mix(kind as u64);
        mix(u64::from(shadow_active));
        mix(u64::from(shadow_prefix.to_bits()));
        mix(u64::from(effective_stride));
    }
    hash
}

fn union_bounds(a: Bounds, b: Bounds) -> Bounds {
    Bounds {
        min: Vec3::new(
            a.min.x.min(b.min.x),
            a.min.y.min(b.min.y),
            a.min.z.min(b.min.z),
        ),
        max: Vec3::new(
            a.max.x.max(b.max.x),
            a.max.y.max(b.max.y),
            a.max.z.max(b.max.z),
        ),
    }
}
