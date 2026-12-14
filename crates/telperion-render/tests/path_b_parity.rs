//! WebGPU Studio parity still capture for `core-unified-path-b-materials`.
//! Captures Oregon White Oak (age 40, seed 42: whole, bark close-up, leaf close-up)
//! and Japanese Maple (age 20, seed 42: whole, palmate leaf close-up) for exact
//! before/after regression checks and side-by-side UE 5.9 parity comparison.

use std::path::PathBuf;
use telperion_core::{
    math::Vec3,
    mesh::{self, TreeMesh},
    presets::Preset,
};
use telperion_render::{
    render, write_png, Camera, Gpu, Level, Renderer, SceneRow, View, STILL_FORMAT,
};

fn build_species(preset_id: &str, age: u32, seed: u32) -> (telperion_core::Family, TreeMesh) {
    let mut family = Preset::from_id(preset_id).unwrap().parameters();
    family.skeleton.seed = seed;
    family.age = f64::from(age);
    let mesh = mesh::build(&family).unwrap();
    (family, mesh)
}

fn find_outer_leaf_cluster(mesh: &TreeMesh) -> Vec3 {
    let n = mesh.foliage.instances.len();
    let centre = Vec3::new(
        0.5 * (mesh.bounds.min.x + mesh.bounds.max.x),
        0.5 * (mesh.bounds.min.y + mesh.bounds.max.y),
        0.5 * (mesh.bounds.min.z + mesh.bounds.max.z),
    );
    let mut best = Vec3::new(centre.x + 1.5, centre.y, centre.z + 1.0);
    let mut best_score = f64::NEG_INFINITY;
    let step = (n / 1500).max(1);
    for i in (0..n).step_by(step) {
        let p = mesh.foliage.instances.position(i);
        let score = (p.x - centre.x) * 0.7 + (p.z - centre.z) * 0.7 - (p.y - centre.y).abs() * 1.1;
        if score > best_score {
            best_score = score;
            best = p;
        }
    }
    let to_center = Vec3::new(centre.x - best.x, 0.0, centre.z - best.z);
    let len = to_center.length().max(1e-4);
    best + to_center * (0.28 / len)
}

#[test]
#[ignore = "explicit GPU gallery capture; set PATH_B_GALLERY_DIR"]
fn capture_webgpu_studio_parity_stills() {
    let out_dir =
        PathBuf::from(std::env::var_os("PATH_B_GALLERY_DIR").unwrap_or_else(|| {
            "/tmp/telperion-gallery/core-unified-path-b-materials/webgpu".into()
        }));
    std::fs::create_dir_all(&out_dir).unwrap();

    let gpu = pollster::block_on(Gpu::request(None)).expect("hardware WebGPU required");
    let mut renderer = Renderer::new(gpu, STILL_FORMAT);
    renderer.set_view(View::Whole);
    let scene = SceneRow {
        sun_azimuth: 40.0,
        sun_elevation: 30.0,
        ..SceneRow::default()
    };
    renderer.set_scene(scene);

    // 1. Oregon White Oak (Age 40, Seed 42): whole, bark macro close-up, canopy leaf close-up.
    let (oak_family, oak_mesh) = build_species("oregon-white-oak", 40, 42);
    renderer.submit_at(&oak_mesh, Level::Chosen).unwrap();
    renderer.set_family(&oak_family);

    let h = oak_mesh.bounds.max.y.max(3.0);
    let r = (0.5 * (oak_mesh.bounds.max.x - oak_mesh.bounds.min.x))
        .max(0.5 * (oak_mesh.bounds.max.z - oak_mesh.bounds.min.z))
        .max(1.5);
    let cx = 0.5 * (oak_mesh.bounds.min.x + oak_mesh.bounds.max.x);
    let cz = 0.5 * (oak_mesh.bounds.min.z + oak_mesh.bounds.max.z);

    let oak_whole_cam = Camera {
        position: Vec3::new(cx + r * 2.5, h * 0.45, cz + r * 2.2),
        target: Vec3::new(cx, h * 0.45, cz),
        field_of_view: 48.0,
        near: 0.05,
        far: 200.0,
    };
    let f = render(&mut renderer, &oak_whole_cam, 1280, 720).unwrap();
    write_png(&out_dir.join("webgpu_oak_whole.png"), &f).unwrap();

    let bark_y = (h * 0.09).clamp(0.55, 1.0);
    let oak_bark_cam = Camera {
        position: Vec3::new(0.95, bark_y + 0.06, 0.95),
        target: Vec3::new(0.0, bark_y, 0.0),
        field_of_view: 36.0,
        near: 0.02,
        far: 50.0,
    };
    let f = render(&mut renderer, &oak_bark_cam, 1280, 720).unwrap();
    write_png(&out_dir.join("webgpu_oak_bark.png"), &f).unwrap();

    let oak_leaf_target = find_outer_leaf_cluster(&oak_mesh);
    let oak_leaf_cam = Camera {
        position: oak_leaf_target + Vec3::new(0.55, 0.10, 0.55),
        target: oak_leaf_target,
        field_of_view: 40.0,
        near: 0.01,
        far: 50.0,
    };
    let f = render(&mut renderer, &oak_leaf_cam, 1280, 720).unwrap();
    write_png(&out_dir.join("webgpu_oak_leaf.png"), &f).unwrap();

    // 2. Japanese Maple (Age 20, Seed 42): whole, smooth bark macro close-up, and 1024^2 SDF palmate leaf close-up.
    let (maple_family, maple_mesh) = build_species("japanese-maple", 20, 42);
    renderer.submit_at(&maple_mesh, Level::Chosen).unwrap();
    renderer.set_family(&maple_family);

    let mh = maple_mesh.bounds.max.y.max(2.0);
    let mr = (0.5 * (maple_mesh.bounds.max.x - maple_mesh.bounds.min.x))
        .max(0.5 * (maple_mesh.bounds.max.z - maple_mesh.bounds.min.z))
        .max(1.2);
    let mcx = 0.5 * (maple_mesh.bounds.min.x + maple_mesh.bounds.max.x);
    let mcz = 0.5 * (maple_mesh.bounds.min.z + maple_mesh.bounds.max.z);

    let maple_whole_cam = Camera {
        position: Vec3::new(mcx + mr * 2.4, mh * 0.48, mcz + mr * 2.1),
        target: Vec3::new(mcx, mh * 0.46, mcz),
        field_of_view: 48.0,
        near: 0.05,
        far: 200.0,
    };
    let f = render(&mut renderer, &maple_whole_cam, 1280, 720).unwrap();
    write_png(&out_dir.join("webgpu_maple_whole.png"), &f).unwrap();

    let maple_leaf_target = find_outer_leaf_cluster(&maple_mesh);
    let maple_leaf_cam = Camera {
        position: maple_leaf_target + Vec3::new(0.38, 0.06, 0.38),
        target: maple_leaf_target,
        field_of_view: 38.0,
        near: 0.01,
        far: 50.0,
    };
    let f = render(&mut renderer, &maple_leaf_cam, 1280, 720).unwrap();
    write_png(&out_dir.join("webgpu_maple_leaf.png"), &f).unwrap();

    let mbark_y = (mh * 0.14).clamp(0.40, 0.75);
    let maple_bark_cam = Camera {
        position: Vec3::new(0.60, mbark_y + 0.04, 0.60),
        target: Vec3::new(0.0, mbark_y, 0.0),
        field_of_view: 36.0,
        near: 0.02,
        far: 50.0,
    };
    let f = render(&mut renderer, &maple_bark_cam, 1280, 720).unwrap();
    write_png(&out_dir.join("webgpu_maple_bark.png"), &f).unwrap();
}
