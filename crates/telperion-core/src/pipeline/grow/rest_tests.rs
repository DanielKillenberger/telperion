use super::super::environment_tests::{above, height};
use super::super::ModelConstants;
use super::*;
use crate::presets::{Preset, CATALOGUE};

fn rested(mut s: GrowthSession) -> GrowthSession {
    let small = Small::take(&mut s).unwrap();
    assert!(s.arena().segs.is_empty() && s.arena().cohorts.is_empty());
    small.give(&mut s).unwrap();
    s
}

#[test]
fn a_tree_that_rests_between_its_years_is_the_tree_that_does_not() {
    for (_, preset, ..) in CATALOGUE {
        let family = Preset::from_id(preset).unwrap().parameters();
        let begin = || {
            let traits = family.traits.to_traits();
            GrowthSession::begin(traits, ModelConstants::default(), 7)
        };
        let (mut awake, mut resting) = (begin(), rested(begin()));
        for year in 1..=26 {
            awake.grow_to(year);
            resting.grow_to(year);
            assert!(awake.state() == resting.state(), "{preset} {year}");
            resting = rested(resting);
            assert!(awake.state() == resting.state(), "{preset} {year}, rested");
        }
    }
}

/// A cut splits shoots and wakes buds, so fewer rules hold.
#[test]
fn a_cut_tree_rests_as_it_stands() {
    for preset in [
        Preset::OregonWhiteOak,
        Preset::JapaneseMaple,
        Preset::DatePalm,
    ] {
        let family = preset.parameters();
        let traits = family.traits.to_traits();
        let mut tree = GrowthSession::begin(traits, ModelConstants::default(), 7);
        tree.grow_to(20);
        tree.cut(&above(0.6 * height(&tree)), &family.canopy)
            .unwrap();
        let coats = tree.arena().stood.coats.len();
        assert_eq!(coats > 0, preset == Preset::DatePalm);
        for year in 21..=26 {
            let before = tree.state();
            tree = rested(tree);
            assert!(tree.state() == before, "{preset:?} {year}");
            tree.grow_to(year);
        }
    }
}

/// A pack between two years reads the tree and leaves it small.
#[test]
fn a_read_tree_grows_on_as_one_that_was_not() {
    use crate::mesh::{GrowthSession, RestingSession};
    let family = Preset::OregonWhiteOak.parameters();
    let mut awake = GrowthSession::begin(family.clone()).unwrap();
    let mut resting = RestingSession::new(GrowthSession::begin(family).unwrap());
    let drawn = |tree: &GrowthSession| {
        let year = f64::from(tree.committed());
        format!("{:?}", tree.drawn(year).unwrap())
    };
    for year in [12.0, 13.0] {
        awake.grow_to(year).unwrap();
        resting.wake().unwrap().grow_to(year).unwrap();
        resting.rest();
        let small = resting.held();
        for _ in 0..2 {
            assert!(resting.read(drawn).unwrap() == drawn(&awake), "{year}");
            assert_eq!(resting.held(), small);
        }
    }
}
