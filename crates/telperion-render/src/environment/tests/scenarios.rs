//! Studio's four scenes, read from the file its page loads and grown
//! through the page's own conversion (studio-environment-and-pruning R4-R7).
use super::super::*;
use serde_json::Value;
use telperion_core::{
    mesh::{GrowthSession, TreeMesh},
    presets::Preset,
    CutOutcome,
};

const FILE: &str = include_str!("../../../../../apps/studio/scenarios.json");

struct Scene {
    obstacles: Vec<Obstacle>,
    /// Each cut's year and region, in the page's order.
    cuts: Vec<(u32, Region)>,
    preset: Preset,
    seed: u32,
    age: f64,
}

fn scene(name: &str) -> Scene {
    let file: Value = serde_json::from_str(FILE).unwrap();
    let scene = &file[name];
    let environment = &scene["environment"];
    let cut = |v: &Value| {
        (
            v["year"].as_u64().unwrap() as u32,
            region_of(&v["region"]).unwrap(),
        )
    };
    Scene {
        obstacles: obstacles(&environment["obstacles"].to_string()).unwrap(),
        cuts: environment["cuts"]
            .as_array()
            .unwrap()
            .iter()
            .map(cut)
            .collect(),
        preset: Preset::from_id(scene["preset"].as_str().unwrap()).unwrap(),
        seed: scene["seed"].as_u64().unwrap() as u32,
        age: scene["age"].as_f64().unwrap(),
    }
}

impl Scene {
    /// The scene's tree before its first year, under its obstacles or under
    /// an open sky.
    fn begin(&self, open: bool) -> GrowthSession {
        // The obstacles and cut volumes were measured on this growth habit.
        let mut family = crate::controls::family(self.preset);
        (family.skeleton.seed, family.age) = (self.seed, self.age);
        let mut tree = GrowthSession::begin(family).unwrap();
        if !open {
            tree.set_occluders(occluders(&self.obstacles));
        }
        tree
    }
}

/// Where the drawn wood's highest point stands: the leader's tip.
fn leader(tree: &GrowthSession, at: f64) -> [f64; 3] {
    let curve = tree.drawn(at).unwrap().curve;
    let top = curve
        .points
        .iter()
        .max_by(|a, b| a.centre.y.total_cmp(&b.centre.y));
    let top = top.unwrap().centre;
    [top.x, top.y, top.z]
}

fn opaque(center: P3, half: P3) -> Occluder {
    Occluder {
        solid: Solid::cuboid([0.; 3], 0., center, half, 0.),
        attenuation: f64::INFINITY,
    }
}

#[test]
fn the_alcove_is_the_cores_alcove_and_its_beech_leans_out() {
    let alcove = scene("alcove");
    // `a_beech_in_a_solid_alcove_leans_out_from_its_first_years`' own solids.
    let core = vec![
        opaque([-2., 4., 0.], [0.5, 4., 20.]),
        opaque([0., 5., 0.], [1.5, 0.5, 20.]),
    ];
    assert_eq!(occluders(&alcove.obstacles), core);
    assert_eq!((alcove.preset, alcove.seed), (Preset::EuropeanBeech, 1001));
    let (mut open, mut lit) = (alcove.begin(true), alcove.begin(false));
    for age in [3., 4., 5.] {
        open.grow_to(age).unwrap();
        lit.grow_to(age).unwrap();
        let lean = lit.crown_summary().center[0] - open.crown_summary().center[0];
        let top = leader(&lit, age)[0] - leader(&open, age)[0];
        println!("alcove {age}: crown {lean:+.4} m, drawn top {top:+.4} m towards the opening");
        assert!(lean > 0.0, "{age}: {lean}");
    }
}

#[test]
fn the_side_wall_is_the_cores_wall_and_moves_the_crown_away() {
    let wall = scene("wall");
    // `environment_tests::wall(3.)`, which the core's wall test grows under.
    assert_eq!(
        occluders(&wall.obstacles),
        vec![opaque([3.25, 4., 0.], [0.25, 4., 10.])]
    );
    assert_eq!(
        (wall.preset, wall.seed, wall.age),
        (Preset::EuropeanBeech, 1001, 30.)
    );
    let (mut open, mut walled) = (wall.begin(true), wall.begin(false));
    open.grow_to(30.).unwrap();
    walled.grow_to(30.).unwrap();
    let dx = walled.crown_summary().center[0] - open.crown_summary().center[0];
    println!("side wall 30: crown {dx:+.4} m");
    assert!(dx < -0.01, "{dx}");
}

#[test]
fn the_overhang_turns_the_beech_towards_its_open_edge() {
    let overhang = scene("overhang");
    let (mut open, mut under) = (overhang.begin(true), overhang.begin(false));
    for age in [4., 8., 12.] {
        open.grow_to(age).unwrap();
        under.grow_to(age).unwrap();
        let lean = leader(&under, age)[0] - leader(&open, age)[0];
        let crown = under.crown_summary().center[0] - open.crown_summary().center[0];
        println!(
            "overhang {age}: leader {lean:+.4} m, crown {crown:+.4} m, top {:.2} of {:.2} m",
            leader(&under, age)[1],
            leader(&open, age)[1]
        );
    }
    let crown = under.crown_summary().center[0] - open.crown_summary().center[0];
    assert!(crown > 0.15, "{crown}");
}

/// The scene grown to `age` through its cuts, each after its own year's
/// growth, and what each cut took.
fn grown(scene: &Scene, age: f64) -> (GrowthSession, Vec<CutOutcome>) {
    let mut tree = scene.begin(false);
    let mut taken = Vec::new();
    for (year, region) in scene
        .cuts
        .iter()
        .filter(|(year, _)| f64::from(*year) <= age)
    {
        tree.grow_to(f64::from(*year)).unwrap();
        taken.push(tree.cut(&region.solid()).unwrap());
    }
    tree.grow_to(age).unwrap();
    (tree, taken)
}

fn same(a: &TreeMesh, b: &TreeMesh) -> bool {
    a.curve == b.curve && a.foliage.instances == b.foliage.instances && a.bounds == b.bounds
}

#[test]
fn the_topped_trunk_is_cut_at_25_and_raises_a_new_leader() {
    let topped = scene("topped");
    let [(year, region)] = topped.cuts.as_slice() else {
        panic!("one cut");
    };
    assert_eq!(
        (*year, topped.preset, topped.seed),
        (25, Preset::EuropeanBeech, 1001)
    );
    // `cut_tests::above(2.51)`, a third of the beech's 7.68 m drawn top at 25.
    let above = Solid::from_world([0.; 3], 0., &[([0., 2.51, 0.], [0., -1., 0.])]);
    assert_eq!(region.solid(), above);
    let mut tree = topped.begin(false);
    tree.grow_to(25.).unwrap();
    let whole = leader(&tree, 25.)[1];
    let out = tree.cut(&region.solid()).unwrap();
    assert!(out.severed > 0 && out.removed_segments > 0, "{out:?}");
    let stump = leader(&tree, 25.)[1];
    println!("topped 25: drawn top {whole:.2} m, {stump:.2} m after the cut, {out:?}");
    assert!(stump < whole / 2., "{stump} of {whole}");
    tree.grow_to(40.).unwrap();
    let tall = leader(&tree, 40.)[1];
    println!("topped 40: drawn top {tall:.2} m");
    assert!(tall >= 1.5 * 2.51, "{tall}");
    // The scene plays on to 45, still alive and growing.
    tree.grow_to(45.).unwrap();
    assert!(leader(&tree, 45.)[1] >= tall);
    assert!(!tree.drawn(45.).unwrap().foliage.instances.leaves.is_empty());
}

#[test]
fn a_fresh_replay_is_the_continuous_run_and_a_cut_happens_once() {
    let mut scene = scene("wall");
    scene.age = 22.;
    let above = |h: f64| Region::Plane {
        point: [0., h, 0.],
        outward: [0., -1., 0.],
    };
    // Two cuts in one year, in the page's order, then one the year after.
    scene.cuts = vec![(15, above(3.)), (15, above(2.)), (16, above(1.5))];
    let (first, taken) = grown(&scene, 22.);
    let (again, retaken) = grown(&scene, 22.);
    assert!(
        taken.len() == 3 && taken.iter().all(|out| out.severed > 0),
        "{taken:?}"
    );
    assert_eq!(taken, retaken);
    assert!(same(&first.drawn(22.).unwrap(), &again.drawn(22.).unwrap()));
    // A continuous run that stops at each year on the way is the same tree.
    let mut walked = scene.begin(false);
    let mut walked_taken = Vec::new();
    for year in 1..=22 {
        walked.grow_to(f64::from(year) - 0.3).unwrap();
        walked.grow_to(f64::from(year)).unwrap();
        for (_, region) in scene.cuts.iter().filter(|(at, _)| *at == year) {
            walked_taken.push(walked.cut(&region.solid()).unwrap());
        }
    }
    assert_eq!(taken, walked_taken);
    assert!(same(
        &first.drawn(22.).unwrap(),
        &walked.drawn(22.).unwrap()
    ));
    // Before its year the cut is absent: 14.7 is the uncut tree's 14.7.
    let (early, none) = grown(&scene, 14.7);
    let mut uncut = scene.begin(false);
    uncut.grow_to(14.7).unwrap();
    assert!(none.is_empty());
    assert!(same(
        &early.drawn(14.7).unwrap(),
        &uncut.drawn(14.7).unwrap()
    ));
    // The same cuts the other way round are another tree: order is kept.
    scene.cuts.swap(0, 1);
    let (_, swapped) = grown(&scene, 22.);
    assert_ne!(taken, swapped);
    // Cleared obstacles leave the open-sky tree's bytes.
    let mut cleared = scene.begin(false);
    cleared.set_occluders(occluders(&[]));
    let mut open = scene.begin(true);
    cleared.grow_to(12.).unwrap();
    open.grow_to(12.).unwrap();
    assert!(same(
        &cleared.drawn(12.).unwrap(),
        &open.drawn(12.).unwrap()
    ));
}
