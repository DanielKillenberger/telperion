//! What a crown carries of leaf is what is drawn of it.
//!
//! The grower counts a tree's leaf, shades the crown with it and pays for it.
//! Until 28 Dec 2026 the needles that found no twig were dropped in silence:
//! a Scots pine of 12 years lost a quarter of its own.
#![cfg(feature = "geometry")]
use std::sync::atomic::{AtomicUsize, Ordering};
use telperion_core::{pipeline::executor, presets, Family};

/// The least share of its leaf a tree draws, and the most: a leaf too many
/// is as untrue as one too few.
const LEAST: f64 = 0.98;
const MOST: f64 = 1.02;
const AGES: [f64; 5] = [100., 60., 30., 12., 5.];
const THREADS: usize = 4;

/// The share drawn of the leaf `id` carries at `age`; none for a palm, whose
/// fronds stand at its top and not on shoots.
fn share(id: &str, age: f64) -> Option<f64> {
    let mut family = presets::by_identity(id).unwrap();
    family.age = age;
    let tree = executor::grow(&family).unwrap().expansion().unwrap();
    let leaf = tree.leaf_area().unwrap()?;
    Some(leaf.drawn / (leaf.carried * leaf.share))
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
        .map(|(id, age, share)| format!("{id} at {age}: {share:.3}"))
        .collect();
    assert!(
        strayed.is_empty(),
        "leaf left out or added:\n{}",
        strayed.join("\n")
    );
}

/// A row that steps by a whole number changes what one placement holds, a
/// shoot or a lone leaf, two needles or one, and never the leaf of the tree.
#[test]
fn a_first_step_keeps_the_leaf() {
    let area = |family: &Family| {
        let tree = executor::grow(family).unwrap().expansion().unwrap();
        tree.leaf_area().unwrap().unwrap()
    };
    let singles = |family: &mut Family| family.canopy.leaflet_count -= 1e-6;
    let fronds = |family: &mut Family| family.canopy.rosette_fronds += 1e-4;
    let steps: [(&str, &dyn Fn(&mut Family)); 4] = [
        ("scots-pine", &singles),
        ("scots-pine", &fronds),
        ("norway-spruce", &fronds),
        ("weeping-willow", &fronds),
    ];
    for (id, step) in steps {
        let mut family = presets::by_identity(id).unwrap();
        family.age = 12.;
        let own = area(&family);
        step(&mut family);
        let near = area(&family);
        let moved = near.drawn / own.drawn - 1.;
        assert_ne!(near.placed, own.placed, "{id}: no whole number moved");
        assert!(moved.abs() < 0.01, "{id}: its leaf moves by {moved}");
    }
}
