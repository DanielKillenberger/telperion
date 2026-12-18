// Native 1024² gallery. Run as a temporary telperion-render example.
use std::{path::Path, sync::Arc};
use telperion_core::{
    foliage::withered,
    math::Vec3,
    mesh,
    presets::{Family, Preset},
};
use telperion_render::{
    render, write_png, Camera, ForestRenderer, Gpu, Renderer, SceneRow, TreePlacement, View,
    STILL_FORMAT,
};
const SIZE: (u32, u32) = (1024, 1024);
fn study(f: &mut Family, name: &str, value: f64) {
    let p = &mut f.bloom;
    p.florets = 1.;
    // Retain the host’s rachis. At zero the existing renderer applies
    // per-leaf curl to this mesh before shading it as a flower.
    p.pedicel = 0.095;
    p.spread = 64.;
    p.petal_notch = 0.055;
    p.petal_length = 0.032;
    p.petal_width = 0.018;
    p.open = 63.;
    p.petal_cup = 0.1;
    p.petal_curl = 0.12;
    p.stamens = 2.;
    p.stamen_length = 0.036;
    p.stamen_width = 0.0012;
    p.corolla_fusion = 0.49;
    p.bilateral_symmetry = 1.;
    p.lower_lip_scale = 0.72;
    let mut color = match name {
        "trumpet" => {
            p.corolla_fusion = 0.74;
            p.bilateral_symmetry = 0.42;
            p.open = 54.;
            p.petal_curl = 0.25;
            p.lower_lip_scale = 0.28;
            p.stamens = 4.;
            p.stamen_length = 0.022;
            [0.37, 0.16, 0.76]
        }
        "redbud" => {
            p.corolla_fusion = 0.09;
            p.bilateral_symmetry = 0.95;
            p.lower_lip_scale = -0.43;
            p.open = 78.;
            p.petal_width = 0.025;
            p.petal_cup = 0.16;
            p.stamen_length = 0.014;
            [0.85, 0.09, 0.32]
        }
        _ => [0.36, 0.33, 0.84],
    };
    if !matches!(name, "redbud" | "trumpet" | "bilateral") {
        f.age = 14.;
        f.supernatural.enabled = false;
        p.flowering = 0.88;
        p.axillary_share = value;
        f.canopy.opposite_leaves = 1.;
        p.florets = 2.;
        p.rachis = 0.003;
        p.pedicel = 0.018;
        p.spread = 16.;
        p.droop = 0.;
        p.petal_length = 0.024;
        p.petal_width = 0.013;
        p.stamen_length = 0.029;
        p.stamen_width = 0.001;
        if name == "rosemary" {
            f.element.length = 0.112;
            f.element.base_fullness = 1.15;
            f.element.tip_sharpness = 0.8;
            f.element.width = 0.019;
            f.element.connector_length = 0.002;
            f.element.serration_depth = 0.;
            f.element.margin_roll = 0.45;
            f.element.widest_at = 0.55;
        } else if name == "yoshino" {
            f.bloom = Preset::YoshinoCherry.parameters().bloom;
            f.bloom.flowering = 0.88;
            f.canopy.opposite_leaves = 0.;
            return;
        } else {
            p.bilateral_symmetry = 0.;
            p.lower_lip_scale = 0.;
            p.petal_notch = 0.;
            p.corolla_fusion = 0.38;
            p.open = 78.;
            p.stamen_length = 0.008;
            p.florets = 1.;
            p.petal_length = 0.022;
            p.petal_width = 0.011;
            if name == "forsythia" {
                p.petals = 4.;
                color = [1., 0.58, 0.018];
            } else {
                p.corolla_fusion = 0.53;
                f.canopy.opposite_leaves = 0.;
                color = [1., 0.97, 0.9];
            }
        }
    }
    let m = &mut f.material;
    [m.bloom_front_red, m.bloom_front_green, m.bloom_front_blue] = color;
    [m.bloom_back_red, m.bloom_back_green, m.bloom_back_blue] = color.map(|v| v * 0.84);
    [m.bloom_eye_red, m.bloom_eye_green, m.bloom_eye_blue] = [0.98, 0.73, 0.31];
}

fn main() {
    let args = std::env::args().collect::<Vec<_>>();
    let root = Path::new(&args[1]);
    let gpu = pollster::block_on(Gpu::request(None)).unwrap();
    assert!(gpu.adapter.name.contains("3080"));
    println!("{}", gpu.adapter.name);
    for name in [
        "rosemary",
        "yoshino",
        "forsythia",
        "jasmine",
        "bilateral",
        "trumpet",
        "redbud",
    ] {
        if args.len() > 2 && !args[2..].iter().any(|n| n == name) {
            continue;
        }
        let mut f = Preset::YoshinoCherry.parameters();
        f.skeleton.seed = 42;
        study(&mut f, name, 1.);
        let label = name;
        let t = Arc::new(mesh::drawn(&f).unwrap());
        let mut r = Renderer::new(gpu.clone(), STILL_FORMAT);
        r.set_figure(false);
        r.set_view(View::Whole);
        r.submit(&t).unwrap();
        r.set_family(&f);
        let scene = SceneRow {
            sun_azimuth: 45.,
            sun_elevation: 35.,
            haze_distance: 0.,
            ..Default::default()
        };
        r.set_scene(scene);
        let save = |shot: &str, still: &telperion_render::Still| {
            assert!(still.has_subject());
            write_png(&root.join(format!("{label}-{shot}.png")), still).unwrap();
            println!("{label} {shot} {:?}", still.stats);
        };
        let o = t.organ.as_ref().unwrap();
        let s = &o.instances;
        let sight = if matches!(name, "rosemary" | "forsythia" | "jasmine") {
            Vec3::new(-0.6, 0.75, 1.)
        } else {
            Vec3::new(0.4, 0.24, 1.)
        }
        .normalized();
        let axis = |i| {
            let m = s.matrix(i);
            Vec3::new(m[4] as f64, m[5] as f64, m[6] as f64)
        };
        let sight = std::env::var("ANGLE").ok().map_or(sight, |raw| {
            let a: f64 = raw.parse().unwrap();
            Vec3::new(a.cos(), 0.33, a.sin()).normalized()
        });
        let score = |i| s.position(i).dot(sight) + axis(i).dot(sight) * 0.85;
        let i = (0..s.len())
            .filter(|&i| !withered(s.leaves[i]) && axis(i).normalized().dot(sight) > 0.84)
            .max_by(|&a, &b| score(a).total_cmp(&score(b)))
            .unwrap();
        let span = f.bloom.petal_length * axis(i).length();
        let dir = axis(i).normalized();
        let right = Vec3::Y.cross(dir).normalized();
        let target = s.position(i) + dir * (0.45 * span);
        let cam = |v: Vec3, scale: f64| Camera {
            target,
            position: target + v.normalized() * (scale * span),
            near: 0.0005,
            far: 500.,
            field_of_view: 38.,
        };
        let camera = cam(dir + right * 0.48, 4.2);
        for (shot, c) in [
            ("oblique", camera.clone()),
            ("front", cam(dir, 4.2)),
            ("side", cam(right + dir * 0.35, 4.2)),
            ("crown", cam(sight, 18.)),
        ] {
            save(shot, &render(&mut r, &c, 1024, 1024).unwrap());
        }
        if name == "rosemary" {
            // Look across an opposite pair of inflorescences.
            let j = (2..s.len().saturating_sub(3))
                .filter(|&j| {
                    withered(s.leaves[j])
                        && withered(s.leaves[j + 3])
                        && s.position(j) == s.position(j + 3)
                })
                .max_by(|&a, &b| score(a).total_cmp(&score(b)))
                .unwrap();
            let across = axis(j).cross(axis(j + 3)).normalized();
            let view = if across.dot(sight) > 0. {
                across
            } else {
                -across
            };
            let c = Camera {
                target: s.position(j),
                position: s.position(j) + view * 0.245,
                near: 0.0005,
                far: 500.,
                field_of_view: 38.,
            };
            save("pair", &render(&mut r, &c, 1024, 1024).unwrap());
        }
        drop(r);
        let mut forest = ForestRenderer::new(gpu.clone(), STILL_FORMAT);
        forest.set_scene(scene);
        forest
            .add_tree_streaming(&t, &f, TreePlacement::new(Vec3::ZERO, 0.))
            .unwrap();
        for id in forest.wanted_heroes(&camera, SIZE) {
            forest.submit_hero_mesh(id, t.clone()).unwrap();
        }
        for _ in 0..4 {
            forest.render(&camera, 1024, 1024).unwrap();
        }
        save("forest", &forest.render(&camera, 1024, 1024).unwrap());
        println!("{:?}", forest.last_stats());
    }
}
