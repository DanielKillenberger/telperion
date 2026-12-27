//! Consumer-driven GPU wind contract (`fn-388`):
//! - `wind_strength = 0.0` is strictly dormant (bit-identical to default).
//! - `wind_strength > 0.0` driven by `MotionRig` + `set_wind_time` visibly sways
//!   both wood and foliage across time on the GPU.
//! - `View::Leaf` stays stationary even with wind enabled.
use crate::common;

use telperion_core::{mesh, presets::Preset};
use telperion_render::{
    hero_pose, render, Renderer, SceneRow, Still, View, GROUND_REACH, STILL_FORMAT,
};

const SIZE: (u32, u32) = (320, 240);

fn mean_diff(a: &Still, b: &Still) -> f64 {
    let sum: u64 = a
        .rgba
        .iter()
        .zip(&b.rgba)
        .map(|(x, y)| u64::from(x.abs_diff(*y)))
        .sum();
    sum as f64 / a.rgba.len() as f64
}

#[test]
fn wind_is_dormant_at_zero_and_sways_wood_and_foliage_when_enabled() {
    let Some(gpu) = common::gpu() else { return };
    let mut family = Preset::OregonWhiteOak.parameters();
    family.age = 15.0;
    family.skeleton.seed = 42;
    let tree = mesh::drawn(&family).unwrap();
    assert!(tree.motion.trunk_compliance > 0.0);

    let mut renderer = Renderer::new(gpu, STILL_FORMAT);
    renderer.submit(&tree).unwrap();
    renderer.set_family(&family);
    let camera = hero_pose(tree.bounds, SIZE.0 as f64 / SIZE.1 as f64, GROUND_REACH);

    // Settle the wood curve's initial dynamic vertex budget (fn-258) before asserting caching.
    for _ in 0..2 {
        render(&mut renderer, &camera, SIZE.0, SIZE.1).unwrap();
    }

    // 1. Default wind_strength == 0.0 is strictly dormant regardless of wind_time
    //    and preserves sun shadow caching.
    let calm0 = render(&mut renderer, &camera, SIZE.0, SIZE.1).unwrap();
    let calm_shadow = renderer.shadow_depths().expect("calm shadow map");
    renderer.set_wind_time(3.5);
    let calm1 = render(&mut renderer, &camera, SIZE.0, SIZE.1).unwrap();
    assert_eq!(
        calm0.rgba, calm1.rgba,
        "wind at strength=0 must be strictly dormant"
    );
    assert!(
        renderer.shadow_cached(),
        "calm frames must still reuse the cached shadow map"
    );

    // 2. Enabling wind visibly moves the tree AND its cast shadow map across time
    //    in both Whole and Bare views.
    renderer.set_scene(SceneRow {
        wind_strength: 0.85,
        wind_direction: 30.0,
        wind_gust: 0.45,
        ..SceneRow::default()
    });
    renderer.set_wind_time(0.4);
    let sway_a = render(&mut renderer, &camera, SIZE.0, SIZE.1).unwrap();
    assert!(
        !renderer.shadow_cached(),
        "active wind must redraw the shadow map"
    );
    let shadow_a = renderer.shadow_depths().expect("wind shadow map A");
    renderer.set_wind_time(1.9);
    let sway_b = render(&mut renderer, &camera, SIZE.0, SIZE.1).unwrap();
    assert!(
        !renderer.shadow_cached(),
        "advancing wind phase must redraw the shadow map"
    );
    let shadow_b = renderer.shadow_depths().expect("wind shadow map B");
    let d_whole = mean_diff(&sway_a, &sway_b);
    assert!(
        d_whole > 0.25,
        "whole tree must visibly sway across wind time (mean diff {d_whole:.4}/255)"
    );
    let moved_texels = shadow_a
        .iter()
        .zip(&shadow_b)
        .filter(|(a, b)| (*a - *b).abs() > 1e-4)
        .count();
    let moved_from_calm = calm_shadow
        .iter()
        .zip(&shadow_b)
        .filter(|(a, b)| (*a - *b).abs() > 1e-4)
        .count();
    assert!(
        moved_texels > 200 && moved_from_calm > 200,
        "shadow map must move with swaying wood/foliage (moved_texels={moved_texels}, from_calm={moved_from_calm})"
    );

    renderer.set_view(View::Bare);
    renderer.set_wind_time(0.4);
    let bare_a = render(&mut renderer, &camera, SIZE.0, SIZE.1).unwrap();
    renderer.set_wind_time(1.9);
    let bare_b = render(&mut renderer, &camera, SIZE.0, SIZE.1).unwrap();
    let d_bare = mean_diff(&bare_a, &bare_b);
    assert!(
        d_bare > 0.05,
        "bare wood must visibly sway across wind time (mean diff {d_bare:.4}/255)"
    );

    // 3. Single-leaf inspection view stays stationary even with strong wind.
    renderer.set_view(View::Leaf);
    let leaf_cam = hero_pose(
        renderer.bounds().unwrap(),
        SIZE.0 as f64 / SIZE.1 as f64,
        GROUND_REACH,
    );
    renderer.set_wind_time(0.4);
    let leaf_a = render(&mut renderer, &leaf_cam, SIZE.0, SIZE.1).unwrap();
    renderer.set_wind_time(1.9);
    let leaf_b = render(&mut renderer, &leaf_cam, SIZE.0, SIZE.1).unwrap();
    assert_eq!(
        leaf_a.rgba, leaf_b.rgba,
        "single-leaf view must stay stationary under wind"
    );
}
