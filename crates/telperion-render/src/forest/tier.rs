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

/// Reference viewport height (px) used to normalize projected tree heights so
/// LOD tier assignment is invariant to canvas resolution and HiDPI DPR scaling.
const REF_VIEWPORT_HEIGHT: f64 = 1080.0;

/// Screen-size thresholds and foliage prefixes governing forest tier selection.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TierPolicy {
    /// 1080p-normalized projected vertical height (px) at which retained/recipe
    /// trees promote to full-detail residency (`< 14 mm` fine twigs, `100%`
    /// foliage placements, and hierarchical wind poses inside the shared forest
    /// arenas). Ready streamed meshes (`add_tree_streaming`) may promote earlier
    /// at `hero_px * PREWARM_UPLOAD` (`0.55 * hero_px`) so their detail glides
    /// start smoothly before reaching `hero_px`.
    pub hero_px: f64,
    /// Minimum 1080p-normalized projected vertical height (px) for Mid wood and Mid foliage prefix.
    pub mid_px: f64,
    /// 1080p-normalized projected vertical height (px) at or below which Far trees
    /// clamp to `horizon_prefix`; between `horizon_px` and `mid_px`, foliage prefix
    /// smoothly interpolates from `horizon_prefix` up to `far_prefix`.
    pub horizon_px: f64,
    /// Foliage prefix share for Mid tier (default 0.15, within the resident
    /// `FoliageArena` prefix of 0.30, which bounds it).
    pub mid_prefix: f32,
    /// Foliage prefix share at the Mid/Far boundary (`mid_px`, default 0.05).
    pub far_prefix: f32,
    /// Minimum foliage prefix share floor for tiny horizon-distant trees (default 0.008).
    pub horizon_prefix: f32,
    /// Maximum concurrently resident full-detail trees in the LRU `HeroPool`
    /// (default 4 on `TierPolicy::default()`; valley presets raise this to 16);
    /// excess candidates continue smoothly on their coarse resident arena spans.
    pub max_heroes: usize,
    /// Optional fixed tier override for visible (in-frustum) trees, used for
    /// deterministic measurements and tests. Trees outside the camera frustum
    /// still classify as `ForestTier::Culled`.
    pub forced: Option<ForestTier>,
    /// Share of `hero_px` a tree already `Hero` keeps that tier down to, so
    /// a camera hovering at the boundary does not swap it every frame
    /// (default `1.0`: no band; the valley uses `0.80`).
    pub hero_hold: f64,
    /// Share of `mid_px` a tree already `Mid` or `Hero` keeps `Mid` down to
    /// (default `1.0`: no band; the valley uses `0.85`).
    pub mid_hold: f64,
    /// Width, as a share of `hero_px` above `hero_hold * hero_px`, over which
    /// a Hero crown glides from the share `Mid` handed it to its full leaves
    /// (default `0.0`: the full crown at once; the valley uses `0.25`).
    pub hero_ramp: f64,
    /// Largest change of that glide in one frame (default `1.0`: immediate;
    /// the valley uses `0.06`, about a third of a second at 60 FPS).
    pub hero_ramp_rate: f32,
    /// Share of `hero_px` at which a streaming tree's full mesh is asked
    /// for, so it is refined before it arrives (default `0.68`).
    pub prewarm: f64,
}

impl Default for TierPolicy {
    fn default() -> Self {
        Self {
            hero_px: 580.0,
            mid_px: 180.0,
            horizon_px: 40.0,
            mid_prefix: 0.15,
            far_prefix: 0.04,
            horizon_prefix: 0.006,
            max_heroes: 4,
            forced: None,
            hero_hold: 1.0,
            mid_hold: 1.0,
            hero_ramp: 0.0,
            hero_ramp_rate: 1.0,
            prewarm: 0.68,
        }
    }
}

/// One tree's classification: its tier, foliage prefix, squared distance
/// from the eye and 1080p-normalized projected height (`0` when culled).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Classified {
    pub(crate) tier: ForestTier,
    pub(crate) prefix: Option<f32>,
    pub(crate) dist_sq: f64,
    pub(crate) norm_px: f64,
}

impl TierPolicy {
    /// Classifies a tree with `world_bounds` against precomputed frustum
    /// `planes` and vertical `ppm` (pixels per metre at 1 m depth), returning
    /// `(tier, prefix_share, dist_sq)`.
    pub fn classify_planes(
        &self,
        world_bounds: Bounds,
        camera: &Camera,
        viewport: (u32, u32),
        planes: &[[f32; 4]; 6],
        ppm: f64,
    ) -> (ForestTier, Option<f32>, f64) {
        self.classify_planes_hysteresis(
            world_bounds,
            camera,
            viewport,
            planes,
            ppm,
            ForestTier::Culled,
        )
    }

    /// `classify_planes` for a tree that was `prev` last frame: a `Hero`
    /// keeps its tier down to `hero_hold * hero_px` and a `Mid` or `Hero`
    /// keeps `Mid` down to `mid_hold * mid_px`. A forced tier or a `prev`
    /// of `Culled` classifies exactly as `classify_planes`.
    pub fn classify_planes_hysteresis(
        &self,
        world_bounds: Bounds,
        camera: &Camera,
        viewport: (u32, u32),
        planes: &[[f32; 4]; 6],
        ppm: f64,
        prev: ForestTier,
    ) -> (ForestTier, Option<f32>, f64) {
        let c = self.classify_with(world_bounds, camera, viewport, planes, ppm, prev);
        (c.tier, c.prefix, c.dist_sq)
    }

    pub(crate) fn classify_with(
        &self,
        world_bounds: Bounds,
        camera: &Camera,
        viewport: (u32, u32),
        planes: &[[f32; 4]; 6],
        ppm: f64,
        prev: ForestTier,
    ) -> Classified {
        let centre = (world_bounds.min + world_bounds.max) * 0.5;
        let radius = ((world_bounds.max - world_bounds.min) * 0.5).length();
        let dist_sq = (centre - camera.position).length_squared();
        let classified = |tier, prefix, norm_px| Classified {
            tier,
            prefix,
            dist_sq,
            norm_px,
        };
        for p in planes {
            let signed = f64::from(p[0]) * centre.x
                + f64::from(p[1]) * centre.y
                + f64::from(p[2]) * centre.z
                + f64::from(p[3]);
            if signed < -radius {
                return classified(ForestTier::Culled, None, 0.0);
            }
        }
        let forward = (camera.target - camera.position).normalized();
        let depth = (centre - camera.position)
            .dot(forward)
            .max(camera.near.max(1e-6));
        let height = (world_bounds.max.y - world_bounds.min.y).max(0.0);
        let projected_px = height * ppm / depth;
        let norm_px = projected_px * (REF_VIEWPORT_HEIGHT / f64::from(viewport.1.max(1)));
        if let Some(tier) = self.forced {
            return classified(tier, self.prefix_for(tier), norm_px);
        }
        let hero_at = match prev {
            ForestTier::Hero => self.hero_px * self.hero_hold.clamp(0.0, 1.0),
            _ => self.hero_px,
        };
        let mid_at = match prev {
            ForestTier::Hero | ForestTier::Mid => self.mid_px * self.mid_hold.clamp(0.0, 1.0),
            _ => self.mid_px,
        };
        let lo = self.horizon_prefix.clamp(1e-4, 1.0);
        let hi = self.mid_prefix.clamp(lo, 1.0);
        let far = self.far_prefix.clamp(lo, hi);
        if norm_px >= hero_at {
            classified(ForestTier::Hero, None, norm_px)
        } else if norm_px >= mid_at {
            classified(ForestTier::Mid, Some(self.mid_prefix_at(norm_px)), norm_px)
        } else if norm_px <= self.horizon_px {
            classified(ForestTier::Far, Some(lo), norm_px)
        } else {
            let t = ((norm_px - self.horizon_px) / (self.mid_px - self.horizon_px).max(1.0))
                .clamp(0.0, 1.0) as f32;
            let prefix = (lo + (far - lo) * t.powf(1.6)).clamp(lo, far);
            classified(ForestTier::Far, Some(prefix), norm_px)
        }
    }

    /// The foliage prefix a `Mid` tree draws at `norm_px`: `far_prefix` at
    /// `mid_px` (and below it, inside the hold band) rising to `mid_prefix`
    /// at `hero_px`.
    pub(crate) fn mid_prefix_at(&self, norm_px: f64) -> f32 {
        let lo = self.horizon_prefix.clamp(1e-4, 1.0);
        let hi = self.mid_prefix.clamp(lo, 1.0);
        let far = self.far_prefix.clamp(lo, hi);
        let t = ((norm_px - self.mid_px) / (self.hero_px - self.mid_px).max(1.0)).clamp(0.0, 1.0)
            as f32;
        (far + (hi - far) * t.powf(1.5)).clamp(lo, hi)
    }

    /// The Hero crown's glide in `[0, 1]` wanted at `norm_px`: `0` at the
    /// hold line, where it draws what `Mid` handed it, and `1` a `hero_ramp`
    /// share of `hero_px` above it; always `1` when `hero_ramp` is zero.
    #[cfg(test)]
    pub(crate) fn hero_glide(&self, norm_px: f64) -> f32 {
        if self.hero_ramp <= 0.0 || self.forced == Some(ForestTier::Hero) {
            return 1.0;
        }
        let hold = self.hero_px * self.hero_hold.clamp(0.0, 1.0);
        ((norm_px - hold) / (self.hero_px * self.hero_ramp).max(1.0)).clamp(0.0, 1.0) as f32
    }

    /// Classifies a tree with `world_bounds` against `camera` and `viewport`.
    ///
    /// First tests the tree's world bounding sphere against all six camera
    /// frustum planes; any tree wholly outside a plane is `ForestTier::Culled`
    /// (even when `forced` is set). Visible trees honor `forced` when present,
    /// and otherwise select `Hero`, `Mid`, or `Far` by projected vertical height
    /// normalized to a `1080 px` reference viewport height.
    pub fn classify(
        &self,
        world_bounds: Bounds,
        camera: &Camera,
        viewport: (u32, u32),
    ) -> ForestTier {
        let aspect = crate::pass::aspect_of(viewport);
        let planes = crate::select::frame::planes(&camera.view_projection(aspect));
        let ppm = crate::select::frame::pixels_per_metre(
            f64::from(viewport.1.max(1)),
            camera.field_of_view,
        );
        self.classify_planes(world_bounds, camera, viewport, &planes, ppm)
            .0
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
mod hysteresis_tests;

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

        // Close: ~16 m tall at 35 m -> ~678 norm px >= 460 px -> Hero.
        let near_cam = camera_at(Vec3::new(0.0, 8.0, 35.0), target);
        assert_eq!(
            policy.classify(bounds, &near_cam, viewport),
            ForestTier::Hero
        );

        // Mid distance: ~16 m tall at 100 m -> ~237 norm px in [150, 460) -> Mid.
        let mid_cam = camera_at(Vec3::new(0.0, 8.0, 100.0), target);
        assert_eq!(policy.classify(bounds, &mid_cam, viewport), ForestTier::Mid);

        // Far distance: ~16 m tall at 220 m -> ~108 norm px < 150 px -> Far.
        let far_cam = camera_at(Vec3::new(0.0, 8.0, 220.0), target);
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
    fn classify_is_invariant_across_hidpi_viewport_scaling() {
        let policy = TierPolicy::default();
        let bounds = tree_bounds();
        let target = Vec3::new(0.0, 8.0, 0.0);

        // Sweep across Hero, Mid, and Far distances, including near the 580 px and 180 px boundaries.
        let cases = [
            (25.0, ForestTier::Hero),
            (38.0, ForestTier::Hero),
            (46.0, ForestTier::Mid),
            (100.0, ForestTier::Mid),
            (125.0, ForestTier::Mid),
            (150.0, ForestTier::Far),
            (320.0, ForestTier::Far),
        ];
        for (z, expected) in cases {
            let cam = camera_at(Vec3::new(0.0, 8.0, z), target);
            let at_1080p = policy.classify(bounds, &cam, (1920, 1080));
            let at_4k = policy.classify(bounds, &cam, (3840, 2160));
            let at_720p = policy.classify(bounds, &cam, (1280, 720));
            let at_1440p = policy.classify(bounds, &cam, (2560, 1440));
            assert_eq!(at_1080p, expected, "z={z} at 1080p");
            assert_eq!(at_4k, at_1080p, "z={z}: 4K must match 1080p");
            assert_eq!(at_720p, at_1080p, "z={z}: 720p must match 1080p");
            assert_eq!(at_1440p, at_1080p, "z={z}: 1440p must match 1080p");
        }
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
        assert_eq!(policy.prefix_for(ForestTier::Mid), Some(0.15));
        assert_eq!(policy.prefix_for(ForestTier::Far), Some(0.04));
        assert_eq!(policy.prefix_for(ForestTier::Culled), None);
        assert_eq!(policy.horizon_px, 40.0);
        assert_eq!(policy.horizon_prefix, 0.006);
        assert_eq!(policy.max_heroes, 4);

        let extreme = TierPolicy {
            mid_prefix: 5.0,
            far_prefix: -1.0,
            ..Default::default()
        };
        assert_eq!(extreme.prefix_for(ForestTier::Mid), Some(1.0));
        assert_eq!(extreme.prefix_for(ForestTier::Far), Some(1e-4));
    }

    #[test]
    fn classify_planes_scales_prefix_smoothly_and_monotonically_with_distance() {
        let policy = TierPolicy::default();
        let bounds = tree_bounds();
        let viewport = (1920, 1080);
        let target = Vec3::new(0.0, 8.0, 0.0);
        let classify = |z: f64| {
            let cam = camera_at(Vec3::new(0.0, 8.0, z), target);
            let aspect = crate::pass::aspect_of(viewport);
            let planes = crate::select::frame::planes(&cam.view_projection(aspect));
            let ppm =
                crate::select::frame::pixels_per_metre(f64::from(viewport.1), cam.field_of_view);
            policy.classify_planes(bounds, &cam, viewport, &planes, ppm)
        };

        let (mid_near_tier, mid_near_p, _) = classify(55.0);
        let (mid_far_tier, mid_far_p, _) = classify(120.0);
        let (far_near_tier, far_near_p, far_d2) = classify(200.0);
        let (far_mid_tier, far_mid_p, _) = classify(350.0);
        let (hz_tier, hz_p, hz_d2) = classify(750.0);

        assert_eq!(mid_near_tier, ForestTier::Mid);
        assert_eq!(mid_far_tier, ForestTier::Mid);
        assert_eq!(far_near_tier, ForestTier::Far);
        assert_eq!(far_mid_tier, ForestTier::Far);
        assert_eq!(hz_tier, ForestTier::Far);
        assert!((far_d2 - 200.0 * 200.0).abs() < 1e-3);
        assert!(hz_d2 > far_d2);

        let p0 = mid_near_p.unwrap();
        let p1 = mid_far_p.unwrap();
        let p2 = far_near_p.unwrap();
        let p3 = far_mid_p.unwrap();
        let p4 = hz_p.unwrap();
        assert!(p0 <= policy.mid_prefix && p0 > p1);
        assert!(p1 >= policy.far_prefix && p1 > p2);
        assert!(p2 < policy.far_prefix && p2 > p3);
        assert!(p3 >= policy.horizon_prefix && p3 >= p4);
        assert_eq!(p4, policy.horizon_prefix);
    }

    #[test]
    fn horizon_px_controls_far_to_horizon_prefix_ramp() {
        let bounds = tree_bounds();
        let viewport = (1920, 1080);
        let target = Vec3::new(0.0, 8.0, 0.0);
        // At z = 350 m, a 16 m tree projects to ~60 norm px (inside Far tier < 180 px).
        let cam = camera_at(Vec3::new(0.0, 8.0, 350.0), target);
        let aspect = crate::pass::aspect_of(viewport);
        let planes = crate::select::frame::planes(&cam.view_projection(aspect));
        let ppm = crate::select::frame::pixels_per_metre(f64::from(viewport.1), cam.field_of_view);

        let low_horizon = TierPolicy {
            horizon_px: 16.0,
            ..TierPolicy::default()
        };
        let default_horizon = TierPolicy::default();
        let high_horizon = TierPolicy {
            horizon_px: 80.0,
            ..TierPolicy::default()
        };

        let (t_low, p_low, _) = low_horizon.classify_planes(bounds, &cam, viewport, &planes, ppm);
        let (t_def, p_def, _) =
            default_horizon.classify_planes(bounds, &cam, viewport, &planes, ppm);
        let (t_high, p_high, _) =
            high_horizon.classify_planes(bounds, &cam, viewport, &planes, ppm);

        assert_eq!(t_low, ForestTier::Far);
        assert_eq!(t_def, ForestTier::Far);
        assert_eq!(t_high, ForestTier::Far);

        let (p_low, p_def, p_high) = (p_low.unwrap(), p_def.unwrap(), p_high.unwrap());
        assert_eq!(
            p_high, high_horizon.horizon_prefix,
            "norm_px <= horizon_px must clamp directly to horizon_prefix"
        );
        assert!(
            p_low > p_def && p_def > p_high,
            "lowering horizon_px must raise the interpolated Far prefix: low={p_low} def={p_def} high={p_high}"
        );
    }
}
