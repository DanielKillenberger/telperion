use std::{
    hash::{DefaultHasher, Hasher},
    path::Path,
    sync::Arc,
};
use telperion_core::{foliage::withered, math::Vec3, mesh, presets::Preset};
use telperion_render::{
    hero_pose, measure, render, write_png, Camera, ForestRenderer, Frame, Gpu, Renderer, SceneRow,
    TreePlacement, View, GROUND_REACH, STILL_FORMAT,
};

fn main() {
    let args = std::env::args().collect::<Vec<_>>();
    let root = Path::new(&args[1]);
    let gpu = pollster::block_on(Gpu::request(None)).unwrap();
    println!("{}", gpu.adapter.name);
    assert!(gpu.adapter.name.contains("3080"));
    for name in &args[2..] {
        let mut f = Preset::from_id(name)
            .unwrap_or(Preset::YoshinoCherry)
            .parameters();
        f.skeleton.seed = 42;
        if name == "dormant" {
            f.supernatural.flowering.age14 = None;
        }
        let tint = match name.as_str() {
            "jacaranda" => Some([0.34, 0.12, 0.79]),
            "magnolia" => Some([0.98, 0.80, 0.74]),
            "poinciana" => Some([0.95, 0.115, 0.032]),
            _ => None,
        };
        if let Some([r, g, b]) = tint {
            let m = &mut f.material;
            m.bloom_front_red = r;
            m.bloom_front_green = g;
            m.bloom_front_blue = b;
            m.bloom_back_red = r;
            m.bloom_back_green = g;
            m.bloom_back_blue = b;
            m.bloom_eye_red = 0.88;
            m.bloom_eye_green = 0.44;
            m.bloom_eye_blue = 0.10;
            f.bloom.petal_notch = 0.;
        }
        if std::env::var_os("MESH").is_some() {
            let t = mesh::build(&f).unwrap();
            let mut h = DefaultHasher::new();
            for c in &t.wood.as_ref().unwrap().chunks {
                h.write(bytemuck::cast_slice(&c.positions));
                h.write(bytemuck::cast_slice(&c.indices));
                h.write(bytemuck::cast_slice(&c.normals));
                h.write(bytemuck::cast_slice(&c.coords));
                h.write(&c.sky_visibility);
            }
            print!("{name} {:016x}", h.finish());
            for o in std::iter::once(&t.foliage).chain(t.organ.iter()) {
                let mut h = DefaultHasher::new();
                h.write(format!("{:?}{:?}", o.element, o.instances.reference).as_bytes());
                h.write(bytemuck::cast_slice(&o.instances.leaves));
                h.write(&o.instances.sky_visibility);
                print!(" {:016x}", h.finish());
            }
            println!();
            continue;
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
        let whole = hero_pose(r.bounds().unwrap(), 1., GROUND_REACH);
        let save =
            |shot: &str, still: &_| write_png(&root.join(format!("{name}-{shot}.png")), still).unwrap();
        println!(
            "{name} organs {}",
            t.organ.as_ref().map_or(0, |o| o.instances.len())
        );
        if std::env::var_os("TIME").is_some() {
            let frame = Frame::new(&r, "timing", (1024, 1024));
            for _ in 0..3 {
                let report = measure(&mut r, &whole, (1024, 1024), frame.target()).unwrap();
                println!("time {name} {}", report.p50_ms().unwrap());
            }
            continue;
        }
        save("whole", &render(&mut r, &whole, 1024, 1024).unwrap());
        let Some(o) = &t.organ else {
            continue;
        };
        let s = &o.instances;
        let dir = Vec3::new(0.35, -0.3, 1.).normalized();
        let axis = |i| {
            let m = s.matrix(i);
            Vec3::new(m[4] as f64, m[5] as f64, m[6] as f64)
        };
        let score = |i| s.position(i).dot(dir) + 0.2 * axis(i).dot(dir);
        let i = (0..s.len())
            .filter(|&i| !withered(s.leaves[i]) && axis(i).normalized().dot(dir) > 0.72)
            .max_by(|&a, &b| score(a).total_cmp(&score(b)))
            .unwrap();
        let target = s.position(i);
        let span = f
            .supernatural
            .bloom
            .petal_length
            .unwrap_or(f.bloom.petal_length)
            * axis(i).length();
        let cam = |scale| Camera {
            target,
            position: target + dir * (span * scale),
            near: 0.0005,
            far: 500.,
            field_of_view: 38.,
        };
        println!("{name} {i} {span} {target:?}");
        save("macro", &render(&mut r, &cam(5.), 1024, 1024).unwrap());
        save("crown", &render(&mut r, &cam(75.), 1024, 1024).unwrap());
        r.set_scene(SceneRow {
            sun_azimuth: 200.,
            sun_elevation: 22.,
            ..scene
        });
        save("backlit", &render(&mut r, &cam(5.), 1024, 1024).unwrap());
        r.set_view(View::Clay);
        save("clay", &render(&mut r, &cam(5.), 1024, 1024).unwrap());
        drop(r);
        let mut forest = ForestRenderer::new(gpu.clone(), STILL_FORMAT);
        forest.set_scene(scene);
        forest
            .add_tree_streaming(&t, &f, TreePlacement::new(Vec3::new(0., 0., 0.), 0.))
            .unwrap();
        let camera = cam(10.);
        for id in forest.wanted_heroes(&camera, (1024, 1024)) {
            forest.submit_hero_mesh(id, t.clone()).unwrap();
        }
        for _ in 0..4 {
            forest.render(&camera, 1024, 1024).unwrap();
        }
        save("forest", &forest.render(&camera, 1024, 1024).unwrap());
        println!("{:?}", forest.last_stats());
    }
}
