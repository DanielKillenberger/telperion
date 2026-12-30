//! Texel-snapped 2-Cascade Shadow Map (CSM) support for `ForestRenderer`:
//! pairs the wide forest shadow map (Cascade 1) with a tight 2048×2048 near
//! cascade (108 m span, ~5.3 cm/texel, Cascade 0) snapped to sun-space texels.
use bytemuck::{Pod, Zeroable};
use telperion_core::{math::Vec3, surface::Bounds};

use crate::material_atlas::MaterialAtlas;
use crate::{
    buffer::Owned,
    device::Gpu,
    scene::SceneRow,
    shadow::{Light, Shadow, RESOLUTION},
    Camera,
};

/// Default half-extent (metres) of the near shadow cascade (~108 m full span).
pub(crate) const NEAR_HALF_EXTENT_M: f64 = 54.0;
const FOCUS_AHEAD_M: f64 = 24.0;
const NEAR_DEPTH_REACH_M: f64 = 220.0;
const CASTER_SWAY_PAD_M: f64 = 1.5;

/// Uniform block describing Cascade 0 (near cascade) for forest lit shaders (`80` bytes).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
pub(crate) struct NearCascadeUniform {
    pub matrix: [f32; 16],
    /// `[active_flag (1.0/0.0), texel_inv (1.0/2048.0), normal_offset_m, filter_texels]`.
    pub params: [f32; 4],
}

impl NearCascadeUniform {
    pub(crate) fn dormant() -> Self {
        Self {
            matrix: [0.0; 16],
            params: [0.0, 1.0 / RESOLUTION as f32, 0.0, 0.0],
        }
    }

    pub(crate) fn active(light: &Light, row: &SceneRow) -> Self {
        Self {
            matrix: light.view_projection,
            params: [
                1.0,
                1.0 / RESOLUTION as f32,
                (row.shadow_normal_offset * light.texel_size) as f32,
                row.shadow_filter_texels.clamp(0.5, 2.0) as f32,
            ],
        }
    }
}

/// Owns the near-cascade `Shadow` (`2048×2048`), `NearCascadeUniform` buffer,
/// the Hero group matching `Shadow::layout()`, and the combined
/// 10-binding `@group(2)` bind group for forest wood, foliage, and terrain.
pub(crate) struct ForestShadow {
    pub(super) near: Shadow,
    pub(super) uniform: Owned,
    layout: wgpu::BindGroupLayout,
    group: wgpu::BindGroup,
}

impl ForestShadow {
    pub(crate) fn new(gpu: &Gpu, wide: &Shadow, atlas: &MaterialAtlas) -> Self {
        let near = Shadow::new(gpu, atlas);
        let uniform = Owned::create(
            gpu,
            &wgpu::BufferDescriptor {
                label: Some("forest near cascade"),
                size: size_of::<NearCascadeUniform>() as u64,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            },
        );
        let frag_entry = |binding, ty| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty,
            count: None,
        };
        let depth_ty = wgpu::BindingType::Texture {
            sample_type: wgpu::TextureSampleType::Depth,
            view_dimension: wgpu::TextureViewDimension::D2,
            multisampled: false,
        };
        let uniform_ty = wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Uniform,
            has_dynamic_offset: false,
            min_binding_size: None,
        };
        let layout = crate::material_atlas::layout(
            gpu,
            &[
                frag_entry(0, depth_ty),
                frag_entry(
                    1,
                    wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Comparison),
                ),
                frag_entry(2, depth_ty),
                frag_entry(3, uniform_ty),
            ],
        );
        let group = Self::sampled_group(gpu, &layout, wide, &near, &uniform, atlas);
        let this = Self {
            near,
            uniform,
            layout,
            group,
        };
        this.write_uniform(gpu, &NearCascadeUniform::dormant());
        this
    }

    fn sampled_group(
        gpu: &Gpu,
        layout: &wgpu::BindGroupLayout,
        wide: &Shadow,
        near: &Shadow,
        uniform: &Owned,
        atlas: &MaterialAtlas,
    ) -> wgpu::BindGroup {
        atlas.group(
            gpu,
            layout,
            &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(wide.view()),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(wide.sampler()),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::TextureView(near.view()),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: uniform.as_entire_binding(),
                },
            ],
        )
    }
    pub(crate) fn rebind(&mut self, gpu: &Gpu, wide: &mut Shadow, atlas: &MaterialAtlas) {
        wide.rebind(gpu, atlas);
        self.near.rebind(gpu, atlas);
        self.group = Self::sampled_group(gpu, &self.layout, wide, &self.near, &self.uniform, atlas);
    }
    pub(crate) fn layout(&self) -> &wgpu::BindGroupLayout {
        &self.layout
    }

    pub(crate) fn group(&self) -> &wgpu::BindGroup {
        &self.group
    }

    pub(crate) fn bind_near_hero(&self, pass: &mut wgpu::RenderPass<'_>) {
        self.near.bind(pass);
    }

    pub(crate) fn begin_near<'encoder>(
        &self,
        encoder: &'encoder mut wgpu::CommandEncoder,
        clear: bool,
        timestamps: Option<wgpu::RenderPassTimestampWrites<'_>>,
    ) -> wgpu::RenderPass<'encoder> {
        self.near.begin(encoder, clear, timestamps)
    }

    pub(crate) fn write_uniform(&self, gpu: &Gpu, data: &NearCascadeUniform) {
        gpu.queue
            .write_buffer(&self.uniform, 0, bytemuck::bytes_of(data));
    }

    pub(crate) fn uniform_bytes(&self) -> u64 {
        self.uniform.size()
    }
}

/// Fits a texel-snapped orthographic near shadow cascade centered `24 m` ahead
/// of `camera` (clamped vertically into `forest_bounds`), returning `(Light, Bounds)`
/// where `Bounds` is the conservative world-space AABB enclosing near casters.
pub(crate) fn fit_near_light(
    row: &SceneRow,
    camera: &Camera,
    forest_bounds: Bounds,
    half_extent_m: f64,
) -> (Light, Bounds) {
    fit_near_grid(row, camera, forest_bounds, half_extent_m, 1)
}

/// Whole texels preserve the shadow lattice as the crop moves. In a still
/// stand the crop can stay put for several steps without changing the scale.
pub(super) fn fit_near_grid(
    row: &SceneRow,
    camera: &Camera,
    forest_bounds: Bounds,
    half_extent_m: f64,
    step_texels: u32,
) -> (Light, Bounds) {
    let (az, el) = (row.sun_azimuth.to_radians(), row.sun_elevation.to_radians());
    let back = Vec3::new(el.cos() * az.sin(), el.sin(), el.cos() * az.cos());
    let reference = if back.y.abs() > 0.999 {
        Vec3::Z
    } else {
        Vec3::Y
    };
    let right = reference.cross(back).normalized();
    let up = back.cross(right);

    let look = camera.target - camera.position;
    let horiz = Vec3::new(look.x, 0.0, look.z);
    let horiz_forward = if horiz.length_squared() > 1e-12 {
        horiz.normalized()
    } else {
        Vec3::ZERO
    };
    let (min_y, max_y) = (
        forest_bounds.min.y.min(forest_bounds.max.y),
        forest_bounds.min.y.max(forest_bounds.max.y),
    );
    let above = (camera.position.y - max_y).max(0.0);
    let ahead = FOCUS_AHEAD_M + (above * 1.5).min(72.0);
    let mut focus = camera.position + horiz_forward * ahead;
    focus.y = focus.y.clamp(min_y, max_y);

    let half = half_extent_m.max(1.0);
    let texel_size = (2.0 * half) / f64::from(RESOLUTION);
    let step = texel_size * f64::from(step_texels.max(1));
    let snap = |v: f64| (v / step).round() * step;
    let (cx, cy, cz) = (
        snap(right.dot(focus)),
        snap(up.dot(focus)),
        snap(back.dot(focus)),
    );

    let depth_reach = NEAR_DEPTH_REACH_M.max((max_y - min_y) + 180.0);
    let (low_x, high_x) = (cx - half, cx + half);
    let (low_y, high_y) = (cy - half, cy + half);
    let (low_z, high_z) = (cz - depth_reach, cz + depth_reach);

    let across = |lo: f64, hi: f64| (2.0 / (hi - lo), -(hi + lo) / (hi - lo));
    let (near, far) = (-high_z, -low_z);
    let depth = (1.0 / (near - far), near / (near - far));
    let axes = [
        (right, across(low_x, high_x)),
        (up, across(low_y, high_y)),
        (back, depth),
    ];

    let mut view_projection = [0.0f32; 16];
    for (slot, (axis, (scale, offset))) in axes.iter().enumerate() {
        view_projection[slot] = (axis.x * scale) as f32;
        view_projection[4 + slot] = (axis.y * scale) as f32;
        view_projection[8 + slot] = (axis.z * scale) as f32;
        view_projection[12 + slot] = *offset as f32;
    }
    view_projection[15] = 1.0;

    let (mut min, mut max) = (
        Vec3::new(f64::MAX, f64::MAX, f64::MAX),
        Vec3::new(f64::MIN, f64::MIN, f64::MIN),
    );
    for x in [low_x, high_x] {
        for y in [low_y, high_y] {
            for z in [low_z, high_z] {
                let p = right * x + up * y + back * z;
                min = Vec3::new(min.x.min(p.x), min.y.min(p.y), min.z.min(p.z));
                max = Vec3::new(max.x.max(p.x), max.y.max(p.y), max.z.max(p.z));
            }
        }
    }
    let light = Light {
        view_projection,
        direction: [back.x as f32, back.y as f32, back.z as f32, 0.0],
        texel_size,
    };
    (light, Bounds { min, max })
}

pub(crate) fn bounds_overlap(a: Bounds, b: Bounds) -> bool {
    a.min.x <= b.max.x
        && a.max.x >= b.min.x
        && a.min.y <= b.max.y
        && a.max.y >= b.min.y
        && a.min.z <= b.max.z
        && a.max.z >= b.min.z
}

fn project_bounds_extents(bounds: Bounds, light: &Light, pad: f64) -> ([f64; 3], [f64; 3]) {
    let min = bounds.min - Vec3::new(pad, pad, pad);
    let max = bounds.max + Vec3::new(pad, pad, pad);
    let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
    let m = &light.view_projection;
    for x in [min.x, max.x] {
        for y in [min.y, max.y] {
            for z in [min.z, max.z] {
                for axis in 0..3 {
                    let v = f64::from(m[axis]) * x
                        + f64::from(m[4 + axis]) * y
                        + f64::from(m[8 + axis]) * z
                        + f64::from(m[12 + axis]);
                    lo[axis] = lo[axis].min(v);
                    hi[axis] = hi[axis].max(v);
                }
            }
        }
    }
    (lo, hi)
}

/// True when `bounds` (padded for wind sway) intersects the near cascade's orthographic box.
pub(crate) fn intersects_near_frustum(bounds: Bounds, light: &Light) -> bool {
    let (lo, hi) = project_bounds_extents(bounds, light, CASTER_SWAY_PAD_M);
    hi[0] >= -1.0 && lo[0] <= 1.0 && hi[1] >= -1.0 && lo[1] <= 1.0 && hi[2] >= 0.0 && lo[2] <= 1.0
}

/// The views whose light the near map gives, and the lowest height a shadow
/// falls to there.
pub(crate) struct NearViews {
    pub(crate) planes: Vec<[[f32; 4]; 6]>,
    pub(crate) low: f64,
}

impl NearViews {
    /// Whether the shadow `bounds` throws, from its top down to the lowest
    /// ground, meets a view: a tree behind the eye still darkens what is in
    /// front of it, and one whose shadow falls behind too casts for nobody.
    pub(crate) fn meets_shadow(&self, bounds: Bounds, light: &Light) -> bool {
        let pad = Vec3::new(CASTER_SWAY_PAD_M, CASTER_SWAY_PAD_M, CASTER_SWAY_PAD_M);
        let (min, max) = (bounds.min - pad, bounds.max + pad);
        let sun = Vec3::new(
            f64::from(light.direction[0]),
            f64::from(light.direction[1]),
            f64::from(light.direction[2]),
        );
        let length = ((max.y - self.low) / sun.y.max(1e-6)).max(0.0);
        let fall = sun * -length;
        self.planes.iter().any(|view| {
            view.iter().all(|&plane| {
                let [x, y, z, d] = plane.map(f64::from);
                let furthest = |n: f64, lo: f64, hi: f64| (n * lo).max(n * hi);
                let caster = furthest(x, min.x, max.x)
                    + furthest(y, min.y, max.y)
                    + furthest(z, min.z, max.z);
                caster + Vec3::new(x, y, z).dot(fall).max(0.0) + d >= 0.0
            })
        })
    }
}

/// True when all 8 corners of `bounds` sit safely inside Cascade 0's interior (`[0.02, 0.98]` UV).
pub(crate) fn contained_in_near_cascade(bounds: Bounds, light: &Light) -> bool {
    let (lo, hi) = project_bounds_extents(bounds, light, 0.0);
    lo[0] >= -0.96
        && hi[0] <= 0.96
        && lo[1] >= -0.96
        && hi[1] <= 0.96
        && lo[2] >= 0.01
        && hi[2] <= 0.99
}

#[cfg(test)]
mod tests;
