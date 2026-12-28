//! Exercise the public toggles against the GPU's actual selection counts.
use crate::common;
use std::sync::Arc;
use telperion_core::{math::Vec3, mesh, presets::Preset, Detail};
use telperion_render::{
    hero_pose, render, write_png, Camera, DiagnosticMode, ForestRenderer, Renderer, SceneRow,
    Still, TreePlacement, GROUND_REACH, STILL_FORMAT,
};

const MODES: [DiagnosticMode; 3] = [
    DiagnosticMode::LodTier,
    DiagnosticMode::FoliageLevel,
    DiagnosticMode::WindActivity,
];

fn capture(mode: DiagnosticMode, image: &Still) {
    if let Some(path) = std::env::var_os("TELPERION_INSPECT_DIR") {
        let path = std::path::PathBuf::from(path).join(format!("{mode:?}.png"));
        write_png(&path, image).unwrap();
    }
}

#[test]
fn studio_keeps_curve_and_leaf_counts_while_the_projection_moves() {
    let Some(gpu) = common::gpu() else { return };
    let mut family = Preset::OregonWhiteOak.parameters();
    family.age = 15.;
    let mesh = mesh::drawn(&family).unwrap();
    let mut r = Renderer::new(gpu, STILL_FORMAT);
    r.submit(&mesh).unwrap();
    r.set_family(&family);
    let near = hero_pose(mesh.bounds, 1., GROUND_REACH);
    let far = Camera {
        position: near.target + (near.position - near.target) * 10.,
        far: near.far * 12.,
        ..near
    };
    let original = render(&mut r, &near, 320, 320).unwrap();
    let counts = r.level_counts().unwrap();
    let demand = r.curve_report().unwrap().demand;
    r.set_lod_frozen(true);
    let moved = render(&mut r, &far, 320, 320).unwrap();
    assert!(original.rgba != moved.rgba);
    assert_eq!(r.level_counts().unwrap(), counts);
    assert_eq!(r.curve_report().unwrap().demand, demand);
    r.set_lod_frozen(false);
    render(&mut r, &far, 320, 320).unwrap();
    assert_ne!(r.level_counts().unwrap(), counts);
    assert_ne!(r.curve_report().unwrap().demand, demand);
    for mode in MODES {
        r.set_diagnostic_mode(mode);
        let image = render(&mut r, &near, 320, 320).unwrap();
        assert!(image.rgba != original.rgba, "{mode:?}");
        if mode == DiagnosticMode::LodTier {
            let mut peeling = family.drawn_material();
            peeling.bark_shedding = 1.0;
            peeling.peel_curl = 0.5;
            assert!(telperion_materials::inputs::peel_inputs(&peeling, 0)[1][3] > 0.0);
            r.set_material(peeling);
            assert!(image.rgba == render(&mut r, &near, 320, 320).unwrap().rgba);
            r.set_family(&family);
        }
    }
    r.set_diagnostic_mode(DiagnosticMode::Off);
    assert!(render(&mut r, &near, 320, 320).unwrap().rgba == original.rgba);
}

#[test]
fn streamed_forest_freezes_visibility_and_restores_normal_shading() {
    let Some(gpu) = common::gpu() else { return };
    let mut forest = ForestRenderer::new(gpu, STILL_FORMAT);
    let mut family = Preset::OregonWhiteOak.parameters();
    family.age = 18.;
    family.skeleton.seed = 77;
    let mesh = mesh::drawn(&family).unwrap();
    let coarse = mesh::drawn_with_detail(
        &family,
        Detail {
            min_wood_radius: 0.014,
            foliage_prefix: 0.3,
        },
    )
    .unwrap();
    let height = mesh.bounds.max.y;
    let place = |x, z| TreePlacement::new(Vec3::new(x * height, 0., z * height), 0.);
    let id = forest
        .add_tree_streaming(&coarse, &family, place(-0.5, 0.))
        .unwrap();
    forest
        .add_tree_streaming(&coarse, &family, place(1.4, -2.4))
        .unwrap();
    forest
        .add_tree_streaming(&coarse, &family, place(0.4, -9.))
        .unwrap();
    let pose = Camera {
        position: Vec3::new(0., height * 0.53, height * 1.95),
        target: Vec3::new(0., height * 0.53, 0.),
        field_of_view: 38.,
        near: 0.05,
        far: 500.,
    };
    let away = Camera {
        target: pose.position + Vec3::new(0., 0., 10.),
        ..pose
    };
    let (w, h) = if std::env::var_os("TELPERION_INSPECT_DIR").is_some() {
        (1280, 800)
    } else {
        (448, 280)
    };
    let draw = |forest: &mut ForestRenderer, eye| forest.render(eye, w, h).unwrap();
    draw(&mut forest, &pose);
    assert!(forest.wanted_heroes(&pose, (w, h)).contains(&id));
    forest.set_lod_frozen(true);
    assert!(forest.wanted_heroes(&away, (w, h)).contains(&id));
    forest.submit_hero_mesh(id, Arc::new(mesh)).unwrap();
    forest.set_scene(SceneRow {
        wind_strength: 0.7,
        ..SceneRow::default()
    });
    for step in 0..12 {
        forest.set_wind_time(step as f32 * 0.1);
        draw(&mut forest, &pose);
    }
    let original = draw(&mut forest, &pose);
    let tiers = forest.last_stats();
    eprintln!("frozen {tiers:?}, {} triangles", original.stats.triangles);
    assert_eq!(
        (tiers.hero_trees, tiers.mid_trees, tiers.far_trees),
        (1, 1, 1)
    );
    assert!(original.stats.instances > 0);
    let moved = draw(&mut forest, &away);
    assert!(original.rgba != moved.rgba);
    assert_eq!(forest.last_stats(), tiers);
    assert_eq!(moved.stats.instances, original.stats.instances);
    assert_eq!(moved.stats.triangles, original.stats.triangles);
    capture(DiagnosticMode::Off, &original);
    let mut previous = original.rgba.clone();
    for mode in MODES {
        forest.set_diagnostic_mode(mode);
        let image = draw(&mut forest, &pose);
        assert!(
            image.rgba != previous && image.rgba != original.rgba,
            "{mode:?}"
        );
        capture(mode, &image);
        previous = image.rgba;
    }
    forest.set_diagnostic_mode(DiagnosticMode::Off);
    assert!(draw(&mut forest, &pose).rgba == original.rgba);
    forest.set_lod_frozen(false);
    draw(&mut forest, &away);
    assert_eq!(forest.last_stats().culled_trees, 3);
}
