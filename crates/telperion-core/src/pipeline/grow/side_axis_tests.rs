//! How far a side axis grows in a year (`sideAxisReach`).
use super::crown_tests::crown_stats;
use super::environment_tests::{height, session, traits_of};
use super::Traits;
use crate::presets::Preset;

/// Side axes held back leave the crown narrower and the tree no lower, where a
/// leader leads and where none does.
#[test]
fn side_axes_held_back_draw_the_crown_in_and_leave_the_height() {
    for preset in [
        Preset::EuropeanBeech,
        Preset::OregonWhiteOak,
        Preset::ScotsPine,
    ] {
        let tree = |side_axis_reach| {
            let held = Traits {
                side_axis_reach,
                ..traits_of(preset)
            };
            (1..=12).fold([0.; 2], |[wide, tall], seed| {
                let mut tree = session(held, seed);
                tree.grow_to(40);
                [wide + crown_stats(&tree).1, tall + height(&tree)]
            })
        };
        let [free, held] = [1., 0.5].map(tree);
        let [wide, tall] = [held[0] / free[0], held[1] / free[1]];
        assert!(
            wide < 0.85 && tall > 0.97,
            "{preset:?}: {wide:.2} {tall:.2}"
        );
    }
}

/// Only what stands under a leader is held: the trunk grows in full, and a
/// branch is let go by as much as it has become a trunk.
#[test]
fn a_trunk_grows_in_full_and_a_new_one_is_let_go_by_degree() {
    let held = Traits {
        side_axis_reach: 0.4,
        ..traits_of(Preset::EuropeanBeech)
    };
    let reach = [(0, 0.), (1, 0.), (3, 0.), (1, 0.5), (1, 1.)].map(|(o, r)| held.axis_reach(o, r));
    for (got, want) in reach.into_iter().zip([1., 0.4, 0.4, 0.7, 1.]) {
        assert!((got - want).abs() < 1e-12, "{reach:?}");
    }
}
