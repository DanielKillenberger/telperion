use super::*;

#[test]
#[ignore = "paired RTX 3080 junction proof"]
fn pairs() {
    let dir = PathBuf::from(std::env::var_os("BURL_DIR").unwrap());
    let gpu = pollster::block_on(Gpu::request(None)).unwrap();
    assert!(gpu.adapter.name.contains("RTX 3080"));
    let mut renderer = Renderer::new(gpu, STILL_FORMAT);

    let mut cases = Vec::new();
    for (name, african) in [("african", true), ("madagascar", false)] {
        for seed in [1, 7, 13, 42] {
            cases.push((format!("{name}_{seed:02}"), family(seed, african), true));
        }
    }
    for (name, mut f) in [
        ("olive", olive::mediterranean_olive(13, 0.7)),
        ("oak", Preset::OregonWhiteOak.parameters()),
    ] {
        for strength in [0., 3.] {
            f.traits.wood.storage_parenchyma = strength;
            cases.push((format!("{name}_{strength}"), f.clone(), false));
        }
    }
    for (name, f, full) in cases {
        if let Ok(filter) = std::env::var("BURL_CASE") {
            if !name.contains(&filter) {
                continue;
            }
        }
        let m = built(&name, &f);
        renderer.submit_at(&m, Level::Chosen).unwrap();
        renderer.set_family(&f);
        if full {
            let cam = hero(&[&m]);
            paired(
                &mut renderer,
                &dir,
                &format!("{name}_whole"),
                View::Whole,
                cam,
            );
            paired(
                &mut renderer,
                &dir,
                &format!("{name}_bare"),
                View::Bare,
                cam,
            );
            let c = &m.curve;
            let stem = c.run_points(c.runs.iter().find(|r| r.trunk).unwrap());
            let height = stem.last().unwrap().centre.y * 0.21;
            let mid = stem
                .iter()
                .min_by(|a, b| {
                    (a.centre.y - height)
                        .abs()
                        .total_cmp(&(b.centre.y - height).abs())
                })
                .unwrap();
            let target = mid.centre;
            let position = target + Vec3::new(0.72, 0.05, 0.69) * mid.radius * 3.7;
            paired(
                &mut renderer,
                &dir,
                &format!("{name}_belly"),
                View::Bare,
                Camera {
                    position,
                    target,
                    near: mid.radius,
                    far: 300.,
                    field_of_view: 42.,
                },
            );
        }
        let c = &m.curve;
        let run = c
            .runs
            .iter()
            .filter(|r| {
                !r.trunk
                    && !r.root
                    && r.count > 3
                    && c.runs[r.parent as usize].trunk
                    && c.run_points(r)[0].centre.y > 0.4
            })
            .max_by(|a, b| {
                c.run_points(a)[1]
                    .radius
                    .total_cmp(&c.run_points(b)[1].radius)
            })
            .unwrap();
        let anchors = c
            .fillet(run.first)
            .map(|f| f.meridians.iter().filter(|m| m[1] > 0.).count());
        eprintln!("{name} supported anchors {anchors:?}");
        let p = c.run_points(run);
        let parent = c.run_points(&c.runs[run.parent as usize]);
        let base = parent
            .iter()
            .min_by(|a, b| {
                (a.along - p[0].along)
                    .abs()
                    .total_cmp(&(b.along - p[0].along).abs())
            })
            .unwrap();
        let axis = base.normal.cross(base.binormal);
        let edge = p
            .iter()
            .find(|q| axis.cross(q.centre - base.centre).length() > base.radius)
            .unwrap_or(&p[1]);
        let side = axis.cross(edge.centre - base.centre).normalized();
        let target = edge.centre.lerp(base.centre, 0.15);
        let r = p[1].radius;
        eprintln!(
            "{name} first {} r {r} R {} centre {target:?}",
            run.first, base.radius
        );
        for (label, sign) in [("left", -1.), ("right", 1.)] {
            let dirn = (side * sign + side.cross(axis) * 0.65 - Vec3::Y * 0.12).normalized();
            let cam = Camera {
                position: target + dirn * (r * 8.).max(0.7),
                target,
                field_of_view: 42.,
                near: (r * 3.).max(0.25),
                far: 300.,
            };

            paired(
                &mut renderer,
                &dir,
                &format!("{name}_{label}"),
                View::Bare,
                cam,
            );
        }
    }
}

fn family(seed: u32, african: bool) -> Family {
    let mut f = shoulders::baobab(seed, african);
    if african {
        f.traits.form.basitony = 0.;
    }
    f.traits.wood.storage_focus = if african { 0.50 } else { 0.92 };
    f.traits.wood.storage_parenchyma = 12.;
    f
}

fn paired(r: &mut Renderer, dir: &Path, name: &str, view: View, mut cam: Camera) {
    let path = dir.parent().unwrap().join(format!("{name}.camera"));
    if dir.ends_with("before") {
        let p = cam.position;
        let t = cam.target;
        std::fs::write(
            path,
            format!(
                "{} {} {} {} {} {} {} {} {}",
                p.x, p.y, p.z, t.x, t.y, t.z, cam.near, cam.far, cam.field_of_view
            ),
        )
        .unwrap();
    } else {
        let data = std::fs::read_to_string(path).unwrap();
        let v: Vec<f64> = data
            .split_whitespace()
            .map(|n| n.parse().unwrap())
            .collect();
        cam = Camera {
            position: Vec3::new(v[0], v[1], v[2]),
            target: Vec3::new(v[3], v[4], v[5]),
            near: v[6],
            far: v[7],
            field_of_view: v[8],
        };
    }
    still(r, dir, name, view, false, &cam);
}

#[test]
#[ignore = "dormant mesh and GPU identity"]
fn dormant() {
    use std::{
        io::Write,
        process::{Command, Stdio},
    };
    let dir = PathBuf::from(std::env::var_os("BURL_DIR").unwrap());
    let gpu = pollster::block_on(Gpu::request(None)).unwrap();
    assert!(gpu.adapter.name.contains("RTX 3080"));
    let mut renderer = Renderer::new(gpu, STILL_FORMAT);
    for &(_, name, _, _) in telperion_core::presets::CATALOGUE {
        let f = Preset::from_id(name).unwrap().parameters();
        assert_eq!(f.traits.wood.storage_parenchyma, 0.);
        let mut sha = Command::new("sha256sum")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        write!(
            std::io::BufWriter::new(sha.stdin.take().unwrap()),
            "{:?}",
            mesh::build(&f).unwrap()
        )
        .unwrap();
        let out = sha.wait_with_output().unwrap();
        assert!(out.status.success());
        eprintln!("native {name} {}", String::from_utf8(out.stdout).unwrap());
        let m = built(name, &f);
        renderer.submit_at(&m, Level::Chosen).unwrap();
        renderer.set_family(&f);
        still(
            &mut renderer,
            &dir,
            &format!("dormant_{name}"),
            View::Whole,
            false,
            &hero(&[&m]),
        );
    }
}

#[test]
#[ignore = "paired timestamp samples"]
fn burl_timing() {
    use telperion_render::{measure, ForestRenderer, Frame, Session, TreePlacement};
    let gpu = || pollster::block_on(Gpu::request(None)).unwrap();
    let size = (1024, 1024);
    let mut f = family(1, true);
    if std::env::var_os("DORMANT").is_some() {
        f.traits.wood.storage_parenchyma = 0.;
    }
    let m = mesh::drawn(&f).unwrap();
    let cam = hero(&[&m]);
    let mut r = Renderer::new(gpu(), STILL_FORMAT);
    r.submit_at(&m, Level::Chosen).unwrap();
    r.set_family(&f);
    let frame = Frame::new(&r, "burl", size);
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
    let frame = forest.frame("burl", size);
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
