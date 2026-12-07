//! Rigid world placements for individual trees in a forest: translation plus
//! right-handed Y-axis yaw, with exact inverses that bring world cameras,
//! shadow matrices, and wind directions into each tree's local frame so every
//! existing single-tree shader draws directly into shared world depth and
//! shadow maps.
use telperion_core::{math::Vec3, surface::Bounds};

use crate::{shadow::Light, Camera, SceneRow};

/// Rigid horizontal placement of one tree in world space (metres, Y up, right-handed).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TreePlacement {
    pub position: Vec3,
    pub yaw_rad: f64,
}

impl Default for TreePlacement {
    fn default() -> Self {
        Self {
            position: Vec3::ZERO,
            yaw_rad: 0.0,
        }
    }
}

/// Right-handed rotation about +Y: `(x*cos + z*sin, y, -x*sin + z*cos)`.
fn rotate_y(angle: f64, v: Vec3) -> Vec3 {
    let (s, c) = angle.sin_cos();
    Vec3::new(v.x * c + v.z * s, v.y, -v.x * s + v.z * c)
}

/// Column-major 4×4 matrix product `a * b`.
fn mul_mat4_col(a: &[f64; 16], b: &[f64; 16]) -> [f32; 16] {
    let mut out = [0.0f32; 16];
    for col in 0..4 {
        for row in 0..4 {
            let sum: f64 = (0..4).map(|k| a[k * 4 + row] * b[col * 4 + k]).sum();
            out[col * 4 + row] = sum as f32;
        }
    }
    out
}

impl TreePlacement {
    pub fn new(position: Vec3, yaw_rad: f64) -> Self {
        Self { position, yaw_rad }
    }

    pub fn is_finite(&self) -> bool {
        self.position.is_finite() && self.yaw_rad.is_finite()
    }

    /// Maps a tree-local point into world space: `R_y(yaw_rad) * local + position`.
    pub fn world_point(&self, local: Vec3) -> Vec3 {
        rotate_y(self.yaw_rad, local) + self.position
    }

    /// Exact inverse of `world_point`: `R_y(-yaw_rad) * (world - position)`.
    pub fn local_point(&self, world: Vec3) -> Vec3 {
        rotate_y(-self.yaw_rad, world - self.position)
    }

    /// Rotates a world-space direction vector into tree-local space.
    pub fn local_direction(&self, world_dir: Vec3) -> Vec3 {
        rotate_y(-self.yaw_rad, world_dir)
    }

    fn model_matrix_f64(&self) -> [f64; 16] {
        let (s, c) = self.yaw_rad.sin_cos();
        [
            c,
            0.0,
            -s,
            0.0,
            0.0,
            1.0,
            0.0,
            0.0,
            s,
            0.0,
            c,
            0.0,
            self.position.x,
            self.position.y,
            self.position.z,
            1.0,
        ]
    }

    /// Column-major 4×4 rigid transform `M` such that
    /// `M * [x, y, z, 1]^T == [world_point(x, y, z), 1]^T`.
    pub fn model_matrix(&self) -> [f32; 16] {
        self.model_matrix_f64().map(|v| v as f32)
    }

    /// Tight world-space AABB enclosing all 8 transformed corners of `local`.
    pub fn world_bounds(&self, local: Bounds) -> Bounds {
        let (a, b) = (local.min, local.max);
        let corners = [
            Vec3::new(a.x, a.y, a.z),
            Vec3::new(b.x, a.y, a.z),
            Vec3::new(a.x, b.y, a.z),
            Vec3::new(b.x, b.y, a.z),
            Vec3::new(a.x, a.y, b.z),
            Vec3::new(b.x, a.y, b.z),
            Vec3::new(a.x, b.y, b.z),
            Vec3::new(b.x, b.y, b.z),
        ];
        let first = self.world_point(corners[0]);
        let (mut min, mut max) = (first, first);
        for &corner in &corners[1..] {
            let w = self.world_point(corner);
            min = Vec3::new(min.x.min(w.x), min.y.min(w.y), min.z.min(w.z));
            max = Vec3::new(max.x.max(w.x), max.y.max(w.y), max.z.max(w.z));
        }
        Bounds { min, max }
    }

    /// Expresses a world camera in this tree's local space so
    /// `local_camera.view_projection(aspect) * local == world.view_projection(aspect) * world_point(local)`.
    pub fn local_camera(&self, world: &Camera) -> Camera {
        Camera {
            position: self.local_point(world.position),
            target: self.local_point(world.target),
            field_of_view: world.field_of_view,
            near: world.near,
            far: world.far,
        }
    }

    /// Expresses a shared world sun light in this tree's local space via
    /// `LVP_local = LVP_world * M_tree` and rotated light direction.
    pub fn local_light(&self, world: &Light) -> Light {
        let world_vp = world.view_projection.map(f64::from);
        let model = self.model_matrix_f64();
        let view_projection = mul_mat4_col(&world_vp, &model);
        let dir = self.local_direction(Vec3::new(
            f64::from(world.direction[0]),
            f64::from(world.direction[1]),
            f64::from(world.direction[2]),
        ));
        Light {
            view_projection,
            direction: [dir.x as f32, dir.y as f32, dir.z as f32, world.direction[3]],
            texel_size: world.texel_size,
        }
    }

    /// Adjusts `world`'s wind direction into this tree's local horizontal frame.
    ///
    /// Both `scene/frame.rs` and `wind.rs` interpret `wind_direction` (degrees)
    /// as horizontal vector `(cos θ, 0, sin θ)`. Under inverse right-handed Y
    /// rotation `R_y(-yaw)`, `(cos θ, 0, sin θ)` maps to
    /// `(cos(θ + yaw), 0, sin(θ + yaw))`.
    pub fn local_scene_row(&self, world: &SceneRow) -> SceneRow {
        let mut local = *world;
        local.wind_direction = (world.wind_direction + self.yaw_rad.to_degrees()).rem_euclid(360.0);
        local
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{hero_pose, shadow, GROUND_REACH};

    fn mul_mat4_vec4(m: &[f32; 16], v: [f32; 4]) -> [f64; 4] {
        let mut out = [0.0f64; 4];
        for (row, slot) in out.iter_mut().enumerate() {
            *slot = (0..4)
                .map(|col| f64::from(m[col * 4 + row]) * f64::from(v[col]))
                .sum();
        }
        out
    }

    fn sample_placements() -> [TreePlacement; 4] {
        [
            TreePlacement::default(),
            TreePlacement::new(Vec3::new(12.5, 0.0, -7.25), 0.7),
            TreePlacement::new(Vec3::new(-18.0, 1.5, 22.0), std::f64::consts::FRAC_PI_2),
            TreePlacement::new(Vec3::new(5.0, -0.4, 31.0), -2.35),
        ]
    }

    fn sample_points() -> [Vec3; 4] {
        [
            Vec3::ZERO,
            Vec3::new(3.2, 8.5, -1.7),
            Vec3::new(-4.1, 0.25, 5.9),
            Vec3::new(1.0, 18.0, 2.5),
        ]
    }

    #[test]
    fn placement_round_trips_points_and_matches_model_matrix() {
        assert!(TreePlacement::default().is_finite());
        assert!(!TreePlacement::new(Vec3::new(f64::NAN, 0.0, 0.0), 0.0).is_finite());
        assert!(!TreePlacement::new(Vec3::ZERO, f64::INFINITY).is_finite());

        for placement in sample_placements() {
            let m = placement.model_matrix();
            for p in sample_points() {
                let w = placement.world_point(p);
                let back = placement.local_point(w);
                assert!(
                    (back - p).length() < 1e-12,
                    "round-trip failed for {placement:?} at {p:?}: {back:?}"
                );
                let mv = mul_mat4_vec4(&m, [p.x as f32, p.y as f32, p.z as f32, 1.0]);
                assert!((mv[0] - w.x).abs() < 1e-4, "{mv:?} vs {w:?}");
                assert!((mv[1] - w.y).abs() < 1e-4, "{mv:?} vs {w:?}");
                assert!((mv[2] - w.z).abs() < 1e-4, "{mv:?} vs {w:?}");
                assert!((mv[3] - 1.0).abs() < 1e-6, "{mv:?}");
            }
        }
    }

    #[test]
    fn local_camera_view_projection_matches_world_camera_times_model() {
        let forest_bounds = Bounds {
            min: Vec3::new(-30.0, 0.0, -30.0),
            max: Vec3::new(30.0, 24.0, 30.0),
        };
        let aspect = 16.0 / 9.0;
        let world_cam = hero_pose(forest_bounds, aspect, GROUND_REACH);
        let world_vp = world_cam.view_projection(aspect);

        for placement in sample_placements() {
            let local_cam = placement.local_camera(&world_cam);
            let local_vp = local_cam.view_projection(aspect);
            for p in sample_points() {
                let w = placement.world_point(p);
                let clip_world =
                    mul_mat4_vec4(&world_vp, [w.x as f32, w.y as f32, w.z as f32, 1.0]);
                let clip_local =
                    mul_mat4_vec4(&local_vp, [p.x as f32, p.y as f32, p.z as f32, 1.0]);
                for axis in 0..4 {
                    assert!(
                        (clip_local[axis] - clip_world[axis]).abs() < 1e-4,
                        "clip mismatch on axis {axis} for {placement:?} at {p:?}: \
                         local={clip_local:?} world={clip_world:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn local_light_view_projection_matches_world_light_times_model() {
        let forest_bounds = Bounds {
            min: Vec3::new(-30.0, 0.0, -30.0),
            max: Vec3::new(30.0, 24.0, 30.0),
        };
        let row = SceneRow {
            sun_azimuth: 142.0,
            sun_elevation: 32.0,
            ..Default::default()
        };
        let world_light = shadow::light(&row, &[forest_bounds]);

        for placement in sample_placements() {
            let local_light = placement.local_light(&world_light);
            assert_eq!(local_light.texel_size, world_light.texel_size);
            assert_eq!(local_light.direction[3], world_light.direction[3]);
            let world_dir = Vec3::new(
                f64::from(world_light.direction[0]),
                f64::from(world_light.direction[1]),
                f64::from(world_light.direction[2]),
            );
            let expected_dir = placement.local_direction(world_dir);
            let actual_dir = Vec3::new(
                f64::from(local_light.direction[0]),
                f64::from(local_light.direction[1]),
                f64::from(local_light.direction[2]),
            );
            assert!((actual_dir - expected_dir).length() < 1e-5);

            for p in sample_points() {
                let w = placement.world_point(p);
                let clip_world = mul_mat4_vec4(
                    &world_light.view_projection,
                    [w.x as f32, w.y as f32, w.z as f32, 1.0],
                );
                let clip_local = mul_mat4_vec4(
                    &local_light.view_projection,
                    [p.x as f32, p.y as f32, p.z as f32, 1.0],
                );
                for axis in 0..4 {
                    assert!(
                        (clip_local[axis] - clip_world[axis]).abs() < 1e-4,
                        "shadow clip mismatch on axis {axis} for {placement:?} at {p:?}: \
                         local={clip_local:?} world={clip_world:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn local_scene_row_wind_direction_matches_rotated_world_wind_vector() {
        let wind_vec = |deg: f64| {
            let rad = deg.to_radians();
            Vec3::new(rad.cos(), 0.0, rad.sin())
        };
        for world_deg in [0.0, 35.0, 127.5, 290.0] {
            let world_row = SceneRow {
                wind_direction: world_deg,
                wind_strength: 0.6,
                ..Default::default()
            };
            let world_wind = wind_vec(world_deg);
            for placement in sample_placements() {
                let local_row = placement.local_scene_row(&world_row);
                assert!(
                    local_row.validate().is_ok(),
                    "local scene row failed validation: {local_row:?}"
                );
                let expected = placement.local_direction(world_wind);
                let actual = wind_vec(local_row.wind_direction);
                assert!(
                    (actual - expected).length() < 1e-12,
                    "wind mismatch for world_deg={world_deg}, placement={placement:?}: \
                     actual={actual:?} expected={expected:?} (local_deg={})",
                    local_row.wind_direction
                );
            }
        }
    }

    #[test]
    fn world_bounds_encloses_all_eight_transformed_corners() {
        let local = Bounds {
            min: Vec3::new(-4.5, 0.0, -3.2),
            max: Vec3::new(6.1, 19.4, 5.3),
        };
        let (a, b) = (local.min, local.max);
        let corners = [
            Vec3::new(a.x, a.y, a.z),
            Vec3::new(b.x, a.y, a.z),
            Vec3::new(a.x, b.y, a.z),
            Vec3::new(b.x, b.y, a.z),
            Vec3::new(a.x, a.y, b.z),
            Vec3::new(b.x, a.y, b.z),
            Vec3::new(a.x, b.y, b.z),
            Vec3::new(b.x, b.y, b.z),
        ];
        for placement in sample_placements() {
            let wb = placement.world_bounds(local);
            assert!((wb.min.y - (local.min.y + placement.position.y)).abs() < 1e-12);
            assert!((wb.max.y - (local.max.y + placement.position.y)).abs() < 1e-12);
            for c in corners {
                let w = placement.world_point(c);
                assert!(w.x >= wb.min.x - 1e-12 && w.x <= wb.max.x + 1e-12);
                assert!(w.y >= wb.min.y - 1e-12 && w.y <= wb.max.y + 1e-12);
                assert!(w.z >= wb.min.z - 1e-12 && w.z <= wb.max.z + 1e-12);
            }
        }
    }
}
