//! Unit tests for the core closed-loop grower (`fn-384`).
use super::engine::grow_closed_loop;
use super::light::LightField;
use super::traits::{GrowthTraits, ModelConstants};

#[test]
fn default_growth_traits_validate_and_conserve_carbon_at_age_40() {
    let g = GrowthTraits::default();
    assert_eq!(g.validate(), Ok(()));
    let traits = g.to_traits();
    let mc = ModelConstants::default();
    let grown = grow_closed_loop(&traits, &mc, 1001, 40);
    assert!(grown.alive, "default woody centroid died by age 40");
    assert!(
        grown.max_eps_flow < 1e-11 && grown.max_eps_stock < 1e-11,
        "carbon conservation drift: flow={:e}, stock={:e}",
        grown.max_eps_flow,
        grown.max_eps_stock
    );
    let max_h = grown
        .arena
        .segs
        .iter()
        .enumerate()
        .filter(|(_, s)| s.alive())
        .map(|(i, _)| grown.sagged.tips[i][2])
        .fold(0.0f64, f64::max);
    assert!(
        (8.0..=30.0).contains(&max_h),
        "default woody centroid age-40 height out of range: {max_h:.2} m"
    );
}

#[test]
fn fast_cell_centered_light_sweep_matches_naive_reference() {
    let deposits = [
        ([0.1, -0.2, 3.0], 2.5),
        ([1.2, 0.7, 5.5], 4.0),
        ([-0.8, 1.4, 2.2], 1.8),
        ([0.0, 0.0, 7.0], 3.2),
    ];
    let fast = LightField::build(&deposits, 0.5);
    let naive = LightField::build_naive_reference(&deposits, 0.5);
    for p in [
        [0.0, 0.0, 1.0],
        [0.5, 0.5, 4.0],
        [-0.4, 0.9, 2.5],
        [1.0, 0.2, 6.0],
    ] {
        let df = (fast.sample(p) - naive.sample(p)).abs();
        assert!(df < 1e-4, "light sweep mismatch at {p:?}: {df}");
    }
}
