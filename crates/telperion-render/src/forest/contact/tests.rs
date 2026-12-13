use telperion_core::{math::Vec3, mesh, presets::Preset};

use super::local_contacts;
use crate::{
    forest::{renderer::ForestRenderer, ForestTier, TierPolicy, TreePlacement},
    wind::{Contact, LimbPose, WindSolver},
    Camera, Gpu, SceneRow, FIELD_OF_VIEW, STILL_FORMAT,
};

const A: (f64, f64, f64) = (0.0, 0.0, 0.0);
const B: (f64, f64, f64) = (26.0, 3.0, 1.1);

fn oak() -> mesh::TreeMesh {
    let mut oak = Preset::OregonWhiteOak.parameters();
    oak.age = 20.0;
    mesh::drawn(&oak).expect("oak drawn")
}

fn placement((x, z, yaw): (f64, f64, f64)) -> TreePlacement {
    TreePlacement::new(Vec3::new(x, 0.0, z), yaw)
}

fn bytes(poses: &[LimbPose]) -> Vec<u8> {
    bytemuck::cast_slice(poses).to_vec()
}

/// A world-space sphere on tree A's longest first-order bough, 80 % out,
/// pushing across it. Tree A stands at the origin unrotated, so its local
/// rest poses are world positions.
fn contact_on_a(poses: &[LimbPose]) -> Contact {
    let p = poses
        .iter()
        .filter(|p| p.dir[3] == 0.65)
        .min_by(|a, b| a.base_rest[3].total_cmp(&b.base_rest[3]))
        .expect("a first-order bough");
    let at = |k: usize| p.base_rest[k] + 0.8 * p.dir[k] / p.base_rest[3];
    let across = [-p.dir[2], 0.0, p.dir[0]];
    Contact::new([at(0), at(1), at(2)], 0.5, across).unwrap()
}

#[test]
fn a_world_contact_moves_only_the_tree_it_reaches() {
    let built = oak();
    let make = || {
        let mut s = WindSolver::default();
        s.set_tree(&built.curve, built.motion, built.bounds, None, None);
        s
    };
    let (mut a, mut b, mut a_plain, mut b_plain) = (make(), make(), make(), make());
    let world = [contact_on_a(a.poses())];
    for strength in [0.6, 0.0] {
        for k in 1..=180 {
            let t = k as f32 / 60.0;
            a.set_contacts(&local_contacts(&placement(A), &world));
            b.set_contacts(&local_contacts(&placement(B), &world));
            for s in [&mut a, &mut b, &mut a_plain, &mut b_plain] {
                s.advance_lagged(t, 0.0, strength, 0.4, 0.5);
            }
        }
        assert_ne!(bytes(a.poses()), bytes(a_plain.poses()), "tree A is pushed");
        assert_eq!(
            bytes(b.poses()),
            bytes(b_plain.poses()),
            "tree B sways as before"
        );
    }
}

#[test]
fn the_largest_world_push_on_a_turned_tree_keeps_its_poses_finite() {
    let built = oak();
    let mut s = WindSolver::default();
    s.set_tree(&built.curve, built.motion, built.bounds, None, None);
    let rest = bytes(s.poses());
    // Turned an eighth of a turn, the push's local x is sqrt(2) f32::MAX.
    let turned = placement((0.0, 0.0, std::f64::consts::FRAC_PI_4));
    let world = [Contact::new([0.0, 6.0, 0.0], 30.0, [f32::MAX, 0.0, f32::MAX]).unwrap()];
    s.set_contacts(&local_contacts(&turned, &world));
    for k in 1..=60 {
        s.advance(k as f32 / 60.0, 0.0, 0.0, 0.0);
    }
    assert_ne!(bytes(s.poses()), rest, "the push moves the tree");
    let floats: &[f32] = bytemuck::cast_slice(s.poses());
    assert!(
        floats.iter().all(|v| v.is_finite()),
        "every pose stays finite"
    );
}

fn forest(gpu: Gpu, built: &mesh::TreeMesh, wind_strength: f64) -> ForestRenderer {
    let mut family = Preset::OregonWhiteOak.parameters();
    family.age = 20.0;
    let mut forest = ForestRenderer::new(gpu, STILL_FORMAT);
    for at in [A, B] {
        forest
            .add_tree(built, &family, placement(at))
            .expect("oak placed");
    }
    forest.set_scene(SceneRow {
        wind_strength,
        wind_gust: 0.5,
        wind_direction: 35.0,
        ..Default::default()
    });
    forest.set_tier_policy(TierPolicy {
        forced: Some(ForestTier::Hero),
        hero_ramp: 1.0,
        hero_ramp_rate: 1.0,
        ..Default::default()
    });
    forest.set_wind_time(1.0);
    forest.render(&CAM, 320, 180).expect("heroes promoted");
    forest
}

const CAM: Camera = Camera {
    position: Vec3::new(13.0, 8.0, 34.0),
    target: Vec3::new(13.0, 5.0, 1.0),
    field_of_view: FIELD_OF_VIEW,
    near: 0.2,
    far: 400.0,
};

#[test]
fn forest_contacts_push_tree_a_and_leave_tree_b_bit_identical() {
    let (Ok(g1), Ok(g2)) = (
        pollster::block_on(Gpu::request(None)),
        pollster::block_on(Gpu::request(None)),
    ) else {
        return;
    };
    let built = oak();
    let (mut pushed, mut plain) = (forest(g1, &built, 0.6), forest(g2, &built, 0.6));
    let poses = |f: &ForestRenderer, id: usize| {
        bytes(f.hero_pool.get(id).expect("resident hero").wind.poses())
    };
    let start_b = poses(&plain, 1);
    let world = contact_on_a(bytemuck::cast_slice(&poses(&pushed, 0)));
    for k in 1..=90 {
        pushed.set_contacts(&[world]);
        let t = 1.0 + k as f32 / 60.0;
        pushed.set_wind_time(t);
        plain.set_wind_time(t);
    }
    assert_ne!(poses(&pushed, 0), poses(&plain, 0), "tree A is pushed");
    assert_eq!(
        poses(&pushed, 1),
        poses(&plain, 1),
        "tree B sways as before"
    );
    assert_ne!(poses(&plain, 1), start_b, "tree B is swaying in the wind");
}

#[test]
fn in_calm_only_the_pushed_tree_opens_its_sway_in_the_shaders() {
    let Ok(gpu) = pollster::block_on(Gpu::request(None)) else {
        return;
    };
    let built = oak();
    let mut forest = forest(gpu, &built, 0.0);
    let limb_count = |f: &ForestRenderer, id: usize| f.gpu_table.trees()[id].wind_meta[1];
    assert_eq!((limb_count(&forest, 0), limb_count(&forest, 1)), (0.0, 0.0));
    forest.render(&CAM, 320, 180).expect("still frame");
    assert!(forest.shadow_cached(), "a still forest reuses its shadows");
    let poses = forest.hero_pool.get(0).expect("resident hero").wind.poses();
    let rest = bytes(poses);
    let world = contact_on_a(poses);
    for k in 1..=30 {
        forest.set_contacts(&[world]);
        forest.set_wind_time(1.0 + k as f32 / 60.0);
    }
    forest.render(&CAM, 320, 180).expect("pushed frame");
    assert!(
        limb_count(&forest, 0) > 0.0,
        "the pushed tree carries its limbs"
    );
    assert_eq!(limb_count(&forest, 1), 0.0, "the calm neighbour stays shut");
    assert!(!forest.shadow_cached(), "the push redraws the shadows");

    // A calm scene change while the push holds leaves the bough where it is.
    let pushed = bytes(forest.hero_pool.get(0).expect("resident hero").wind.poses());
    assert_ne!(pushed, rest);
    forest.set_scene(SceneRow {
        sun_elevation: 20.0,
        ..*forest.scene()
    });
    let after = bytes(forest.hero_pool.get(0).expect("resident hero").wind.poses());
    assert_eq!(after, pushed, "the scene change keeps the push");
}
