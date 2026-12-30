//! Every run of a tree's wood faces the way it grows. The renderers draw wood
//! from outside alone, so a run whose frame is mirrored would show its far wall
//! from within, and its near one not at all.
use super::*;
use crate::presets::{self, Family};

/// No ring of a trunk faces down its trunk, and no more than half the ring ends
/// of another run do: a hard bend can turn one ring past a right angle to a
/// span beside it, a mirrored run turns them all.
fn runs_forward(name: &str, curve: &Curve) {
    assert!(!curve.runs.is_empty(), "{name}: no wood");
    for (i, run) in curve.runs.iter().enumerate() {
        let (mut spans, mut back) = (0, 0);
        for [a, b] in curve.run_points(run).array_windows() {
            let way = b.centre - a.centre;
            if way.length() > 1e-9 {
                spans += 1;
                let faces = [a, b].map(|p| p.normal.cross(p.binormal).dot(way));
                back += faces.iter().filter(|f| **f <= 0.0).count();
            }
        }
        let most = if run.trunk { 0 } else { spans };
        assert!(
            back <= most,
            "{name}: run {i}, {back} of {spans} spans' ends"
        );
    }
}

fn trees() -> impl Iterator<Item = (String, Family)> {
    let ids = presets::CATALOGUE.iter().map(|row| row.1);
    ids.flat_map(|id| {
        [1.0, 4.0, 25.0].map(|age| {
            let mut family = presets::by_identity(id).unwrap();
            family.age = age;
            (format!("{id} at {age}"), family)
        })
    })
}

#[test]
fn the_wood_of_every_tree_faces_the_way_it_grows() {
    for (name, family) in trees() {
        runs_forward(&name, &crate::mesh::drawn(&family).unwrap().curve);
    }
}

/// A stump, and a trunk with few limbs or none left to it: the tree grown with
/// the cut, and the ends a game lays on the tree it holds.
#[test]
fn what_a_saw_leaves_faces_the_way_it_grew() {
    let tool = CutTool::CHAINSAW;
    for (name, family) in trees().filter(|(_, f)| f.age > 1.0) {
        let age = family.age;
        let mut grown = GrowthSession::begin(family.clone()).unwrap();
        grown.grow_to(age).unwrap();
        for y in [2.0, 0.5, 0.1] {
            let name = format!("{name}, sawn at {y} m");
            let above = Solid::from_world([0.0; 3], 0.0, &[([0.0, y, 0.0], [0.0, -1.0, 0.0])]);
            grown.cut_with(&above, &tool).unwrap();
            runs_forward(&name, &grown.drawn(age).unwrap().curve);
            let mut held = StandingTree::grow(family.clone()).unwrap();
            if let Some(cut) = held.cut(&above, &tool).unwrap() {
                runs_forward(&name, &cut.limbs);
            }
        }
    }
}
