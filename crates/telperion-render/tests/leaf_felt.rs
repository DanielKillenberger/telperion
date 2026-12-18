mod common;
#[path = "common/olive.rs"]
mod olive;
use std::path::PathBuf;
use telperion_core::{math::Vec3, mesh, params, pipeline::executor, presets::Preset};
use telperion_render::{render, write_png, Camera, Level, Renderer, SceneRow, View, STILL_FORMAT};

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
    let mut tree = mesh::build(&f).unwrap();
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
            r.set_view(View::Whole);
            let mut tree = mesh::drawn(&f).unwrap();
            let inst = &tree.foliage.instances;
            let axis = Vec3::new(0.4, 0.86, 1.).normalized();
            let target = (0..inst.len())
                .map(|i| inst.position(i))
                .max_by(|a, b| a.dot(axis).total_cmp(&b.dot(axis)))
                .unwrap();
            r.submit_at(
                &tree,
                Level::Forced((tree.foliage.element.levels.len() - 1) as u32),
            )
            .unwrap();
            r.set_family(&f);
            let cam = Camera {
                position: target + axis * (f.element.length * 3.5),
                target,
                field_of_view: 38.,
                near: 0.001,
                far: 100.,
            };
            let still = render(&mut r, &cam, 1024, 1024).unwrap();
            write_png(&dir.join(format!("{id}-{seed}.png")), &still).unwrap();

            // Show the same blade without neighbours occluding its rolled edge.
            if seed == 1 {
                r.set_view(View::Leaf);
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
