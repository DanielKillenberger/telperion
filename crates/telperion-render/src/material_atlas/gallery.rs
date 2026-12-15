//! Full-resolution 1024×1024 WebGPU Studio gallery & GPU frame-time capture for
//! `stress-field-bark-and-3d-leaf-curl` BEFORE vs AFTER visual QA & Clay parity.

use crate::{
    measure, render, write_png, Camera, Frame, Gpu, Level, Renderer, SceneRow, View, STILL_FORMAT,
};
use std::path::PathBuf;
use telperion_core::{
    math::Vec3,
    mesh::{self, TreeMesh},
    presets::Preset,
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
    best + to_center * (0.24 / len)
}

fn tree_metrics(mesh: &TreeMesh) -> (f64, f64, f64, f64) {
    let h = mesh.bounds.max.y.max(2.0);
    let r = (0.5 * (mesh.bounds.max.x - mesh.bounds.min.x))
        .max(0.5 * (mesh.bounds.max.z - mesh.bounds.min.z))
        .max(1.2);
    let cx = 0.5 * (mesh.bounds.min.x + mesh.bounds.max.x);
    let cz = 0.5 * (mesh.bounds.min.z + mesh.bounds.max.z);
    (h, r, cx, cz)
}

#[test]
#[ignore = "explicit 1024x1024 GPU gallery capture; set STRESS_GALLERY_DIR"]
fn capture_stress_field_gallery() {
    let out_dir = PathBuf::from(std::env::var_os("STRESS_GALLERY_DIR").unwrap_or_else(|| {
        "/tmp/telperion-gallery/stress-field-bark-and-3d-leaf-curl/after".into()
    }));
    std::fs::create_dir_all(&out_dir).unwrap();

    let gpu = pollster::block_on(Gpu::request(None)).expect("hardware WebGPU required");
    let mut renderer = Renderer::new(gpu, STILL_FORMAT);
    let scene = SceneRow {
        sun_azimuth: 40.0,
        sun_elevation: 30.0,
        ..SceneRow::default()
    };
    renderer.set_scene(scene);
    let edge = 1024u32;

    // 1. Oregon White Oak (Age 40, Seed 42): whole, bark close-up, leaf close-up, clay whole + timing.
    let (oak_family, oak_mesh) = build_species("oregon-white-oak", 40, 42);
    renderer.submit_at(&oak_mesh, Level::Chosen).unwrap();
    renderer.set_family(&oak_family);
    let (oh, or, ocx, ocz) = tree_metrics(&oak_mesh);

    let oak_whole_cam = Camera {
        position: Vec3::new(ocx + or * 2.45, oh * 0.46, ocz + or * 2.15),
        target: Vec3::new(ocx, oh * 0.45, ocz),
        field_of_view: 48.0,
        near: 0.05,
        far: 200.0,
    };
    let timing_frame = Frame::new(&renderer, "timing", (edge, edge));
    renderer.set_view(View::Whole);
    let f = render(&mut renderer, &oak_whole_cam, edge, edge).unwrap();
    write_png(&out_dir.join("webgpu_oak_whole.png"), &f).unwrap();
    let measure_stable = |r: &mut Renderer, cam: &Camera| {
        for _ in 0..3 {
            let rep = measure(r, cam, (edge, edge), timing_frame.target()).unwrap();
            if rep.p50_ms().is_some() {
                return rep;
            }
        }
        measure(r, cam, (edge, edge), timing_frame.target()).unwrap()
    };
    let oak_whole_timing = measure_stable(&mut renderer, &oak_whole_cam);

    let bark_y = (oh * 0.09).clamp(0.55, 1.0);
    let oak_bark_cam = Camera {
        position: Vec3::new(0.85, bark_y + 0.05, 0.85),
        target: Vec3::new(0.0, bark_y, 0.0),
        field_of_view: 34.0,
        near: 0.02,
        far: 50.0,
    };
    let f = render(&mut renderer, &oak_bark_cam, edge, edge).unwrap();
    write_png(&out_dir.join("webgpu_oak_bark.png"), &f).unwrap();
    let oak_bark_timing = measure_stable(&mut renderer, &oak_bark_cam);

    let oak_leaf_target = find_outer_leaf_cluster(&oak_mesh);
    let oak_leaf_cam = Camera {
        position: oak_leaf_target + Vec3::new(0.42, 0.08, 0.42),
        target: oak_leaf_target,
        field_of_view: 38.0,
        near: 0.01,
        far: 50.0,
    };
    let f = render(&mut renderer, &oak_leaf_cam, edge, edge).unwrap();
    write_png(&out_dir.join("webgpu_oak_leaf.png"), &f).unwrap();
    let oak_leaf_timing = measure_stable(&mut renderer, &oak_leaf_cam);

    // Clay mode parity check (must stay 100% byte-identical: 0 differing pixels).
    renderer.set_view(View::Clay);
    let f_clay = render(&mut renderer, &oak_whole_cam, edge, edge).unwrap();
    write_png(&out_dir.join("webgpu_oak_clay.png"), &f_clay).unwrap();
    renderer.set_view(View::Whole);

    // 2. Silver Birch (Age 35, Seed 42): bark close-up + whole.
    let (birch_family, birch_mesh) = build_species("silver-birch", 35, 42);
    renderer.submit_at(&birch_mesh, Level::Chosen).unwrap();
    renderer.set_family(&birch_family);
    let (bh, br, bcx, bcz) = tree_metrics(&birch_mesh);
    let birch_whole_cam = Camera {
        position: Vec3::new(bcx + br * 2.4, bh * 0.47, bcz + br * 2.1),
        target: Vec3::new(bcx, bh * 0.46, bcz),
        field_of_view: 48.0,
        near: 0.05,
        far: 200.0,
    };
    let f = render(&mut renderer, &birch_whole_cam, edge, edge).unwrap();
    write_png(&out_dir.join("webgpu_birch_whole.png"), &f).unwrap();

    let b_bark_y = (bh * 0.24).clamp(1.2, 2.6);
    let birch_bark_cam = Camera {
        position: Vec3::new(0.68, b_bark_y + 0.04, 0.68),
        target: Vec3::new(0.0, b_bark_y, 0.0),
        field_of_view: 34.0,
        near: 0.02,
        far: 50.0,
    };
    let f = render(&mut renderer, &birch_bark_cam, edge, edge).unwrap();
    write_png(&out_dir.join("webgpu_birch_bark.png"), &f).unwrap();

    // 3. Japanese Maple (Age 20, Seed 42): leaf close-up, whole, bark close-up.
    let (maple_family, maple_mesh) = build_species("japanese-maple", 20, 42);
    renderer.submit_at(&maple_mesh, Level::Chosen).unwrap();
    renderer.set_family(&maple_family);
    let (mh, mr, mcx, mcz) = tree_metrics(&maple_mesh);
    let maple_whole_cam = Camera {
        position: Vec3::new(mcx + mr * 2.35, mh * 0.48, mcz + mr * 2.05),
        target: Vec3::new(mcx, mh * 0.46, mcz),
        field_of_view: 48.0,
        near: 0.05,
        far: 200.0,
    };
    let f = render(&mut renderer, &maple_whole_cam, edge, edge).unwrap();
    write_png(&out_dir.join("webgpu_maple_whole.png"), &f).unwrap();

    let maple_leaf_target = find_outer_leaf_cluster(&maple_mesh);
    let maple_leaf_cam = Camera {
        position: maple_leaf_target + Vec3::new(0.32, 0.05, 0.32),
        target: maple_leaf_target,
        field_of_view: 36.0,
        near: 0.01,
        far: 50.0,
    };
    let f = render(&mut renderer, &maple_leaf_cam, edge, edge).unwrap();
    write_png(&out_dir.join("webgpu_maple_leaf.png"), &f).unwrap();

    let mbark_y = (mh * 0.14).clamp(0.40, 0.75);
    let maple_bark_cam = Camera {
        position: Vec3::new(0.55, mbark_y + 0.04, 0.55),
        target: Vec3::new(0.0, mbark_y, 0.0),
        field_of_view: 34.0,
        near: 0.02,
        far: 50.0,
    };
    let f = render(&mut renderer, &maple_bark_cam, edge, edge).unwrap();
    write_png(&out_dir.join("webgpu_maple_bark.png"), &f).unwrap();

    // 4. Yoshino Cherry (Age 25, Seed 42): bark close-up.
    let (cherry_family, cherry_mesh) = build_species("yoshino-cherry", 25, 42);
    renderer.submit_at(&cherry_mesh, Level::Chosen).unwrap();
    renderer.set_family(&cherry_family);
    let (ch, _, _, _) = tree_metrics(&cherry_mesh);
    let c_bark_y = (ch * 0.16).clamp(0.65, 1.4);
    let cherry_bark_cam = Camera {
        position: Vec3::new(0.72, c_bark_y + 0.04, 0.72),
        target: Vec3::new(0.0, c_bark_y, 0.0),
        field_of_view: 34.0,
        near: 0.02,
        far: 50.0,
    };
    let f = render(&mut renderer, &cherry_bark_cam, edge, edge).unwrap();
    write_png(&out_dir.join("webgpu_cherry_bark.png"), &f).unwrap();

    // 5. Norway Spruce (Age 40, Seed 42): bark/crown close-up.
    let (spruce_family, spruce_mesh) = build_species("norway-spruce", 40, 42);
    renderer.submit_at(&spruce_mesh, Level::Chosen).unwrap();
    renderer.set_family(&spruce_family);
    let (sh, _, _, _) = tree_metrics(&spruce_mesh);
    let s_bark_y = (sh * 0.14).clamp(0.9, 2.0);
    let spruce_cam = Camera {
        position: Vec3::new(1.15, s_bark_y + 0.15, 1.15),
        target: Vec3::new(0.0, s_bark_y + 0.25, 0.0),
        field_of_view: 40.0,
        near: 0.02,
        far: 80.0,
    };
    let f = render(&mut renderer, &spruce_cam, edge, edge).unwrap();
    write_png(&out_dir.join("webgpu_spruce_bark_crown.png"), &f).unwrap();

    let metrics_json = format!(
        "{{\n  \"oak_whole_median_ms\": {:.4},\n  \"oak_whole_p95_ms\": {:.4},\n  \"oak_bark_median_ms\": {:.4},\n  \"oak_bark_p95_ms\": {:.4},\n  \"oak_leaf_median_ms\": {:.4},\n  \"oak_leaf_p95_ms\": {:.4}\n}}\n",
        oak_whole_timing.p50_ms().unwrap_or(-1.0),
        oak_whole_timing.p95_ms().unwrap_or(-1.0),
        oak_bark_timing.p50_ms().unwrap_or(-1.0),
        oak_bark_timing.p95_ms().unwrap_or(-1.0),
        oak_leaf_timing.p50_ms().unwrap_or(-1.0),
        oak_leaf_timing.p95_ms().unwrap_or(-1.0),
    );
    std::fs::write(out_dir.join("webgpu_metrics.json"), &metrics_json).unwrap();
    eprintln!("WebGPU 1024x1024 gallery metrics:\n{metrics_json}");
}
