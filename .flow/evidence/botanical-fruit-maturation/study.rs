// Copy into telperion-render/examples/fruit_study.rs for the captures.
// Every shot is a real camera in the complete tree, including clay.
use std::{env, fs, path::Path};
use telperion_core::{math::Vec3, mesh, params, presets::Preset};
use telperion_render::{
    hero_pose, render, write_png, Camera, Gpu, Level, Renderer, View, GROUND_REACH, STILL_FORMAT,
};

fn main() {
    let args = env::args().collect::<Vec<_>>();
    let [_, preset, recipe, seed, prefix, views, size] = args.as_slice() else {
        panic!()
    };
    let base = Preset::from_id(preset).unwrap().parameters();
    let mut family = params::overlay(
        &base,
        &serde_json::from_str(&fs::read_to_string(recipe).unwrap()).unwrap(),
    )
    .unwrap();
    family.skeleton.seed = seed.parse().unwrap();
    let tree = mesh::drawn(&family).unwrap();
    let o = &tree.organ.as_ref().unwrap().instances;
    let p = &family.bloom;
    let r = p.petal_length * p.ovary_expansion;
    let mut sites = Vec::new();
    for (i, state) in o.development.iter().enumerate() {
        if state[1] == 0 {
            continue;
        }
        let m = o.matrix(i);
        let y = Vec3::new(m[4].into(), m[5].into(), m[6].into()) * (state[1] as f64 / 255.);
        let center = o.position(i) + y * (r * p.axial_expansion * 0.86);
        sites.push((center, y.length(), i));
    }
    println!(
        "{prefix} {} fruit, {} foliage, {} mm nominal",
        sites.len(),
        tree.foliage.instances.len(),
        r * 2000.
    );
    let gpu = pollster::block_on(Gpu::request(None)).unwrap();
    println!("{}", gpu.adapter.name);
    let mut renderer = Renderer::new(gpu, STILL_FORMAT);
    renderer.submit_at(&tree, Level::Chosen).unwrap();
    renderer.set_family(&family);
    renderer.set_figure(false);
    let whole = hero_pose(renderer.bounds().unwrap(), 1., GROUND_REACH);
    let size = size.parse().unwrap();
    for view in views.split(';') {
        let fields = view.split(',').collect::<Vec<_>>();
        let name = fields[0];
        renderer.set_organ_mask(name.starts_with("mask"));
        renderer.set_view(if name.starts_with("clay") || name.starts_with("mask") {
            View::Clay
        } else {
            View::Whole
        });
        let camera = if name == "whole" {
            whole.clone()
        } else {
            let num = |k: usize| fields[k].parse::<f64>().unwrap();
            let (s, c) = num(1).to_radians().sin_cos();
            let back = Vec3::new(s, num(2), c).normalized();
            let span = num(3);
            let score = |(at, scale, _): &(Vec3, f64, usize)| {
                if p.old_wood_flowering > 0. {
                    let direction = Vec3::new(at.x, 0., at.z);
                    direction.normalized().dot(back)
                        - direction.length() * 0.8
                        - (at.y - num(4)).abs() * 0.45
                        + scale * 0.08
                } else {
                    at.dot(back) + scale * 0.35
                }
            };
            let (target, scale, id) = if fields.len() > 5 {
                *sites.iter().find(|s| s.2 == num(5) as usize).unwrap()
            } else {
                *sites
                    .iter()
                    .max_by(|a, b| score(a).total_cmp(&score(b)))
                    .unwrap()
            };
            println!(
                "{name} id {id}, diameter {:.2} mm at {target:?}",
                scale * r * 2000.
            );
            Camera {
                position: target + back * (span / (2. * 12f64.to_radians().tan())),
                target,
                field_of_view: 24.,
                near: 0.002,
                far: 200.,
            }
        };
        let still = render(&mut renderer, &camera, size, size).unwrap();
        write_png(Path::new(&format!("{prefix}-{name}.png")), &still).unwrap();
    }
}
