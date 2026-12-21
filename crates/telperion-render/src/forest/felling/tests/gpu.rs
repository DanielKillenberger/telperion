//! Felling through the forest renderer, on a real adapter: the hinge in the
//! descriptor, the neighbour's limbs under the falling crown, the trees a
//! fall promotes, and the stills of `forest-physical-felling`.
use telperion_core::{math::Vec3, mesh, Family};

use super::{bend_deg, oak};
use crate::{
    forest::{
        felling::{FellCut, FellState, FellingSummary},
        renderer::ForestRenderer,
        ForestTier, TierPolicy, TreePlacement,
    },
    headless::Still,
    wind::Contact,
    Camera, Gpu, SceneRow, FIELD_OF_VIEW, STILL_FORMAT,
};

mod regrown;
mod stills;

const FRAME: f64 = 1.0 / 60.0;

fn camera(eye: Vec3, target: Vec3) -> Camera {
    Camera {
        position: eye,
        target,
        field_of_view: FIELD_OF_VIEW,
        near: 0.2,
        far: 1200.0,
    }
}

fn heroes() -> TierPolicy {
    TierPolicy {
        forced: Some(ForestTier::Hero),
        hero_ramp: 1.0,
        hero_ramp_rate: 1.0,
        ..TierPolicy::default()
    }
}

/// The valley page's policy: sixteen Heroes from 220 px, gliding in.
fn valley() -> TierPolicy {
    TierPolicy {
        max_heroes: 16,
        hero_px: 220.0,
        mid_px: 150.0,
        mid_prefix: 0.3,
        far_prefix: 0.08,
        horizon_prefix: 0.015,
        hero_hold: 0.80,
        mid_hold: 0.85,
        hero_ramp: 0.25,
        hero_ramp_rate: 0.06,
        prewarm: 0.50,
        ..TierPolicy::default()
    }
}

fn forest(gpu: Gpu, tree: &(Family, mesh::TreeMesh), at: &[TreePlacement]) -> ForestRenderer {
    let mut forest = ForestRenderer::new(gpu, STILL_FORMAT);
    for &placement in at {
        forest
            .add_tree(&tree.1, &tree.0, placement)
            .expect("oak placed");
    }
    forest.set_scene(SceneRow::default());
    forest
}

/// Steps the fall one frame at a time, the wind clock with it, until
/// `done`, and returns the most tree `watched` was bent on the way.
fn run(
    forest: &mut ForestRenderer,
    clock: &mut f64,
    watched: usize,
    done: impl Fn(&ForestRenderer) -> bool,
) -> f64 {
    let mut peak = 0.0_f64;
    for _ in 0..3600 {
        if done(forest) {
            return peak;
        }
        forest.step_felling(FRAME);
        *clock += FRAME;
        forest.set_wind_time(*clock as f32);
        let slot = forest.hero_pool.get(watched).expect("a resident hero");
        peak = peak.max(bend_deg(slot.wind.poses()));
    }
    panic!("the fall did not get there in a minute");
}

fn rendered(forest: &mut ForestRenderer, view: &Camera, size: (u32, u32)) -> Still {
    let still = forest.render(view, size.0, size.1).expect("a frame");
    assert!(forest.frame_error().is_none(), "{:?}", forest.frame_error());
    still
}

#[test]
fn a_felled_tree_turns_on_its_hinge_and_whips_its_neighbour() {
    let Ok(gpu) = pollster::block_on(Gpu::request(None)) else {
        return;
    };
    let tree = oak();
    let height = tree.1.bounds.max.y;
    let beside = Vec3::new(0.62 * height, 0.0, 0.22 * height);
    let at = [
        TreePlacement::new(Vec3::ZERO, 0.7),
        TreePlacement::new(beside, 1.1),
    ];
    let view = camera(Vec3::new(4.0, 6.0, 30.0), Vec3::new(4.0, 4.0, 0.0));
    let mut forest = forest(gpu, &tree, &at);
    forest.set_tier_policy(heroes());
    forest.set_wind_time(1.0);
    rendered(&mut forest, &view, (320, 180));
    let standing = forest.trees[0].world_bounds;
    assert_eq!(forest.fell_state(0), FellState::Standing);
    assert_eq!(forest.gpu_table.trees()[0].fell, [0.0; 4]);

    let cut = FellCut {
        aim: [1.0, 0.0],
        ..FellCut::default()
    };
    assert!(forest
        .fell_tree(0, cut, view.position)
        .expect("tree 0 stands"));
    assert!(!forest.fell_tree(0, cut, view.position).expect("cut once"));
    assert!(forest.fell_tree(9, cut, view.position).is_err());
    let no_cut = FellCut {
        height_m: 0.0,
        ..cut
    };
    assert!(forest.fell_tree(1, no_cut, view.position).is_err());

    let mut clock = 1.0;
    let tilted = |f: &ForestRenderer| f.felling_states()[0].tilt_rad >= 40.0_f64.to_radians();
    let early = run(&mut forest, &mut clock, 1, tilted);
    let falling = FellingSummary {
        falling: 1,
        ..FellingSummary::default()
    };
    assert_eq!(forest.felling_summary(), falling);
    assert!((6..=8).contains(&forest.felling_contacts().len()));
    assert_eq!(forest.contacts.len(), forest.felling_contacts().len());
    let state = forest.felling_states()[0];
    let lane = forest.gpu_table.trees()[0].fell;
    assert_eq!((lane[2], lane[3]), (state.tilt_rad as f32, 0.6));
    assert!((lane[0].hypot(lane[1]) - 1.0).abs() < 1e-6, "a unit axis");
    rendered(&mut forest, &view, (320, 180));

    let lying = |f: &ForestRenderer| f.fell_state(0) == FellState::Resting;
    let peak = early.max(run(&mut forest, &mut clock, 1, lying));
    assert!(forest.felling_contacts().is_empty() && forest.contacts.is_empty());
    let own = forest.hero_pool.get(0).expect("a resident hero");
    assert_eq!(
        bend_deg(own.wind.poses()),
        0.0,
        "no limb of the felled tree answers"
    );
    let lies = forest.trees[0].world_bounds;
    assert!(lies.max.x > standing.max.x + 0.5 * height, "{lies:?}");
    assert!(
        lies.max.y < standing.max.y,
        "the log lies lower than it stood"
    );
    assert_eq!(forest.bounds.map(|b| b.max.x), Some(lies.max.x));

    let settled = |f: &ForestRenderer| f.wind_time > 20.0;
    run(&mut forest, &mut clock, 1, settled);
    let slot = forest.hero_pool.get(1).expect("a resident hero");
    let left = bend_deg(slot.wind.poses());
    println!("forest neighbour limb deflection: peak {peak:.2} deg, {left:.3} deg at rest");
    assert!(peak > 3.0, "the neighbour bends {peak} degrees");
    assert!(
        left < 0.05 * peak,
        "it springs back: {left} of {peak} degrees"
    );

    assert_eq!(forest.clear_fallen_logs(), 1);
    assert!(!forest.set_tree_stump_only(0), "cleared once");
    assert_eq!(forest.fell_state(0), FellState::StumpOnly);
    assert!(forest.gpu_table.trees()[0].fell[2] < 0.0);
    let stump = forest.trees[0].world_bounds;
    assert!((stump.max.y - 0.6).abs() < 1e-9, "{stump:?}");
    rendered(&mut forest, &view, (320, 180));
    assert!(forest
        .pick_tree(view.position, Vec3::new(-4.0, -5.0, -30.0))
        .is_none());
    forest.clear();
    assert!(forest.felling_states().is_empty());
}

#[test]
fn the_log_is_drawn_lying_where_the_fall_put_it() {
    let Ok(gpu) = pollster::block_on(Gpu::request(None)) else {
        return;
    };
    // Fixed camera and silhouette crop from the original felling study.
    let mut family = crate::controls::family(telperion_core::presets::Preset::OregonWhiteOak);
    family.age = 20.;
    let tree = (family.clone(), mesh::drawn(&family).unwrap());
    let view = camera(Vec3::new(0.0, 4.0, 34.0), Vec3::new(0.0, 4.0, 0.0));
    let mut forest = forest(gpu, &tree, &[TreePlacement::new(Vec3::ZERO, 0.7)]);
    let size = (320, 180);
    let standing = rendered(&mut forest, &view, size);
    let pick = forest
        .pick_tree(view.position, Vec3::new(0.0, -2.0, -34.0))
        .expect("the tree is picked");
    assert_eq!(pick.index, 0);
    assert!((28.0..34.0).contains(&pick.distance), "{pick:?}");
    assert!((pick.point - view.position).length() - pick.distance < 1e-9);

    let cut = FellCut {
        aim: [1.0, 0.0],
        ..FellCut::default()
    };
    forest.fell_tree(0, cut, view.position).expect("felled");
    while forest.fell_state(0) == FellState::Falling {
        forest.step_felling(FRAME);
    }
    let lying = rendered(&mut forest, &view, size);
    forest.clear_fallen_logs();
    let stump = rendered(&mut forest, &view, size);

    // Columns left of the trunk, and right of it where the log lies.
    let changed = |a: &Still, b: &Still, columns: std::ops::Range<usize>| {
        let differs = |p: usize| a.rgba[4 * p..4 * p + 4] != b.rgba[4 * p..4 * p + 4];
        let row = |y: usize| {
            columns
                .clone()
                .filter(move |x| differs(y * 320 + x))
                .count()
        };
        (0..180).map(row).sum::<usize>()
    };
    let (left, right) = (
        changed(&stump, &lying, 0..150),
        changed(&stump, &lying, 170..320),
    );
    // Centered spray roll and per-blade pose place the age-20 oak's fallen
    // silhouette right at ~400 px on the 320x180 frame with 0 px on the left.
    assert!(
        right >= 350 && right > 8 * left.max(1),
        "log: {left} left, {right} right"
    );
    let gone = changed(&standing, &stump, 0..320);
    assert!(gone > 400, "the standing tree is gone: {gone} pixels");
}

#[test]
fn a_fall_promotes_the_trees_within_its_reach() {
    let Ok(gpu) = pollster::block_on(Gpu::request(None)) else {
        return;
    };
    let tree = oak();
    let height = tree.1.bounds.max.y;
    let at = [
        TreePlacement::new(Vec3::ZERO, 0.0),
        TreePlacement::new(Vec3::new(0.7 * height, 0.0, 0.0), 1.1),
        TreePlacement::new(Vec3::new(-6.0 * height, 0.0, 0.0), 2.2),
    ];
    let view = camera(Vec3::new(0.0, 12.0, 160.0), Vec3::new(0.0, 4.0, 0.0));
    let mut forest = forest(gpu, &tree, &at);
    rendered(&mut forest, &view, (320, 180));
    let tiers = |f: &ForestRenderer| f.trees.iter().map(|t| t.last_tier).collect::<Vec<_>>();
    assert!(
        !tiers(&forest).contains(&ForestTier::Hero),
        "{:?}",
        tiers(&forest)
    );

    forest
        .fell_tree(0, FellCut::default(), view.position)
        .expect("felled");
    assert_eq!(
        forest.felling_states()[0].aim,
        [0.0, -1.0],
        "away from the eye"
    );
    forest.step_felling(FRAME);
    rendered(&mut forest, &view, (320, 180));
    let now = tiers(&forest);
    assert_eq!((now[0], now[1]), (ForestTier::Hero, ForestTier::Hero));
    assert_ne!(now[2], ForestTier::Hero, "the far tree is out of reach");
    assert!(forest.hero_pool.get(1).is_some());
}

/// The page's trees stream their Hero meshes in: a fall asks for the ones
/// in its reach, and they are promoted once their meshes arrive. Under the
/// valley's policy a tree this small on screen glides in from no detail at
/// all, yet its limbs are drawn bending from the first blow.
#[test]
fn a_fall_streams_in_the_heroes_within_its_reach() {
    let Ok(gpu) = pollster::block_on(Gpu::request(None)) else {
        return;
    };
    let (family, built) = oak();
    let height = built.bounds.max.y;
    let mut forest = ForestRenderer::new(gpu, STILL_FORMAT);
    for x in [0.0, 0.7 * height, -6.0 * height] {
        let at = TreePlacement::new(Vec3::new(x, 0.0, 0.0), 1.1);
        forest
            .add_tree_streaming(&built, &family, at)
            .expect("oak placed");
    }
    forest.set_scene(SceneRow::default());
    forest.set_tier_policy(valley());
    let view = camera(Vec3::new(0.0, 12.0, 160.0), Vec3::new(0.0, 4.0, 0.0));
    let size = (320, 180);
    for _ in 0..600 {
        if forest.trees.iter().all(|t| t.spawn_blend >= 0.999) {
            break;
        }
        rendered(&mut forest, &view, size);
    }
    assert!(
        forest.wanted_heroes(&view, size).is_empty(),
        "too far to want"
    );
    let small = forest.trees[1].norm_px;
    assert!(small < 121.0, "under the Hero glide's start: {small} px");

    let cut = FellCut {
        aim: [1.0, 0.0],
        ..FellCut::default()
    };
    forest.fell_tree(0, cut, view.position).expect("felled");
    assert_eq!(forest.wanted_heroes(&view, size), vec![0, 1]);
    let full = std::sync::Arc::new(built);
    forest.submit_hero_mesh(0, full.clone()).expect("queued");
    forest.submit_hero_mesh(1, full).expect("queued");
    let mut clock = 1.0;
    let (mut peak, mut promoted, mut drawn_bent) = (0.0_f64, false, 0);
    while forest.fell_state(0) == FellState::Falling {
        forest.step_felling(FRAME);
        clock += FRAME;
        forest.set_wind_time(clock as f32);
        rendered(&mut forest, &view, size);
        let slot = forest.hero_pool.get(1);
        peak = peak.max(slot.map_or(0.0, |s| bend_deg(s.wind.poses())));
        promoted |= forest.trees[1].last_tier == ForestTier::Hero;
        assert_ne!(forest.trees[2].last_tier, ForestTier::Hero);
        if slot.is_some_and(|s| s.wind.contact_moved()) {
            // What the shaders read: the limb range and the limb wind's share.
            let [_, limbs, blend, _] = forest.gpu_table.trees()[1].wind_meta;
            assert!(limbs > 0.0 && blend > 0.0, "{limbs} limbs at {blend}");
            drawn_bent += 1;
        }
    }
    assert!(promoted, "the neighbour was drawn in detail under the fall");
    assert!(drawn_bent > 30, "its bent limbs drawn {drawn_bent} frames");
    assert!(forest.hero_pool.get(2).is_none(), "the far tree did not");
    assert!(forest.wanted_heroes(&view, size).is_empty());
    assert!(peak > 3.0, "the streamed neighbour bends {peak} degrees");
}

#[test]
fn clearing_the_forest_mid_fall_leaves_no_fall_pressing() {
    let Ok(gpu) = pollster::block_on(Gpu::request(None)) else {
        return;
    };
    let tree = oak();
    let at = [
        TreePlacement::new(Vec3::ZERO, 0.0),
        TreePlacement::new(Vec3::new(8.0, 0.0, 0.0), 1.1),
    ];
    let mut forest = forest(gpu, &tree, &at);
    let own = Contact::new([40.0, 2.0, 0.0], 1.0, [0.0, 0.0, 1.0]).expect("a contact");
    forest.set_contacts(&[own]);
    forest
        .fell_tree(0, FellCut::default(), Vec3::new(0.0, 2.0, 30.0))
        .expect("felled");
    for _ in 0..30 {
        forest.step_felling(FRAME);
    }
    assert!(forest.contacts.len() > 1 && !forest.felling_contacts().is_empty());

    forest.clear();
    assert_eq!(forest.contacts, vec![own], "only the caller's own contact");
    assert!(forest.felling_contacts().is_empty());
    assert_eq!(forest.felling_summary(), FellingSummary::default());
}
