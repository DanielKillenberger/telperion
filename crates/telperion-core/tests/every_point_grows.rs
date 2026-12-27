//! A point of the tree space a hair from another grows as that one does: no
//! row on its way to nothing leaves a piece of wood too short for the mesh.
mod over_seeds;
use over_seeds::over_seeds;
use telperion_core::{
    blend::families,
    pipeline::{self, Request},
    presets::{by_identity, Family},
};

fn at(id: &str, seed: u32) -> Family {
    let mut family = by_identity(id).expect("a shipped preset");
    family.skeleton.seed = seed;
    family
}

/// The triangles of the tree's wood that span no area; a tree refused for
/// them, or for anything else, is as bad as can be.
fn collapsed(family: &Family) -> f64 {
    match pipeline::build(family, Request::mesh()) {
        Ok(built) => built.outputs.wood.expect("wood was asked for").dropped as f64,
        Err(refused) => {
            println!("seed {}: {refused}", family.skeleton.seed);
            f64::INFINITY
        }
    }
}

/// At three years of needles a pine's shoots stop crooking. Just under it
/// they crook by next to nothing.
#[test]
fn a_pine_whose_needles_live_a_hair_under_three_years_grows() {
    over_seeds("a pine a hair under three years", 12, 0.0, |seed| {
        let mut pine = at("scots-pine", seed);
        pine.traits.wood.leaf_years -= 1e-7 * f64::from(1 + seed % 4 * 13);
        collapsed(&pine)
    })
    .holds(12, 0.0);
}

/// A spruce of six years passes three on its way to a tree that sheds.
#[test]
fn a_spruce_walks_past_three_years_to_a_broadleaf() {
    let broadleaves = [
        "european-beech",
        "silver-birch",
        "oregon-white-oak",
        "japanese-maple",
    ];
    over_seeds("a spruce passing three years", 12, 0.0, |seed| {
        let to = at(broadleaves[seed as usize % 4], seed);
        let from = at("norway-spruce", seed);
        let years = |f: &Family| f.traits.wood.leaf_years;
        let three = (years(&from) - 3.0) / (years(&from) - years(&to));
        let near = families(&from, &to, three + 1e-7).unwrap();
        assert!((-1e-5..0.0).contains(&(years(&near) - 3.0)));
        collapsed(&near)
    })
    .holds(12, 0.0);
}
