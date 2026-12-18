//! Same flowering specimen and cameras in both renderers.
use std::{path::PathBuf, sync::Arc};
use telperion_core::{foliage::withered, math::Vec3, mesh, params::overlay, presets::Preset};
use telperion_render::{
    render, write_png, Camera, ForestRenderer, Gpu, Level, Renderer, TreePlacement, STILL_FORMAT,
};

#[test]
#[ignore = "RTX 3080 combined study, set ROSEMARY_DIR"]
fn gallery() {
    let dir = PathBuf::from(std::env::var_os("ROSEMARY_DIR").unwrap());
    let recipe = std::fs::read("../telperion-core/tests/rosemary.json").unwrap();
    let mut f = overlay(
        &Preset::EuropeanBeech.parameters(),
        &serde_json::from_slice(&recipe).unwrap(),
    )
    .unwrap();
    let gpu = pollster::block_on(Gpu::request(None)).unwrap();
    assert!(gpu.adapter.name.contains("3080"));
    println!("{}", gpu.adapter.name);
    let mut hero = Renderer::new(gpu.clone(), STILL_FORMAT);
    hero.set_figure(false);
    for seed in [1, 7] {
        f.skeleton.seed = seed;
        let m = Arc::new(mesh::drawn(&f).unwrap());
        let foliage = &m.foliage.instances;
        let flowers = &m.organ.as_ref().unwrap().instances;
        let high = m.curve.points.iter().map(|p| p.centre.y).fold(0., f64::max);
        println!(
            "seed {seed} height {high} {:?} leaves {} flowers {}",
            m.bounds,
            foliage.len(),
            flowers.len()
        );
        let centre = m.bounds.min.lerp(m.bounds.max, 0.5);
        let span = m.bounds.max - m.bounds.min;
        let sight = Vec3::new(0.6, 0.23, 0.8).normalized();
        let mut views = vec![(
            "whole",
            centre,
            sight,
            span.x.max(span.y).max(span.z) * 1.72,
        )];
        if seed == 1 {
            let sprig = m
                .curve
                .runs
                .iter()
                .zip(m.curve.shoot_links())
                .filter(|(_, l)| l >> 31 != 0)
                .map(|(r, _)| m.curve.run_points(r).last().unwrap().centre)
                .max_by(|a, b| a.y.total_cmp(&b.y))
                .unwrap();
            let axis = |i| {
                let x = flowers.matrix(i);
                Vec3::new(x[4].into(), x[5].into(), x[6].into())
            };
            let look = Vec3::new(0., 0.2, -1.).normalized();
            let score = |i| flowers.position(i).dot(look + Vec3::Y) + axis(i).dot(look) * 0.045;
            let i = (0..flowers.len())
                .filter(|&i| {
                    !withered(flowers.leaves[i])
                        && axis(i).length() > 0.55
                        && axis(i).normalized().dot(look) > 0.65
                })
                .max_by(|&a, &b| score(a).total_cmp(&score(b)))
                .unwrap();
            let flower = flowers.position(i) + axis(i) * 0.002;
            println!("flower {flower:?} axis {:?} sprig {sprig:?}", axis(i));
            // Near-sessile florets share their axil with a close sibling.
            let facing = axis(i).normalized();
            views.extend([
                (
                    "collar",
                    Vec3::new(0., 0.065, 0.),
                    Vec3::new(0.6, 0.06, 0.8),
                    0.26,
                ),
                (
                    "sprig",
                    sprig - Vec3::Y * 0.022,
                    sight + Vec3::Y * 0.25,
                    0.12,
                ),
                ("flower", flower, facing, 0.067),
                ("lip", flower, facing, 0.022),
            ]);
        }
        hero.submit_at(&m, Level::Chosen).unwrap();
        hero.set_family(&f);
        let mut forest = ForestRenderer::new(gpu.clone(), STILL_FORMAT);
        let id = forest
            .add_tree_streaming(&m, &f, TreePlacement::new(Vec3::ZERO, 0.))
            .unwrap();
        forest.submit_hero_mesh(id, m).unwrap();
        for (view, target, angle, dist) in views {
            let cam = Camera {
                position: target + angle.normalized() * dist,
                target,
                field_of_view: 38.,
                // Scale the near plane with the shot so offscreen stretches
                // behind the eye cannot consume the whole macro tube budget.
                near: (dist * 0.2).min(0.1),
                far: 20.,
            };
            for _ in 0..5 {
                render(&mut hero, &cam, 1024, 1024).unwrap();
                forest.render(&cam, 1024, 1024).unwrap();
            }
            let a = render(&mut hero, &cam, 1024, 1024).unwrap();
            let b = forest.render(&cam, 1024, 1024).unwrap();
            let wood = hero.curve_report().expect("settled Hero wood");
            println!("{view}-{seed} {wood:?}");
            assert_eq!(wood.overrun, 0, "{view}-{seed} lost wood");
            assert!(
                wood.tube_triangles + wood.ribbon_triangles > 0,
                "{view}-{seed} drew no wood"
            );
            assert_eq!(forest.last_stats().hero_trees, 1);
            assert!(forest.frame_error().is_none());
            for (engine, img) in [("hero", a), ("forest", b)] {
                write_png(&dir.join(format!("{view}-{seed}-{engine}.png")), &img).unwrap();
            }
        }
    }
}
