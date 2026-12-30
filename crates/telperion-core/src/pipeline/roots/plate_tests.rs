//! A tree whose wood cannot pay for the plate its species strives for gets the
//! plate it can pay for, by degree
//! (`a-tree-grows-the-root-plate-its-wood-can-pay-for`).
use super::*;
use crate::{
    over_seeds::over_seeds,
    pipeline::{build, Request},
    presets::Preset,
    tree::NodeKind,
    Family,
};

/// Twelve trees that were refused for their root plate until 27 Dec 2026. Ten
/// are points of that day's count of the tree space.
///
/// Points 3 and 10 were changed on 30 Dec 2026. They were stumps that died
/// young. Since a tip rests in a lean year they live on and have the wood for
/// the whole plate, so they no longer ask what this test asks. In their place
/// stand our silver birch and Norway spruce with a `coarseRootRatio` of 0.002,
/// which were refused then as well.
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
        // Fronds join the tree after its roots and hold no wood for them. Ten of
        // these points mix in the palm.
        let fronds = family.canopy.rosette_fronds > 0.0;
        let mut stem = tree.clone();
        for n in &mut stem.nodes {
            if fronds && n.kind != NodeKind::Structural {
                (n.start_radius, n.radius) = (0.0, 0.0);
            }
        }
        let wood = family.traits.wood.coarse_root_ratio * shoot_volume(&stem);
        assert!(
            roots > 0.99 * wood && roots <= wood,
            "point {i}: {roots} of {wood}"
        );
        let got = tree.root_plate();
        assert!(
            got > 0.0 && got < family.traits.roots.plate,
            "point {i}: {got}"
        );
    }
}

fn oak() -> (Tree, RootTraits) {
    oak_of(42)
}

fn oak_of(seed: u32) -> (Tree, RootTraits) {
    let mut oak = Preset::OregonWhiteOak.parameters();
    oak.skeleton.seed = seed;
    oak.age = 20.0;
    let tree = build(&oak, Request::default()).unwrap().skeleton.tree;
    (tree, oak.traits.roots)
}

/// The plate got, each collar's width and height, and the roots' volume.
fn laid(tree: &Tree, roots: &RootTraits, ratio: f64) -> Vec<f64> {
    let mut tree = tree.clone();
    tree.roots = layout_roots(&tree, roots, ratio, &Collar::WOOD, 7).unwrap();
    let mut out = vec![tree.root_plate(), roots_volume(&tree.roots, &flat_ground)];
    for c in tree.roots.iter().filter_map(|r| r.collar) {
        out.extend([c.width_a, c.height_b]);
    }
    out
}

/// Walks `n` steps. Returns the largest relative change of a reading in one
/// step, and the first and the last plate.
fn steepest(n: usize, at: impl Fn(f64) -> Vec<f64>) -> (f64, [f64; 2]) {
    let first = at(0.0);
    let (mut before, mut most) = (first.clone(), 0.0f64);
    for i in 1..=n {
        let now = at(i as f64 / n as f64);
        assert_eq!(now.len(), before.len(), "a root came or went at step {i}");
        for (k, (a, b)) in before.iter().zip(&now).enumerate() {
            let jump = (a - b).abs() / a.max(*b);
            if jump > most {
                most = jump;
                println!("step {i}, reading {k}: {a} to {b}");
            }
        }
        before = now;
    }
    (most, [first[0], before[0]])
}

/// `steepest`, held under `most`. Returns the first and the last plate.
fn walk(n: usize, most: f64, at: impl Fn(f64) -> Vec<f64>) -> [f64; 2] {
    let (jump, plates) = steepest(n, at);
    assert!(jump < most, "a reading moves by {jump} in one step");
    plates
}

#[test]
fn the_plate_gives_way_without_a_jump() {
    let jump = |seed| {
        let (tree, roots) = oak_of(seed);
        // Less and less wood, down to a twentieth of what the collars take. A
        // step changes the wood by a thousandth.
        let (less, [rich, poor]) =
            steepest(4000, |t| laid(&tree, &roots, 0.02 * (-4.0 * t).exp_fixed()));
        let asked = roots.plate;
        assert!((rich - asked).abs() < 1e-9 && poor < 0.1 * asked, "{poor}");

        // More and more plate asked of the same wood: it stops where the wood ends.
        let of = |plate| RootTraits { plate, ..roots };
        let (more, [small, full]) = steepest(2000, |t| {
            laid(&tree, &of(0.1 * (2.3 * t).exp_fixed()), 0.003)
        });
        assert!((small - 0.1).abs() < 1e-9 && full < 0.7, "{full}");
        less.max(more)
    };
    // On some oaks a root thins faster than the wood it is paid from. Before the
    // trunk lost its hidden rules 9 of oaks 1 to 24 passed the bar, the worst by
    // 1.1 %. Of six, four may: a false red in 32.
    over_seeds("an oak's plate", 6, 2e-3, jump).holds(2, 1.1e-2);
}

/// A station of the plan or a fork inside the collar enters a root this short
/// all at once, and the plate must not follow it.
#[test]
fn the_plate_passes_stations_and_forks_of_the_plan_without_a_jump() {
    let (tree, mut roots) = oak();
    roots.forking = 3.0;
    let girth = |r: f64| {
        let mut tree = tree.clone();
        tree.nodes[0].radius = r;
        laid(&tree, &roots, 0.002)
    };
    // The station 0.13 m out meets the collar at 0.1444 m of radius.
    walk(400, 5e-4, |t| girth(0.1440 + 0.0008 * t));
    walk(4000, 2e-3, |t| girth(0.3 + 0.4 * t));
}

/// A station of the plan just past the collar makes the shortest root twice the
/// volume of a bare collar, and forks a thick trunk has overgrown make it longer.
/// Where the wood no longer pays for either, the root goes by degree and leaves no
/// wood unused, its tips stay in the soil, and the tree still meshes at the end.
#[test]
fn the_last_short_root_goes_without_a_jump() {
    let mut willow = Preset::WeepingWillow.parameters();
    willow.age = 20.0;
    let grown = build(&willow, Request::default()).unwrap().skeleton.tree;
    let of = willow.traits.roots;
    #[rustfmt::skip]
    let cases = [
        // The trunk, where its old border lies over the least wood below, and its roots.
        // The station 0.13 m out lies 0.05 mm past the collar.
        ((0.13 - 5e-5) / 0.9, 7.3, RootTraits { count: 12.0, ..of }),
        (2.0, 7.3, RootTraits { forking: 3.0, count: 5.0, ..of }),
        // A collar so high that its buried end is nearer a fork than the fork's station.
        (0.5, 1.35, RootTraits { forking: 3.0, count: 1.0, buttress: 30.0, plate: 0.013, ..of }),
    ];
    for (radius, border, roots) in cases {
        let mut tree = grown.clone();
        (tree.nodes[0].radius, tree.nodes[0].start_radius) = (radius, radius);
        let wood = shoot_volume(&tree);
        let lay = |ratio| layout_roots(&tree, &roots, ratio, &Collar::WOOD, 7).unwrap();
        let asked = collar_sections(radius, &roots, 7)[0].height_b;
        // The least wood that still pays for the collars asked for.
        let (mut poor, mut least) = (0.0, 1e4);
        for _ in 0..60 {
            let mid = 0.5 * (poor + least);
            if lay(mid)[0].collar.unwrap().height_b < asked {
                poor = mid;
            } else {
                least = mid;
            }
        }
        // From just above the old border, where the tree was refused, past the bare collars.
        walk(400, 2e-2, |t| {
            let ratio = border * least * (-3.0 * t).exp_fixed();
            let runs = lay(ratio);
            for tip in runs.iter().map(|r| r.samples.last().unwrap()) {
                assert!(tip.position.y + 1.9 * tip.radius < 0.0, "a tip at {ratio}");
            }
            for fork in runs.iter().filter(|r| r.parent.is_some()) {
                let from = fork.samples[0].position;
                let off = |s: &RootSample| (s.position.x - from.x).hypot(s.position.z - from.z);
                let root = &runs[fork.parent.unwrap() as usize].samples;
                let gap = root.iter().map(off).fold(f64::MAX, f64::min);
                assert!(gap < 2e-6, "a fork {gap} off its root at {ratio}");
            }
            let share = roots_volume(&runs, &flat_ground) / (ratio * wood);
            assert!(
                share > 0.98 && share <= 1.0,
                "{share} of the wood at {ratio}"
            );
            laid(&tree, &roots, ratio)
        });
        tree.roots = lay(least);
        crate::pipeline::from_tree(&willow, &mut tree, Request::mesh(), 0.0).unwrap();
    }
}

/// A reach so small that a share of it is zero, or lost in rounding, still leaves
/// every root its collar, and the plate still goes by degree.
#[test]
fn a_reach_next_to_nothing_keeps_the_collars() {
    let (tree, mut roots) = oak();
    for reach in [1e-317, 1e-14] {
        roots.reach = reach;
        let count = roots.count.ceil() as usize;
        walk(1000, 2e-2, |t| {
            let out = laid(&tree, &roots, 0.02 * (-4.0 * t).exp_fixed());
            assert_eq!(out.len(), 2 + 2 * count, "{reach}");
            out
        });
    }
}

#[test]
fn a_tree_without_wood_for_roots_has_none() {
    let (tree, roots) = oak();
    assert!(layout_roots(&tree, &roots, 0.0, &Collar::WOOD, 7)
        .unwrap()
        .is_empty());
    // And it is where ever less wood leads.
    let mut plate = 1.0;
    for e in 3..12 {
        let next = laid(&tree, &roots, 10_f64.powi(-e))[0];
        assert!(next < 0.2 * plate, "{next}");
        plate = next;
    }

    let mut family = Preset::OregonWhiteOak.parameters();
    family.age = 12.0;
    family.traits.wood.coarse_root_ratio = 0.0;
    let bare = build(&family, Request::mesh()).unwrap();
    assert!(bare.skeleton.tree.roots.is_empty());
    assert_eq!(bare.skeleton.tree.root_plate(), 0.0);
}
