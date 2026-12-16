use super::*;

fn baobab(seed: u32, african: bool) -> Family {
    let mut f = madagascar_baobab(seed, 0.92);
    if african {
        f.age = 29.0;
        f.traits.form.branch_readiness = 0.95;
        f.traits.form.height_scale = 18.0;
        f.traits.form.basitony = 0.65;
        f.traits.form.apical_relax_height_m = 4.5;
        f.traits.form.crown_clear_frac = 0.30;
        f.traits.form.lateral_angle_target = 0.85;
        f.traits.form.apical_control = 0.49;
        f.traits.form.shoot_max_m = 0.85;
        f.traits.wood.storage_parenchyma = 11.5;
    }
    f
}

fn close(target: Vec3, dir: Vec3) -> Camera {
    Camera {
        position: target + dir.normalized() * 3.0,
        target,
        field_of_view: 38.0,
        near: 0.02,
        far: 120.0,
    }
}

fn capture(r: &mut Renderer, dir: &Path, name: &str, f: &Family) {
    let m = built(name, f);
    let mut bends = 0;
    let mut lips = 0;
    for run in &m.curve.runs {
        if run.root || run.count < 3 {
            continue;
        }
        let pts = &m.curve.points[run.first as usize..][..run.count as usize];
        if !run.trunk
            && pts[1].radius > 0.08
            && (pts[1].radius >= pts[0].radius || pts[2].radius > pts[1].radius)
        {
            lips += 1;
            eprintln!(
                "lip {} at {:?} radii {:?}",
                run.first,
                pts[0].centre,
                pts[..3].iter().map(|p| p.radius).collect::<Vec<_>>()
            );
        }
        for (i, pair) in pts.windows(2).enumerate() {
            let [a, b] = [pair[0], pair[1]];
            let angle = a
                .normal
                .cross(a.binormal)
                .dot(b.normal.cross(b.binormal))
                .clamp(-1., 1.)
                .acos();
            if a.radius.max(b.radius) > 0.08
                && angle * a.radius.max(b.radius) >= a.centre.distance(b.centre)
            {
                bends += 1;
                eprintln!(
                    "bend {} ring {i} at {:?} r={} ds={} angle={angle}",
                    run.first,
                    a.centre,
                    a.radius,
                    a.centre.distance(b.centre)
                );
            }
        }
    }
    eprintln!("{name} folds={bends} lips={lips}");
    let cam = hero(&[&m]);
    let points = &m.curve.points;
    let trunk = m.curve.runs.iter().find(|x| x.trunk).unwrap();
    let stem = &points[trunk.first as usize..(trunk.first + trunk.count) as usize];
    let top = stem.last().unwrap().centre.y;
    let mid = stem
        .iter()
        .min_by(|a, b| {
            (a.centre.y - top * 0.42)
                .abs()
                .total_cmp(&(b.centre.y - top * 0.42).abs())
        })
        .unwrap();
    let branch = m
        .curve
        .runs
        .iter()
        .filter(|x| {
            !x.trunk && !x.root && x.count >= 3 && points[x.first as usize].centre.y > top * 0.48
        })
        .max_by(|a, b| a.largest_radius.total_cmp(&b.largest_radius))
        .unwrap();
    let p = &points[branch.first as usize..][..3];
    let exit = p[1].centre - p[0].centre;
    let radial = Vec3::new(exit.x, 0.0, exit.z).normalized();
    let summit = close(
        p[1].centre,
        radial + Vec3::new(-radial.z, 0.1, radial.x) * 1.6,
    );
    let knot = close(
        mid.centre,
        if name.starts_with("deposit") || name.starts_with("focus") {
            Vec3::new(0.7, 0., 0.7)
        } else {
            Vec3::new(0.72, 0.0, -0.69)
        },
    );
    eprintln!(
        "{name} shoulder {:?} radii {:?} mid {:?}",
        p[1].centre,
        p.iter().map(|x| x.radius).collect::<Vec<_>>(),
        mid.centre
    );
    r.submit_at(&m, Level::Chosen).unwrap();
    r.set_family(f);
    for (shot, view, figure, c) in [
        ("whole", View::Whole, true, &cam),
        ("bare", View::Bare, true, &cam),
        ("shoulder", View::Bare, false, &summit),
        ("knot", View::Bare, false, &knot),
    ] {
        let file = dir.parent().unwrap().join(format!("{name}_{shot}.camera"));
        let mut camera = *c;
        if dir.ends_with("before") {
            std::fs::write(
                &file,
                format!(
                    "{} {} {} {} {} {}",
                    c.position.x, c.position.y, c.position.z, c.target.x, c.target.y, c.target.z
                ),
            )
            .unwrap();
        } else {
            let data = std::fs::read_to_string(file).unwrap();
            let v: Vec<f64> = data
                .split_whitespace()
                .map(|x| x.parse().unwrap())
                .collect();
            camera.position = Vec3::new(v[0], v[1], v[2]);
            camera.target = Vec3::new(v[3], v[4], v[5]);
        }
        still(r, dir, &format!("{name}_{shot}"), view, figure, &camera);
        if shot == "whole" && (name.ends_with("_01") || name == "deposit_0.0") {
            let size = (1024, 1024);
            let target = telperion_render::Frame::new(r, "shoulder proof", size);
            let report = telperion_render::measure(r, &camera, size, target.target()).unwrap();
            eprintln!(
                "{name} GPU {:?} {:?} total {:?} {:?}",
                report.p50_ms(),
                report.p95_ms(),
                report.total_p50_ms(),
                report.verdict()
            );
        }
    }
}

#[test]
#[ignore = "RTX 3080 parenchyma close-ups"]
fn gallery() {
    let dir = PathBuf::from(std::env::var_os("SHOULDERS_DIR").unwrap());
    std::fs::create_dir_all(&dir).unwrap();
    let gpu = pollster::block_on(Gpu::request(None)).unwrap();
    eprintln!("{}", gpu.adapter.name);
    assert!(gpu.adapter.name.contains("RTX 3080"));
    let mut r = Renderer::new(gpu, STILL_FORMAT);
    r.set_scene(SceneRow {
        sun_azimuth: 42.,
        sun_elevation: 32.,
        ..SceneRow::default()
    });
    for (name, african) in [("madagascar", false), ("african", true)] {
        for seed in [1, 7, 13, 42] {
            capture(
                &mut r,
                &dir,
                &format!("{name}_{seed:02}"),
                &baobab(seed, african),
            );
        }
    }
    for value in [0., 2., 5., 10., 12.] {
        let mut f = baobab(1, true);
        f.age = 17.0;
        f.traits.wood.storage_parenchyma = value;
        capture(&mut r, &dir, &format!("deposit_{value:.1}"), &f);
    }
    for focus in [0.2, 0.5, 0.9] {
        let mut f = baobab(1, true);
        f.age = 17.0;
        f.traits.wood.storage_focus = focus;
        capture(&mut r, &dir, &format!("focus_{focus:.1}"), &f);
    }
}
