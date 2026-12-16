//! RTX 3080 1024x1024 BEFORE/AFTER visual proof gallery for `organic-cambial-fluting`.

use std::path::{Path, PathBuf};
use telperion_core::{
    math::Vec3,
    mesh::{self, TreeMesh},
    presets::{Family, Preset},
};
use telperion_render::{
    render, write_png, Camera, Gpu, Level, Renderer, SceneRow, View, STILL_FORMAT,
};

fn still(r: &mut Renderer, dir: &Path, name: &str, view: View, figure: bool, cam: &Camera) {
    r.set_figure(figure);
    r.set_view(view);
    let mut img = render(r, cam, 1024, 1024).unwrap();
    for _ in 0..3 {
        let settled = r
            .curve_report()
            .is_none_or(|rep| rep.overrun == 0 && rep.scale <= 1.0);
        if settled {
            break;
        }
        img = render(r, cam, 1024, 1024).unwrap();
    }
    if let Some(rep) = r.curve_report() {
        assert!(
            rep.overrun == 0 && rep.scale <= 1.0,
            "{name}: curve feedback did not settle (overrun={}, scale={})",
            rep.overrun,
            rep.scale
        );
    }
    write_png(&dir.join(format!("{name}.png")), &img).unwrap();
}

fn whole_cam(mesh: &TreeMesh) -> Camera {
    let (min, max) = (mesh.bounds.min, mesh.bounds.max);
    let h = (max.y - min.y).max(2.0);
    let r = (0.5 * (max.x - min.x)).max(0.5 * (max.z - min.z)).max(1.2);
    let (cx, cz) = (0.5 * (min.x + max.x), 0.5 * (min.z + max.z));
    let dist = (h * 1.30).max(r * 2.75);
    Camera {
        position: Vec3::new(cx + dist * 0.72, min.y + h * 0.48, cz + dist * 0.72),
        target: Vec3::new(cx, min.y + h * 0.48, cz),
        field_of_view: 44.0,
        near: 0.05,
        far: 300.0,
    }
}

fn trunk_cam(mesh: &TreeMesh) -> Camera {
    let h = (mesh.bounds.max.y - mesh.bounds.min.y).max(2.0);
    let trunk_r = mesh
        .curve
        .runs
        .first()
        .map_or(0.4, |r| r.largest_radius)
        .max(0.2);
    let target = Vec3::new(0.0, mesh.bounds.min.y + (0.14 * h).min(4.5), 0.0);
    let az = 34.0_f64.to_radians();
    let dir = Vec3::new(az.cos(), 0.14, az.sin()).normalized();
    let dist = (trunk_r * 7.5).clamp(2.4, 8.5);
    Camera {
        position: target + dir * dist,
        target,
        field_of_view: 38.0,
        near: 0.02,
        far: 150.0,
    }
}

/// Close-up camera aimed directly at a mid-crown limb/fork junction where
/// medium scaffold wood meets slender branches (r ~ 0.045..0.14 m).
fn limb_fork_cam(mesh: &TreeMesh) -> Camera {
    let h = (mesh.bounds.max.y - mesh.bounds.min.y).max(2.0);
    let mut best: Option<(Vec3, f64)> = None;
    for run in &mesh.curve.runs {
        if run.trunk || run.root || run.count < 4 {
            continue;
        }
        let pts = mesh.curve.run_points(run);
        let mid = &pts[pts.len() / 3];
        if mid.radius >= 0.045
            && mid.radius <= 0.14
            && mid.centre.y >= h * 0.35
            && mid.centre.y <= h * 0.68
        {
            let radial = mid.centre.x.hypot(mid.centre.z);
            let score = radial + mid.radius * 8.0;
            if best.is_none_or(|(_, s)| score > s) {
                best = Some((mid.centre, score));
            }
        }
    }
    let target = best
        .map(|(p, _)| p)
        .unwrap_or_else(|| Vec3::new(0.0, h * 0.50, 0.0));
    let out = Vec3::new(target.x, 0.0, target.z);
    let dir = if out.length() > 0.1 {
        (out.normalized() * 0.85
            + Vec3::new(-out.z, 0.0, out.x).normalized() * 0.45
            + Vec3::new(0.0, -0.22, 0.0))
        .normalized()
    } else {
        Vec3::new(0.85, -0.20, 0.48).normalized()
    };
    Camera {
        position: target + dir * 2.1,
        target,
        field_of_view: 36.0,
        near: 0.02,
        far: 120.0,
    }
}

/// Smooth-barked hornbeam / musclewood specimen (in-memory only): smooth grey
/// European Beech bark makes organic cambial sinew maximally legible.
fn musclewood(seed: u32, cambial_fluting: f64, spiral_grain: f64) -> Family {
    let mut f = Preset::EuropeanBeech.parameters();
    f.skeleton.seed = seed;
    f.age = 55.0;
    f.surface.cambial_fluting = cambial_fluting;
    f.surface.spiral_grain = spiral_grain;
    f
}

#[test]
#[ignore = "RTX 3080 AFTER visual proof capture for organic-cambial-fluting"]
fn capture_after_fluting_gallery() {
    let dir = PathBuf::from(
        std::env::var_os("FLUTING_AFTER_DIR")
            .unwrap_or_else(|| ".flow/evidence/organic-cambial-fluting/raw/after".into()),
    );
    std::fs::create_dir_all(&dir).unwrap();

    let gpu = pollster::block_on(Gpu::request(None)).expect("hardware WebGPU required");
    let mut r = Renderer::new(gpu, STILL_FORMAT);
    r.set_scene(SceneRow {
        sun_azimuth: 42.0,
        sun_elevation: 30.0,
        ..SceneRow::default()
    });

    // 1. Laurelin & Telperion AFTER captures (exact matched cameras to BEFORE).
    for (tag, preset) in [
        ("laurelin", Preset::Laurelin),
        ("telperion", Preset::Telperion),
    ] {
        let f = preset.parameters();
        let m = mesh::drawn(&f).unwrap();
        let trunk_r = m.curve.runs.first().map_or(0.0, |run| run.largest_radius);
        let limb_cam = limb_fork_cam(&m);
        let trk_cam = trunk_cam(&m);
        let whl_cam = whole_cam(&m);
        eprintln!(
            "[after {tag}] H={:.2}m trunk_r={:.3}m fluting={:.2} spiral={:.2} limb_target=({:.2},{:.2},{:.2})",
            m.bounds.max.y,
            trunk_r,
            f.surface.cambial_fluting,
            f.surface.spiral_grain,
            limb_cam.target.x,
            limb_cam.target.y,
            limb_cam.target.z
        );
        r.submit_at(&m, Level::Chosen).unwrap();
        r.set_family(&f);
        still(
            &mut r,
            &dir,
            &format!("after_{tag}_limb_bare"),
            View::Bare,
            false,
            &limb_cam,
        );
        still(
            &mut r,
            &dir,
            &format!("after_{tag}_limb_clay"),
            View::Clay,
            false,
            &limb_cam,
        );
        still(
            &mut r,
            &dir,
            &format!("after_{tag}_trunk_bare"),
            View::Bare,
            false,
            &trk_cam,
        );
        still(
            &mut r,
            &dir,
            &format!("after_{tag}_trunk_clay"),
            View::Clay,
            false,
            &trk_cam,
        );
        still(
            &mut r,
            &dir,
            &format!("after_{tag}_whole"),
            View::Whole,
            true,
            &whl_cam,
        );
    }

    // 2. Musclewood / Hornbeam-style organic fluting walk (0.00..1.00 on unobstructed seed 13).
    let base_mw = musclewood(13, 0.0, 0.0);
    let base_mesh = mesh::drawn(&base_mw).unwrap();
    let mw_trunk_cam = trunk_cam(&base_mesh);
    let mw_limb_cam = limb_fork_cam(&base_mesh);
    eprintln!(
        "[musclewood] H={:.2}m trunk_r={:.3}m",
        base_mesh.bounds.max.y,
        base_mesh
            .curve
            .runs
            .first()
            .map_or(0.0, |run| run.largest_radius)
    );
    for (tag, level) in [
        ("000", 0.0),
        ("025", 0.25),
        ("050", 0.50),
        ("075", 0.75),
        ("100", 1.00),
    ] {
        let f = musclewood(13, level, 0.0);
        let m = mesh::drawn(&f).unwrap();
        r.submit_at(&m, Level::Chosen).unwrap();
        r.set_family(&f);
        still(
            &mut r,
            &dir,
            &format!("walk_fluting_{tag}_trunk_bare"),
            View::Bare,
            false,
            &mw_trunk_cam,
        );
        if tag == "000" || tag == "100" {
            still(
                &mut r,
                &dir,
                &format!("walk_fluting_{tag}_limb_bare"),
                View::Bare,
                false,
                &mw_limb_cam,
            );
        }
    }

    // 3. Natural helical spiral grain walk (-0.60, 0.00, +0.60 at cambialFluting = 0.80).
    for (tag, spiral) in [("neg60", -0.60), ("000", 0.0), ("pos60", 0.60)] {
        let f = musclewood(13, 0.80, spiral);
        let m = mesh::drawn(&f).unwrap();
        r.submit_at(&m, Level::Chosen).unwrap();
        r.set_family(&f);
        still(
            &mut r,
            &dir,
            &format!("walk_spiral_{tag}_trunk_bare"),
            View::Bare,
            false,
            &mw_trunk_cam,
        );
    }

    // 4. 4-seed organic flute diversity check (seeds 1, 7, 13, 42 at cambialFluting = 0.75).
    for seed in [1u32, 7, 13, 42] {
        let f = musclewood(seed, 0.75, 0.18);
        let m = mesh::drawn(&f).unwrap();
        let cam = trunk_cam(&m);
        r.submit_at(&m, Level::Chosen).unwrap();
        r.set_family(&f);
        still(
            &mut r,
            &dir,
            &format!("diversity_seed_{seed:02}_trunk_bare"),
            View::Bare,
            false,
            &cam,
        );
    }
}
