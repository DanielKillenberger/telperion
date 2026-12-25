//! Near trees whose sway steps elsewhere, against ones that step here.
use std::sync::{Arc, OnceLock};

use telperion_core::{
    math::Vec3,
    mesh::{self, TreeMesh},
    Family,
};

use super::NearWindSolvers;
use crate::{
    forest::{ForestRenderer, ForestTier, TierPolicy, TreePlacement},
    wind::Contact,
    Camera, Gpu, SceneRow, STILL_FORMAT,
};

const CAM: Camera = Camera {
    position: Vec3::new(0.0, 4.0, 24.0),
    target: Vec3::new(0.0, 3.0, 0.0),
    field_of_view: 48.0,
    near: 0.1,
    far: 200.0,
};
const FRAME: f32 = 1.0 / 60.0;

fn tree() -> &'static (Family, Arc<TreeMesh>) {
    static TREE: OnceLock<(Family, Arc<TreeMesh>)> = OnceLock::new();
    TREE.get_or_init(|| {
        let mut family = Family::default();
        family.age = 12.0;
        let built = Arc::new(mesh::drawn(&family).expect("grown"));
        (family, built)
    })
}

/// Two streamed trees asked near, their details handed in.
fn forest(wind_strength: f64) -> Option<ForestRenderer> {
    let gpu = pollster::block_on(Gpu::request(None)).ok()?;
    let (family, built) = tree();
    let mut forest = ForestRenderer::new(gpu, STILL_FORMAT);
    forest.set_tier_policy(TierPolicy {
        forced: Some(ForestTier::Hero),
        ..Default::default()
    });
    forest.set_scene(SceneRow {
        wind_strength,
        wind_gust: 0.5,
        wind_direction: 35.0,
        ..Default::default()
    });
    for x in [-3.0, 3.0] {
        let at = TreePlacement::new(Vec3::new(x, 0.0, 0.0), 0.7);
        let id = forest
            .add_tree_streaming(built, family, at)
            .expect("stands");
        forest.submit_hero_mesh(id, built.clone()).expect("queued");
    }
    Some(forest)
}

fn picture(forest: &mut ForestRenderer) -> Vec<u8> {
    forest.render(&CAM, 320, 180).expect("drawn").rgba
}

/// Carries one request to `solvers` and back; whether there was one.
fn carry(forest: &mut ForestRenderer, solvers: &mut NearWindSolvers) -> bool {
    let Some(request) = forest.near_wind_request().expect("written") else {
        return false;
    };
    let answer = solvers.answer(&request).expect("answered");
    forest.near_wind_reply(&answer).expect("taken");
    true
}

fn poses(forest: &ForestRenderer, id: usize) -> Vec<u8> {
    let wind = &forest.hero_pool.get(id).expect("resident").wind;
    let twigs: &[u8] = bytemuck::cast_slice(wind.twigs());
    [bytemuck::cast_slice(wind.poses()), twigs].concat()
}

#[test]
fn a_sway_stepped_away_draws_the_picture_of_one_stepped_here() {
    let (Some(mut here), Some(mut away)) = (forest(0.6), forest(0.6)) else {
        return;
    };
    let mut solvers = NearWindSolvers::default();
    away.send_near_wind_away();
    away.set_wind_time(1.0);
    here.set_wind_time(1.0);
    // Without a pose no tree goes near, however often it is drawn.
    for _ in 0..3 {
        picture(&mut away);
        assert!(away.hero_pool.is_empty() && away.has_pending_heroes());
    }
    for _ in 0..2 {
        assert!(carry(&mut away, &mut solvers));
        picture(&mut away);
    }
    assert_eq!((away.hero_pool.len(), solvers.len()), (2, 2));
    for _ in 0..5 {
        picture(&mut here);
    }
    for k in 1..=40 {
        let seconds = 1.0 + k as f32 * FRAME;
        here.set_wind_time(seconds);
        away.set_wind_time(seconds);
        assert!(!away.near_wind_settled());
        assert!(carry(&mut away, &mut solvers));
        assert!(away.near_wind_settled(), "one exchange settles a still");
        if k % 10 == 0 {
            assert!(picture(&mut here) == picture(&mut away), "picture {k}");
        }
        for id in 0..2 {
            assert!(poses(&here, id) == poses(&away, id), "tree {id} at {k}");
        }
    }
    assert!(!carry(&mut away, &mut solvers), "the clock stands");
}

#[test]
fn a_late_answer_covers_the_whole_time_and_one_is_under_way_at_most() {
    let Some(mut forest) = forest(0.6) else {
        return;
    };
    let mut solvers = NearWindSolvers::default();
    forest.send_near_wind_away();
    forest.set_wind_time(1.0);
    for _ in 0..3 {
        picture(&mut forest);
        carry(&mut forest, &mut solvers);
    }
    picture(&mut forest);
    let time = |f: &ForestRenderer| f.hero_pool.get(0).expect("resident").wind.time;
    let start = time(&forest);
    let request = {
        forest.set_wind_time(1.1);
        forest.near_wind_request().expect("written").expect("due")
    };
    let before = poses(&forest, 0);
    for k in 1..=30 {
        forest.set_wind_time(1.1 + k as f32 * FRAME);
        assert!(forest.near_wind_request().expect("held").is_none());
        picture(&mut forest);
    }
    assert!(poses(&forest, 0) == before, "it holds the pose it had");
    let answer = solvers.answer(&request).expect("answered");
    forest.near_wind_reply(&answer).expect("taken");
    assert!(
        forest.near_wind_reply(&answer).is_err(),
        "an answer counts once"
    );
    picture(&mut forest);
    assert!((time(&forest) - start - 0.1).abs() < 1e-4);
    assert!(carry(&mut forest, &mut solvers));
    picture(&mut forest);
    assert!((time(&forest) - start - 0.6).abs() < 1e-4);
}

#[test]
fn an_answer_for_a_tree_that_left_poses_no_other() {
    let Some(mut forest) = forest(0.6) else {
        return;
    };
    let mut solvers = NearWindSolvers::default();
    forest.send_near_wind_away();
    forest.set_wind_time(1.0);
    for _ in 0..3 {
        picture(&mut forest);
        carry(&mut forest, &mut solvers);
    }
    picture(&mut forest);
    forest.set_wind_time(1.1);
    let request = forest.near_wind_request().expect("written").expect("due");
    // Its slot empties and is asked for again while the answer is out.
    forest.hero_pool.remove(0);
    let (_, built) = tree();
    forest.submit_hero_mesh(0, built.clone()).expect("queued");
    picture(&mut forest);
    let answer = solvers.answer(&request).expect("answered");
    forest.near_wind_reply(&answer).expect("taken");
    picture(&mut forest);
    assert!(
        forest.hero_pool.get(0).is_none(),
        "it waits for a pose of its own"
    );
    assert!(carry(&mut forest, &mut solvers));
    picture(&mut forest);
    assert!(forest.hero_pool.get(0).is_some());
    assert_eq!(solvers.len(), 2, "the twin that left is gone");

    // An answer to a forest cleared since finds nobody.
    forest.set_wind_time(1.2);
    let request = forest.near_wind_request().expect("written").expect("due");
    forest.clear();
    let answer = solvers.answer(&request).expect("answered");
    forest.near_wind_reply(&answer).expect("taken");
    picture(&mut forest);
    assert!(forest.near_wind_settled() && forest.frame_error().is_none());
}

#[test]
fn in_calm_only_a_contact_asks_for_a_pose() {
    let Some(mut forest) = forest(0.0) else {
        return;
    };
    let mut solvers = NearWindSolvers::default();
    forest.send_near_wind_away();
    forest.set_wind_time(1.0);
    picture(&mut forest);
    assert_eq!(forest.hero_pool.len(), 2, "rest needs no answer");
    assert!(!carry(&mut forest, &mut solvers));

    let rest = poses(&forest, 0);
    let trunk = Contact::from_parts([-3.0, 2.0, 0.0, 1.5, 0.0, 0.0, 0.0]).expect("a sphere");
    let touches = |f: &ForestRenderer| f.hero_pool.get(0).expect("near").wind.contact_moved();
    let mut clock = 1.0;
    let mut step = |forest: &mut ForestRenderer, pressed: bool| {
        clock += FRAME;
        forest.set_contacts(&[trunk][..usize::from(pressed)]);
        forest.set_wind_time(clock);
        carry(forest, &mut solvers)
    };
    for _ in 0..30 {
        assert!(step(&mut forest, true));
    }
    let pressed = poses(&forest, 0);
    assert!(touches(&forest) && pressed != rest);
    let spent = (0..6_000).position(|_| !step(&mut forest, false));
    assert!(spent.is_some(), "it never came to rest");
    assert!(poses(&forest, 0) == rest && !touches(&forest));
}

#[test]
fn a_brief_press_bends_the_tree_though_its_answer_comes_after() {
    let Some(mut forest) = forest(0.0) else {
        return;
    };
    let mut solvers = NearWindSolvers::default();
    forest.send_near_wind_away();
    forest.set_wind_time(1.0);
    picture(&mut forest);
    let rest = poses(&forest, 0);
    let trunk = Contact::from_parts([-3.0, 2.0, 0.0, 1.5, 0.0, 0.0, 0.0]).expect("a sphere");
    forest.set_contacts(&[trunk]);
    forest.set_wind_time(1.0 + FRAME);
    let request = forest.near_wind_request().expect("written").expect("due");
    forest.set_contacts(&[]);
    forest.set_wind_time(1.0 + 2.0 * FRAME);
    picture(&mut forest);
    let answer = solvers.answer(&request).expect("answered");
    forest.near_wind_reply(&answer).expect("taken");
    assert!(poses(&forest, 0) != rest, "the press shows");
    assert!(!forest.near_wind_settled(), "it is of an earlier time");
    let spent = (3..6_000).position(|k| {
        forest.set_wind_time(1.0 + k as f32 * FRAME);
        !carry(&mut forest, &mut solvers)
    });
    assert!(spent.is_some() && poses(&forest, 0) == rest, "it recovers");
}

#[test]
fn an_answer_does_not_step_a_tree_that_sways_here() {
    let (Some(mut alone), Some(mut beside)) = (forest(0.6), forest(0.6)) else {
        return;
    };
    // Both trees near before the wind goes away: they go on swaying here.
    let mut solvers = NearWindSolvers::default();
    for forest in [&mut alone, &mut beside] {
        forest.set_wind_time(1.0);
        for _ in 0..3 {
            picture(forest);
        }
    }
    beside.send_near_wind_away();
    beside.hero_pool.remove(1);
    let (_, built) = tree();
    beside.submit_hero_mesh(1, built.clone()).expect("queued");
    for k in 1..=5 {
        for forest in [&mut alone, &mut beside] {
            forest.set_wind_time(1.0 + k as f32 * FRAME);
            picture(forest);
        }
        carry(&mut beside, &mut solvers);
        picture(&mut beside);
    }
    assert!(solvers.len() == 1 && beside.hero_pool.len() == 2);
    assert!(poses(&alone, 0) == poses(&beside, 0));
}

#[test]
fn a_tree_pressed_on_its_way_in_waits_for_its_pose_past_the_release() {
    let Some(mut forest) = forest(0.0) else {
        return;
    };
    let mut solvers = NearWindSolvers::default();
    forest.send_near_wind_away();
    forest.set_wind_time(1.0);
    let press = |x| Contact::from_parts([x, 2.0, 0.0, 1.5, 0.0, 0.0, 0.0]).expect("a sphere");
    forest.set_contacts(&[press(-3.0), press(3.0)]);
    picture(&mut forest);
    let first = forest
        .hero_pool
        .staged
        .as_ref()
        .expect("on its way")
        .tree_id;
    let request = forest.near_wind_request().expect("written").expect("due");
    forest.set_contacts(&[]);
    forest.set_wind_time(1.0 + FRAME);
    picture(&mut forest);
    assert!(
        forest.hero_pool.get(first).is_none(),
        "its pose is on its way"
    );
    let answer = solvers.answer(&request).expect("answered");
    forest.near_wind_reply(&answer).expect("taken");
    picture(&mut forest);
    let near = &forest.hero_pool.get(first).expect("near").wind;
    let rest: &[u8] = bytemuck::cast_slice(near.limbs().poses());
    assert!(near.touched() && poses(&forest, first)[..rest.len()] != *rest);
}
