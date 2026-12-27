//! Trees whose crown is twigs as much as leaves. Far off a tree gathers both
//! into fewer, each kind in its own colour: were its leaves to stand for its
//! twigs, a crown of bark would turn into one of leaf.
use super::*;
use telperion_core::params;

/// A tree this many times its height away is a far one, and still so tall on
/// screen that its colour is plain to see.
const HEIGHTS: [f64; 2] = [4.0, 12.0];
/// The side in pixels of a picture the tree fills, so large that its twigs are
/// drawn no wider than they are.
const CLOSE: f64 = 2400.0;

/// The tree of `recipe` seen from afar covers what it covers on the larger
/// picture, give or take `cover`, in the colour it has there.
fn is_the_tree_it_is(name: &str, recipe: &str, cover: RangeInclusive<f64>) {
    let family = params::parse(&serde_json::from_str(recipe).unwrap()).unwrap();
    let Some(subject) = Subject::of(family) else {
        return;
    };
    let size = subject.tree.bounds.max - subject.tree.bounds.min;
    let across = size.x.hypot(size.z).max(size.y);
    let alone = TierPolicy {
        max_heroes: 0,
        ..TierPolicy::default()
    };
    let scene = under(SUNS[0]);
    let mut forest = subject.stood(0.0, alone, scene);
    let mut wrong = Vec::new();
    for heights in HEIGHTS {
        let distance = heights * subject.tall();
        let metre =
            f64::from(SCREEN[1]) / (2.0 * distance * (0.5 * FIELD_OF_VIEW).to_radians().tan());
        let larger = 0.85 * CLOSE / (across * metre);
        let [bare, whole] = subject.bounds_on(scene, distance, ([CLOSE as u32; 2], larger));
        let [empty, _] = subject.bounds(scene, distance);
        for coarser in [1.0, COARSER] {
            forest.coarser = coarser;
            let seen = drawn(&mut forest, subject.tall(), distance);
            let full = hides(&empty, &seen) / (hides(&bare, &whole) / larger.powi(2));
            let [own, meant] = [mean(&empty, &seen), mean(&bare, &whole)];
            let hue = [0, 1, 2].map(|c| own[c] / meant[c]);
            println!("{name} {distance:.0} m x{coarser}: cover {full:.3}, colour {hue:.2?}");
            if !cover.contains(&full) || hue.iter().any(|c| !(0.8..=1.25).contains(c)) {
                wrong.push((distance, coarser, full, hue));
            }
        }
    }
    assert!(wrong.is_empty(), "{name}: {wrong:?}");
}

macro_rules! recipe {
    ($file:literal) => {
        include_str!(concat!($file, ".family.json"))
    };
}

#[test]
fn a_far_lantern_of_few_leaves_is_the_tree_it_is() {
    is_the_tree_it_is("lantern", recipe!("lantern"), 0.9..=1.1);
}

#[test]
fn a_far_sagebrush_is_the_tree_it_is() {
    is_the_tree_it_is("sagebrush", recipe!("big-sagebrush"), 0.9..=1.1);
}

#[test]
fn a_far_witch_hazel_is_the_tree_it_is() {
    is_the_tree_it_is("witch hazel", recipe!("witch-hazel"), 0.9..=1.1);
}

#[test]
fn a_far_hawthorn_is_the_tree_it_is() {
    is_the_tree_it_is("hawthorn", recipe!("hawthorn"), 0.9..=1.1);
}

#[test]
fn a_far_umbrella_thorn_is_the_tree_it_is() {
    is_the_tree_it_is("umbrella thorn", recipe!("umbrella-thorn"), 0.9..=1.1);
}

#[test]
fn a_far_italian_cypress_is_the_tree_it_is() {
    is_the_tree_it_is("cypress", recipe!("italian-cypress"), 0.9..=1.1);
}
