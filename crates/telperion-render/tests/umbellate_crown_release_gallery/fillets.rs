use super::*;

#[test]
#[ignore = "paired RTX 3080 junction proof"]
fn junctions() {
    let dir = PathBuf::from(std::env::var_os("JUNCTION_DIR").unwrap());
    let gpu = pollster::block_on(Gpu::request(None)).unwrap();
    assert!(gpu.adapter.name.contains("RTX 3080"));
    let mut renderer = Renderer::new(gpu, STILL_FORMAT);
    for (name, f) in specimens() {
        let start = std::time::Instant::now();
        let m = built(name, &f);
        eprintln!(
            "{name} build {:?}, collars {} of {} runs",
            start.elapsed(),
            m.curve.fillets.len(),
            m.curve.runs.len()
        );
        renderer.submit_at(&m, Level::Chosen).unwrap();
        renderer.set_family(&f);
        let whole = hero(&[&m]);
        still(
            &mut renderer,
            &dir,
            &format!("{name}_whole"),
            View::Whole,
            false,
            &whole,
        );
        still(
            &mut renderer,
            &dir,
            &format!("{name}_distant"),
            View::Bare,
            false,
            &whole,
        );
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
            for (mode, v) in [("clay", View::Clay), ("bare", View::Bare)] {
                still(
                    &mut renderer,
                    &dir,
                    &format!("{name}_{label}_{mode}"),
                    v,
                    false,
                    &cam,
                );
            }
        }
    }
}

fn specimens() -> [(&'static str, Family); 8] {
    let mut beech = Preset::EuropeanBeech.parameters();
    beech.age = 55.;
    beech.skeleton.seed = 13;
    let mut muscle = beech.clone();
    muscle.surface.cambial_fluting = 1.;
    [
        ("european_beech", beech),
        ("musclewood", muscle),
        ("oregon_white_oak", Preset::OregonWhiteOak.parameters()),
        ("mediterranean_olive", olive::mediterranean_olive(13, 0.7)),
        ("madagascar_07", shoulders::baobab(7, false)),
        ("african_baobab", shoulders::baobab(1, true)),
        ("telperion", Preset::Telperion.parameters()),
        ("laurelin", Preset::Laurelin.parameters()),
    ]
}

#[test]
#[ignore = "paired mesh::drawn timings and exact collar comparison"]
fn collar_preparation() {
    let dir = PathBuf::from(std::env::var_os("JUNCTION_DIR").unwrap());
    for (name, f) in specimens() {
        let start = std::time::Instant::now();
        let m = mesh::drawn(&f).unwrap();
        let ms = start.elapsed().as_secs_f64() * 1000.;
        eprintln!("{name} {ms:.3} ms");
        let bytes: Vec<_> = m
            .curve
            .fillets
            .iter()
            .flat_map(|f| f.words())
            .flat_map(u32::to_le_bytes)
            .collect();
        assert!(!bytes.is_empty());
        std::fs::write(dir.join(format!("{name}.fillets")), bytes).unwrap();
    }
}
