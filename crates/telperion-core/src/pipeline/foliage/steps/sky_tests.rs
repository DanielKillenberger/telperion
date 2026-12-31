//! What a leaf or a shoot covers of its own leaf.
use super::{cover, seen_from};
use crate::{
    blend::centroid,
    math::Vec3,
    params,
    pipeline::foliage::{build_element, Element, ElementParams},
    presets::Family,
};
use rayon::prelude::*;

/// The leaf or the shoot a tree of `family` is drawn with.
fn drawn(mut family: Family) -> Element {
    family.age = 3.;
    let grown = crate::pipeline::executor::grow(&family).unwrap();
    grown.expansion().unwrap().element().clone()
}

/// `e` leaning over by `lean` and turned by `turn`.
fn turned(mut e: Element, lean: f64, turn: f64) -> Element {
    for p in &mut e.positions {
        *p = p.rotate(Vec3::X, lean).rotate(Vec3::Y, turn);
    }
    e
}

#[test]
fn a_flat_leaf_covers_all_of_its_leaf_however_it_stands() {
    let flat = ElementParams {
        connector_length: 1e-6,
        cup: 0.,
        curl: 0.,
        lobe_count: 5,
        axial_segments: 40,
        cross_segments: 8,
        ..Family::default().element
    };
    for lobes in [0., 0.6] {
        let leaf = build_element(ElementParams {
            lobe_depth: lobes,
            ..flat
        })
        .unwrap();
        for (lean, turn) in [(0., 0.), (0.7, 0.3), (1.57, 1.), (2.2, 2.9)] {
            let share = cover(&turned(leaf.clone(), lean, turn));
            assert!((share - 1.).abs() < 0.01, "lobes {lobes}: {share}");
        }
    }
}

/// Narrower than a cell of the grid, a leaf is still seen, and by degree.
#[test]
fn a_leaf_as_thin_as_a_thread_covers_all_of_its_leaf() {
    for width in [
        0.0005, 0.002, 0.004, 0.004_33, 0.006, 0.008_15, 0.008_2, 0.02,
    ] {
        let blade = build_element(ElementParams {
            card: true,
            length: 1.,
            width,
            cup: 0.,
            curl: 0.,
            ..Family::default().element
        });
        let blade = blade.unwrap();
        for (lean, turn) in [(0., 0.), (0.7, 0.3), (2.2, 2.9)] {
            let share = cover(&turned(blade.clone(), lean, turn));
            assert!((share - 1.).abs() < 0.01, "{width} m wide: {share}");
        }
    }
}

/// Two lobed leaves crossing on one another let the sky through their gaps.
#[test]
fn a_gap_between_lobes_hides_nothing() {
    let lobed = ElementParams {
        connector_length: 1e-6,
        cup: 0.,
        curl: 0.,
        lobe_count: 5,
        lobe_depth: 0.6,
        axial_segments: 40,
        cross_segments: 8,
        ..Family::default().element
    };
    let one = build_element(lobed).unwrap();
    let mut two = one.clone();
    let count = one.positions.len() as u32;
    let across = |p: &Vec3| p.rotate(Vec3::Z, 0.6) + Vec3::new(0., 0., 1e-4);
    two.positions.extend(one.positions.iter().map(across));
    two.coords.extend_from_slice(&one.coords);
    two.indices.extend(one.indices.iter().map(|i| i + count));
    // Counted from the front on a fine lattice, by the outline itself.
    let cut = crate::pipeline::foliage::margin::Cut::of(&one).unwrap();
    let sky = super::Sky::over(&two.positions, &two.indices);
    let hides = |e: &Element| {
        let cut = (Some(&cut), &e.coords[..]);
        sky.hidden_by(&e.positions, &e.indices, cut)
    };
    let share = cover(&two);
    let known = hides(&two) / (2. * hides(&one));
    assert!((share - known).abs() < 0.02, "{share} for {known}");
    let whole = |e: &Element| sky.hidden(&e.positions, &e.indices);
    let filled = whole(&two) / (2. * whole(&one));
    assert!(
        (filled - known).abs() > 0.03,
        "the gaps tell nothing: {filled}"
    );
}

#[test]
fn a_leaf_behind_another_covers_nothing_more() {
    let one = build_element(Family::default().element).unwrap();
    let mut two = one.clone();
    two.indices.extend_from_slice(&one.indices);
    let share = cover(&two) / cover(&one);
    assert!((share - 0.5).abs() < 1e-9, "{share}");
}

#[test]
fn few_directions_see_what_many_do() {
    for (_, id, ..) in params::CATALOGUE {
        let e = drawn(params::by_identity(id).unwrap());
        let (few, many) = (cover(&e), seen_from(&e, 240));
        assert!((few - many).abs() < 0.01, "{id}: {few} for {many}");
    }
}

/// How much of its own leaf the drawn leaf covers `t` of the way from a spruce
/// to a beech, where the crown covers what it grew.
fn crown_covers(t: f64) -> f64 {
    let [spruce, beech] =
        ["norway-spruce", "european-beech"].map(|id| params::by_identity(id).unwrap());
    let mut family = centroid(&[(&spruce, 1. - t), (&beech, t)]).unwrap();
    family.age = 3.;
    // A limb bears its leaf on the mean of many, and a tree so young has few.
    // From tree to tree the share strays by up to .055 in needle shoots and
    // .021 in blades (one standard deviation), so the mean of so many by
    // under .004; over 480 trees it closes on 1.
    let own = family.skeleton.seed;
    let trees: Vec<_> = (0..if t < 0.355 { 240_u32 } else { 48 })
        .into_par_iter()
        .map(|more| {
            let mut family = family.clone();
            family.skeleton.seed = own + more;
            let grown = crate::pipeline::executor::grow(&family).unwrap();
            grown.expansion().unwrap().leaf_area().unwrap().unwrap()
        })
        .collect();
    let drawn: f64 = trees.iter().map(|leaf| leaf.drawn * leaf.cover).sum();
    let covers = drawn / trees.iter().map(|leaf| leaf.carried).sum::<f64>();
    assert!((covers - 1.).abs() < 0.01, "{t}: {covers}");
    trees[0].cover
}

#[test]
fn a_crown_covers_what_it_grew_while_its_shoots_bear_needles() {
    for t in [0., 0.1, 0.2] {
        crown_covers(t);
    }
}

/// Between a needle and a broad leaf the shoot turns into single blades, which
/// hide much less of each other. The crown closes alike on both sides of that.
#[test]
fn a_crown_covers_what_it_grew_all_the_way_from_needles_to_blades() {
    let shares = [0.3, 0.35, 0.36, 0.4, 0.7, 1.].map(crown_covers);
    // The walk crossed the switch, or it showed nothing.
    assert!(shares[1] < 0.3 && shares[2] > 0.9, "{shares:?}");
}
