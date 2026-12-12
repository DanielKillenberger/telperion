//! Hysteresis bands and the Hero crown's glide (R4).
use super::*;
use crate::FIELD_OF_VIEW;
use telperion_core::math::Vec3;

const VIEWPORT: (u32, u32) = (1920, 1080);

fn bounds() -> Bounds {
    Bounds {
        min: Vec3::new(-4.0, 0.0, -4.0),
        max: Vec3::new(4.0, 16.0, 4.0),
    }
}

/// The camera distance at which the 16 m tree projects to `px` at 1080p.
fn distance_for(px: f64) -> f64 {
    let ppm = crate::select::frame::pixels_per_metre(f64::from(VIEWPORT.1), FIELD_OF_VIEW);
    16.0 * ppm / px
}

fn classify(policy: &TierPolicy, px: f64, prev: ForestTier) -> (ForestTier, f64) {
    let z = distance_for(px);
    let cam = Camera {
        position: Vec3::new(0.0, 8.0, z),
        target: Vec3::new(0.0, 8.0, 0.0),
        field_of_view: FIELD_OF_VIEW,
        near: 0.1,
        far: 5_000.0,
    };
    let aspect = crate::pass::aspect_of(VIEWPORT);
    let planes = crate::select::frame::planes(&cam.view_projection(aspect));
    let ppm = crate::select::frame::pixels_per_metre(f64::from(VIEWPORT.1), cam.field_of_view);
    let c = policy.classify_with(bounds(), &cam, VIEWPORT, &planes, ppm, prev);
    let (tier, prefix, dist_sq) =
        policy.classify_planes_hysteresis(bounds(), &cam, VIEWPORT, &planes, ppm, prev);
    assert_eq!((tier, prefix, dist_sq), (c.tier, c.prefix, c.dist_sq));
    (c.tier, c.norm_px)
}

fn banded() -> TierPolicy {
    TierPolicy {
        hero_px: 460.0,
        mid_px: 150.0,
        hero_hold: 0.80,
        mid_hold: 0.85,
        hero_ramp: 0.25,
        hero_ramp_rate: 0.06,
        ..TierPolicy::default()
    }
}

#[test]
fn hero_holds_down_to_eighty_percent_and_mid_to_eighty_five() {
    let policy = banded();
    // A Hero stays Hero inside its band and falls to Mid below it.
    assert_eq!(
        classify(&policy, 0.85 * 460.0, ForestTier::Hero).0,
        ForestTier::Hero
    );
    assert_eq!(
        classify(&policy, 0.78 * 460.0, ForestTier::Hero).0,
        ForestTier::Mid
    );
    // A Mid tree at the same height is not promoted until it reaches hero_px.
    assert_eq!(
        classify(&policy, 0.85 * 460.0, ForestTier::Mid).0,
        ForestTier::Mid
    );
    assert_eq!(
        classify(&policy, 1.01 * 460.0, ForestTier::Mid).0,
        ForestTier::Hero
    );
    // Mid keeps its tier down to 85 % of mid_px; a Far tree needs all of it.
    assert_eq!(
        classify(&policy, 0.90 * 150.0, ForestTier::Mid).0,
        ForestTier::Mid
    );
    assert_eq!(
        classify(&policy, 0.80 * 150.0, ForestTier::Mid).0,
        ForestTier::Far
    );
    assert_eq!(
        classify(&policy, 0.90 * 150.0, ForestTier::Far).0,
        ForestTier::Far
    );
    assert_eq!(
        classify(&policy, 1.01 * 150.0, ForestTier::Far).0,
        ForestTier::Mid
    );
}

#[test]
fn culled_prev_and_dormant_bands_classify_as_without_hysteresis() {
    let banded = banded();
    let plain = TierPolicy::default();
    for px in [40.0, 120.0, 140.0, 170.0, 300.0, 400.0, 470.0, 600.0, 900.0] {
        for prev in [
            ForestTier::Hero,
            ForestTier::Mid,
            ForestTier::Far,
            ForestTier::Culled,
        ] {
            // Default holds of 1.0 make every `prev` the same classification.
            assert_eq!(
                classify(&plain, px, prev).0,
                classify(&plain, px, ForestTier::Culled).0,
                "px={px} prev={prev:?}"
            );
        }
        let no_band = TierPolicy {
            hero_hold: 1.0,
            mid_hold: 1.0,
            ..banded
        };
        assert_eq!(
            classify(&banded, px, ForestTier::Culled).0,
            classify(&no_band, px, ForestTier::Hero).0,
            "px={px}: a Culled prev ignores the bands"
        );
    }
}

#[test]
fn hero_glide_runs_from_the_hold_line_and_is_full_when_dormant() {
    let policy = banded();
    assert_eq!(policy.hero_glide(0.80 * 460.0), 0.0);
    assert!((policy.hero_glide(460.0) - 0.8).abs() < 1e-5);
    assert_eq!(policy.hero_glide(1.05 * 460.0), 1.0);
    assert_eq!(TierPolicy::default().hero_glide(580.0), 1.0);
    let forced = TierPolicy {
        forced: Some(ForestTier::Hero),
        ..policy
    };
    assert_eq!(forced.hero_glide(0.0), 1.0);
}

#[test]
fn early_hero_inherits_the_far_crown_before_the_mid_line() {
    let policy = TierPolicy {
        hero_px: 220.0,
        mid_prefix: 0.3,
        far_prefix: 0.08,
        horizon_prefix: 0.015,
        ..banded()
    };
    let px = policy.hero_px * super::super::streaming::PREWARM_UPLOAD;
    let cam = Camera {
        position: Vec3::new(0.0, 8.0, distance_for(px)),
        target: Vec3::new(0.0, 8.0, 0.0),
        field_of_view: FIELD_OF_VIEW,
        near: 0.1,
        far: 5_000.0,
    };
    let planes =
        crate::select::frame::planes(&cam.view_projection(crate::pass::aspect_of(VIEWPORT)));
    let ppm = crate::select::frame::pixels_per_metre(f64::from(VIEWPORT.1), FIELD_OF_VIEW);
    let (tier, prefix, _) = policy.classify_planes(bounds(), &cam, VIEWPORT, &planes, ppm);
    assert_eq!(tier, ForestTier::Far);
    assert!(prefix.unwrap() < policy.far_prefix);
    assert_eq!(prefix, Some(policy.coarse_prefix_at(px)));
}
