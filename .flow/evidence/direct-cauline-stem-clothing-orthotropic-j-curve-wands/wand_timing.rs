//! Copy into crates/telperion-render/tests on each revision before compiling the ignored ABBA timing test.
use std::sync::Arc;
use telperion_core::{math::Vec3, mesh, presets::Preset};
use telperion_render::{
    render, Camera, ForestRenderer, Gpu, Level, Renderer, TreePlacement, STILL_FORMAT,
};

#[test]
#[ignore = "RTX 3080 combined study, ABBA timing"]
fn timing() {
    let mut f = Preset::NorwaySpruce.parameters();
    f.age = 40.;
    let gpu = pollster::block_on(Gpu::request(None)).unwrap();
    assert!(gpu.adapter.name.contains("3080"));
    println!("{}", gpu.adapter.name);
    let mut hero = Renderer::new(gpu.clone(), STILL_FORMAT);
    hero.set_figure(false);
    for seed in [1] {
        f.skeleton.seed = seed;
        let m = Arc::new(mesh::drawn(&f).unwrap());
        let centre = m.bounds.min.lerp(m.bounds.max, 0.5);
        let span = m.bounds.max - m.bounds.min;
        let sight = Vec3::new(0.6, 0.23, 0.8).normalized();
        let views = vec![(
            "whole",
            centre,
            sight,
            span.x.max(span.y).max(span.z) * 1.72,
        )];
        hero.submit_at(&m, Level::Chosen).unwrap();
        hero.set_family(&f);
        let mut forest = ForestRenderer::new(gpu.clone(), STILL_FORMAT);
        let id = forest
            .add_tree_streaming(&m, &f, TreePlacement::new(Vec3::ZERO, 0.))
            .unwrap();
        forest.submit_hero_mesh(id, m).unwrap();
        for (_view, target, angle, dist) in views {
            let cam = Camera {
                position: target + angle.normalized() * dist,
                target,
                field_of_view: 38.,
                near: 0.0005,
                far: 20.,
            };
            for engine in ["hero", "forest"] {
                let mut samples = Vec::new();
                for i in 0..160 {
                    let start = std::time::Instant::now();
                    if engine == "hero" {
                        render(&mut hero, &cam, 1024, 1024).unwrap();
                    } else {
                        forest.render(&cam, 1024, 1024).unwrap();
                    }
                    if i >= 40 {
                        samples.push(start.elapsed().as_secs_f64() * 1000.);
                    }
                }
                samples.sort_by(f64::total_cmp);
                eprintln!("{engine} {:.4}", samples[60]);
            }
            assert_eq!(forest.last_stats().hero_trees, 1);
            assert!(forest.frame_error().is_none());
        }
    }
}
