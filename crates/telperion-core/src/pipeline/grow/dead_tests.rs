//! Dead limbs that stand, and the living tree that knows nothing of them.
use super::carry::{read, write};
use super::convert::{tree_from_parts_with_env, SeasonPose};
use super::dead::{worn, DeadPiece};
use super::environment_tests::beyond;
use super::rest::Small;
use super::{GrowthSession, ModelConstants};
use crate::math::Vec3;
use crate::pipeline::surface::{Curve, CurveRun};
use crate::pipeline::{self, Built, Request};
use crate::presets::{Family, Preset};
use crate::tree::{Node, Tree};
use std::collections::{BTreeMap, BTreeSet};

fn family(preset: Preset, seed: u32, age: f64, years_per_cm: f64) -> Family {
    let mut family = preset.parameters();
    (family.skeleton.seed, family.age) = (seed, age);
    family.traits.form.dead_wood_years_per_cm = years_per_cm;
    family
}

fn session(family: &Family) -> GrowthSession {
    let traits = family.traits.to_traits();
    let seed = family.skeleton.seed.into();
    let mut session = GrowthSession::begin(traits, ModelConstants::default(), seed);
    session.grow_to(family.age as u32);
    session
}

fn built(family: &Family) -> Built {
    let request = Request {
        curve: true,
        leaves: true,
        ..Request::default()
    };
    pipeline::build(family, request).unwrap()
}

/// Trees that have given limbs up by the age they are shown at.
const TREES: [(Preset, u32, f64); 3] = [
    (Preset::ScotsPine, 1, 50.),
    (Preset::SilverBirch, 1, 40.),
    (Preset::OregonWhiteOak, 2, 60.),
];

/// How much dead wood stands, in metres of limb.
fn standing(tree: &Tree) -> f64 {
    let nodes = tree.nodes.iter().filter(|n| n.dead);
    let long = |n: &Node| {
        let on = &tree.nodes[n.parent.unwrap() as usize];
        if on.dead {
            on.position.distance(n.position)
        } else {
            0.0
        }
    };
    nodes.map(long).sum()
}

#[test]
fn the_living_tree_is_the_same_whatever_stands_dead_on_it() {
    for (preset, seed, age) in TREES {
        let with = |row| family(preset, seed, age, row);
        let (none, much) = (built(&with(0.)), built(&with(8.)));
        let [bare, tree] = [&none, &much].map(|b| &b.skeleton.tree);
        assert!(bare.nodes.iter().all(|n| !n.dead));
        assert!(
            standing(tree) > 0.,
            "{preset:?} has no dead limb to tell by"
        );
        let living: Vec<_> = tree.living().collect();
        assert!(living.iter().copied().eq(&bare.nodes), "{preset:?}: wood");
        assert!(tree.roots == bare.roots, "{preset:?}: roots");
        let [was, is] = [&none, &much].map(|b| b.outputs.curve.as_ref().unwrap());
        assert_eq!(was.height, is.height);
        let points = |curve: &Curve| -> Vec<_> {
            let runs = curve.runs.iter().filter(|r| !r.dead);
            let of = |r: &CurveRun| {
                let first = r.first as usize;
                format!("{:?}", &curve.points[first..first + r.count as usize])
            };
            runs.map(of).collect()
        };
        let (was, is) = (points(was), points(is));
        assert_eq!(was.len(), is.len(), "{preset:?}: runs");
        let other = was.iter().zip(&is).filter(|(a, b)| a != b).count();
        assert_eq!(other, 0, "{preset:?}: of {} runs", was.len());
        let leaves = |b: &Built| format!("{:?}", b.outputs.leaves);
        assert!(leaves(&none) == leaves(&much), "{preset:?}: leaves");
    }
}

#[test]
fn a_dead_limb_hangs_on_wood_and_is_no_wider_than_it() {
    for (preset, seed, age) in TREES {
        let tree = built(&family(preset, seed, age, 8.)).skeleton.tree;
        tree.validate_solved().unwrap();
        for i in (1..tree.nodes.len()).filter(|&i| tree.is_dead_foot(i)) {
            let foot = &tree.nodes[i];
            // On the axis of the wood it stands on, beside the joint it names.
            let on = foot.parent.unwrap() as usize;
            let near = |a: Vec3, b: Vec3| {
                let way = b - a;
                let t = (foot.position - a).dot(way) / way.dot(way).max(1e-18);
                foot.position.distance(a + way * t.clamp(0., 1.))
            };
            let below = tree.nodes[on].parent.map(|p| p as usize);
            let above = tree.living().filter(|n| n.parent == Some(on as u32));
            let at = tree.nodes[on].position;
            let mut gap = below.map_or(f64::MAX, |p| near(tree.nodes[p].position, at));
            for n in above {
                gap = gap.min(near(at, n.position));
            }
            assert!(gap < 1e-3, "{preset:?} {i}: {gap} m off its bearer");
        }
    }
}

/// The tree as it is drawn with `passed` of its last year gone.
fn drawn(session: &GrowthSession, family: &Family, passed: f64) -> Tree {
    let input = pipeline::GrowInput::of(family).unwrap();
    let season = SeasonPose {
        passed,
        ..SeasonPose::summer()
    };
    tree_from_parts_with_env(
        session.arena(),
        session.last_light(),
        &session.try_sag().unwrap(),
        session.committed(),
        session.traits(),
        &input,
        season,
        &[],
        session.committed_occluders(),
        None,
    )
    .unwrap()
}

#[test]
fn dead_wood_wears_through_the_turn_of_a_year_without_a_jump() {
    for (preset, seed, age) in TREES {
        let family = family(preset, seed, age, 6.);
        let mut session = session(&family);
        let whole = |s: &GrowthSession, passed| drawn(s, &family, passed);
        let steps = [0., 0.25, 0.5, 0.75, 1.].map(|at| standing(&whole(&session, at)));
        let wears = steps.windows(2).all(|w| w[1] <= w[0] + 1e-9);
        assert!(wears && steps[4] < steps[0], "{preset:?}: {steps:?} m");
        let before = whole(&session, 1.);
        let old: BTreeSet<u64> = session.arena().dead.iter().map(|p| p.key).collect();
        let living =
            |s: &GrowthSession| -> BTreeSet<u64> { s.arena().segs.iter().map(|s| s.key).collect() };
        let lived = living(&session);
        session.grow_to(age as u32 + 1);
        let after = whole(&session, 0.);
        let still = living(&session);
        // How far the nodes both years draw have moved, of the dead limbs that
        // stood already and of the living.
        let mut moved = [0.0f64; 2];
        let mut of = [0usize; 2];
        let at: BTreeMap<u64, &Node> = before
            .nodes
            .iter()
            .map(|n| (n.identity.birth_order(), n))
            .collect();
        for node in &after.nodes[1..] {
            let key = node.identity.birth_order();
            let Some(was) = at.get(&key).filter(|was| was.dead == node.dead) else {
                continue;
            };
            let known = if node.dead { &old } else { &lived };
            let both = (0..4).any(|n| known.contains(&key.wrapping_sub(n)));
            if both && (node.dead || still.contains(&key) || still.contains(&key.wrapping_sub(1))) {
                let k = usize::from(node.dead);
                of[k] += 1;
                moved[k] = moved[k].max(was.position.distance(node.position));
            }
        }
        assert!(
            of[1] > 0 && moved[1] <= moved[0].max(0.01),
            "{preset:?}: {moved:?}"
        );
    }
}

#[test]
fn a_longer_standing_time_only_adds_dead_wood_and_by_degree() {
    for (preset, seed, age) in TREES {
        let row = |row| standing(&built(&family(preset, seed, age, row)).skeleton.tree);
        assert_eq!(row(0.), 0.);
        let steps = [0.01, 2., 4., 4.01, 6., 8.].map(row);
        assert!(
            steps.windows(2).all(|w| w[0] <= w[1] + 1e-6),
            "{preset:?}: {steps:?}"
        );
        assert!(steps[0] <= 0.01 * steps[5], "{preset:?}: {steps:?}");
        assert!(
            steps[3] - steps[2] <= 0.02 * steps[5],
            "{preset:?}: {steps:?}"
        );
    }
}

#[test]
fn a_dead_limb_wears_back_from_its_thin_end_to_a_stub() {
    let taper = DeadPiece {
        on: 0,
        on_dead: false,
        onward: false,
        key: 1,
        year: 10,
        at: 0.5,
        off: [0.; 3],
        way: [0., 1., 0.],
        side: [1., 0., 0.],
        radius: 0.03,
        tip: 0.01,
        wide: [0.03, 0.01],
    };
    // Six centimetres at its foot and two at its end, at five years each.
    let left = [9.9, 10., 20., 29.9, 30.].map(|years| taper.standing(worn(years, 5.)));
    let expected = [1., 1., 0.5, 0.005, 0.];
    for (left, expected) in left.into_iter().zip(expected) {
        assert!((left - expected).abs() < 1e-6, "{left} for {expected}");
    }
    assert_eq!(taper.standing(worn(0.5, 0.)), 0.);
}

#[test]
fn no_leaf_and_no_flower_hangs_on_dead_wood() {
    for (preset, seed, age) in TREES {
        let tree = built(&family(preset, seed, age, 8.)).skeleton.tree;
        let dead = |n: u32| tree.nodes[n as usize].dead;
        assert!(!tree.bearing_edges().any(|n| dead(n as u32)));
        assert!(!tree.bearing.iter().any(|&n| dead(n)));
        for (i, node) in tree.nodes.iter().enumerate().filter(|(_, n)| !n.dead) {
            assert!(
                node.parent.is_none_or(|p| !dead(p)),
                "{preset:?} {i} lives on dead wood"
            );
        }
    }
}

#[test]
fn a_cut_takes_the_dead_wood_inside_it_and_shortens_what_reaches_in() {
    let (preset, seed, age) = TREES[0];
    let family = family(preset, seed, age, 8.);
    let mut tree = session(&family);
    let reach = |t: &Tree| {
        let dead = t.nodes.iter().filter(|n| n.dead);
        dead.map(|n| n.position.x).fold(f64::MIN, f64::max)
    };
    let before = drawn(&tree, &family, 1.);
    let at = 0.5 * reach(&before);
    let stood = tree.arena().dead.len();
    tree.cut(&beyond(at), &family.canopy).unwrap();
    let after = drawn(&tree, &family, 1.);
    assert!(reach(&after) <= at + 1e-3, "{} m past {at}", reach(&after));
    assert!(
        reach(&after) > 0.8 * at,
        "nothing was shortened: {}",
        reach(&after)
    );
    assert!(tree.arena().dead.len() < stood && !tree.arena().dead.is_empty());
    after.validate_solved().unwrap();
    tree.grow_to(age as u32 + 3);
    drawn(&tree, &family, 1.).validate_solved().unwrap();
}

#[test]
fn a_tree_handed_over_keeps_its_dead_wood() {
    let (preset, seed, age) = TREES[0];
    let family = family(preset, seed, age, 6.);
    let mut stays = session(&family);
    let mut goes = session(&family);
    let small = Small::take(&mut goes).unwrap();
    let bytes = write(&goes, &small).unwrap();
    let mut taken = GrowthSession::begin(
        family.traits.to_traits(),
        ModelConstants::default(),
        family.skeleton.seed.into(),
    );
    read(&mut taken, &bytes).unwrap().give(&mut taken).unwrap();
    for years in [0, 3] {
        for tree in [&mut stays, &mut taken] {
            tree.grow_to(age as u32 + years);
        }
        assert!(!stays.arena().dead.is_empty());
        assert!(
            stays.arena().dead == taken.arena().dead,
            "after {years} years"
        );
    }
}

#[test]
fn a_tree_with_dead_limbs_makes_a_mesh_that_moves_and_grows() {
    for (preset, seed, age) in TREES {
        let mut session = crate::mesh::GrowthSession::begin(family(preset, seed, age, 6.)).unwrap();
        session.grow_to(age).unwrap();
        for at in [age - 0.4, age] {
            let full = crate::pipeline::Detail::FULL;
            let (mesh, _, _, growth) = session.mesh_with_growth(at, full, None).unwrap();
            assert!(mesh.curve.runs.iter().any(|r| r.dead), "{preset:?} at {at}");
            assert_eq!(growth.leaf_keys.len(), mesh.foliage.instances.len());
        }
    }
}
