//! Reproduce the two-trees-tolkien-redesign gallery on one adapter.
use telperion_core::{math::Vec3, mesh, presets::Preset};
use telperion_render::{
    render, render_pair, shot_pose, write_png, Camera, Gpu, Renderer, SceneRow, Shot, GROUND_REACH,
    STILL_FORMAT,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dir = std::path::PathBuf::from(std::env::args().nth(1).expect("output directory"));
    let gpu = pollster::block_on(Gpu::request(None))?;
    let scene = SceneRow::parse(
        r#"{"sunRed":0.38,"sunGreen":0.45,"sunBlue":0.6,"skyZenithRed":0.009,"skyZenithGreen":0.016,"skyZenithBlue":0.052,"skyHorizonRed":0.079,"skyHorizonGreen":0.105,"skyHorizonBlue":0.18,"skyGlow":0.05}"#,
    )?;
    let mut trees = Vec::new();
    for (id, peak) in [("telperion", 0.), ("laurelin", 14.)] {
        let mut f = Preset::from_id(id).unwrap().parameters();
        f.skeleton.seed = 1;
        let start = std::time::Instant::now();
        let tree = mesh::drawn(&f)?;
        let organ = tree.organ.as_ref().unwrap();
        let b = tree.bounds;
        println!(
            "{id}: {:?}, {:?}, {} leaves, {} organ instances",
            start.elapsed(),
            b,
            tree.foliage.instances.len(),
            organ.instances.len()
        );
        let mut r = Renderer::new(gpu.clone(), STILL_FORMAT);
        r.submit(&tree)?;
        r.set_family(&f);
        r.set_scene(scene);
        r.set_time(peak);
        let camera = shot_pose(
            b,
            1.,
            GROUND_REACH,
            &Shot {
                azimuth: 20.,
                elevation: 3.,
                fill: 0.83,
                ..Default::default()
            },
        );
        let hero = render(&mut r, &camera, 1920, 1920)?;
        write_png(&dir.join(format!("{id}.png")), &hero)?;
        let toward = Vec3::new(0.342, 0., 0.94).normalized();
        let inst = &organ.instances;
        let target = inst
            .leaves
            .iter()
            .filter(|l| inst.reference.scale(**l) > 0.86)
            .map(|l| inst.reference.position(*l))
            .filter(|p| (0.46..0.79).contains(&(p.y / b.max.y)))
            .max_by(|a, b| a.dot(toward).total_cmp(&b.dot(toward)))
            .unwrap();
        let camera = Camera {
            target,
            position: target + toward * 1.85 + Vec3::Y * 0.15,
            field_of_view: 38.,
            near: 0.005,
            far: 500.,
        };
        write_png(
            &dir.join(format!("{id}-detail.png")),
            &render(&mut r, &camera, 2160, 1440)?,
        )?;
        trees.push(r);
    }
    let [first, second] = trees.as_mut_slice() else {
        unreachable!()
    };
    second.set_figure(false);
    let a = first.bounds().unwrap();
    let b = second.bounds().unwrap();
    let offset = telperion_render::pair_offset(a, b);
    let cam = telperion_render::pair_pose(a, b, offset, 16. / 9.);
    for (name, t) in [("silver", 0.), ("mingling", 7.), ("gold", 14.)] {
        first.set_time(t);
        second.set_time(t);
        write_png(
            &dir.join(format!("{name}.png")),
            &render_pair(first, second, [offset.x, offset.z], &cam, (2560, 1440))?,
        )?;
    }
    Ok(())
}
