use super::*;

fn check_shoot(base: f64, tip: f64, dead: bool, tier: Option<ForestTier>) {
    let Some(gpu) = test_gpu() else { return };
    let (mut family, mut mesh) = shoot(tip);
    if dead {
        family.material.shoot_radius = 0.005;
    }
    let mut points = mesh.curve.points.clone();
    for point in &mut points[2..] {
        point.radius = base + (tip - base) * (point.along - 5.);
    }
    let mut runs = mesh.curve.runs.clone();
    runs[1].largest_radius = base;
    runs[1].dead = dead;
    let split = tier == Some(ForestTier::Mid);
    if split {
        points[0].centre.y = 4.6;
    }
    mesh.curve = Curve::of_runs(points, runs);
    mesh.bounds = mesh.curve.bounds().unwrap();
    let mut cam = camera(12.);
    let ppm = if split {
        // At 13 pixels the two finest gathered levels each draw half.
        let levels = crate::forest::curve_arena::twigs::far_twigs(&mesh.curve, 0., false);
        assert_eq!(levels[1].sticks.len(), 1);
        assert_eq!(levels[2].sticks.len(), 1);
        13. / levels[2].size
    } else {
        PPM
    };
    cam.field_of_view = 2.0 * (256.0 / (ppm * 12.)).atan().to_degrees();
    compare(
        |draw| {
            let mut device = gpu.clone();
            device.curve = Default::default();
            if let Some(tier) = tier {
                let mut forest = ForestRenderer::new(device, STILL_FORMAT);
                forest.set_scene(scene(0.));
                forest.set_tier_policy(TierPolicy {
                    forced: Some(tier),
                    ..Default::default()
                });
                forest
                    .add_tree(&mesh, &family, TreePlacement::new(Vec3::ZERO, 0.))
                    .unwrap();
                let target = forest.frame("twig", (SIZE, SIZE));
                for _ in 0..16 {
                    forest.draw(&cam, (SIZE, SIZE), target.target());
                }
                vec![draw.rows(&[0.], ppm, false, |o| {
                    forest.scene.pixel_offset = o;
                    forest.render(&cam, SIZE, SIZE).unwrap()
                })]
            } else {
                let mut hero = Renderer::new(device, STILL_FORMAT);
                hero.set_scene(scene(0.));
                hero.set_family(&family);
                hero.submit(&mesh).unwrap();
                vec![draw.rows(&[0.], ppm, false, |o| {
                    hero.scene.pixel_offset = o;
                    render(&mut hero, &cam, SIZE, SIZE).unwrap()
                })]
            }
        },
        false,
    );
}

#[test]
fn taper_crosses_the_minimum() {
    for tier in [None, Some(ForestTier::Hero)] {
        check_shoot(0.54 / PPM, 0.24 / PPM, false, tier);
    }
}
#[test]
fn dead_shoot_keeps_its_width() {
    for tier in [None, Some(ForestTier::Hero)] {
        check_shoot(0.0015, 0.00075, true, tier);
    }
}
#[test]
fn gathered_halves_cover_one_shoot() {
    check_shoot(0.0015, 0.0015, false, Some(ForestTier::Mid));
}
