//! RTX 3080 WebGPU Studio visual proof stills for `opposite-attachment`.
//! Renders 1024x1024 baseline (`0.0`) vs opposite-decussate (`1.0`) stills
//! (`whole`, `bare`, `closeup_bare`, `closeup_whole`) for two in-memory
//! synthetic specimens (zero edits to shipped `.values` presets):
//! 1. Synthetic European Ash / Olive (age 36, seed 42)
//! 2. Synthetic Sugar Maple / Dogwood (age 18, seed 7)

use std::path::PathBuf;
use telperion_core::{
    math::Vec3,
    mesh::{self, TreeMesh},
    presets::{Family, Preset},
};
use telperion_render::{
    render, write_png, Camera, Gpu, Level, Renderer, SceneRow, View, STILL_FORMAT,
};

fn synthetic_ash_olive(seed: u32, age: f64, opposite: f64) -> Family {
    let mut f = Preset::Ordinary.parameters();
    f.skeleton.seed = seed;
    f.age = age;
    f.traits.form.height_scale = 28.0;
    f.traits.form.shoot_max_m = 0.95;
    f.traits.form.apical_control = 0.48;
    f.traits.form.branch_readiness = 3.2;
    f.traits.form.insertion_rad = 0.90;
    f.traits.form.lateral_planarity = 0.0;
    f.traits.form.twig_plagiotropy = 0.0;
    f.traits.form.whorl_strength = 0.0;
    f.traits.form.sympodial_abort = 0.08;
    f.traits.form.wander_rad_per_m = 0.14;
    f.traits.form.twig_reach_m = 0.65;
    f.traits.form.twig_fork_prob = 0.88;
    f.traits.form.crown_clear_frac = 0.24;
    f.traits.form.crown_clear_strength = 4.0;
    f.traits.form.opposite_branching = opposite;
    f.element.length = 0.095;
    f.element.width = 0.045;
    f.canopy.opposite_leaves = opposite;
    f
}

fn synthetic_maple_dogwood(seed: u32, age: f64, opposite: f64) -> Family {
    let mut f = Preset::JapaneseMaple.parameters();
    f.skeleton.seed = seed;
    f.age = age;
    f.traits.form.shoot_max_m = 0.82;
    f.traits.form.apical_control = 0.46;
    f.traits.form.branch_readiness = 3.0;
    f.traits.form.insertion_rad = 0.92;
    f.traits.form.lateral_planarity = 0.0;
    f.traits.form.twig_plagiotropy = 0.0;
    f.traits.form.whorl_strength = 0.0;
    f.traits.form.wander_rad_per_m = 0.12;
    f.traits.form.twig_reach_m = 0.58;
    f.traits.form.twig_fork_prob = 0.90;
    f.traits.form.opposite_branching = opposite;
    f.element.length = 0.135;
    f.element.width = 0.115;
    f.canopy.opposite_leaves = opposite;
    f
}

fn hero_camera(mesh: &TreeMesh) -> Camera {
    let min = mesh.bounds.min;
    let max = mesh.bounds.max;
    let h = (max.y - min.y).max(2.0);
    let r = (0.5 * (max.x - min.x)).max(0.5 * (max.z - min.z)).max(1.2);
    let cx = 0.5 * (min.x + max.x);
    let cz = 0.5 * (min.z + max.z);
    let dist = (h * 1.32).max(r * 2.85);
    Camera {
        position: Vec3::new(cx + dist * 0.72, min.y + h * 0.48, cz + dist * 0.72),
        target: Vec3::new(cx, min.y + h * 0.48, cz),
        field_of_view: 44.0,
        near: 0.05,
        far: 200.0,
    }
}

/// Find a prominent outer sunward twig/branch fork node for bare close-up inspection.
fn find_outer_fork_target(mesh: &TreeMesh) -> (Vec3, Vec3) {
    let min = mesh.bounds.min;
    let max = mesh.bounds.max;
    let centre = Vec3::new(
        0.5 * (min.x + max.x),
        min.y + 0.62 * (max.y - min.y),
        0.5 * (min.z + max.z),
    );
    let mut best = Vec3::new(centre.x + 1.0, centre.y, centre.z + 1.0);
    let mut best_score = f64::NEG_INFINITY;
    for run in &mesh.curve.runs {
        if run.trunk || run.count < 2 {
            continue;
        }
        let p = mesh.curve.points[run.first as usize].centre;
        if p.y < min.y + 0.42 * (max.y - min.y) {
            continue;
        }
        let radial = Vec3::new(p.x - centre.x, 0.0, p.z - centre.z);
        let r_dist = radial.length();
        let sunward = (p.x - centre.x) * 0.72 + (p.z - centre.z) * 0.70;
        let elev = (p.y - centre.y).abs();
        let score = sunward + 0.35 * r_dist - 0.6 * elev;
        if score > best_score {
            best_score = score;
            best = p;
        }
    }
    let out_dir = Vec3::new(best.x - centre.x, 0.15, best.z - centre.z).normalized();
    (best, out_dir)
}

/// Find an exposed outer-upper sunlit leafy twig tip framed tangentially against
/// clean sky so opposite-decussate leaf pairs and paired forks read unmistakably.
fn find_sky_spray_camera(mesh: &TreeMesh, dist: f64) -> Camera {
    let min = mesh.bounds.min;
    let max = mesh.bounds.max;
    let h = (max.y - min.y).max(1.0);
    let centre = Vec3::new(
        0.5 * (min.x + max.x),
        min.y + 0.66 * h,
        0.5 * (min.z + max.z),
    );
    let n = mesh.foliage.instances.len();
    let mut best = Vec3::new(centre.x + 1.0, centre.y, centre.z + 1.0);
    let mut best_score = f64::NEG_INFINITY;
    let step = (n / 3000).max(1);
    for i in (0..n).step_by(step) {
        let p = mesh.foliage.instances.position(i);
        // Pick the farthest protruding upper-outer spray on the sunlit (+X, +Z) side.
        if p.y < min.y + 0.52 * h || p.y > max.y - 0.08 * h {
            continue;
        }
        let rx = p.x - centre.x;
        let rz = p.z - centre.z;
        let r = (rx * rx + rz * rz).sqrt();
        let sunward = rx * 0.72 + rz * 0.70;
        let score = r * 1.4 + sunward * 0.65 + (p.y - centre.y) * 0.45;
        if score > best_score {
            best_score = score;
            best = p;
        }
    }
    // Look tangentially across the protruding spray slightly upward into open sky
    // so background crown clutter stays off to one side instead of behind the leaves.
    let radial = Vec3::new(best.x - centre.x, 0.0, best.z - centre.z).normalized();
    let tangent = Vec3::new(-radial.z, 0.0, radial.x).normalized();
    let target = best - radial * 0.14;
    let cam_dir = (tangent * 0.85 + radial * 0.52 + Vec3::new(0.0, -0.22, 0.0)).normalized();
    Camera {
        position: target + cam_dir * dist,
        target,
        field_of_view: 32.0,
        near: 0.01,
        far: 60.0,
    }
}

fn capture_pair(
    renderer: &mut Renderer,
    out_dir: &PathBuf,
    slug: &str,
    fam0: &Family,
    fam1: &Family,
    closeup_bare_dist: f64,
    closeup_whole_dist: f64,
) {
    let mesh0 = mesh::drawn(fam0).expect("build baseline mesh");
    let mesh1 = mesh::drawn(fam1).expect("build opposite mesh");
    eprintln!(
        "[{slug}] baseline: runs={}, leaves={}, h={:.2}m | opposite: runs={}, leaves={}, h={:.2}m",
        mesh0.curve.runs.len(),
        mesh0.foliage.instances.len(),
        mesh0.bounds.max.y,
        mesh1.curve.runs.len(),
        mesh1.foliage.instances.len(),
        mesh1.bounds.max.y,
    );

    // Use a matched hero camera spanning the larger of the two specimens.
    let whole_cam = if mesh1.bounds.max.y >= mesh0.bounds.max.y {
        hero_camera(&mesh1)
    } else {
        hero_camera(&mesh0)
    };

    for (tag, fam, m) in [("0", fam0, &mesh0), ("1", fam1, &mesh1)] {
        renderer.submit_at(m, Level::Chosen).unwrap();
        renderer.set_family(fam);

        // 1. Whole view (1024x1024)
        renderer.set_view(View::Whole);
        let img = render(renderer, &whole_cam, 1024, 1024).unwrap();
        write_png(&out_dir.join(format!("{slug}_whole_{tag}.png")), &img).unwrap();

        // 2. Bare skeleton view (1024x1024)
        renderer.set_view(View::Bare);
        let img = render(renderer, &whole_cam, 1024, 1024).unwrap();
        write_png(&out_dir.join(format!("{slug}_bare_{tag}.png")), &img).unwrap();

        // 3. Close-up bare branching view (1024x1024)
        let (fork_target, fork_out) = find_outer_fork_target(m);
        let bare_close_cam = Camera {
            position: fork_target + fork_out * closeup_bare_dist + Vec3::new(0.0, 0.08, 0.0),
            target: fork_target,
            field_of_view: 34.0,
            near: 0.01,
            far: 60.0,
        };
        renderer.set_view(View::Bare);
        let img = render(renderer, &bare_close_cam, 1024, 1024).unwrap();
        write_png(
            &out_dir.join(format!("{slug}_closeup_bare_{tag}.png")),
            &img,
        )
        .unwrap();

        // 4. Close-up whole leaf spray view (1024x1024, framed tangentially against sky)
        let whole_close_cam = find_sky_spray_camera(m, closeup_whole_dist);
        renderer.set_view(View::Whole);
        let img = render(renderer, &whole_close_cam, 1024, 1024).unwrap();
        write_png(
            &out_dir.join(format!("{slug}_closeup_whole_{tag}.png")),
            &img,
        )
        .unwrap();
    }
}

#[test]
#[ignore = "RTX 3080 GPU visual proof capture for opposite-attachment"]
fn capture_opposite_attachment_gallery() {
    let out_dir = PathBuf::from(
        std::env::var_os("OPPOSITE_GALLERY_DIR")
            .unwrap_or_else(|| "/tmp/telperion-gallery/opposite-attachment".into()),
    );
    std::fs::create_dir_all(&out_dir).unwrap();

    let gpu = pollster::block_on(Gpu::request(None)).expect("hardware WebGPU required");
    let mut renderer = Renderer::new(gpu, STILL_FORMAT);
    renderer.set_scene(SceneRow {
        sun_azimuth: 42.0,
        sun_elevation: 32.0,
        ..SceneRow::default()
    });

    // 1. Synthetic European Ash / Olive (age 36, seed 42)
    let ash0 = synthetic_ash_olive(42, 36.0, 0.0);
    let ash1 = synthetic_ash_olive(42, 36.0, 1.0);
    capture_pair(&mut renderer, &out_dir, "ash", &ash0, &ash1, 1.05, 0.72);

    // 2. Synthetic Sugar Maple / Dogwood (age 18, seed 7)
    let maple0 = synthetic_maple_dogwood(7, 18.0, 0.0);
    let maple1 = synthetic_maple_dogwood(7, 18.0, 1.0);
    capture_pair(
        &mut renderer,
        &out_dir,
        "maple",
        &maple0,
        &maple1,
        0.80,
        0.58,
    );
}
