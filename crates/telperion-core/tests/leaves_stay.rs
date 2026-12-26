//! A crown keeps its leaves from one year to the next. Every shipped species
//! is grown on from its own age, and the beech, whose inner crown once stood
//! full and bare by turns, through all of its middle years.
mod leaf_years;
use leaf_years::{crown, flipping_share, over_years};
use telperion_core::presets::{by_identity, CATALOGUE};
use telperion_core::Family;

/// The largest share of a crown that may come and go in three years running.
const MOST: f64 = 0.02;

fn assert_leaves_stay(name: &str, family: Family, from: u32, to: u32) {
    let mut years = Vec::new();
    over_years(family, from, to, |age, mesh| {
        assert!(mesh.foliage_instances() > 0, "{name} is bare at {age}");
        years.push(crown(mesh));
        if let [.., a, b, c] = &years[..] {
            let share = flipping_share([a, b, c]);
            assert!(
                share <= MOST,
                "{name}: {:.1} % flips by {age}",
                100. * share
            );
        }
    });
}

#[test]
fn a_beech_keeps_its_inner_leaves_as_it_grows() {
    for seed in [42, 8, 15] {
        let mut beech = by_identity("european-beech").unwrap();
        beech.skeleton.seed = seed;
        assert_leaves_stay(&format!("beech {seed}"), beech, 18, 60);
    }
}

#[test]
fn every_shipped_species_keeps_its_leaves_past_its_own_age() {
    for &(_, id, ..) in CATALOGUE {
        let family = by_identity(id).unwrap();
        let age = family.age as u32;
        assert_leaves_stay(id, family, age, age + 4);
    }
}
