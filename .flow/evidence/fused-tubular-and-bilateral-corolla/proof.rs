// Run as a temporary telperion-render example, with and without --cfg corolla.
use std::{
    hash::{DefaultHasher, Hasher},
    path::Path,
    sync::Arc,
};
use telperion_core::{
    foliage::withered,
    math::Vec3,
    mesh,
    presets::{Family, Preset, CATALOGUE},
};
use telperion_render::{
    hero_pose, measure, render, write_png, Camera, ForestRenderer, Frame, Gpu, Renderer, SceneRow,
    Session, TreePlacement, View, GROUND_REACH, STILL_FORMAT,
};
const SIZE: (u32, u32) = (1024, 1024);

#[cfg(corolla)]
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
    let color = match name {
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
    if name == "fusion" {
        p.corolla_fusion = value;
    }
    if name == "symmetry" {
        p.bilateral_symmetry = value;
    }
    let m = &mut f.material;
    [m.bloom_front_red, m.bloom_front_green, m.bloom_front_blue] = color;
    [m.bloom_back_red, m.bloom_back_green, m.bloom_back_blue] = color.map(|v| v * 0.84);
    [m.bloom_eye_red, m.bloom_eye_green, m.bloom_eye_blue] = [0.98, 0.73, 0.31];
}

fn main() {
    let args = std::env::args().collect::<Vec<_>>();
    let root = Path::new(&args[1]);
    let mode = &args[2];
    let gpu = pollster::block_on(Gpu::request(None)).unwrap();
    assert!(gpu.adapter.name.contains("3080"));
    println!("{}", gpu.adapter.name);
    let mut jobs = Vec::new();
    if mode == "capture" {
        for seed in [42, 7] {
            for name in ["rosemary", "trumpet", "redbud"] {
                jobs.push((name, seed, 0.));
            }
        }
        for name in ["fusion", "symmetry"] {
            for x in [0., 0.05, 0.25, 0.5, 0.75, 0.90, 0.95, 0.99, 1.] {
                if name == "symmetry" && x > 0.75 && x < 1. {
                    continue;
                }
                jobs.push((name, 42, x));
            }
        }
    } else {
        for &(_, id, _, _) in CATALOGUE {
            jobs.push((id, 42, 0.));
        }
    }
    for (name, seed, x) in jobs {
        if args.len() > 3 && !args[3..].iter().any(|a| a == name) {
            continue;
        }
        let mut f = Preset::from_id(name)
            .unwrap_or(Preset::YoshinoCherry)
            .parameters();
        f.skeleton.seed = seed;
        #[cfg(corolla)]
        if mode == "capture" {
            study(&mut f, name, x);
        }
        let label = format!("{name}-{seed}-{x:.2}");
        if mode == "digest" {
            let t = mesh::build(&f).unwrap();
            let mut h = DefaultHasher::new();
            for c in &t.wood.as_ref().unwrap().chunks {
                h.write(bytemuck::cast_slice(&c.positions));
                h.write(bytemuck::cast_slice(&c.indices));
                h.write(bytemuck::cast_slice(&c.normals));
                h.write(bytemuck::cast_slice(&c.coords));
                h.write(&c.sky_visibility);
            }
            for o in std::iter::once(&t.foliage).chain(t.organ.iter()) {
                h.write(format!("{:?}{:?}", o.element, o.instances.reference).as_bytes());
                h.write(bytemuck::cast_slice(&o.instances.leaves));
                h.write(&o.instances.sky_visibility);
            }
            println!("mesh {label} {:016x}", h.finish());
        }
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
        let mut camera = hero_pose(r.bounds().unwrap(), 1., GROUND_REACH);
        let save = |shot: &str, still: &telperion_render::Still| {
            assert!(still.has_subject());
            write_png(&root.join(format!("{label}-{shot}.png")), still).unwrap();
            println!("{label} {shot} {:?}", still.stats);
        };
        if mode == "capture" {
            let o = t.organ.as_ref().unwrap();
            let s = &o.instances;
            let sight = Vec3::new(0.4, 0.24, 1.).normalized();
            let axis = |i| {
                let m = s.matrix(i);
                Vec3::new(m[4] as f64, m[5] as f64, m[6] as f64)
            };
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
            camera = cam(dir + right * 0.48, 4.2);
            for (shot, c) in [
                ("oblique", camera.clone()),
                ("front", cam(dir, 4.2)),
                ("side", cam(right + dir * 0.35, 4.2)),
                ("crown", cam(sight, 30.)),
            ] {
                save(shot, &render(&mut r, &c, 1024, 1024).unwrap());
            }
            if matches!(name, "fusion" | "symmetry") {
                continue;
            }
        } else if mode == "time" {
            let frame = Frame::new(&r, "timing", SIZE);
            for _ in 0..3 {
                let ms = loop {
                    let report = measure(&mut r, &camera, SIZE, frame.target()).unwrap();
                    if let Some(ms) = report.p50_ms() {
                        break ms;
                    }
                    println!("invalid hero {name} {:?}", report.verdict());
                    assert!(matches!(
                        report.verdict(),
                        telperion_render::Verdict::Contended(_)
                    ));
                };
                println!("hero {name} {ms}");
            }
        } else {
            save("hero", &render(&mut r, &camera, 1024, 1024).unwrap());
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
        if mode == "time" {
            let frame = forest.frame("timing", SIZE);
            let session = Session::new(forest.gpu()).unwrap();
            let mut valid = 0;
            while valid < 3 {
                let mut times = Vec::new();
                for i in 0..136 {
                    forest.draw_timed(&camera, SIZE, frame.target(), session.timed());
                    session.resolve(forest.gpu());
                    let ms = session.read_ms(forest.gpu()).unwrap()[0];
                    if i >= 16 {
                        times.push(ms);
                    }
                }
                if let telperion_render::Verdict::Contended(reason) =
                    telperion_render::judge(&times)
                {
                    println!("invalid forest {name} {reason}");
                    continue;
                }
                assert!(telperion_render::judge(&times).is_valid());
                valid += 1;
                times.sort_by(f64::total_cmp);
                println!("forest {name} {}", times[60]);
            }
        } else {
            save("forest", &forest.render(&camera, 1024, 1024).unwrap());
            println!("{:?}", forest.last_stats());
        }
    }
}
