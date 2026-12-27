//! A point of the tree space a hair from another grows as that one does: no
//! row on its way to nothing leaves a piece of wood too short for the mesh.
mod over_seeds;
use over_seeds::over_seeds;
use telperion_core::{
    blend::families,
    catalogue::entry,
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

/// The pieces of wood of one run under a fiftieth of a millimetre long: what
/// is left of a length on its way to nothing. A refused tree is as bad as can
/// be. Where a run starts beside its bearer's own node is left out: that
/// piece lies in the bearer's wood.
fn slivers(family: &Family) -> f64 {
    let built = match pipeline::build(family, Request::mesh()) {
        Ok(built) => built,
        Err(refused) => {
            println!("seed {}: {refused}", family.skeleton.seed);
            return f64::INFINITY;
        }
    };
    let nodes = &built.skeleton.tree.nodes;
    let short = nodes.iter().filter(|node| {
        let Some(from) = node.parent.map(|p| &nodes[p as usize]) else {
            return false;
        };
        from.branch == node.branch && node.position.distance(from.position) < 2e-5
    });
    let wood = built.outputs.wood.expect("wood was asked for");
    (short.count() + wood.dropped) as f64
}

/// `id` grows whole with `row` at each of `values`, whatever its seed.
fn grows_with(id: &str, row: &str, values: &[f64]) {
    over_seeds(&format!("{id} with {row} by a hair"), 12, 0.0, |seed| {
        let mut family = at(id, seed);
        let value = values[seed as usize % values.len()];
        entry(row).expect("a row").set(&mut family).put(value);
        slivers(&family)
    })
    .holds(12, 0.0);
}

/// A fan gathers its leaflets' stations into one point.
#[test]
fn a_palm_a_hair_from_a_fan_grows() {
    let gathered = [0.9999, 0.99999, 0.999999, 0.9999999];
    grows_with("date-palm", "/canopy/leafletFanSpread", &gathered);
}

/// A dead frond as good as gone still has every station of its rachis.
#[test]
fn a_palm_whose_dead_fronds_are_a_hair_long_grows() {
    let short = [1e-7, 1e-6, 1e-5, 1e-4];
    grows_with("date-palm", "/canopy/skirtLength", &short);
}

#[test]
fn a_palm_whose_rachis_is_a_hair_long_grows() {
    let short = [1e-7, 1e-5, 1e-4, 1e-3];
    grows_with("date-palm", "/canopy/rachisLength", &short);
}

/// A boot of the trunk's lattice as good as without width.
#[test]
fn a_palm_whose_boots_are_a_hair_wide_grows() {
    let narrow = [1e-8, 1e-7, 1e-6];
    grows_with("date-palm", "/canopy/leafBaseWidth", &narrow);
}

/// A boot that stands as good as nowhere out of the bark.
#[test]
fn a_palm_whose_boots_are_a_hair_long_grows() {
    let short = [1e-8, 1e-7, 1e-6];
    grows_with("date-palm", "/canopy/leafBaseLength", &short);
}

/// A joint a hair from forking to both sides ends its shoot a hair on.
#[test]
fn a_beech_a_hair_from_forking_in_pairs_grows() {
    let paired = [0.9999, 0.99999, 0.999999, 0.9999999];
    grows_with("european-beech", "/traits/form/oppositeBranching", &paired);
}
