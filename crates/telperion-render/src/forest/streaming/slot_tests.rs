//! Near trees' detail where fewer slots are left than trees that ask.
use std::sync::Arc;

use telperion_core::{math::Vec3, mesh, Family};

use super::tests::forest;
use crate::{
    forest::{ForestRenderer, TreePlacement},
    Camera, TierPolicy,
};

const SLOTS: usize = 6;
const TREES: usize = 24;
const RATE: f32 = 1.0 / 36.0;

/// An avenue of one young tree every 2 metres, each with its detail at hand.
fn avenue(trees: usize) -> Option<ForestRenderer> {
    let mut forest = forest()?;
    plant(&mut forest, 0..trees);
    forest.set_tier_policy(policy(20.0));
    Some(forest)
}

fn plant(forest: &mut ForestRenderer, places: std::ops::Range<usize>) {
    let mut family = Family::default();
    family.age = 6.0;
    let full = Arc::new(mesh::drawn(&family).unwrap());
    for i in places {
        let side = if i % 2 == 0 { -2.0 } else { 2.0 };
        let at = TreePlacement::new(Vec3::new(side, 0.0, -2.0 * i as f64), 0.0);
        forest.add_tree_streaming(&full, &family, at).unwrap();
    }
}

fn policy(hero_px: f64) -> TierPolicy {
    TierPolicy {
        max_heroes: SLOTS,
        hero_px,
        mid_px: 10.0,
        hero_hold: 0.8,
        hero_ramp: 0.25,
        hero_ramp_rate: RATE,
        prewarm: 0.5,
        ..TierPolicy::default()
    }
}

/// Draws from `z`, handing in every detail that is wanted.
fn draw(forest: &mut ForestRenderer, z: f64) {
    look(forest, z, -10.0);
}

/// Draws from `z` toward what lies `ahead` metres on along the avenue.
fn look(forest: &mut ForestRenderer, z: f64, ahead: f64) {
    let camera = Camera {
        position: Vec3::new(0.0, 2.0, z),
        target: Vec3::new(0.0, 2.0, z + ahead),
        field_of_view: 48.0,
        near: 0.1,
        far: 300.0,
    };
    let mut family = Family::default();
    family.age = 6.0;
    for id in forest.wanted_heroes(&camera, (256, 144)) {
        let full = Arc::new(mesh::drawn(&family).unwrap());
        forest.submit_hero_mesh(id, full).unwrap();
    }
    forest.render(&camera, 256, 144).unwrap();
}

#[test]
fn walking_past_trees_brings_detail_in_with_the_way_and_not_at_a_slot() {
    let Some(mut forest) = avenue(TREES) else {
        return;
    };
    for _ in 0..60 {
        draw(&mut forest, 12.0);
    }
    let blends = |forest: &ForestRenderer| -> Vec<f32> {
        forest.trees.iter().map(|t| t.detail_blend).collect()
    };
    let start = blends(&forest);
    assert_eq!(start[0], 1.0, "the nearest is whole: {start:?}");
    assert!(start[SLOTS] == 0.0, "{start:?}");
    let mut before = start;
    let mut slot_since = [None; TREES];
    let mut waits = Vec::new();
    for picture in 0..700 {
        draw(&mut forest, 12.0 - 0.03 * f64::from(picture));
        let now = blends(&forest);
        for id in SLOTS..TREES {
            let step = (now[id] - before[id]).abs();
            assert!(step <= RATE + 1e-6, "tree {id} moved by {step}");
            if forest.hero_pool.get(id).is_none() {
                continue;
            }
            let since = *slot_since[id].get_or_insert(picture);
            if now[id] == 1.0 && before[id] < 1.0 {
                waits.push(picture - since);
            }
        }
        before = now;
    }
    // The fade alone takes 36 pictures; the way to the tree takes longer.
    assert!(waits.len() >= 2, "{waits:?} pictures to full detail");
    assert!(waits.iter().all(|&w| w > 90), "{waits:?} pictures");
}

#[test]
fn trees_that_all_have_a_slot_show_all_their_detail() {
    let Some(mut forest) = avenue(SLOTS) else {
        return;
    };
    for _ in 0..60 {
        draw(&mut forest, 12.0);
    }
    for tree in &forest.trees {
        assert_eq!((tree.slot_share, tree.detail_blend), (1.0, 1.0));
    }
}

/// A tree drawn from its own mesh takes a slot only from `hero_px` on, so
/// below that it leaves the slots to the trees behind it.
#[test]
fn trees_too_small_for_a_slot_take_no_detail_from_one_behind_them() {
    let Some(mut forest) = forest() else {
        return;
    };
    let mut family = Family::default();
    family.age = 3.0;
    let small = mesh::drawn(&family).unwrap();
    for i in 0..SLOTS + 2 {
        let at = Vec3::new(i as f64 - 3.5, 0.0, 0.0);
        let at = TreePlacement::new(at, 0.0);
        forest.add_tree(&small, &family, at).unwrap();
    }
    family.age = 20.0;
    let tall = mesh::drawn(&family).unwrap();
    let at = TreePlacement::new(Vec3::new(0.0, 0.0, -6.0), 0.0);
    let tall = forest.add_tree(&tall, &family, at).unwrap();
    // Sizes first, with no tree near enough for a slot it would then hold.
    forest.set_tier_policy(policy(1e9));
    draw(&mut forest, 12.0);
    let size = |id: usize| forest.trees[id].norm_px;
    let largest = (0..tall).map(size).fold(0.0, f64::max);
    let smallest = (0..tall).map(size).fold(f64::MAX, f64::min);
    let hero_px = 1.1 * largest;
    assert!(size(tall) > 1.3 * hero_px, "{} at {hero_px}", size(tall));
    assert!(smallest > 0.6 * hero_px, "{smallest} at {hero_px}");
    forest.set_tier_policy(policy(hero_px));
    for _ in 0..60 {
        draw(&mut forest, 12.0);
    }
    assert_eq!(forest.trees[tall].slot_share, 1.0);
}

#[test]
fn a_cleared_forest_leaves_nothing_of_its_edge_to_the_next() {
    let Some(mut forest) = avenue(TREES) else {
        return;
    };
    for _ in 0..60 {
        draw(&mut forest, 12.0);
    }
    assert_eq!(forest.trees[SLOTS].slot_share, 0.0);
    forest.clear();
    plant(&mut forest, SLOTS..SLOTS + 1);
    draw(&mut forest, 12.0);
    assert_eq!(forest.trees[0].slot_share, 1.0);
}

#[test]
fn a_tree_looked_away_from_has_its_detail_when_the_eye_turns_back() {
    let Some(mut forest) = avenue(SLOTS) else {
        return;
    };
    for _ in 0..60 {
        draw(&mut forest, 12.0);
    }
    for _ in 0..5 {
        look(&mut forest, 12.0, 10.0);
    }
    assert_eq!(forest.trees[0].detail_blend, 0.0, "it is out of view");
    draw(&mut forest, 12.0);
    for tree in &forest.trees {
        assert_eq!((tree.hero_blend, tree.detail_blend), (1.0, 1.0));
    }
}

/// One whose detail came onto the card in the picture it came into view with
/// has shown little of it, so it gives its slot to a nearer one soon.
#[test]
fn a_tree_new_to_the_card_comes_in_little_by_little() {
    let Some(mut forest) = avenue(SLOTS) else {
        return;
    };
    // The first picture is whole at once whatever it shows.
    look(&mut forest, 12.0, 10.0);
    look(&mut forest, 12.0, 10.0);
    draw(&mut forest, 12.0);
    draw(&mut forest, 12.0);
    let shown = forest.trees.iter().map(|tree| tree.detail_blend);
    let most = shown.fold(0.0, f32::max);
    assert!(most > 0.0 && most < 0.1, "{most}");
}
