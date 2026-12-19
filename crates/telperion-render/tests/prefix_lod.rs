//! fn-389: area-preserving whole-tree foliage prefix LOD and shadow prefix.
mod common;
#[path = "../../telperion-core/tests/shoot_controls/mod.rs"]
mod controls;

use telperion_core::{mesh, presets::Preset};
use telperion_render::{
    hero_pose, render, Camera, Renderer, SceneRow, Still, View, GROUND_REACH, STILL_FORMAT,
};

fn linear(v: u8) -> f64 {
    let c = f64::from(v) / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

/// Mean linear-light difference between the whole and bare views, measuring
/// how much of the frame the crown covers.
fn covered(whole: &Still, bare: &Still) -> f64 {
    let pixels = (whole.width * whole.height) as usize;
    let mut diff = 0.0;
    for i in 0..pixels {
        let base = i * 4;
        for c in 0..3 {
            diff += (linear(whole.rgba[base + c]) - linear(bare.rgba[base + c])).abs();
        }
    }
    diff / pixels as f64
}

#[test]
fn explicit_prefix_slices_dispatch_and_preserves_total_counts() {
    let Some(gpu) = common::gpu() else { return };
    let mut renderer = Renderer::new(gpu, STILL_FORMAT);
    for preset in [Preset::OregonWhiteOak, Preset::EuropeanBeech] {
        let family = preset.parameters();
        let tree = mesh::build(&family).expect("the tree grew");
        renderer.submit(&tree).expect("the tree fits the device");
        renderer.set_family(&family);
        let total = tree.foliage_instances() as u32;
        let camera = hero_pose(tree.bounds, 1.0, GROUND_REACH);

        for share in [0.25_f32, 0.06_f32] {
            renderer.set_foliage_prefix(Some(share));
            renderer.set_view(View::Whole);
            render(&mut renderer, &camera, 256, 256).expect("the frame was drawn");
            let expected_active =
                ((f64::from(total) * f64::from(share)).ceil() as u32).clamp(1, total);
            let active = renderer.foliage_active_instances();
            let counts = renderer.level_counts().expect("counts read back");
            let sum: u32 = counts.iter().sum();
            let drawn = total - *counts.last().expect("unseen bucket");
            eprintln!(
                "{preset:?} share={share}: active={active}/{total} (expected {expected_active}), drawn={drawn}, casters={}",
                renderer.caster_instances()
            );
            assert_eq!(active, expected_active, "{preset:?} share={share}");
            assert_eq!(sum, total, "{preset:?} share={share}: {counts:?}");
            assert!(
                drawn <= active,
                "{preset:?} share={share}: drawn {drawn} > active {active}"
            );
            assert_eq!(
                renderer.caster_instances(),
                active,
                "{preset:?} share={share}: shadow casters did not match active prefix"
            );
        }
        renderer.set_foliage_prefix(None);
    }
}

#[test]
fn automatic_distance_prefix_shrinks_active_instances_when_far() {
    let Some(gpu) = common::gpu() else { return };
    let mut renderer = Renderer::new(gpu, STILL_FORMAT);
    let family = Preset::OregonWhiteOak.parameters();
    let tree = mesh::build(&family).expect("the tree grew");
    renderer.submit(&tree).expect("the tree fits the device");
    renderer.set_family(&family);
    renderer.set_foliage_prefix(None);

    let total = tree.foliage_instances() as u32;
    let hero = hero_pose(tree.bounds, 1.0, GROUND_REACH);
    let offset = hero.position - hero.target;
    let far = Camera {
        position: hero.target + offset * 10.0,
        far: hero.far * 12.0,
        ..hero
    };

    render(&mut renderer, &far, 256, 256).expect("far frame was drawn");
    let share = renderer.foliage_prefix_share();
    let active = renderer.foliage_active_instances();
    let counts = renderer.level_counts().expect("counts read back");
    eprintln!("far 10x oak: share={share:.4}, active={active}/{total}");
    assert!(
        share < 0.5,
        "automatic distance prefix stayed high at 10x distance: share={share}"
    );
    assert!(
        active < total / 2,
        "automatic distance prefix did not cut active instances below half: {active}/{total}"
    );
    assert_eq!(counts.iter().sum::<u32>(), total);
}

#[test]
fn crown_coverage_is_preserved_across_prefixes() {
    let Some(gpu) = common::gpu() else { return };
    let mut renderer = Renderer::new(gpu, STILL_FORMAT);
    for preset in [
        Preset::OregonWhiteOak,
        Preset::EuropeanBeech,
        Preset::NorwaySpruce,
    ] {
        let family = controls::family(preset);
        let tree = mesh::build(&family).expect("the tree grew");
        renderer.submit(&tree).expect("the tree fits the device");
        renderer.set_family(&family);
        let camera = hero_pose(tree.bounds, 1.0, GROUND_REACH);

        renderer.set_view(View::Bare);
        let bare = render(&mut renderer, &camera, 256, 256).expect("bare frame");

        renderer.set_view(View::Whole);
        renderer.set_foliage_prefix(Some(1.0));
        let full = render(&mut renderer, &camera, 256, 256).expect("full frame");
        let full_cov = covered(&full, &bare);
        assert!(full_cov > 0.0, "{preset:?}: full crown covered nothing");

        for (share, max_rel_err) in [(0.25_f32, 0.30_f64), (0.06_f32, 0.50_f64)] {
            renderer.set_foliage_prefix(Some(share));
            let sliced = render(&mut renderer, &camera, 256, 256).expect("prefix frame");
            let cov = covered(&sliced, &bare);
            let ratio = cov / full_cov;
            eprintln!(
                "{preset:?} prefix={share:.2}: coverage={cov:.5} vs full={full_cov:.5} (ratio={ratio:.3})"
            );
            assert!(
                (ratio - 1.0).abs() <= max_rel_err,
                "{preset:?} prefix={share:.2}: coverage {cov:.5} drifted from full {full_cov:.5} (ratio={ratio:.3})"
            );
        }
        renderer.set_foliage_prefix(None);
    }
}

#[test]
fn wind_and_shadow_render_cleanly_with_prefix_lod() {
    let Some(gpu) = common::gpu() else { return };
    let mut renderer = Renderer::new(gpu, STILL_FORMAT);
    let family = Preset::OregonWhiteOak.parameters();
    let tree = mesh::build(&family).expect("the tree grew");
    renderer.submit(&tree).expect("the tree fits the device");
    renderer.set_family(&family);
    renderer.set_foliage_prefix(Some(0.25));
    renderer.set_scene(SceneRow {
        wind_strength: 0.6,
        ..SceneRow::default()
    });
    renderer.set_wind_time(1.2);
    let camera = hero_pose(tree.bounds, 1.0, GROUND_REACH);
    let still = render(&mut renderer, &camera, 256, 256).expect("wind + prefix frame");
    assert!(still.has_subject(), "wind + prefix frame came out blank");
    assert!(
        renderer.frame_error().is_none(),
        "GPU error during wind + prefix render: {:?}",
        renderer.frame_error()
    );
    let total = tree.foliage_instances() as u32;
    let active = renderer.foliage_active_instances();
    assert_eq!(
        active,
        ((f64::from(total) * 0.25).ceil() as u32).clamp(1, total)
    );
    assert_eq!(renderer.caster_instances(), active);
    let depths = renderer.shadow_depths().expect("shadow depths read back");
    let lit_shadowed = depths.iter().filter(|d| **d < 1.0).count();
    assert!(lit_shadowed > 0, "wind + prefix shadow map was empty");
}

#[test]
fn small_explicit_prefix_keeps_shadow_casters_when_active_below_stride() {
    let Some(gpu) = common::gpu() else { return };
    let mut renderer = Renderer::new(gpu, STILL_FORMAT);
    let mut tree = mesh::build(&common::ordinary()).expect("the tree grew");
    tree.curve = Default::default();
    renderer.set_figure(false);
    renderer.submit(&tree).expect("the tree fits the device");
    let total = tree.foliage_instances() as u32;
    assert!(total >= 100);
    // Pick an explicit prefix whose active count is 4 (< stride = 8).
    let share = (4.0_f32 / total as f32).max(1e-4);
    let expected_active = ((f64::from(total) * f64::from(share)).ceil() as u32).clamp(1, total);
    let stride = expected_active.max(4) * 2;
    renderer.set_foliage_prefix(Some(share));
    renderer.set_scene(SceneRow {
        caster_stride: stride as f64,
        ..SceneRow::default()
    });
    let camera = hero_pose(tree.bounds, 1.0, GROUND_REACH);
    render(&mut renderer, &camera, 128, 128).expect("small prefix + stride frame");
    assert_eq!(renderer.foliage_active_instances(), expected_active);
    assert!(
        expected_active < stride,
        "test requires active ({expected_active}) < stride ({stride})"
    );
    assert_eq!(
        renderer.caster_instances(),
        1,
        "clamped stride must keep at least one shadow caster"
    );
    let depths = renderer.shadow_depths().expect("shadow depths read back");
    assert!(
        depths.iter().any(|d| *d < 1.0),
        "foliage shadow map must not be empty when active < stride"
    );
}
