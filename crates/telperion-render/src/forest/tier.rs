//! Distance- and frustum-driven LOD tier classification for forest rendering.
//! Purely geometric (projected pixel height + bounding sphere frustum test) with
//! zero species knowledge.
use telperion_core::surface::Bounds;

use crate::Camera;

/// Rendering tier assigned to one placed tree for the current frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ForestTier {
    Hero,
    Mid,
    Far,
    Culled,
}

/// Screen-size thresholds and foliage prefixes governing forest tier selection.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TierPolicy {
    /// Minimum projected vertical height (in pixels) for full GPU Curve + Hero foliage.
    pub hero_px: f64,
    /// Minimum projected vertical height (in pixels) for Mid static wood + Mid foliage prefix.
    pub mid_px: f64,
    /// Foliage prefix share for Mid tier (default 0.25).
    pub mid_prefix: f32,
    /// Foliage prefix share for Far tier (default 0.06).
    pub far_prefix: f32,
    /// Optional fixed tier override for visible (in-frustum) trees, used for
    /// deterministic measurements and tests. Trees outside the camera frustum
    /// still classify as `ForestTier::Culled`.
    pub forced: Option<ForestTier>,
}

impl Default for TierPolicy {
    fn default() -> Self {
        Self {
            hero_px: 240.0,
            mid_px: 70.0,
            mid_prefix: 0.25,
            far_prefix: 0.06,
            forced: None,
        }
    }
}

impl TierPolicy {
    /// Classifies a tree with `world_bounds` against `camera` and `viewport`.
    ///
    /// First tests the tree's world bounding sphere against all six camera
    /// frustum planes; any tree wholly outside a plane is `ForestTier::Culled`
    /// (even when `forced` is set). Visible trees honor `forced` when present,
    /// and otherwise select `Hero`, `Mid`, or `Far` by projected vertical height
    /// in pixels.
    pub fn classify(
        &self,
        world_bounds: Bounds,
        camera: &Camera,
        viewport: (u32, u32),
    ) -> ForestTier {
        let centre = (world_bounds.min + world_bounds.max) * 0.5;
        let radius = ((world_bounds.max - world_bounds.min) * 0.5).length();
        let aspect = crate::pass::aspect_of(viewport);
        let planes = crate::select::frame::planes(&camera.view_projection(aspect));
        for p in &planes {
            let signed = f64::from(p[0]) * centre.x
                + f64::from(p[1]) * centre.y
                + f64::from(p[2]) * centre.z
                + f64::from(p[3]);
            if signed < -radius {
                return ForestTier::Culled;
            }
        }
        if let Some(tier) = self.forced {
            return tier;
        }
        let forward = (camera.target - camera.position).normalized();
        let depth = (centre - camera.position)
            .dot(forward)
            .max(camera.near.max(1e-6));
        let height = (world_bounds.max.y - world_bounds.min.y).max(0.0);
        let ppm = crate::select::frame::pixels_per_metre(
            f64::from(viewport.1.max(1)),
            camera.field_of_view,
        );
        let projected_px = height * ppm / depth;
        if projected_px >= self.hero_px {
            ForestTier::Hero
        } else if projected_px >= self.mid_px {
            ForestTier::Mid
        } else {
            ForestTier::Far
        }
    }

    /// Foliage prefix share for `tier`: `None` for automatic lossless distance
    /// prefix (`Hero`) or invisible (`Culled`), and clamped `(0, 1]` share for
    /// `Mid` and `Far`.
    pub fn prefix_for(&self, tier: ForestTier) -> Option<f32> {
        match tier {
            ForestTier::Hero | ForestTier::Culled => None,
            ForestTier::Mid => Some(self.mid_prefix.clamp(1e-4, 1.0)),
            ForestTier::Far => Some(self.far_prefix.clamp(1e-4, 1.0)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::FIELD_OF_VIEW;
    use telperion_core::math::Vec3;

    fn tree_bounds() -> Bounds {
        Bounds {
            min: Vec3::new(-4.0, 0.0, -4.0),
            max: Vec3::new(4.0, 16.0, 4.0),
        }
    }

    fn camera_at(position: Vec3, target: Vec3) -> Camera {
        Camera {
            position,
            target,
            field_of_view: FIELD_OF_VIEW,
            near: 0.1,
            far: 2_000.0,
        }
    }

    #[test]
    fn classify_transitions_hero_mid_far_culled_by_distance_and_angle() {
        let policy = TierPolicy::default();
        let bounds = tree_bounds();
        let viewport = (1280, 720);
        let target = Vec3::new(0.0, 8.0, 0.0);

        // Close: ~16 m tall at 35 m -> ~478 px >= 240 px -> Hero.
        let near_cam = camera_at(Vec3::new(0.0, 8.0, 35.0), target);
        assert_eq!(
            policy.classify(bounds, &near_cam, viewport),
            ForestTier::Hero
        );

        // Mid distance: ~16 m tall at 120 m -> ~140 px in [70, 240) -> Mid.
        let mid_cam = camera_at(Vec3::new(0.0, 8.0, 120.0), target);
        assert_eq!(policy.classify(bounds, &mid_cam, viewport), ForestTier::Mid);

        // Far distance: ~16 m tall at 400 m -> ~42 px < 70 px -> Far.
        let far_cam = camera_at(Vec3::new(0.0, 8.0, 400.0), target);
        assert_eq!(policy.classify(bounds, &far_cam, viewport), ForestTier::Far);

        // Turned directly away from the tree -> Culled.
        let away_cam = camera_at(Vec3::new(0.0, 8.0, 35.0), Vec3::new(0.0, 8.0, 100.0));
        assert_eq!(
            policy.classify(bounds, &away_cam, viewport),
            ForestTier::Culled
        );

        // Far off to the side outside the horizontal frustum -> Culled.
        let side_cam = camera_at(Vec3::new(0.0, 8.0, 35.0), Vec3::new(200.0, 8.0, 35.0));
        assert_eq!(
            policy.classify(bounds, &side_cam, viewport),
            ForestTier::Culled
        );
    }

    #[test]
    fn forced_override_applies_to_visible_trees_and_preserves_frustum_culling() {
        let bounds = tree_bounds();
        let viewport = (1280, 720);
        let visible_cam = camera_at(Vec3::new(0.0, 8.0, 35.0), Vec3::new(0.0, 8.0, 0.0));
        let away_cam = camera_at(Vec3::new(0.0, 8.0, 35.0), Vec3::new(0.0, 8.0, 100.0));

        for forced in [
            ForestTier::Hero,
            ForestTier::Mid,
            ForestTier::Far,
            ForestTier::Culled,
        ] {
            let policy = TierPolicy {
                forced: Some(forced),
                ..Default::default()
            };
            assert_eq!(policy.classify(bounds, &visible_cam, viewport), forced);
            assert_eq!(
                policy.classify(bounds, &away_cam, viewport),
                ForestTier::Culled
            );
        }
    }

    #[test]
    fn prefix_for_returns_expected_clamped_shares() {
        let policy = TierPolicy::default();
        assert_eq!(policy.prefix_for(ForestTier::Hero), None);
        assert_eq!(policy.prefix_for(ForestTier::Mid), Some(0.25));
        assert_eq!(policy.prefix_for(ForestTier::Far), Some(0.06));
        assert_eq!(policy.prefix_for(ForestTier::Culled), None);

        let extreme = TierPolicy {
            mid_prefix: 5.0,
            far_prefix: -1.0,
            ..Default::default()
        };
        assert_eq!(extreme.prefix_for(ForestTier::Mid), Some(1.0));
        assert_eq!(extreme.prefix_for(ForestTier::Far), Some(1e-4));
    }
}
