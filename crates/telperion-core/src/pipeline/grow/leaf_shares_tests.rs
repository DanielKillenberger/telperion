use super::traits::{whole_shoots, ModelConstants, Traits};
use crate::presets::Preset;

const PATH: f64 = 1.5e-3;

/// A beech bearer's break-even cost at `PATH`, and its leaves' own part.
fn beech() -> (Traits, f64, f64, f64, f64) {
    let traits = Preset::EuropeanBeech.parameters().traits.to_traits();
    let mc = ModelConstants::default();
    let (r, n) = (traits.r_ls(10., &mc), traits.n_sap(40, &mc));
    let (own, cost) = (
        traits.break_even_c(0., r, n),
        traits.break_even_c(PATH, r, n),
    );
    (traits, r, n, own, cost)
}

/// The two shares meet at break-even, and renewal ends at the leaves' own
/// cost: a hair's change in earnings never moves either by more than a hair.
#[test]
fn a_bearer_answers_its_earnings_by_degree() {
    let (t, r, n, own, cost) = beech();
    let renewed = |earned| t.renewed_share(earned, cost, PATH, r, n);
    let opened = |earned| t.opened_share(earned, cost);
    assert!(own < cost);
    let hair = 1e-9 * cost;
    assert_eq!((renewed(cost), opened(cost)), (1., 0.));
    assert!(renewed(cost - hair) > 1. - 1e-6 && opened(cost + hair) < 1e-6);
    assert_eq!(renewed(own - hair), 0.);
    assert!(renewed(own + hair) < 1e-6);
    assert!((renewed(0.5 * (own + cost)) - 0.5).abs() < 1e-9);
    assert!((opened(1.5 * cost) - 0.5).abs() < 1e-9);
    assert_eq!(opened(2. * cost), 1.);
    assert!(opened(2. * cost - hair) > 1. - 1e-6);

    let steps = 1000;
    let both = |k| {
        let earned = 3. * cost * f64::from(k) / f64::from(steps);
        renewed(earned) + opened(earned)
    };
    for k in 0..steps {
        assert!((0. ..0.05).contains(&(both(k + 1) - both(k))), "at {k}");
    }
}

/// A credit can bring the cost to nothing: whatever is earned renews all.
#[test]
fn a_bearer_that_costs_nothing_keeps_and_fills_everything() {
    let (t, r, n, ..) = beech();
    for cost in [0., -0.1] {
        assert_eq!(t.renewed_share(0., cost, PATH, r, n), 1.);
        assert_eq!(t.opened_share(0., cost), 1.);
    }
}

#[test]
fn a_part_of_a_shoot_is_drawn() {
    assert_eq!((whole_shoots(3., 0.), whole_shoots(0., 0.)), (3, 0));
    assert_eq!((whole_shoots(2.25, 0.2), whole_shoots(2.25, 0.3)), (3, 2));
}
