//! Replay the UE optics cameras through the Studio renderer and stream eight
//! trees on the same device. See docs/unreal-qa.md for the capture order.
use std::{path::Path, sync::Arc};
use telperion_core::{
    foliage::{Element, Instances, Reference},
    math::Vec3,
    mesh::{self, Foliage, TreeMesh},
    presets::Preset,
    surface::Bounds,
};
use telperion_render::{
    render, write_png, Camera, ForestRenderer, Gpu, Renderer, SceneRow, TreePlacement, View,
    STILL_FORMAT,
};

const PRESETS: [(&str, u32); 4] = [
    ("oregon-white-oak", 40),
    ("japanese-maple", 20),
    ("silver-birch", 40),
    ("norway-spruce", 40),
];

fn main() {
    let root = std::env::args().nth(1).expect("gallery root");
    let gpu = pollster::block_on(Gpu::request(None)).unwrap();
    let scene = SceneRow {
        sun_azimuth: 40.,
        sun_elevation: 30.,
        sun_red: 3.,
        sun_green: 2.88,
        sun_blue: 2.7,
        sky_glow: 0.,
        haze_distance: 0.,
        ..Default::default()
    };
    studio(Path::new(&root), gpu.clone(), scene);
    grove(Path::new(&root), gpu, scene);
}

fn blade(element: Element) -> TreeMesh {
    let min = Vec3::new(-0.1, 1., -0.1);
    let max = Vec3::new(0.1, 1.2, 0.1);
    let mut instances = Instances::new(Reference::spanning(min, max));
    instances.push(&[
        1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 0., 1., 0., 1.,
    ]);
    TreeMesh {
        wood: None,
        curve: Default::default(),
        foliage: Foliage { element, instances },
        organ: None,
        thorns: None,
        bounds: Bounds { min, max },
        motion: Default::default(),
    }
}

fn studio(root: &Path, gpu: Gpu, scene: SceneRow) {
    let mut renderer = Renderer::new(gpu, STILL_FORMAT);
    renderer.set_view(View::Whole);
    renderer.set_figure(false);
    for (id, age) in PRESETS {
        let poses = std::fs::read_to_string(root.join("ue").join(id).join("cameras.txt")).unwrap();
        let mut family = Preset::from_id(id).unwrap().parameters();
        family.skeleton.seed = 42;
        family.age = f64::from(age);
        renderer.set_scene(scene);
        let tree = mesh::drawn(&family).unwrap();
        renderer.submit(&tree).unwrap();
        // Match the UE instance, including any leaves carried on the same shoot.
        let element = tree.foliage.element;
        renderer.set_family(&family);
        for line in poses.lines() {
            let (name, values) = line.split_once(' ').unwrap();
            let v: Vec<f64> = values
                .split_whitespace()
                .map(|x| x.parse().unwrap())
                .collect();
            let point = |i: usize| Vec3::new(-v[i + 1], v[i + 2], v[i]) * 0.01;
            let camera = Camera {
                position: point(0),
                target: point(3),
                field_of_view: 2.0
                    * ((v[6].to_radians() * 0.5).tan() * 9. / 16.)
                        .atan()
                        .to_degrees(),
                near: 0.001,
                far: 500.,
            };
            if name == "upper" {
                renderer.submit(&blade(element.clone())).unwrap();
                renderer.set_family(&family);
            }
            if matches!(name, "backlit" | "backlit-opaque" | "sky-only") {
                let mut tissue = family.drawn_material();
                println!(
                    "{id} linear tint {} {} {} strength {}",
                    tissue.transmission_red,
                    tissue.transmission_green,
                    tissue.transmission_blue,
                    tissue.transmission_strength
                );
                if name == "backlit-opaque" {
                    tissue.transmission_strength = 0.;
                }
                renderer.set_material(tissue);
                let key = if name == "sky-only" { 0. } else { 1. };
                renderer.set_scene(SceneRow {
                    sun_azimuth: 12.,
                    sun_elevation: 12.,
                    sun_red: key * scene.sun_red,
                    sun_green: key * scene.sun_green,
                    sun_blue: key * scene.sun_blue,
                    ..scene
                });
            }
            if name.starts_with("check-") {
                let mut marker = family.drawn_material();
                marker.leaf_front_red = 1.;
                marker.leaf_front_green = 0.;
                marker.leaf_front_blue = 0.;
                marker.leaf_back_red = 0.;
                marker.leaf_back_green = 0.;
                marker.leaf_back_blue = 1.;
                renderer.set_material(marker);
                renderer.set_scene(scene);
            }
            if matches!(name, "lower" | "check-lower") {
                if name == "lower" {
                    renderer.set_family(&family);
                }
                renderer.set_scene(SceneRow {
                    sun_azimuth: scene.sun_azimuth + 180.0,
                    ..scene
                });
            }
            if name == "dark" {
                renderer.set_scene(SceneRow {
                    sun_red: 0.,
                    sun_green: 0.,
                    sun_blue: 0.,
                    sky_zenith_red: 0.,
                    sky_zenith_green: 0.,
                    sky_zenith_blue: 0.,
                    sky_horizon_red: 0.,
                    sky_horizon_green: 0.,
                    sky_horizon_blue: 0.,
                    ..scene
                });
            }
            let still = render(&mut renderer, &camera, 1280, 720).unwrap();
            let dest = root.join("webgpu").join(id).join(format!("{name}.png"));
            write_png(&dest, &still).unwrap();
            println!("{}", dest.display());
        }
    }
}

fn grove(root: &Path, gpu: Gpu, scene: SceneRow) {
    let mut forest = ForestRenderer::new(gpu, STILL_FORMAT);
    forest.set_scene(scene);
    let mut trees = Vec::new();
    for i in 0..8 {
        let mut family = Preset::from_id(PRESETS[i % 4].0).unwrap().parameters();
        family.skeleton.seed = 42 + i as u32;
        family.age = 20.;
        let tree = Arc::new(mesh::drawn(&family).unwrap());
        let base = Vec3::new((i % 4) as f64 * 4. - 6., 0., -6. * (i / 4) as f64);
        forest
            .add_tree_streaming(&tree, &family, TreePlacement::new(base, 0.))
            .unwrap();
        trees.push(tree);
    }
    for distance in (10..=50).rev() {
        let camera = Camera {
            position: Vec3::new(0., 4., f64::from(distance)),
            target: Vec3::new(0., 4., 0.),
            field_of_view: 46.,
            near: 0.05,
            far: 200.,
        };
        for id in forest.wanted_heroes(&camera, (1280, 720)) {
            forest.submit_hero_mesh(id, trees[id].clone()).unwrap();
        }
        let still = forest.render(&camera, 1280, 720).unwrap();
        if [10, 25, 50].contains(&distance) {
            write_png(&root.join(format!("forest-{distance}.png")), &still).unwrap();
        }
        let mut n = 0;
        let mut sum = 0.;
        for p in still.rgba.chunks_exact(4) {
            let green = p[1] > p[0].saturating_add(10) && p[1] > p[2].saturating_add(10);
            let red = p[0] > p[1].saturating_add(30) && p[0] > p[2].saturating_add(30);
            if green || red {
                n += 1;
                sum +=
                    0.2126 * f64::from(p[0]) + 0.7152 * f64::from(p[1]) + 0.0722 * f64::from(p[2]);
            }
        }
        assert!(n > 0, "no foliage colours at {distance} m");
        println!(
            "forest {distance} {n} {:.3} {:?}",
            sum / f64::from(n),
            forest.last_stats()
        );
    }
}
