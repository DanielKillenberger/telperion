//! Matched cameras over synthetic studies, always through mesh::drawn.
use crate::common;
use std::path::PathBuf;
use telperion_core::{math::Vec3, mesh, params, presets::Preset};
use telperion_render::{render, write_png, Camera, Level, Renderer, SceneRow, View, STILL_FORMAT};

#[test]
#[ignore = "RTX 3080 fascicle studies"]
fn axillary_gallery() {
    let dir = PathBuf::from(std::env::var_os("FASCICLE_GALLERY").unwrap());
    let gpu = common::gpu().unwrap();
    println!("{}", gpu.adapter.name);
    let mut r = Renderer::new(gpu, STILL_FORMAT);
    r.set_figure(false);
    r.set_view(View::Whole);
    r.set_scene(SceneRow {
        sun_azimuth: 30.,
        sun_elevation: 38.,
        ..Default::default()
    });
    for (name, length, width, opp, seed, color) in [
        ("rosemary", 0.019, 0.0036, 1., 1, [0.009, 0.049, 0.016]),
        ("lavender", 0.032, 0.005, 1., 7, [0.115, 0.19, 0.15]),
        ("larch", 0.027, 0.0016, 0., 3, [0.09, 0.23, 0.035]),
        ("cedar", 0.039, 0.0024, 0., 9, [0.025, 0.10, 0.077]),
    ] {
        let mut f = params::overlay(
            &Preset::EuropeanBeech.parameters(),
            &serde_json::from_str(include_str!("common/stool/rosemary.json")).unwrap(),
        )
        .unwrap();
        f.age = 5.;
        f.skeleton.seed = seed;
        f.traits.form.opposite_branching = opp;
        f.traits.form.twig_plagiotropy = 0.5;
        // Resolve one blade per primary site as in leaf_felt's shoot study.
        f.traits.form.rosette_leaf_cap = 0.001;
        f.traits.form.fine_shoot_leaf_m2 = 0.006;
        f.traits.form.fine_shoot_len_m = 0.072;
        f.canopy.opposite_leaves = opp;
        f.element.length = length;
        f.element.width = width;
        f.element.base_fullness = 0.35;
        f.element.margin_roll = -0.92 * opp;
        f.element.cup = 0.05;
        f.element.axial_segments = 12;
        f.element.cross_segments = 24;
        f.material.thickness = 2.3;
        f.material.leaf_form_variation = 0.1;
        f.material.leaf_back_red = color[0] * 1.3;
        f.material.leaf_back_green = color[1] * 1.3;
        f.material.leaf_back_blue = color[2] * 1.3;
        f.material.leaf_back_pubescence = 0.85 * opp;
        f.material.leaf_front_red = color[0];
        f.material.leaf_front_green = color[1];
        f.material.leaf_front_blue = color[2];
        let mut views = None;
        for step in [0, 1, 2] {
            if step == 1 && name != "rosemary" {
                continue;
            }
            f.canopy.axillary_flush = f64::from(step) / 2.;
            let tree = mesh::drawn(&f).unwrap();
            let inst = &tree.foliage.instances;
            let cameras = views.get_or_insert_with(|| {
                let radial = Vec3::new(0.62, 1.3, 0.78).normalized();
                let target = (0..inst.len())
                    .map(|i| inst.position(i))
                    .max_by(|a, b| a.dot(radial).total_cmp(&b.dot(radial)))
                    .unwrap()
                    - radial * 0.011;
                let axis = Vec3::new(1., 0.46, -0.09).normalized();
                let close = Camera {
                    position: target + axis * (length * 7.5),
                    target,
                    field_of_view: 38.,
                    near: 0.001,
                    far: 100.,
                };
                let centre = tree.bounds.min.lerp(tree.bounds.max, 0.5);
                let span = tree.bounds.max - tree.bounds.min;
                [
                    ("detail", close),
                    (
                        "whole",
                        Camera {
                            position: centre + axis * (span.x.max(span.z).max(span.y) * 1.9),
                            target: centre,
                            ..close
                        },
                    ),
                ]
            });
            r.set_family(&f);
            r.submit_at(
                &tree,
                Level::Forced((tree.foliage.element.levels.len() - 1) as u32),
            )
            .unwrap();
            for (view, camera) in cameras {
                let still = render(&mut r, camera, 1024, 1024).unwrap();
                write_png(&dir.join(format!("{name}-{view}-{step}.png")), &still).unwrap();
            }
        }
    }
}
