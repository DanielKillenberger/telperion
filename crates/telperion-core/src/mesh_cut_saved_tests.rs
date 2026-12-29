//! A cut tree grown again is the tree the player saw.
use super::*;
use crate::presets::{self, Family};
use crate::surface::{Curve, Saw};
use std::collections::HashMap;

/// All that lies above `y`.
fn above(y: f64) -> Solid {
    Solid::from_world([0.0; 3], 0.0, &[([0.0, y, 0.0], [0.0, -1.0, 0.0])])
}

/// How many of `a` have none of `b` within `near` metres.
fn alone(a: &[Vec3], b: &[Vec3], near: f64) -> usize {
    let cell = |p: Vec3| [p.x, p.y, p.z].map(|v| (v / near).floor() as i64);
    let mut grid = HashMap::<[i64; 3], Vec<Vec3>>::new();
    for &p in b {
        grid.entry(cell(p)).or_default().push(p);
    }
    let found = |p: Vec3| {
        let [x, y, z] = cell(p);
        let by = |k: i64| [k / 9 - 1, k / 3 % 3 - 1, k % 3 - 1];
        (0..27).map(by).any(|[i, j, k]| {
            let there = grid.get(&[x + i, y + j, z + k]);
            there.is_some_and(|there| there.iter().any(|q| q.distance(p) < near))
        })
    };
    a.iter().filter(|&&p| !found(p)).count()
}

/// What stands of the leaves of `tree`, of `age`, once `cuts` have gone through
/// it one after the other, and the limbs the last ends: as it was parted, and
/// as it is built again.
fn cut(mut tree: StandingTree, age: f64, cuts: &[f64]) -> [(Vec<Vec3>, Curve); 2] {
    let tool = CutTool::CHAINSAW;
    let mut limbs = None;
    for &height in cuts {
        let severed = tree.cut(&above(height), &tool).unwrap();
        limbs = severed.map(|severed| severed.limbs);
    }
    for &height in cuts {
        tree.session.cut_with(&above(height), &tool).unwrap();
    }
    let detail = pipeline::Detail::FULL;
    let again = tree.session.mesh_with_detail(age, detail, None);
    let again = again.unwrap().0;
    let parted = &tree.mesh.foliage.instances;
    let stand = (0..parted.len()).filter(|&k| tree.leaves[k].is_some());
    let leaves = &again.foliage.instances;
    let leaves = (0..leaves.len()).map(|k| leaves.position(k)).collect();
    [
        (stand.map(|k| parted.position(k)).collect(), limbs.unwrap()),
        (leaves, again.curve),
    ]
}

/// Each leaf of `again` stands where one of `parted` does, and the other way
/// round, but for two in a thousand. One at the very end of a sawn twig may go
/// either way.
fn same(parted: &[Vec3], again: &[Vec3]) {
    let (new, lost) = (alone(again, parted, 1e-3), alone(parted, again, 1e-3));
    let (was, is) = (parted.len(), again.len());
    println!("  {was} leaves, {is} again, {new} new, {lost} lost");
    let few = 1 + was / 500;
    assert!(was.abs_diff(is) <= 1 && new <= few && lost <= few);
}

/// The area of each cut face, in cm².
fn faces(curve: &Curve) -> Vec<f64> {
    let ends = curve.saws.iter().filter(|saw| saw.years > 0);
    let slant = |saw: &Saw| saw.plane.normal.dot(saw.axis);
    ends.map(|saw| std::f64::consts::PI * (100.0 * saw.radius).powi(2) / slant(saw))
        .collect()
}

fn birch(age: f64) -> Family {
    let mut family = presets::by_identity("silver-birch").unwrap();
    family.age = age;
    family.skeleton.seed = 7;
    family
}

/// The birch the spec was measured on, with its own wood and with stiff wood.
#[test]
fn a_cut_tree_grown_again_has_the_leaves_and_the_faces_it_had() {
    for (height, stiff) in [
        (3.46, true),
        (1.3, true),
        (3.46, false),
        (3.4371843, false),
        (1.3, false),
    ] {
        let mut family = birch(20.0);
        if stiff {
            family.traits.wood.moe_gpa = 40.0;
            family.traits.wood.rho_green = 100.0;
        }
        println!("{height} m, stiff {stiff}");
        let tree = StandingTree::grow(family).unwrap();
        let [(parted, ends), (again, curve)] = cut(tree, 20.0, &[height]);
        same(&parted, &again);
        let (cut, shown) = (faces(&ends), faces(&curve));
        let [all, now] = [&cut, &shown].map(|f| f.iter().sum::<f64>());
        let (faces, left) = (cut.len(), shown.len());
        println!("  {faces} faces of {all:.1} cm2, {left} of {now:.1}");
        assert!((now / all - 1.0).abs() < 0.05, "{now} cm2 for {all}");
        // A twig that ends within the face of a thicker limb shows none.
        assert!(left <= faces && left + 3 >= faces, "{left} for {faces}");
    }
}

#[test]
fn a_tree_cut_twice_grown_again_has_the_leaves_it_had() {
    for (id, cuts) in [
        ("norway-spruce", [8.0, 5.0]),
        ("oregon-white-oak", [5.0, 3.5]),
        ("scots-pine", [6.0, 4.0]),
    ] {
        let mut family = presets::by_identity(id).unwrap();
        family.age = 25.0;
        println!("{id}");
        let tree = StandingTree::grow(family).unwrap();
        let [(parted, _), (again, _)] = cut(tree, 25.0, &cuts);
        assert!(parted.len() > 100);
        same(&parted, &again);
    }
}

/// A limb an earlier year cut bears on what stands of it what it bore.
#[test]
fn a_tree_cut_again_in_a_later_year_has_the_leaves_it_had() {
    let mut session = GrowthSession::begin(birch(22.0)).unwrap();
    session.grow_to(20.0).unwrap();
    session.cut_with(&above(3.46), &CutTool::CHAINSAW).unwrap();
    session.grow_to(22.0).unwrap();
    let tree = StandingTree::of(session, 22.0).unwrap();
    let [(parted, _), (again, _)] = cut(tree, 22.0, &[3.3]);
    same(&parted, &again);
}

/// At its birthday a cherry is not in full leaf, and its wood stands higher by
/// the leaf that is not there: a few millimetres less where a cut took some.
/// The cut itself is made on the tree as it hangs in summer.
#[test]
fn a_cherry_not_in_full_leaf_is_cut_and_grown_again() {
    let mut family = presets::by_identity("yoshino-cherry").unwrap();
    family.age = 25.0;
    let tree = StandingTree::grow(family).unwrap();
    let [(parted, _), (again, _)] = cut(tree, 25.0, &[4.0, 2.5]);
    let (new, lost) = (alone(&again, &parted, 1e-2), alone(&parted, &again, 1e-2));
    let (was, is) = (parted.len(), again.len());
    println!("{was} leaves, {is} again, {new} new, {lost} lost");
    let few = was / 50;
    assert!(was > 100 && was.abs_diff(is) <= few && new <= few && lost <= 2 * few);
}

/// Every face of `again` that lies where `parted` has one, and how many times
/// as wide it is.
fn widths(parted: &Curve, again: &Curve) -> Vec<f64> {
    let sawn = |curve: &Curve| -> Vec<Saw> {
        let saws = curve.saws.iter().filter(|saw| saw.years > 0);
        saws.cloned().collect()
    };
    let shown = sawn(parted);
    let of = |saw: &Saw| {
        let beside = |at: &&Saw| at.centre.distance(saw.centre) < 1e-3;
        let was = shown.iter().find(beside)?;
        Some(saw.radius / was.radius)
    };
    sawn(again).iter().filter_map(of).collect()
}

/// A twig sawn in its first internode is drawn from inside its limb.
#[test]
fn a_sawn_twig_grown_again_is_as_thick_as_it_was() {
    for (id, age, height) in [
        ("weeping-willow", 15.0, 2.594),
        ("silver-birch", 20.0, 4.376),
        ("scots-pine", 25.0, 3.574),
    ] {
        let mut family = presets::by_identity(id).unwrap();
        (family.age, family.skeleton.seed) = (age, 11);
        let tree = StandingTree::grow(family).unwrap();
        let [(_, ends), (_, curve)] = cut(tree, age, &[height]);
        let (cut, wide) = (faces(&ends).len(), widths(&ends, &curve));
        let off = wide.iter().map(|w| (w - 1.0).abs()).fold(0.0, f64::max);
        println!("{id}: {} of {cut} faces, {off:.4} off at most", wide.len());
        assert!(cut > 20 && wide.len() + 3 >= cut, "{id}");
        assert!(off < 0.03, "{id}: {off}");
    }
}
