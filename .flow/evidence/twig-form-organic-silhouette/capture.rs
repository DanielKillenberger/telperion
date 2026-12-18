// Reuse the age-eight terminal runs and camera law from gpu-twig-quality-parity.
use telperion_core::{math::Vec3, mesh, presets::Preset};
use telperion_render::{
    render, write_png, Camera, ForestRenderer, Gpu, Renderer, TreePlacement, View, STILL_FORMAT,
};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dir = std::path::PathBuf::from(std::env::args().nth(1).unwrap());
    std::fs::create_dir_all(&dir)?;
    let gpu = pollster::block_on(Gpu::request(None))?;
    let mut hero = Renderer::new(gpu.clone(), STILL_FORMAT);
    let mut forest = ForestRenderer::new(gpu, STILL_FORMAT);
    for (id, first) in [
        ("european-beech", 1135),
        ("oregon-white-oak", 342),
        ("silver-birch", 1146),
        ("telperion", 2543),
        ("norway-spruce", 1136),
        ("weeping-willow", 197),
    ] {
        let mut family = Preset::from_id(id).unwrap().parameters();
        family.age = 8.;
        family.skeleton.seed = 101;
        let mut built = mesh::drawn(&family)?;
        let run = built.curve.runs.iter().find(|r| r.first == first).unwrap();
        let pts = built.curve.run_points(run);
        let p = pts[0].centre;
        let q = pts.last().unwrap().centre;
        let d = Vec3::new(p.x, 0., p.z).normalized();
        let mut poses = vec![
            ("socket", p, p + d * 0.23),
            (
                "tip",
                q,
                q + (d + (q - p).normalized() * 0.5).normalized() * 0.14,
            ),
        ];
        if id == "telperion" || id == "weeping-willow" {
            let side = Vec3::new(d.z, 0.3, -d.x).normalized();
            poses.push(("side", p, p + side * 0.105));
        }
        hero.submit(&built)?;
        hero.set_figure(false);
        built.organ = None;
        built.foliage.instances.leaves.clear();
        forest.clear();
        forest.add_tree(&built, &family, TreePlacement::new(Vec3::ZERO, 0.))?;
        for (name, target, position) in poses {
            let cam = Camera {
                target,
                position,
                field_of_view: 38.,
                near: 0.002,
                far: 120.,
            };
            println!("{id} {name} {target:?} {position:?}");
            for (view, suffix) in [(View::Bare, "bare"), (View::Whole, "leaf")] {
                hero.set_view(view);
                for _ in 0..4 {
                    render(&mut hero, &cam, 1024, 1024)?;
                }
                write_png(
                    &dir.join(format!("{id}-{name}-{suffix}.png")),
                    &render(&mut hero, &cam, 1024, 1024)?,
                )?;
            }
            for _ in 0..4 {
                forest.render(&cam, 1024, 1024)?;
            }
            write_png(
                &dir.join(format!("{id}-{name}-forestbare.png")),
                &forest.render(&cam, 1024, 1024)?,
            )?;
            println!("{:?}", forest.last_stats());
        }
    }
    Ok(())
}
