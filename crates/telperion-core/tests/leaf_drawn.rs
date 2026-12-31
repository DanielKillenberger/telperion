//! What a crown carries of leaf is what the leaf drawn of it covers: as much,
//! where its leaves lie apart, and more where they lie over one another.
//!
//! The grower counts a tree's leaf, shades the crown with it and pays for it.
//! Until 28 Dec 2026 the needles that found no twig were dropped in silence:
//! a Scots pine of 12 years lost a quarter of its own.
#![cfg(feature = "geometry")]
use std::sync::atomic::{AtomicUsize, Ordering};
use telperion_core::{
    pipeline::{self, executor, FieldRequest, Request},
    presets, Family,
};

/// The least share of its leaf a tree draws, and the most: a leaf too many
/// is as untrue as one too few.
const LEAST: f64 = 0.98;
const MOST: f64 = 1.02;
/// The ages asked for, and how many trees of each, held to the bar together. A
/// limb bears its leaf on the mean of many, and a young tree has few: from tree
/// to tree the share strays by up to .026 at five years and .011 at twelve (one
/// standard deviation, the pine and the maple), so the mean of these by .005.
const AGES: [(f64, u32); 5] = [(100., 1), (60., 1), (30., 1), (12., 8), (5., 24)];
const THREADS: usize = 4;

#[path = "over_seeds/mod.rs"]
mod over_seeds;
use over_seeds::{over_seeds, UNDER_ONE};

/// The share drawn of the leaf that so many trees of `id` carry at `age`; none
/// for a palm, whose fronds stand at its top and not on shoots.
fn share(id: &str, (age, trees): (f64, u32)) -> Option<f64> {
    let mut family = presets::by_identity(id).unwrap();
    family.age = age;
    let own = family.skeleton.seed;
    let (mut drawn, mut carried) = (0., 0.);
    for more in 0..trees {
        family.skeleton.seed = own + more;
        let tree = executor::grow(&family).unwrap().expansion().unwrap();
        let leaf = tree.leaf_area().unwrap()?;
        drawn += leaf.drawn * leaf.cover;
        carried += leaf.carried * leaf.share;
    }
    Some(drawn / carried)
}

#[test]
fn every_shipped_species_draws_the_leaf_it_carries() {
    // The oldest first: they take longest, and none is left for the end.
    let trees: Vec<_> = AGES
        .iter()
        .flat_map(|&age| presets::CATALOGUE.iter().map(move |row| (row.1, age)))
        .collect();
    let next = AtomicUsize::new(0);
    let work = || {
        let mut told = Vec::new();
        while let Some(&(id, age)) = trees.get(next.fetch_add(1, Ordering::Relaxed)) {
            told.extend(share(id, age).map(|share| (id, age, share)));
        }
        told
    };
    let told: Vec<_> = std::thread::scope(|scope| {
        let hands: Vec<_> = (0..THREADS).map(|_| scope.spawn(work)).collect();
        hands.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });
    let bare: std::collections::BTreeSet<_> = trees
        .iter()
        .filter(|&&(id, age)| !told.iter().any(|t| (t.0, t.1) == (id, age)))
        .map(|&(id, _)| id)
        .collect();
    assert!(
        bare.iter().eq(["date-palm"].iter()),
        "no leafy shoots: {bare:?}"
    );
    let strayed: Vec<_> = told
        .iter()
        .filter(|(.., share)| !(LEAST..=MOST).contains(share))
        .map(|(id, (age, _), share)| format!("{id} at {age}: {share:.3}"))
        .collect();
    assert!(
        strayed.is_empty(),
        "leaf left out or added:\n{}",
        strayed.join("\n")
    );
}

/// Between two species a shoot changes by degree: a pair of needles a hair
/// short of two is still a pair, and a crown that begins to stand fronds still
/// bears its leaves by the shoot. Until 28 Dec 2026 such a pine took 74 % more
/// shoots, and such a spruce 68 times as many.
#[test]
fn a_first_step_moves_neither_the_leaf_nor_its_shoots() {
    let area = |family: &Family| {
        let tree = executor::grow(family).unwrap().expansion().unwrap();
        tree.leaf_area().unwrap().unwrap()
    };
    let singles = |family: &mut Family| family.canopy.leaflet_count -= 1e-6;
    let fronds = |family: &mut Family| family.canopy.rosette_fronds += 1e-4;
    let spines = |family: &mut Family| family.canopy.acanthophylls += 1e-5;
    let steps: [(&str, &dyn Fn(&mut Family)); 4] = [
        ("scots-pine", &spines),
        ("scots-pine", &singles),
        ("scots-pine", &fronds),
        ("norway-spruce", &fronds),
    ];
    for (id, step) in steps {
        let mut family = presets::by_identity(id).unwrap();
        family.age = 12.;
        let own = area(&family);
        step(&mut family);
        let near = area(&family);
        let leaf = near.drawn / own.drawn - 1.;
        let shoots = near.placed as f64 / own.placed as f64 - 1.;
        println!("{id}: leaf {leaf:.5}, shoots {shoots:.5}");
        assert!(leaf.abs() < 0.01, "{id}: its leaf moves by {leaf}");
        assert!(shoots.abs() < 0.01, "{id}: its shoots move by {shoots}");
    }
    // A willow's short twigs hold back many of its shoots, and a limb takes one
    // more or less by a hair: 21 of 24 moved by under 1 %, the worst by 1.4 %,
    // before shoots differed in strength, and 21 since, the worst by 1.7 %.
    // Its leaf stays.
    let willow = |seed| {
        let mut family = presets::by_identity("weeping-willow").unwrap();
        (family.age, family.skeleton.seed) = (12., seed);
        let own = area(&family);
        fronds(&mut family);
        let near = area(&family);
        let leaf = near.drawn / own.drawn - 1.;
        assert!(leaf.abs() < 0.01, "willow {seed}: its leaf moves by {leaf}");
        (near.placed as f64 / own.placed as f64 - 1.).abs() / 0.01
    };
    over_seeds("a willow's shoots at a first step", 24, UNDER_ONE, willow).holds(17, 2.8);
}

/// A bundle of one needle that becomes two, the first of them a spine, is as
/// much leaf at every count between: the same leaf stands on as many shoots.
#[test]
fn a_leaflet_that_begins_adds_its_own_leaf_and_no_more() {
    let placed = |leaflets: f64| {
        let mut family = presets::by_identity("scots-pine").unwrap();
        family.age = 12.;
        family.canopy.leaflet_count = leaflets;
        (
            family.canopy.acanthophylls,
            family.canopy.acanthophyll_length,
        ) = (1., 0.1);
        let tree = executor::grow(&family).unwrap().expansion().unwrap();
        let leaf = tree.leaf_area().unwrap().unwrap();
        let share = leaf.drawn * leaf.cover / (leaf.carried * leaf.share);
        assert!((LEAST..=MOST).contains(&share), "{leaflets}: {share:.3}");
        leaf.placed as f64
    };
    let told = [1., 1.02, 1.09, 1.091, 1.4, 1.99, 2.].map(|n| (n, placed(n)));
    println!("{told:?}");
    for pair in told.windows(2) {
        let moved = pair[1].1 / pair[0].1 - 1.;
        assert!(moved.abs() < 0.05, "{pair:?} moves by {moved:.3}");
    }
}

/// The field reads where a tree's leaves are and not how many: its plan
/// reckons with a leaf of nominal size, so its total is from a sixth less than
/// what is placed to ten times that. What a cell holds of all the leaves is
/// right. On eight cells a side the two are 1 to 12 % apart at 30 years, the
/// willow the most, whose plan strews a hanging twig's leaves about it; leaves
/// strewn evenly over the crown's cells would be 62 to 70 %.
#[test]
fn the_field_holds_each_cells_share_of_the_leaves() {
    const N: u32 = 8;
    let apart = |id: &str| {
        let mut family = presets::by_identity(id).unwrap();
        family.age = 30.;
        let request = Request {
            leaves: true,
            field: Some(FieldRequest {
                n: N,
                limb_order: None,
            }),
            ..Request::default()
        };
        let built = pipeline::build(&family, request).unwrap().outputs;
        let (field, placed) = (built.field.unwrap(), built.leaves.unwrap().instances);
        let frame = field.frame;
        let mut held = vec![0.; field.cells.len()];
        for leaf in &placed.leaves {
            let at = (placed.reference.position(*leaf) - frame.origin) / frame.cell;
            let [x, y, z] = [at.x, at.y, at.z].map(|v| (v.max(0.) as usize).min(N as usize - 1));
            held[x + N as usize * (y + N as usize * z)] += 1. / placed.len() as f64;
        }
        let planned: f64 = field.cells.iter().map(|c| c.leaves).sum();
        assert!(planned > 0., "{id}: the field plans no leaf");
        let off = held.iter().zip(&field.cells);
        off.map(|(own, c)| (own - c.leaves / planned).abs())
            .sum::<f64>()
            / 2.
    };
    let told: Vec<_> = presets::CATALOGUE
        .iter()
        .map(|r| (r.1, apart(r.1)))
        .collect();
    println!("{told:.3?}");
    let strayed: Vec<_> = told.iter().filter(|(_, off)| !(*off <= 0.15)).collect();
    assert!(
        strayed.is_empty(),
        "the field misplaces leaves: {strayed:.3?}"
    );
}
