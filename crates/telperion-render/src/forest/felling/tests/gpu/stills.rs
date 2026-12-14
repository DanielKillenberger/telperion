//! The stills of `forest-physical-felling`, on a hillside of the valley.
use telperion_core::math::Vec3;

use super::{camera, forest, heroes, rendered, run};
use crate::{
    forest::{
        felling::{tests::oak, FellCut, FellState},
        renderer::ForestRenderer,
        TreePlacement,
    },
    Camera, Gpu,
};

/// Renders the spec's stills into the directory `STILLS` names:
/// `STILLS=.flow/evidence/forest-physical-felling cargo test ... -- --ignored`.
#[test]
#[ignore]
fn felling_stills() {
    use crate::landscape::{landscape_scene_row, landscape_terrain, terrain_height, ROOT_SINK};
    let dir = std::env::var("STILLS").expect("STILLS names the directory the stills go to");
    let gpu = pollster::block_on(Gpu::request(None)).expect("an adapter");
    let tree = oak();
    let height = tree.1.bounds.max.y;
    // The first place along the valley's flank that slopes like a hillside.
    let grade = |x: f64, z: f64| {
        let dx = terrain_height(x + 1.0, z) - terrain_height(x - 1.0, z);
        let dz = terrain_height(x, z + 1.0) - terrain_height(x, z - 1.0);
        (-0.5 * dx, -0.5 * dz)
    };
    let (x, z) = (0..200)
        .map(|k| (30.0 + f64::from(k), 20.0))
        .find(|&(x, z)| (0.14..0.3).contains(&grade(x, z).0.hypot(grade(x, z).1)))
        .expect("a hillside");
    let (gx, gz) = grade(x, z);
    let down = Vec3::new(gx, 0.0, gz).normalized();
    let across = Vec3::new(-down.z, 0.0, down.x);
    let stand = |p: Vec3, yaw: f64| {
        TreePlacement::new(
            Vec3::new(p.x, terrain_height(p.x, p.z) - ROOT_SINK, p.z),
            yaw,
        )
    };
    let foot = Vec3::new(x, 0.0, z);
    let at = [
        stand(foot, 0.7),
        stand(
            foot + down * (0.62 * height) + across * (0.22 * height),
            1.1,
        ),
        stand(foot - down * (0.5 * height) - across * (0.9 * height), 2.4),
    ];
    let mut forest = forest(gpu, &tree, &at);
    forest.set_scene(landscape_scene_row());
    forest
        .set_terrain(Some(&landscape_terrain(&[])))
        .expect("terrain");
    forest.set_ground_height(Some(Box::new(terrain_height)));
    forest.set_tier_policy(heroes());
    let base = at[0].position;
    let middle = base + down * (0.4 * height) + Vec3::Y * (0.35 * height);
    let wide = camera(
        middle + across * (1.9 * height) + Vec3::Y * (0.25 * height),
        middle,
    );
    let behind = base - down * 2.1 + across * 1.3 + Vec3::Y * 2.3;
    let close = camera(behind, base + down * 0.5 + Vec3::Y * 0.5);
    let size = (1280, 720);
    let save = |forest: &mut ForestRenderer, view: &Camera, name: &str| {
        let still = rendered(forest, view, size);
        let path = std::path::Path::new(&dir).join(name);
        crate::write_png(&path, &still).expect("still written");
    };
    forest.set_wind_time(1.0);
    rendered(&mut forest, &wide, size);

    forest
        .fell_tree(0, FellCut::default(), wide.position)
        .expect("felled");
    let mut clock = 1.0;
    let tilted = |f: &ForestRenderer| f.felling_states()[0].tilt_rad >= 40.0_f64.to_radians();
    let early = run(&mut forest, &mut clock, 1, tilted);
    save(&mut forest, &wide, "mid-fall.png");
    let lying = |f: &ForestRenderer| f.fell_state(0) == FellState::Resting;
    let peak = early.max(run(&mut forest, &mut clock, 1, lying));
    let state = forest.felling_states()[0];
    println!(
        "stills: grade {:.3}, rest tilt {:.1} deg, neighbour peak {peak:.2} deg ({early:.2} by 40 deg)",
        gx.hypot(gz),
        state.rest_tilt_rad.to_degrees()
    );
    let settled = |f: &ForestRenderer| f.wind_time > 12.0;
    run(&mut forest, &mut clock, 1, settled);
    save(&mut forest, &wide, "resting-log.png");
    save(&mut forest, &close, "cut-face.png");
    assert_eq!(forest.clear_fallen_logs(), 1);
    save(&mut forest, &wide, "stump-only.png");
}
