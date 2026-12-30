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
    let mut family = Family::default();
    family.age = 6.0;
    let full = Arc::new(mesh::drawn(&family).unwrap());
    for i in 0..trees {
        let side = if i % 2 == 0 { -2.0 } else { 2.0 };
        let at = TreePlacement::new(Vec3::new(side, 0.0, -2.0 * i as f64), 0.0);
        forest.add_tree_streaming(&full, &family, at).unwrap();
    }
    forest.set_tier_policy(TierPolicy {
        max_heroes: SLOTS,
        hero_px: 20.0,
        mid_px: 10.0,
        hero_hold: 0.8,
        hero_ramp: 0.25,
        hero_ramp_rate: RATE,
        prewarm: 0.5,
        ..TierPolicy::default()
    });
    Some(forest)
}

/// Draws from `z`, handing in every detail that is wanted.
fn draw(forest: &mut ForestRenderer, z: f64) {
    let camera = Camera {
        position: Vec3::new(0.0, 2.0, z),
        target: Vec3::new(0.0, 2.0, z - 10.0),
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
