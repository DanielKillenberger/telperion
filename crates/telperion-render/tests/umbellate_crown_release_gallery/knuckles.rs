use super::*;

fn mediterranean_olive(seed: u32, basitony: f64) -> Family {
    let mut f = Preset::OregonWhiteOak.parameters();
    f.skeleton.seed = seed;
    f.age = 45.0;
    f.traits.form.height_scale = 10.0;
    f.traits.form.shoot_max_m = 0.45;
    f.traits.form.apical_control = 0.32;
    f.traits.form.sympodial_abort = 0.42;
    f.traits.form.sympodial_order_decay = 0.45;
    f.traits.form.crown_clear_frac = 0.05;
    f.traits.form.crown_clear_strength = 0.0;
    f.traits.form.wander_rad_per_m = 0.42;
    f.traits.form.wander_hi = 1.05;
    f.traits.wood.storage_parenchyma = 1.2;
    f.traits.wood.storage_focus = 0.35;
    f.traits.form.basitony = basitony;
    // Small lanceolate sage-olive foliage for clear visual differentiation (in-memory only).
    f.element.lobe_count = 0;
    f.element.lobe_depth = 0.0;
    f.element.length = 0.065;
    f.element.width = 0.018;
    f.material.leaf_front_red = 0.095;
    f.material.leaf_front_green = 0.135;
    f.material.leaf_front_blue = 0.075;
    f.material.leaf_back_red = 0.24;
    f.material.leaf_back_green = 0.27;
    f.material.leaf_back_blue = 0.21;
    f
}

// Follow the strongest outward bough bend in each specimen. Pairs use the
// same rule and field of view even when a different arm wins the light.
fn elbow(m: &TreeMesh) -> Camera {
    let mut best = 0.;
    let mut target = Vec3::new(0., 0., 0.);
    let mut radius = 0.;
    for run in &m.curve.runs {
        if run.root || run.trunk {
            continue;
        }
        let pts = &m.curve.points[run.first as usize..][..run.count as usize];
        for pair in pts.windows(2) {
            let [a, b] = [pair[0], pair[1]];
            let angle = a
                .normal
                .cross(a.binormal)
                .dot(b.normal.cross(b.binormal))
                .clamp(-1., 1.)
                .acos();
            let score = angle * a.radius * a.centre.x.hypot(a.centre.z);
            if score > best {
                best = score;
                target = a.centre;
                radius = a.radius;
            }
        }
    }
    assert!(best > 0.);
    let dir = Vec3::new(target.x, 0., target.z).normalized();
    let side = Vec3::new(-dir.z, -0.4, dir.x);
    Camera {
        position: target + (dir + side * 1.3).normalized() * (radius * 28.).clamp(1.5, 5.),
        target,
        field_of_view: 38.,
        near: 0.02,
        far: 120.,
    }
}

#[test]
#[ignore = "paired RTX 3080 bough and shoot proof"]
fn bough_gallery() {
    let dir = PathBuf::from(std::env::var_os("BOUGH_DIR").unwrap());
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
    let mut capture = |name: String, f: Family| {
        let start = std::time::Instant::now();
        let m = built(&name, &f);
        eprintln!("{name} drawn_ms={}", start.elapsed().as_millis());
        let cam = hero(&[&m]);
        r.submit_at(&m, Level::Chosen).unwrap();
        r.set_family(&f);
        for (shot, view, c) in [
            ("whole", View::Whole, cam),
            ("bare", View::Bare, cam),
            ("elbow", View::Bare, elbow(&m)),
            ("tuft", View::Bare, tuft(&m)),
        ] {
            still(
                &mut r,
                &dir,
                &format!("{name}_{shot}"),
                view,
                shot == "whole" || shot == "bare",
                &c,
            );
        }
    };
    for seed in [1, 7, 13, 42] {
        for (name, african) in [("african", true), ("madagascar", false)] {
            let mut f = shoulders::baobab(seed, african);
            f.traits.form.basitony = 0.;
            f.traits.wood.storage_focus = if african { 0.5 } else { 0.92 };
            f.traits.wood.storage_parenchyma = 12.;
            capture(format!("{name}_{seed:02}"), f);
        }
        capture(format!("single_{seed:02}"), mediterranean_olive(seed, 0.));
        capture(format!("olive_{seed:02}"), mediterranean_olive(seed, 0.7));
    }
    for value in [0., 0.25, 1., 2.5, 6., 9., 12.] {
        let mut f = shoulders::baobab(42, true);
        f.age = 12.;
        f.traits.form.basitony = 0.;
        f.traits.wood.storage_focus = 0.5;
        f.traits.wood.storage_parenchyma = value;
        capture(format!("walk_{value:05.2}"), f);
    }
}
// Select by actual sockets rather than projected overlap in the camera.
// Look for thin daughters concentrated on a short stretch of heavier wood.
fn tuft(m: &TreeMesh) -> Camera {
    let c = &m.curve;
    let mut sockets = vec![Vec::new(); c.runs.len()];
    for run in &c.runs {
        if !run.root && run.parent != u32::MAX && run.count >= 2 {
            let pts = &c.points[run.first as usize..];
            sockets[run.parent as usize].push((pts[0].centre, pts[1].radius));
        }
    }
    let mut best = 0.;
    let mut target = Vec3::new(0., 0., 0.);
    let mut radius = 0.;
    for (axis, children) in c.runs.iter().zip(sockets) {
        if axis.root || axis.trunk || children.is_empty() {
            continue;
        }
        let pts = &c.points[axis.first as usize..][..axis.count as usize];
        for p in pts {
            let r = p.radius;
            if r < 0.01 {
                continue;
            }
            let nearby = children
                .iter()
                .filter(|(tip, b)| *b < 0.35 * r && tip.distance(p.centre) < (4. * r).max(0.12))
                .count();
            let score = nearby as f64 * r.sqrt() * p.centre.x.hypot(p.centre.z);
            if score > best {
                best = score;
                target = p.centre;
                radius = r;
            }
        }
    }
    assert!(best > 0.);
    let dir = Vec3::new(target.x, 0., target.z).normalized();
    let side = Vec3::new(-dir.z, -0.30, dir.x);
    Camera {
        position: target + (dir + side * 1.8).normalized() * (radius * 28.).clamp(1.25, 4.0),
        target,
        field_of_view: 38.,
        near: 0.02,
        far: 120.,
    }
}
