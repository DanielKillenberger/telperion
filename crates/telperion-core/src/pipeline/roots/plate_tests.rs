//! A tree whose wood cannot pay for the plate its species strives for gets the
//! plate it can pay for, by degree
//! (`a-tree-grows-the-root-plate-its-wood-can-pay-for`).
use super::*;
use crate::{
    pipeline::{build, Request},
    tree::NodeKind,
    Family,
};

/// Twelve points of the tree space count of 27 Dec 2026 that were refused for
/// their root plate, four of each of its three ways of drawing.
fn refused() -> Vec<Family> {
    let text = include_str!("../../../tests/refused_root_plates.json");
    let points: Vec<serde_json::Value> = serde_json::from_str(text).unwrap();
    points
        .iter()
        .map(|p| crate::params::parse(p).unwrap())
        .collect()
}

#[test]
fn points_once_refused_for_their_plate_grow_inside_their_wood() {
    let points = refused();
    assert_eq!(points.len(), 12);
    for (i, family) in points.iter().enumerate() {
        let built = build(family, Request::mesh()).unwrap_or_else(|e| panic!("point {i}: {e}"));
        let tree = &built.skeleton.tree;
        let roots = roots_volume(&tree.roots, &flat_ground);
        // These points mix in the palm. Fronds join the tree after its roots and
        // hold no wood for them.
        let mut stem = tree.clone();
        for n in &mut stem.nodes {
            if n.kind != NodeKind::Structural {
                (n.start_radius, n.radius) = (0.0, 0.0);
            }
        }
        let wood = family.traits.wood.coarse_root_ratio * shoot_volume(&stem);
        assert!(
            roots > 0.99 * wood && roots <= wood,
            "point {i}: {roots} of {wood}"
        );
    }
}
