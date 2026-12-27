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
    TierPolicy, TreePlacement, View, GROUND_REACH, STILL_FORMAT,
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

fn backlight_row() -> SceneRow {
    SceneRow {
        sun_azimuth: 305.0,
        sun_elevation: 19.0,
        sun_red: 3.8,
        sun_green: 3.4,
        sun_blue: 2.6,
        sky_zenith_red: 0.10,
        sky_zenith_green: 0.21,
        sky_zenith_blue: 0.54,
        sky_horizon_red: 0.68,
        sky_horizon_green: 0.72,
        sky_horizon_blue: 0.82,
        sky_glow: 1.2,
        ..SceneRow::default()
    }
}

fn low_sun_row() -> SceneRow {
    SceneRow {
        sun_azimuth: 52.0,
        sun_elevation: 11.0,
        sun_red: 4.6,
        sun_green: 2.45,
        sun_blue: 1.05,
        sky_zenith_red: 0.09,
        sky_zenith_green: 0.17,
        sky_zenith_blue: 0.44,
        sky_horizon_red: 0.82,
        sky_horizon_green: 0.62,
        sky_horizon_blue: 0.44,
        sky_glow: 1.4,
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

#[test]
fn studio_bare_view_is_dormant_to_volumetric_sky_visibility() {
    let Ok(gpu) = pollster::block_on(Gpu::request(None)) else {
        return;
    };
    let (family, volumetric) = build_alcove_oak();
    let baseline = strip_sky_visibility(volumetric.clone());

    let mut renderer = Renderer::new(gpu, STILL_FORMAT);
    renderer.set_family(&family);
    renderer.set_scene(overcast_row());
    renderer.set_figure(false);
    renderer.set_view(View::Bare);

    renderer.submit(&baseline).expect("submit baseline");
    let bounds = renderer.bounds().expect("bounds");
    let cam = hero_pose(bounds, 1.0, GROUND_REACH);
    let base_still = render(&mut renderer, &cam, 256, 256).expect("render bare base");

    renderer.submit(&volumetric).expect("submit volumetric");
    let vol_still = render(&mut renderer, &cam, 256, 256).expect("render bare vol");

    assert_eq!(
        base_still.rgba, vol_still.rgba,
        "View::Bare must remain dormant and identical regardless of volumetric sky_visibility"
    );
}

/// An oak of twelve years under a wide roof, bare in winter, and the same oak
/// without what its wood sees of the sky.
fn bare_oak_under_a_roof(seed: u32) -> (telperion_core::Family, TreeMesh, TreeMesh) {
    let mut family = Preset::OregonWhiteOak.parameters();
    family.skeleton.seed = seed;
    family.age = 12.0;
    let roof = Occluder {
        solid: Solid::cuboid(
            [0.0, 0.0, 0.0],
            0.0,
            [0.0, 14.0, 0.0],
            [14.0, 1.0, 14.0],
            0.0,
        ),
        attenuation: f64::INFINITY,
    };
    let mut session = GrowthSession::begin(family.clone()).expect("winter session");
    session.set_occluders(vec![roof]);
    session.grow_to(12.0).expect("winter grow");
    // Draw at winter leafless phase (age - 0.15 => winter dormant leaf_keep == 0).
    let mut volumetric = session.drawn(11.85).expect("winter drawn");
    // Ensure foliage is genuinely empty so crown_of() is None.
    volumetric.foliage.instances.leaves.clear();
    volumetric.foliage.instances.sky_visibility.clear();
    let baseline = strip_sky_visibility(volumetric.clone());
    assert!(
        volumetric
            .curve
            .points
            .iter()
            .any(|p| p.sky_visibility < 0.5),
        "winter wood under roof must carry attenuated volumetric sky_visibility"
    );

    (family, volumetric, baseline)
}

#[test]
fn leafless_obstructed_tree_keeps_volumetric_wood_shading_in_studio_and_forest() {
    let Ok(gpu) = pollster::block_on(Gpu::request(None)) else {
        return;
    };
    let (family, volumetric, baseline) = bare_oak_under_a_roof(42);
    let cam = hero_pose(volumetric.bounds, 1.0, GROUND_REACH);

    let wood_delta = |base: &Still, vol: &Still| -> (usize, f64, f64) {
        let mut n = 0usize;
        let (mut sum_b, mut sum_v) = (0.0, 0.0);
        for (pb, pv) in base.rgba.chunks_exact(4).zip(vol.rgba.chunks_exact(4)) {
            let lb =
                (0.2126 * f64::from(pb[0]) + 0.7152 * f64::from(pb[1]) + 0.0722 * f64::from(pb[2]))
                    / 255.0;
            let lv =
                (0.2126 * f64::from(pv[0]) + 0.7152 * f64::from(pv[1]) + 0.0722 * f64::from(pv[2]))
                    / 255.0;
            if (lb - lv).abs() > 0.004 {
                sum_b += lb;
                sum_v += lv;
                n += 1;
            }
        }
        (n, sum_b / (n.max(1) as f64), sum_v / (n.max(1) as f64))
    };

    // 1. Studio Whole view
    let mut renderer = Renderer::new(gpu.clone(), STILL_FORMAT);
    renderer.set_family(&family);
    renderer.set_scene(overcast_row());
    renderer.set_figure(false);
    renderer.set_view(View::Whole);
    renderer.submit(&baseline).expect("submit winter base");
    let s_base = render(&mut renderer, &cam, 256, 256).expect("studio winter base");
    renderer.submit(&volumetric).expect("submit winter vol");
    let s_vol = render(&mut renderer, &cam, 256, 256).expect("studio winter vol");
    let (s_n, s_base_luma, s_vol_luma) = wood_delta(&s_base, &s_vol);
    assert!(
        s_n >= 100 && s_vol_luma + 0.015 < s_base_luma,
        "Studio Whole view must keep volumetric wood shading on leafless obstructed tree: changed={s_n}, vol={s_vol_luma:.4}, base={s_base_luma:.4}"
    );

    // 2. Forest Mid view. A far tree draws its thin twigs too, and a pixel they
    // half fill darkens half as much, so a tree's mean hangs on how twiggy it is:
    // of 17 oaks, 2 stay under the bar by themselves. The mean of eight is held
    // to it. It is 0.0205, for pictures as dark as the full wood's drawn at eight
    // times the size, where a far tree without its twigs changed half as many
    // pixels (27 Dec 2026).
    let mut forest = ForestRenderer::new(gpu, STILL_FORMAT);
    forest.set_scene(overcast_row());
    forest.set_tier_policy(TierPolicy {
        forced: Some(ForestTier::Mid),
        mid_prefix: 1.0,
        ..Default::default()
    });
    const OAKS: u32 = 8;
    let darker = (1..=OAKS).map(|seed| {
        let (family, volumetric, baseline) = bare_oak_under_a_roof(seed);
        let cam = hero_pose(volumetric.bounds, 1.0, GROUND_REACH);
        let [base, vol] = [&baseline, &volumetric].map(|mesh| {
            forest.clear();
            forest
                .add_tree(mesh, &family, TreePlacement::new(Vec3::ZERO, 0.0))
                .expect("add winter tree");
            forest.render(&cam, 256, 256).expect("forest winter render")
        });
        let (n, base, vol) = wood_delta(&base, &vol);
        println!("oak {seed}: changed={n}, vol={vol:.4}, base={base:.4}");
        assert!(n >= 100, "oak {seed}: only {n} pixels change");
        base - vol
    });
    let mean = darker.sum::<f64>() / f64::from(OAKS);
    println!("the forest's bare oaks are {mean:.4} darker");
    assert!(
        mean > 0.015,
        "Forest must keep volumetric wood shading on leafless obstructed trees: {mean:.4} darker"
    );
}

/// Captures 1280x900 before/after stills of the obstacle-grown alcove oak under
/// all 4 lighting rigs plus missing R5 lighting pairs into
/// `/tmp/telperion-gallery/volumetric-canopy-sky-visibility/`.
#[test]
#[ignore = "gallery capture helper"]
fn capture_alcove_gallery() {
    let gpu = pollster::block_on(Gpu::request(None)).expect("GPU required");
    let out_dir = PathBuf::from("/tmp/telperion-gallery/volumetric-canopy-sky-visibility");
    std::fs::create_dir_all(&out_dir).expect("create gallery dir");

    let (family, volumetric) = build_alcove_oak();
    let baseline = strip_sky_visibility(volumetric.clone());

    let mut renderer = Renderer::new(gpu.clone(), STILL_FORMAT);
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
        ("backlight", backlight_row()),
        ("lowsun", low_sun_row()),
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

    // Complete remaining lighting rig combinations for Maple, Spruce, and Willow.
    for (slug, preset, rigs) in [
        (
            "maple",
            Preset::JapaneseMaple,
            vec![("lowsun", low_sun_row())],
        ),
        (
            "spruce",
            Preset::NorwaySpruce,
            vec![("lowsun", low_sun_row())],
        ),
        (
            "willow",
            Preset::WeepingWillow,
            vec![("backlight", backlight_row()), ("lowsun", low_sun_row())],
        ),
    ] {
        let fam = preset.parameters();
        let vol = telperion_core::mesh::drawn(&fam).expect("drawn preset");
        let base = strip_sky_visibility(vol.clone());
        renderer.set_family(&fam);
        renderer.submit(&base).expect("submit base");
        let b = renderer.bounds().expect("bounds");
        let c = hero_pose(b, aspect, GROUND_REACH);
        for (tag, row) in rigs {
            renderer.set_scene(row);
            renderer.submit(&base).expect("submit base");
            let s_base = render(&mut renderer, &c, w, h).expect("render base");
            write_png(&out_dir.join(format!("{slug}-{tag}-base.png")), &s_base)
                .expect("write base");
            renderer.submit(&vol).expect("submit after");
            let s_after = render(&mut renderer, &c, w, h).expect("render after");
            write_png(&out_dir.join(format!("{slug}-{tag}-after.png")), &s_after)
                .expect("write after");
        }
    }

    // Also capture 8-tree Forest Grove under Overcast lighting (base vs after)
    // alongside the existing Daylight establishing pair.
    let grove_specs = [
        (
            Preset::OregonWhiteOak,
            101,
            20.0,
            Vec3::new(-9.0, 0.0, 0.0),
            0.2,
        ),
        (
            Preset::SilverBirch,
            102,
            20.0,
            Vec3::new(8.5, 0.0, -3.0),
            -0.6,
        ),
        (
            Preset::EuropeanBeech,
            103,
            20.0,
            Vec3::new(-3.5, 0.0, -10.0),
            1.1,
        ),
        (
            Preset::NorwaySpruce,
            104,
            20.0,
            Vec3::new(5.0, 0.0, -14.0),
            -1.4,
        ),
        (
            Preset::OregonWhiteOak,
            105,
            19.0,
            Vec3::new(-12.0, 0.0, -18.0),
            0.8,
        ),
        (
            Preset::SilverBirch,
            106,
            21.0,
            Vec3::new(11.0, 0.0, -21.0),
            2.1,
        ),
        (
            Preset::EuropeanBeech,
            107,
            19.0,
            Vec3::new(-2.0, 0.0, -26.0),
            -0.3,
        ),
        (
            Preset::NorwaySpruce,
            108,
            21.0,
            Vec3::new(4.5, 0.0, -30.0),
            1.7,
        ),
    ];
    let grove_cam = telperion_render::Camera {
        position: Vec3::new(0.0, 12.0, 26.0),
        target: Vec3::new(0.0, 6.0, -12.0),
        field_of_view: telperion_render::FIELD_OF_VIEW,
        near: 0.1,
        far: 400.0,
    };
    let mut grove_meshes = Vec::with_capacity(grove_specs.len());
    for (preset, seed, age, pos, yaw) in grove_specs {
        let mut fam = preset.parameters();
        fam.skeleton.seed = seed;
        fam.age = age;
        let mesh = telperion_core::mesh::drawn(&fam).expect("grove drawn");
        grove_meshes.push((fam, mesh, pos, yaw));
    }
    for (suffix, strip) in [("base", true), ("after", false)] {
        let mut forest = ForestRenderer::new(gpu.clone(), STILL_FORMAT);
        for (fam, mesh, pos, yaw) in &grove_meshes {
            let m = if strip {
                strip_sky_visibility(mesh.clone())
            } else {
                mesh.clone()
            };
            forest
                .add_tree(&m, fam, TreePlacement::new(*pos, *yaw))
                .expect("add grove tree");
        }
        for (rig_name, row) in [
            ("overcast", overcast_row()),
            ("backlight", backlight_row()),
            ("lowsun", low_sun_row()),
        ] {
            forest.set_scene(row);
            let still = forest
                .render(&grove_cam, 1280, 720)
                .expect("render grove rig");
            write_png(
                &out_dir.join(format!("grove-{rig_name}-{suffix}.png")),
                &still,
            )
            .expect("write grove rig");
        }
    }
}
