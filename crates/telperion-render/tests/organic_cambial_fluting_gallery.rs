//! RTX 3080 1024x1024 paired visual proof gallery for `vascular-strand-cambial-fluting`.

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
#[ignore = "RTX 3080 paired visual proof capture for vascular-strand-cambial-fluting"]
fn capture_after_fluting_gallery() {
    let dir = PathBuf::from(
        std::env::var_os("FLUTING_AFTER_DIR")
            .unwrap_or_else(|| ".flow/evidence/vascular-strand-cambial-fluting/raw/after".into()),
    );
    std::fs::create_dir_all(&dir).unwrap();

    let gpu = pollster::block_on(Gpu::request(None)).expect("hardware WebGPU required");
    eprintln!("adapter {:?}", gpu.adapter);
    assert!(gpu.adapter.name.contains("RTX 3080"));
    let mut r = Renderer::new(gpu, STILL_FORMAT);
    r.set_scene(SceneRow {
        sun_azimuth: 120.0,
        sun_elevation: 30.0,
        ..SceneRow::default()
    });

    // 1. Laurelin & Telperion matched captures.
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
            "[{tag}] H={:.2}m trunk_r={:.3}m fluting={:.2} spiral={:.2} limb_target=({:.2},{:.2},{:.2})",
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
            &format!("{tag}_limb_bare"),
            View::Bare,
            false,
            &limb_cam,
        );
        still(
            &mut r,
            &dir,
            &format!("{tag}_limb_clay"),
            View::Clay,
            false,
            &limb_cam,
        );
        still(
            &mut r,
            &dir,
            &format!("{tag}_trunk_bare"),
            View::Bare,
            false,
            &trk_cam,
        );
        still(
            &mut r,
            &dir,
            &format!("{tag}_trunk_clay"),
            View::Clay,
            false,
            &trk_cam,
        );
        still(
            &mut r,
            &dir,
            &format!("{tag}_whole"),
            View::Whole,
            true,
            &whl_cam,
        );
    }

    let base_mw = musclewood(13, 0.0, 0.0);
    let base_mesh = mesh::drawn(&base_mw).unwrap();
    let mw_trunk_cam = trunk_cam(&base_mesh);
    let collar_cam = Camera {
        position: Vec3::new(3.0, 1.6, 2.0),
        target: Vec3::new(0., 1.12, 0.),
        field_of_view: 42.,
        near: 0.02,
        far: 150.,
    };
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
    for (tag, level) in [("000", 0.0), ("035", 0.35), ("070", 0.70), ("100", 1.00)] {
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
        still(
            &mut r,
            &dir,
            &format!("walk_fluting_{tag}_trunk_clay"),
            View::Clay,
            false,
            &mw_trunk_cam,
        );
        still(
            &mut r,
            &dir,
            &format!("walk_fluting_{tag}_collar_clay"),
            View::Clay,
            false,
            &collar_cam,
        );
        still(
            &mut r,
            &dir,
            &format!("walk_fluting_{tag}_collar_bare"),
            View::Bare,
            false,
            &collar_cam,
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

#[test]
#[ignore = "paired RTX timing"]
fn vascular_timing() {
    use telperion_render::{measure, ForestRenderer, Frame, Session, TreePlacement};
    let gpu = || pollster::block_on(Gpu::request(None)).unwrap();
    let size = (1024, 1024);
    let f = musclewood(13, 1., 0.);
    let m = mesh::drawn(&f).unwrap();
    let cam = whole_cam(&m);
    let mut r = Renderer::new(gpu(), STILL_FORMAT);
    r.submit_at(&m, Level::Chosen).unwrap();
    r.set_family(&f);
    let frame = Frame::new(&r, "vascular", size);
    eprintln!(
        "{}",
        measure(&mut r, &cam, size, frame.target())
            .unwrap()
            .to_json()
    );
    drop(r);
    let mut forest = ForestRenderer::new(gpu(), STILL_FORMAT);
    for i in 0..8 {
        let p = Vec3::new((i % 4) as f64 * 5. - 7.5, 0., -(i / 4) as f64 * 8.);
        forest
            .add_tree(&m, &f, TreePlacement::new(p, i as f64))
            .unwrap();
    }
    let cam = Camera {
        position: Vec3::new(0., 8., 25.),
        target: Vec3::new(0., 5., -4.),
        ..cam
    };
    let frame = forest.frame("vascular", size);
    let session = Session::new(forest.gpu()).unwrap();
    let mut times = vec![];
    for i in 0..140 {
        let _ = forest.draw_timed(&cam, size, frame.target(), session.timed());
        assert!(forest.frame_error().is_none());
        session.resolve(forest.gpu());
        let ms = session.read_ms(forest.gpu()).unwrap();
        if i >= 20 {
            times.push(ms[0]);
        }
    }
    times.sort_by(f64::total_cmp);
    eprintln!("forest vegetation p50 {} p95 {}", times[60], times[114]);
}

#[test]
#[ignore = "RTX 3080 matched cross-light views of the collar and first scaffolds"]
fn vascular_sectors() {
    let dir = PathBuf::from(std::env::var_os("FLUTING_AFTER_DIR").unwrap());
    let gpu = pollster::block_on(Gpu::request(None)).unwrap();
    assert!(gpu.adapter.name.contains("RTX 3080"));
    let mut r = Renderer::new(gpu, STILL_FORMAT);
    let f = musclewood(13, 1., 0.);
    let m = mesh::drawn(&f).unwrap();
    r.submit_at(&m, Level::Chosen).unwrap();
    r.set_family(&f);
    for az in [0, 60, 120, 180, 240, 300] {
        let a = f64::from(az).to_radians();
        let cam = Camera {
            position: Vec3::new(4.8 * a.sin(), 1.8, 4.8 * a.cos()),
            target: Vec3::new(0., 1.62, 0.),
            field_of_view: 42.,
            near: 0.05,
            far: 100.,
        };
        r.set_scene(SceneRow {
            sun_azimuth: (f64::from(az) + 67.) % 360.,
            sun_elevation: 21.,
            ..Default::default()
        });
        for (look, view) in [("bare", View::Bare), ("clay", View::Clay)] {
            still(
                &mut r,
                &dir,
                &format!("sector_{az:03}_{look}"),
                view,
                false,
                &cam,
            );
        }
    }
}
