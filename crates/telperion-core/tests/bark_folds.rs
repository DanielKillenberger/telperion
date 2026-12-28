//! Bark never folds over itself at a bend. A young shoot grows small jogs, and
//! the stout wood round it was once drawn with every one of them: a ring tilted
//! until its inner side lay behind the ring before, and a level edge crossed
//! the trunk. On the trees below it lay up to 118 mm behind (28 Dec 2026).
use std::f64::consts::TAU;
use telperion_core::{
    mesh, params,
    presets::{Preset, CATALOGUE},
    surface::{Curve, CurvePoint},
    Family,
};
mod over_seeds;
use over_seeds::{over_seeds, worst_of};

/// How far a ring may lie behind the one before it, metres.
const BAR: f64 = 0.002;
/// Thinner wood is not judged: a twig keeps its jogs.
const STOUT: f64 = 0.05;

/// How far `b` lies ahead of `a` where it is least so, at 64 points round
/// them. Under zero it lies behind, and the bark between them folds.
fn ahead(a: &CurvePoint, b: &CurvePoint) -> f64 {
    let along = |p: &CurvePoint| p.normal.cross(p.binormal);
    let axis = (along(a) + along(b)).normalized();
    let on = |p: &CurvePoint, turn: f64| {
        p.centre + (p.normal * turn.cos() + p.binormal * turn.sin()) * p.radius
    };
    (0..64)
        .map(|k| TAU * f64::from(k) / 64.0)
        .map(|turn| (on(b, turn) - on(a, turn)).dot(axis))
        .fold(f64::MAX, f64::min)
}

/// The stout rings above the ground that follow one another on a trunk, or on
/// a limb past its joint, which lies inside its bearer.
fn stout(curve: &Curve, trunk: bool) -> impl Iterator<Item = (&CurvePoint, &CurvePoint)> {
    let runs = curve
        .runs
        .iter()
        .filter(move |r| r.trunk == trunk && !r.root && !r.fibre && r.section.is_none());
    runs.flat_map(move |run| curve.run_points(run).windows(2).skip(usize::from(!trunk)))
        .map(|w| (&w[0], &w[1]))
        .filter(|(a, b)| a.centre.y >= 0.0 && a.radius.min(b.radius) > STOUT)
}

fn drawn(family: &Family, seed: u32) -> Curve {
    let mut family = family.clone();
    family.skeleton.seed = seed;
    mesh::drawn(&family).unwrap().curve
}

/// The deepest fold on a tree's trunks and limbs, metres.
fn fold(curve: &Curve) -> f64 {
    let pairs = [true, false]
        .into_iter()
        .flat_map(|trunk| stout(curve, trunk));
    worst_of(pairs.map(|(a, b)| -ahead(a, b)).chain([0.0]))
}

fn made(values: &str) -> Family {
    let values = serde_json::from_str(values).unwrap();
    params::overlay(&Family::default(), &values).unwrap()
}

fn no_bark_folds(name: &str, family: &Family, seeds: u32) {
    over_seeds(name, seeds, BAR, |seed| fold(&drawn(family, seed))).holds(seeds as usize, BAR);
}

#[test]
fn no_bark_folds_on_a_shipped_tree() {
    for (_, id, ..) in CATALOGUE {
        no_bark_folds(id, &Preset::from_id(id).unwrap().parameters(), 4);
    }
}

#[test]
fn no_bark_folds_on_laurelins_seventh_tree() {
    let laurelin = Preset::from_id("laurelin").unwrap().parameters();
    let fold = fold(&drawn(&laurelin, 7));
    assert!(fold <= BAR, "{fold}");
}

#[test]
fn no_bark_folds_on_a_made_plane() {
    let plane = made(include_str!("bark_folds/london-plane.json"));
    no_bark_folds("a made plane", &plane, 12);
}

/// Not folding is not enough on a trunk: squeezed to a fifth of its length,
/// the inner side still shows as a level edge.
#[test]
fn no_bark_folds_on_a_made_oak_nor_bunches_on_its_trunk() {
    let oak = made(include_str!("bark_folds/english-oak.json"));
    let mut left = f64::MAX;
    let survey = over_seeds("a made oak", 4, BAR, |seed| {
        let curve = drawn(&oak, seed);
        left = stout(&curve, true)
            .map(|(a, b)| ahead(a, b) / a.centre.distance(b.centre))
            .fold(left, f64::min);
        fold(&curve)
    });
    survey.holds(4, BAR);
    assert!(left >= 0.5, "{left:.3} of a piece's length is left inside");
}
