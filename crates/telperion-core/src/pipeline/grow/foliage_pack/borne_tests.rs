//! How many leaves a limb bears, by its own chance and by degree.
use super::limb::{borne, seats, Law};
use crate::tree::Tree;

/// Chances spread evenly from 0 to 1.
fn chances(n: usize) -> impl Iterator<Item = f64> {
    (0..n).map(move |i| (i as f64 + 0.5) / n as f64)
}

#[test]
fn limbs_bear_on_the_mean_the_leaf_they_have() {
    for amount in (0..=300).map(|i| i as f64 / 100.) {
        let mean = chances(4000).map(|u| borne(amount, u)).sum::<f64>() / 4000.;
        assert!((mean - amount).abs() < 1e-6, "{mean} of {amount}");
    }
    let bare = chances(1000).filter(|&u| borne(0.25, u) == 0.).count();
    assert!((650..=750).contains(&bare), "{bare} of 1000 are bare");
}

/// As a limb's leaf grows one shoot at a time grows from nothing, none that is
/// there leaves, and none pops in.
#[test]
fn the_next_leaf_of_a_limb_grows_from_nothing() {
    for u in chances(50) {
        let mut before = borne(0., u);
        assert_eq!(before, 0.);
        for amount in (1..=30_000).map(|i| i as f64 / 10_000.) {
            let now = borne(amount, u);
            let whole = amount.floor();
            assert!(now >= before && now - before < 0.05, "{before} to {now}");
            assert!((whole..=whole + 1.).contains(&now));
            before = now;
        }
    }
    assert_eq!(seats(0.), (0, 1.));
    assert_eq!(seats(3.), (3, 1.));
    assert_eq!(seats(2.25), (3, 0.25));
}

/// Leaves slide to make room for the one that grows, pairs and lone ones.
#[test]
fn no_seat_jumps_as_a_leaf_grows_in() {
    let tree = Tree::default();
    for (pair, axis) in [(0., 0.), (0.4, 0.), (1., 0.), (0., 1.)] {
        let law = Law {
            tree: &tree,
            unit: 1.,
            one: 1.,
            axis,
            tile: 0.,
            vary: 0.,
            pair,
        };
        for step in 1..5000 {
            let (was, now) = (step as f64 / 1000., (step + 1) as f64 / 1000.);
            let mut last = 0.;
            for slot in 0..seats(was).0 {
                let at = law.station(slot, now);
                let moved = (at - law.station(slot, was)).abs();
                assert!(moved < 0.003, "seat {slot} of {now} moved {moved}");
                assert!(at >= last && at <= now, "seat {slot} of {now} at {at}");
                last = at;
            }
        }
    }
}
