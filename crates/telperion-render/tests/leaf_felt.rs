use crate::common;
use crate::olive;
use std::path::PathBuf;
use telperion_core::{math::Vec3, mesh, params, pipeline::executor, presets::Preset};
use telperion_render::{
    render, write_png, Camera, ForestRenderer, ForestTier, Level, Renderer, SceneRow, TierPolicy,
    View, STILL_FORMAT,
};

#[test]
fn felt_silvers_only_the_lower_face() {
    let Some(gpu) = common::gpu() else { return };
    let out = std::env::var_os("FELT_GALLERY").map(PathBuf::from);
    let mut r = Renderer::new(gpu, STILL_FORMAT);
    let mut f = common::ordinary();
    f.age = 8.;
    f.element = Default::default();
    f.element.cup = 0.;
    f.element.curl = 0.;
    f.element.cross_segments = 24;
    f.element.axial_segments = 16;
    f.material.cuticle_gloss = 1.;
    f.material.leaf_form_variation = 0.;
    f.material.thickness = 2.3;
    let mut tree = mesh::drawn(&f).unwrap();
    r.set_view(View::Leaf);
    r.set_figure(false);
    let size = if out.is_some() { 1024 } else { 192 };
    let target = Vec3::new(0., 0.07, 0.);
    for (i, roll) in [-1., -0.5, -0.1, 0., 0.1, 0.5, 1.].into_iter().enumerate() {
        if roll != 0. && out.is_none() {
            continue;
        }
        f.element.margin_roll = roll;
        tree.foliage.element = executor::element(f.element).unwrap();
        r.submit_at(
            &tree,
            Level::Forced((tree.foliage.element.levels.len() - 1) as u32),
        )
        .unwrap();
        r.set_family(&f);
        for (name, axis) in [
            ("upper", Vec3::new(0., 0., 1.)),
            ("lower", Vec3::new(0., 0., -1.)),
            ("grazing", Vec3::new(0., -0.93, -0.37)),
        ] {
            if roll != 0. && name != "grazing" {
                continue;
            }
            r.set_scene(SceneRow {
                sun_azimuth: if name == "upper" { 0. } else { 180. },
                sun_elevation: 8.,
                ..Default::default()
            });
            let camera = Camera {
                position: target + axis * if name == "grazing" { 0.155 } else { 0.22 },
                target,
                field_of_view: 37.,
                near: 0.001,
                far: 2.,
            };
            let mut prev = None;
            for j in 0..=4 {
                if roll != 0. && j != 0 {
                    continue;
                }
                f.material.leaf_back_pubescence = j as f64 / 4.;
                r.set_material(f.material);
                let still = render(&mut r, &camera, size, size).unwrap();
                if let Some(dir) = &out {
                    let file = if name == "grazing" && j == 0 {
                        format!("roll-{i}")
                    } else {
                        format!("{name}-{j}")
                    };
                    write_png(&dir.join(format!("{file}.png")), &still).unwrap();
                }
                let sum = still.rgba.iter().map(|&x| x as u64).sum::<u64>();
                if let Some((last, bytes)) = prev {
                    if name == "upper" {
                        assert_eq!(still.rgba, bytes);
                    } else {
                        assert!(sum > last, "{name} {j} {sum} {last}");
                    }
                }
                prev = Some((sum, still.rgba));
            }
        }
    }
}

#[test]
#[ignore = "1024px GPU gallery"]
fn shrubs() {
    let dir = PathBuf::from(std::env::var_os("FELT_GALLERY").unwrap());
    let mut r = Renderer::new(common::gpu().unwrap(), STILL_FORMAT);
    r.set_figure(false);
    r.set_scene(SceneRow {
        sun_azimuth: 30.,
        sun_elevation: 38.,
        ..Default::default()
    });
    for seed in [1, 7] {
        let shrub = |json: &str| {
            params::overlay(
                &Preset::EuropeanBeech.parameters(),
                &serde_json::from_str(json).unwrap(),
            )
            .unwrap()
        };
        for (id, mut f, roll, felt) in [
            (
                "rosemary",
                shrub(include_str!("common/stool/rosemary.json")),
                -0.92,
                1.,
            ),
            (
                "rhododendron",
                shrub(include_str!("common/stool/rhododendron.json")),
                -0.48,
                0.55,
            ),
            ("olive", olive::mediterranean_olive(seed, 0.6), -0.25, 0.87),
        ] {
            f.skeleton.seed = seed;
            f.age = f.age.min(12.);
            f.element.cup = 0.05;
            f.element.serration_depth = 0.;
            f.element.margin_roll = roll;
            f.material.cuticle_gloss = 0.95;
            f.material.thickness = 2.3;
            f.material.leaf_form_variation = 0.10;
            f.element.axial_segments = 12;
            f.element.cross_segments = 24;
            f.material.leaf_back_pubescence = felt;
            let blade_family = f.clone();
            let (axis, radial, distance) = shoot_view(id, seed, &mut f);
            r.set_view(View::Whole);
            let mut tree = mesh::drawn(&f).unwrap();
            let inst = &tree.foliage.instances;
            let target = (0..inst.len())
                .map(|i| inst.position(i))
                .max_by(|a, b| a.dot(radial).total_cmp(&b.dot(radial)))
                .unwrap();
            r.submit_at(
                &tree,
                Level::Forced((tree.foliage.element.levels.len() - 1) as u32),
            )
            .unwrap();
            r.set_family(&f);
            let target = if id == "rosemary" {
                target - radial * 0.011
            } else {
                target
            };
            let cam = Camera {
                position: target + axis * (f.element.length * distance),
                target,
                field_of_view: 38.,
                near: 0.001,
                far: 100.,
            };
            let still = render(&mut r, &cam, 1024, 1024).unwrap();
            write_png(&dir.join(format!("{id}-{seed}.png")), &still).unwrap();

            if id == "rosemary" && seed == 1 {
                let mut forest = mid_forest(common::gpu().unwrap());
                forest.set_scene(SceneRow {
                    sun_azimuth: 30.,
                    sun_elevation: 38.,
                    ..Default::default()
                });
                forest.add_tree(&tree, &f, Default::default()).unwrap();
                let still = forest.render(&cam, 1024, 1024).unwrap();
                assert_eq!(forest.last_stats().mid_trees, 1);
                write_png(&dir.join("forest-rosemary.png"), &still).unwrap();
                forest.set_tier_policy(TierPolicy {
                    forced: Some(ForestTier::Hero),
                    ..Default::default()
                });
                let hero = forest.render(&cam, 1024, 1024).unwrap();
                assert_eq!(forest.last_stats().hero_trees, 1);
                write_png(&dir.join("hero-rosemary.png"), &hero).unwrap();
            }
            // Keep the original isolated blade controls independent of shoot framing.
            if seed == 1 {
                let f = blade_family;
                r.set_view(View::Leaf);
                r.set_family(&f);
                tree.foliage.element = executor::element(f.element).unwrap();
                r.submit_at(
                    &tree,
                    Level::Forced((tree.foliage.element.levels.len() - 1) as u32),
                )
                .unwrap();
                let span = f.element.length + f.element.connector_length;
                let target = Vec3::new(0., 0.5 * span, 0.);
                for (name, side) in [("upper", 1.), ("lower", -1.)] {
                    let camera = Camera {
                        position: target + Vec3::new(0.35, -0.2, side).normalized() * (1.7 * span),
                        target,
                        ..cam
                    };
                    let blade = render(&mut r, &camera, 1024, 1024).unwrap();
                    write_png(&dir.join(format!("blade-{id}-{name}.png")), &blade).unwrap();
                }
            }
        }
    }
}

fn shoot_view(id: &str, seed: u32, f: &mut telperion_core::Family) -> (Vec3, Vec3, f64) {
    if id == "rhododendron" {
        let axis = Vec3::new(0.4, 0.86, 1.).normalized();
        return (axis, axis, 3.5);
    }
    // Mixed crowns keep single blades at the stations along the shoot.
    f.traits.form.rosette_leaf_cap = 0.001;
    f.canopy.opposite_leaves = 1.;
    f.canopy.shoot_radius = 0.001;
    f.canopy.size_variation = 0.14;
    f.canopy.scatter = 18.;
    f.canopy.size = 0.8;
    f.material.shoot_red = 0.28;
    f.material.shoot_green = 0.18;
    f.material.shoot_blue = 0.10;
    f.traits.form.twig_plagiotropy = 0.5;

    if id == "rosemary" {
        f.material.leaf_front_red = 0.009;
        f.material.leaf_front_green = 0.049;
        f.material.leaf_front_blue = 0.016;
        f.material.leaf_back_pubescence = 0.85;
        f.age = 5.;
        f.element.length = 0.019;
        f.traits.form.fine_shoot_leaf_m2 = 0.006;
        f.traits.form.fine_shoot_len_m = 0.072;
        f.element.width = 0.0036;
    } else {
        f.material.leaf_back_pubescence = 0.40;
        f.age = 8.;
        f.traits.form.fine_shoot_len_m = 0.11;
        f.traits.form.fine_shoot_leaf_m2 = 0.012;
        f.material.leaf_front_red = 0.052;
        f.material.leaf_front_green = 0.094;
        f.material.leaf_front_blue = 0.059;
        f.element.length = 0.068;
        f.element.width = 0.014;
        f.element.connector_length = 0.005;
    }

    let (angle, y, distance) = match (id, seed) {
        ("rosemary", 1) => (0., 0.46, 4.3),
        ("rosemary", _) => (60., 0.37, 4.1),
        _ => (0., 0.51, 4.0),
    };
    let t = f64::to_radians(angle);
    let offset = if id == "rosemary" { -0.09 } else { 0. };
    let axis = Vec3::new((t + offset).cos(), y, (t + offset).sin()).normalized();
    let radial = Vec3::new((t + 0.9).cos(), 1.3, (t + 0.9).sin()).normalized();
    (axis, radial, distance)
}

fn mid_forest(gpu: telperion_render::Gpu) -> ForestRenderer {
    let mut forest = ForestRenderer::with_samples(gpu, STILL_FORMAT, 4);
    forest.set_tier_policy(TierPolicy {
        forced: Some(ForestTier::Mid),
        ..Default::default()
    });
    forest
}
#[test]
#[ignore = "1024px batched forest gallery"]
fn forest_roll() {
    use telperion_core::{
        foliage::{Instances, Reference},
        mesh::{Foliage, TreeMesh},
        surface::Bounds,
    };

    let dir = PathBuf::from(std::env::var_os("FELT_GALLERY").unwrap());
    let gpu = common::gpu().unwrap();
    for (id, roll) in [
        ("0-neutral", 0.),
        ("1-revolute", -0.9),
        ("2-involute", 0.75),
    ] {
        let mut f = common::ordinary();
        f.element.length = 0.115;
        f.element.width = 0.046;
        f.element.connector_length = 0.007;
        f.element.axial_segments = 16;
        f.element.cross_segments = 32;
        f.element.cup = 0.;
        f.element.curl = 0.;
        f.element.margin_roll = roll;
        f.material.thickness = 2.3;
        f.material.cuticle_gloss = 0.95;
        f.material.leaf_form_variation = 0.;
        f.material.leaf_chroma_variation = 0.;
        f.material.leaf_front_red = 0.018;
        f.material.leaf_front_green = 0.078;
        f.material.leaf_front_blue = 0.028;
        f.material.leaf_back_pubescence = 0.94;

        let min = Vec3::new(-0.1, 1., -0.1);
        let max = Vec3::new(0.1, 1.2, 0.1);
        let mut instances = Instances::new(Reference::spanning(min, max));
        instances.push(&[
            1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 0., 1., 0., 1.,
        ]);
        let tree = TreeMesh {
            wood: None,
            curve: Default::default(),
            foliage: Foliage {
                element: executor::element(f.element).unwrap(),
                instances,
            },
            organ: None,
            thorns: None,
            bounds: Bounds { min, max },
            motion: Default::default(),
        };
        let mut forest = mid_forest(gpu.clone());
        forest.add_tree(&tree, &f, Default::default()).unwrap();
        let target = Vec3::new(0., 1.061, 0.);
        for (view, offset) in [
            ("upper", Vec3::new(0., 0., 0.14)),
            ("lower", Vec3::new(0., 0., -0.14)),
            ("grazing", Vec3::new(0.01, -0.12, -0.05)),
        ] {
            forest.set_scene(SceneRow {
                sun_azimuth: if view == "upper" { 0. } else { 180. },
                sun_elevation: if view == "upper" { 22. } else { 38. },
                ..Default::default()
            });
            let camera = Camera {
                position: target + offset,
                target,
                field_of_view: if view == "grazing" { 42. } else { 53. },
                near: 0.001,
                far: 10.,
            };
            let still = forest.render(&camera, 1024, 1024).unwrap();
            assert_eq!(forest.last_stats().mid_trees, 1);
            write_png(&dir.join(format!("{id}-{view}.png")), &still).unwrap();
        }
    }
}
