//! A crown keeps its leaves from one year to the next. Every shipped species
//! is grown on from its own age, and the beech, whose inner crown once stood
//! full and bare by turns, through all of its middle years.
mod leaf_years;
mod over_seeds;
use leaf_years::{crown, flipping_share, over_years};
use over_seeds::over_seeds;
use rayon::prelude::*;
use telperion_core::presets::{by_identity, CATALOGUE};
use telperion_core::Family;

/// The largest share of a crown that may come and go in three years running.
const MOST: f64 = 0.02;

/// The largest share of a crown that comes and goes in three years running.
fn most_flips(name: &str, family: Family, from: u32, to: u32) -> f64 {
    let (mut years, mut most) = (Vec::new(), 0f64);
    over_years(family, from, to, |age, mesh| {
        assert!(mesh.foliage_instances() > 0, "{name} is bare at {age}");
        years.push(crown(mesh));
        if let [.., a, b, c] = &years[..] {
            most = most.max(flipping_share([a, b, c]));
            years.remove(0);
        }
    });
    most
}

#[test]
fn a_beech_keeps_its_inner_leaves_as_it_grows() {
    // Its middle years, where nearly every beech flips most. Before the trunk
    // lost its hidden rules 2 of beeches 1 to 24 passed the limit, the worst at
    // 4.1 %: of eight, two may, a false red in 41. The mean says more: it was
    // 1.0 %, give or take 0.7, and half as much again would show.
    let flips = |seed| {
        let mut beech = by_identity("european-beech").unwrap();
        beech.skeleton.seed = seed;
        most_flips(&format!("beech {seed}"), beech, 30, 47)
    };
    let flips: Vec<f64> = (1..=8).into_par_iter().map(flips).collect();
    let survey = over_seeds("a beech's leaves", 8, MOST, |k| flips[k as usize - 1]);
    survey.holds(6, 0.042);
    assert!(survey.mean < 0.0148, "{:.4} flips at the mean", survey.mean);
}

#[test]
fn every_shipped_species_keeps_its_leaves_past_its_own_age() {
    for &(_, id, ..) in CATALOGUE {
        let family = by_identity(id).unwrap();
        let age = family.age as u32;
        let share = most_flips(id, family, age, age + 4);
        assert!(share <= MOST, "{id}: {:.1} % flips", 100. * share);
    }
}
