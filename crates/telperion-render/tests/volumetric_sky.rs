//! GPU verification of volumetric 3D `sky_visibility` shading in Studio
//! (`Renderer`) and Forest (`ForestRenderer`), including obstacle/alcove
//! darkening and a gallery capture helper for before/after inspection.

use std::path::PathBuf;

use telperion_core::{
    math::Vec3,
    mesh::{GrowthSession, TreeMesh},
    presets::Preset,
    Occluder, Solid,
};
use telperion_render::{
    hero_pose, render, write_png, ForestRenderer, ForestTier, Gpu, Renderer, SceneRow, Still,
    TierPolicy, TreePlacement, GROUND_REACH, STILL_FORMAT,
};

fn overcast_row() -> SceneRow {
    SceneRow {
        sun_azimuth: 135.0,
        sun_elevation: 55.0,
        sun_red: 0.32,
        sun_green: 0.34,
        sun_blue: 0.36,
        sky_zenith_red: 0.46,
        sky_zenith_green: 0.50,
        sky_zenith_blue: 0.56,
        sky_horizon_red: 0.74,
        sky_horizon_green: 0.76,
        sky_horizon_blue: 0.80,
        sky_glow: 0.04,
        ..SceneRow::default()
    }
}

/// Strips volumetric `sky_visibility` to emulate the legacy single-ellipsoid
/// baseline on the exact same grown geometry.
fn strip_sky_visibility(mut mesh: TreeMesh) -> TreeMesh {
    mesh.foliage.instances.sky_visibility.clear();
    if let Some(organ) = mesh.organ.as_mut() {
        organ.instances.sky_visibility.clear();
    }
    for p in &mut mesh.curve.points {
        p.sky_visibility = 1.0;
    }
    if let Some(wood) = mesh.wood.as_mut() {
        for chunk in &mut wood.chunks {
            chunk.sky_visibility.fill(255);
        }
    }
    mesh
}

/// Grows an English Oak tucked beside an alcove overhang (side wall + roof slab)
/// so half the crown is heavily sheltered from sky light while the opposite lobe
/// reaches out into open sky.
fn build_alcove_oak() -> (telperion_core::Family, TreeMesh) {
    let mut family = Preset::OregonWhiteOak.parameters();
    family.skeleton.seed = 42;
    let age = family.age;
    let roof = Occluder {
        solid: Solid::cuboid([0.0, 0.0, 0.0], 0.0, [4.5, 11.5, 0.0], [5.5, 1.0, 8.0], 0.0),
        attenuation: f64::INFINITY,
    };
    let wall = Occluder {
        solid: Solid::cuboid([0.0, 0.0, 0.0], 0.0, [7.5, 6.0, 0.0], [1.0, 6.0, 8.0], 0.0),
        attenuation: f64::INFINITY,
    };
    let mut session = GrowthSession::begin(family.clone()).expect("alcove session");
    session.set_occluders(vec![roof, wall]);
    session.grow_to(age).expect("alcove grow");
    let mesh = session.drawn(age).expect("alcove drawn");
    (family, mesh)
}

/// Mean linear-ish sRGB luminance across non-sky pixels in the image's middle band.
fn crown_mean_luma(still: &Still) -> f64 {
    let (w, h) = (still.width as usize, still.height as usize);
    let mut sum = 0.0;
    let mut count = 0usize;
    for y in (h / 5)..(h * 3 / 4) {
        for x in (w / 5)..(w * 4 / 5) {
            let at = (y * w + x) * 4;
            let r = f64::from(still.rgba[at]) / 255.0;
            let g = f64::from(still.rgba[at + 1]) / 255.0;
            let b = f64::from(still.rgba[at + 2]) / 255.0;
            // Exclude bright overcast sky background pixels (high neutral blue/grey).
            if b > 0.65 && r > 0.55 && g > 0.58 {
                continue;
            }
            sum += 0.2126 * r + 0.7152 * g + 0.0722 * b;
            count += 1;
        }
    }
    sum / (count.max(1) as f64)
}

#[test]
fn studio_volumetric_sky_darkens_alcove_crown_and_wood() {
    let Ok(gpu) = pollster::block_on(Gpu::request(None)) else {
        return;
    };
    let (family, volumetric) = build_alcove_oak();
    let baseline = strip_sky_visibility(volumetric.clone());

    let mut renderer = Renderer::new(gpu, STILL_FORMAT);
    renderer.set_family(&family);
    renderer.set_scene(overcast_row());
    renderer.set_figure(false);

    renderer.submit(&baseline).expect("submit baseline");
    let bounds = renderer.bounds().expect("bounds");
    let cam = hero_pose(bounds, 1.0, GROUND_REACH);
    let base_still = render(&mut renderer, &cam, 384, 384).expect("render base");

    renderer.submit(&volumetric).expect("submit volumetric");
    let vol_still = render(&mut renderer, &cam, 384, 384).expect("render volumetric");

    let base_luma = crown_mean_luma(&base_still);
    let vol_luma = crown_mean_luma(&vol_still);
    assert!(
        vol_luma + 0.008 < base_luma,
        "volumetric sky_visibility must measurably darken the alcove crown under overcast sky: vol={vol_luma:.4}, base={base_luma:.4}"
    );
    assert!(
        vol_luma > 0.08,
        "volumetric shading must keep rich detail and never crush to black: vol={vol_luma:.4}"
    );
}

#[test]
fn forest_volumetric_sky_darkens_alcove_tree() {
    let Ok(gpu) = pollster::block_on(Gpu::request(None)) else {
        return;
    };
    let (family, volumetric) = build_alcove_oak();
    let baseline = strip_sky_visibility(volumetric.clone());
    let cam = hero_pose(volumetric.bounds, 1.0, GROUND_REACH);

    let render_forest = |gpu: Gpu, mesh: &TreeMesh| -> Still {
        let mut forest = ForestRenderer::new(gpu, STILL_FORMAT);
        forest.set_scene(overcast_row());
        forest
            .add_tree(mesh, &family, TreePlacement::new(Vec3::ZERO, 0.0))
            .expect("add alcove tree");
        forest.set_tier_policy(TierPolicy {
            forced: Some(ForestTier::Mid),
            mid_prefix: 1.0,
            ..Default::default()
        });
        let still = forest.render(&cam, 384, 384).expect("forest render");
        assert!(forest.frame_error().is_none(), "{:?}", forest.frame_error());
        still
    };

    let base_still = render_forest(gpu.clone(), &baseline);
    let vol_still = render_forest(gpu, &volumetric);

    let base_luma = crown_mean_luma(&base_still);
    let vol_luma = crown_mean_luma(&vol_still);
    assert!(
        vol_luma + 0.008 < base_luma,
        "forest volumetric sky_visibility must darken the alcove crown: vol={vol_luma:.4}, base={base_luma:.4}"
    );
    assert!(
        vol_luma > 0.08,
        "forest volumetric shading must not crush to black: vol={vol_luma:.4}"
    );
}

/// Captures 1280x900 before/after stills of the obstacle-grown alcove oak under
/// Daylight and Overcast into `/tmp/telperion-gallery/volumetric-canopy-sky-visibility/`.
#[test]
#[ignore = "gallery capture helper"]
fn capture_alcove_gallery() {
    let gpu = pollster::block_on(Gpu::request(None)).expect("GPU required");
    let out_dir = PathBuf::from("/tmp/telperion-gallery/volumetric-canopy-sky-visibility");
    std::fs::create_dir_all(&out_dir).expect("create gallery dir");

    let (family, volumetric) = build_alcove_oak();
    let baseline = strip_sky_visibility(volumetric.clone());

    let mut renderer = Renderer::new(gpu, STILL_FORMAT);
    renderer.set_family(&family);
    renderer.set_figure(true);

    let (w, h) = (1280u32, 900u32);
    let aspect = f64::from(w) / f64::from(h);
    renderer.submit(&baseline).expect("submit baseline");
    let bounds = renderer.bounds().expect("bounds");
    let cam = hero_pose(bounds, aspect, GROUND_REACH);

    for (tag, row) in [
        ("daylight", SceneRow::default()),
        ("overcast", overcast_row()),
    ] {
        renderer.set_scene(row);
        renderer.submit(&baseline).expect("submit base");
        let base_still = render(&mut renderer, &cam, w, h).expect("render base");
        write_png(&out_dir.join(format!("alcove-{tag}-base.png")), &base_still)
            .expect("write base");

        renderer.submit(&volumetric).expect("submit after");
        let after_still = render(&mut renderer, &cam, w, h).expect("render after");
        write_png(
            &out_dir.join(format!("alcove-{tag}-after.png")),
            &after_still,
        )
        .expect("write after");
    }
}
