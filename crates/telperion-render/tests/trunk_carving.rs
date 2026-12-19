//! A face carved into a beech's lower trunk (the Schrottwichtel gift): it
//! reads on the single tree and on a forest tree at Mid and at Hero, and a
//! tree with no carving draws exactly as before. `CARVING_STILLS=<dir>`
//! writes the carved stills and their uncarved controls there.
mod common;
#[path = "common/face.rs"]
mod face;

use telperion_core::{math::Vec3, mesh, presets::Preset, Family};
use telperion_render::{
    render, write_png, Camera, ForestRenderer, ForestTier, Renderer, Still, TierPolicy,
    TreePlacement, TrunkCarving, View, STILL_FORMAT,
};

const SIDE: u32 = 480;
const YAW: f64 = 0.9;
const PLACED_YAW: f64 = 0.7;

fn beech() -> Family {
    let mut family = Preset::EuropeanBeech.parameters();
    family.age = 45.0;
    family
}

/// The trunk's axis point and radius nearest `height` above the foot.
fn trunk_at(tree: &mesh::TreeMesh, height: f64) -> (Vec3, f64) {
    let curve = &tree.curve;
    curve
        .runs
        .iter()
        .filter(|run| run.trunk)
        .flat_map(|run| &curve.points[run.first as usize..(run.first + run.count) as usize])
        .min_by(|a, b| {
            (a.centre.y - height)
                .abs()
                .total_cmp(&(b.centre.y - height).abs())
        })
        .map(|p| (p.centre, p.radius))
        .expect("a beech has a trunk")
}

/// A window sized to the bole: a face about three radii tall at chest height.
fn window(radius: f64) -> TrunkCarving {
    let span = (3.4 * radius).clamp(0.35, 0.9);
    TrunkCarving {
        y_min: (1.25 - span / 2.0) as f32,
        y_max: (1.25 + span / 2.0) as f32,
        yaw_center: YAW as f32,
        half_angle: (0.42 * span / radius).min(1.45) as f32,
        relief_strength: 0.85,
        burn_strength: 0.75,
    }
}

/// Facing the carving from `world_angle`, close enough for it to fill a third of the frame.
fn facing(axis: Vec3, world_angle: f64, carving: &TrunkCarving) -> Camera {
    let span = f64::from(carving.y_max - carving.y_min);
    let y = f64::from(carving.y_min + carving.y_max) / 2.0;
    let distance = 3.2 * span;
    Camera {
        position: Vec3::new(
            axis.x + distance * world_angle.cos(),
            y,
            axis.z + distance * world_angle.sin(),
        ),
        target: Vec3::new(axis.x, y, axis.z),
        field_of_view: 30.0,
        near: 0.05,
        far: 200.0,
    }
}

/// Pixels whose colour moved by more than 8 levels in any channel, and how
/// far the centre third moved on average.
fn moved(a: &Still, b: &Still) -> (usize, f64) {
    let (w, h) = (a.width as usize, a.height as usize);
    let (mut count, mut centre, mut n) = (0, 0.0, 0);
    for (i, (pa, pb)) in a.rgba.chunks(4).zip(b.rgba.chunks(4)).enumerate() {
        let d = (0..3)
            .map(|c| i32::from(pa[c]).abs_diff(i32::from(pb[c])))
            .max()
            .unwrap();
        count += usize::from(d > 8);
        let (x, y) = (i % w, i / w);
        if (w / 3..2 * w / 3).contains(&x) && (h / 3..2 * h / 3).contains(&y) {
            centre += f64::from(d);
            n += 1;
        }
    }
    (count, centre / f64::from(n))
}

fn keep(name: &str, still: &Still) {
    if let Ok(dir) = std::env::var("CARVING_STILLS") {
        std::fs::create_dir_all(&dir).unwrap();
        write_png(&std::path::Path::new(&dir).join(name), still).unwrap();
    }
}

#[test]
fn a_face_carved_into_the_trunk_reads_and_clearing_it_restores_every_byte() {
    let Some(gpu) = common::gpu() else { return };
    let family = beech();
    let tree = mesh::drawn(&family).unwrap();
    let (axis, radius) = trunk_at(&tree, 1.25);
    let carving = window(radius);
    let mut renderer = Renderer::new(gpu, STILL_FORMAT);
    assert!(renderer.trunk_at(1.25).is_none(), "a trunk before any tree");
    renderer.submit(&tree).unwrap();
    let (centre, bole) = renderer.trunk_at(1.25).expect("the beech's trunk");
    assert!((centre[1] - axis.y).abs() < 1e-3 && (bole - radius).abs() < 1e-3);
    renderer.set_family(&family);
    renderer.set_view(View::Whole);
    renderer.set_figure(false);
    let camera = facing(axis, YAW, &carving);
    let before = render(&mut renderer, &camera, SIDE, SIDE).unwrap();
    renderer
        .set_trunk_carving(&face::face_map(), carving)
        .unwrap();
    let carved = render(&mut renderer, &camera, SIDE, SIDE).unwrap();
    renderer.clear_trunk_carving();
    let cleared = render(&mut renderer, &camera, SIDE, SIDE).unwrap();
    keep("single-uncarved.png", &before);
    keep("single-carved.png", &carved);
    assert!(
        before.rgba == cleared.rgba,
        "clearing the carving left pixels moved"
    );
    let (count, centre) = moved(&before, &carved);
    assert!(
        count > (SIDE * SIDE / 25) as usize,
        "the face moved only {count} pixels"
    );
    assert!(
        centre > 20.0,
        "the face's centre moved only {centre:.1} levels on average"
    );
    // From behind the trunk, the carving is out of sight.
    // The wood fits its tessellation to a new view over its first frame.
    let behind = facing(axis, YAW + std::f64::consts::PI, &carving);
    // Match the adaptive ring spacing on both sides of this comparison.
    // The separate clear assertion above checks the original tessellation.
    renderer
        .set_trunk_carving(&vec![0; 512 * 512 * 4], carving)
        .unwrap();
    render(&mut renderer, &behind, SIDE, SIDE).unwrap();
    let back = render(&mut renderer, &behind, SIDE, SIDE).unwrap();
    renderer
        .set_trunk_carving(&face::face_map(), carving)
        .unwrap();
    let back_carved = render(&mut renderer, &behind, SIDE, SIDE).unwrap();
    keep("single-back-uncarved.png", &back);
    keep("single-back-carved.png", &back_carved);
    assert!(
        moved(&back, &back_carved).0 < (SIDE * SIDE / 400) as usize,
        "the carving shows through the back"
    );
}

#[test]
fn a_forest_tree_carries_its_carving_at_mid_and_hero_and_its_neighbour_none() {
    let Some(gpu) = common::gpu() else { return };
    let family = beech();
    let tree = mesh::drawn(&family).unwrap();
    let (local_axis, radius) = trunk_at(&tree, 1.25);
    let carving = window(radius);
    let (s, c) = PLACED_YAW.sin_cos();
    // The tree's frame turned by its placement (`forest_rotate_y`).
    let axis = Vec3::new(
        local_axis.x * c + local_axis.z * s,
        0.0,
        -local_axis.x * s + local_axis.z * c,
    );
    let camera = facing(axis, YAW - PLACED_YAW, &carving);
    for (tier, name) in [(ForestTier::Mid, "mid"), (ForestTier::Hero, "hero")] {
        let mut forest = ForestRenderer::new(gpu.clone(), STILL_FORMAT);
        forest.set_tier_policy(TierPolicy {
            forced: Some(tier),
            ..Default::default()
        });
        let carved = forest
            .add_tree_streaming(&tree, &family, TreePlacement::new(Vec3::ZERO, PLACED_YAW))
            .unwrap();
        if tier == ForestTier::Hero {
            assert!(forest
                .wanted_heroes(&camera, (SIDE, SIDE))
                .contains(&carved));
            forest
                .submit_hero_mesh(carved, std::sync::Arc::new(mesh::drawn(&family).unwrap()))
                .unwrap();
        }
        let neighbour = forest
            .add_tree_with_recipe(
                &tree,
                family.clone(),
                TreePlacement::new(Vec3::new(-6.0, 0.0, -3.0), PLACED_YAW),
            )
            .unwrap();
        let before = forest.render(&camera, SIDE, SIDE).unwrap();
        let dormant = forest.gpu_bytes().material_atlas;
        forest
            .set_tree_trunk_carving(carved, &face::face_map(), carving)
            .unwrap();
        // The carving maps are counted with the atlas they bind beside.
        let one_layer = 4 * 512 * 512;
        assert!(forest.gpu_bytes().material_atlas >= dormant + 16 * one_layer);
        let with = forest.render(&camera, SIDE, SIDE).unwrap();
        keep(&format!("forest-{name}-uncarved.png"), &before);
        keep(&format!("forest-{name}-carved.png"), &with);
        let (count, centre) = moved(&before, &with);
        assert!(
            count > (SIDE * SIDE / 25) as usize,
            "{name}: the face moved only {count} pixels"
        );
        assert!(
            centre > 20.0,
            "{name}: the face's centre moved only {centre:.1} levels"
        );
        // The neighbour, seen on its own side, is untouched by the carving.
        let (nx, nz) = (-6.0 + axis.x, -3.0 + axis.z);
        let look = facing(Vec3::new(nx, 0.0, nz), YAW - PLACED_YAW, &carving);
        forest.clear_tree_trunk_carving(carved);
        let plain = forest.render(&look, SIDE, SIDE).unwrap();
        forest
            .set_tree_trunk_carving(carved, &face::face_map(), carving)
            .unwrap();
        assert!(
            plain.rgba == forest.render(&look, SIDE, SIDE).unwrap().rgba,
            "{name}: tree {neighbour} changed when tree {carved} was carved"
        );
        assert!(forest
            .set_tree_trunk_carving(9, &face::face_map(), carving)
            .is_err());
    }
}

/// The exact browser-generated maps. Raw inputs and renders stay local.
#[test]
#[ignore = "set CARVING_STILLS to the directory with the exported portrait maps"]
fn portrait_gallery() {
    let dir = std::path::PathBuf::from(std::env::var("CARVING_STILLS").unwrap());
    let gpu = common::gpu().expect("portrait proof requires GPU");
    let family = beech();
    let tree = mesh::drawn(&family).unwrap();
    let (axis, radius) = trunk_at(&tree, 1.25);
    eprintln!("axis {axis:?}, radius {radius}");
    let carving = TrunkCarving {
        relief_strength: 1.,
        burn_strength: 0.2,
        yaw_center: 1.48,
        y_min: (1.25 - 1.15 * radius) as f32,
        y_max: (1.25 + 1.15 * radius) as f32,
        half_angle: 1.13,
    };
    let mut renderer = Renderer::new(gpu.clone(), STILL_FORMAT);
    renderer.submit(&tree).unwrap();
    renderer.set_family(&family);
    renderer.set_view(View::Whole);
    renderer.set_figure(false);
    let mut scene = renderer.scene().clone();
    scene.sun_azimuth = 36.;
    scene.sun_elevation = 24.;
    renderer.set_scene(scene.clone());
    let mut forest = ForestRenderer::new(gpu, STILL_FORMAT);
    forest.set_tier_policy(TierPolicy {
        forced: Some(ForestTier::Hero),
        ..Default::default()
    });
    let id = forest
        .add_tree_with_recipe(&tree, family, TreePlacement::new(Vec3::ZERO, 0.))
        .unwrap();
    let camera = |angle| {
        let mut camera = facing(axis, f64::from(carving.yaw_center) + angle, &carving);
        camera.field_of_view = 24.;
        camera
    };
    let shot = |r: &mut Renderer, name: &str, angle| {
        let img = render(r, &camera(angle), 640, 640).unwrap();
        keep(&format!("{name}.png"), &img);
        img
    };
    shot(&mut renderer, "control", 0.);
    let grazing = shot(&mut renderer, "profile-control", 1.54);
    for name in ["obama", "harris"] {
        let map = std::fs::read(dir.join(format!("{name}.rgba"))).unwrap();
        renderer.set_scene(scene.clone());
        renderer.set_trunk_carving(&map, carving).unwrap();
        shot(&mut renderer, &format!("{name}-front"), 0.);
        shot(&mut renderer, &format!("{name}-angle"), 0.82);
        let profile = shot(&mut renderer, &format!("{name}-profile"), 1.54);
        assert!(moved(&grazing, &profile).0 > 800);
        let mut rake = scene.clone();
        rake.sun_azimuth = 82.;
        rake.sun_elevation = 18.;
        renderer.set_scene(rake);
        shot(&mut renderer, &format!("{name}-rake"), 0.);
        renderer.set_scene(scene.clone());
        renderer
            .set_trunk_carving(
                &map,
                TrunkCarving {
                    relief_strength: 0.25,
                    burn_strength: 1.,
                    ..carving
                },
            )
            .unwrap();
        shot(&mut renderer, &format!("{name}-burned"), 0.);
        forest.set_tree_trunk_carving(id, &map, carving).unwrap();
        keep(
            &format!("{name}-forest.png"),
            &forest.render(&camera(0.), 640, 640).unwrap(),
        );
    }
}
