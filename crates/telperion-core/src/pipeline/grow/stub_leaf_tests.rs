//! The leaves on what a cut left of a twig, in the years after it. A stub too
//! short for a shoot once took a whole one's leaf, drawn as up to millions of
//! leaves too small to see.
use super::Solid;
use crate::mesh::{GrowthSession, TreeMesh};
use crate::over_seeds::{over_seeds, worst_of};
use crate::presets::Preset;

/// The ages a tree is cut at, and the metres above ground.
const CUTS: [(f64, f64); 4] = [(6., 0.5), (6., 1.), (15., 3.), (30., 3.)];

/// The mean area of a leaf, over that of the species' own.
fn mean_leaf(tree: &TreeMesh) -> Option<f64> {
    let leaves = &tree.foliage.instances;
    let area = |i| {
        let m = leaves.matrix(i);
        let long = |at: usize| m[at..at + 3].iter().map(|&c| f64::from(c).powi(2));
        let [across, along] = [0, 4].map(|at| long(at).sum::<f64>().sqrt());
        across * along
    };
    let sum: f64 = (0..leaves.len()).map(area).sum();
    (!leaves.is_empty()).then(|| sum / leaves.len() as f64)
}

/// How many times the leaves of the whole tree a square metre of leaf is drawn
/// as, at the worst of the five years after a cut and of a second cut then.
fn crowding(preset: Preset, seed: u32, (age, height): (f64, f64)) -> f64 {
    let mut family = preset.parameters();
    (family.age, family.skeleton.seed) = (age + 5., seed);
    let mut tree = GrowthSession::begin(family).unwrap();
    tree.grow_to(age).unwrap();
    let whole = mean_leaf(&tree.drawn(age).unwrap()).unwrap();
    let above = |y| Solid::from_world([0.; 3], 0., &[([0., y, 0.], [0., -1., 0.])]);
    tree.cut(&above(height)).unwrap();
    let mut drawn = Vec::new();
    for year in 1..=5 {
        let at = age + f64::from(year);
        tree.grow_to(at).unwrap();
        drawn.push(tree.drawn(at).unwrap());
    }
    tree.cut(&above(0.9 * height)).unwrap();
    drawn.push(tree.drawn(age + 5.).unwrap());
    worst_of(drawn.iter().filter_map(mean_leaf).map(|leaf| whole / leaf))
}

/// Every tree keeps the bar of three. A willow of few leaves comes to 2.4, as
/// those low in its crown are small by nature; the fault went to several hundred.
/// A cherry had it too, on 1 tree in 160 and none of the first 12.
fn holds(preset: Preset) {
    let of = |seed| worst_of(CUTS.map(|cut| crowding(preset, seed, cut)));
    over_seeds(&format!("{preset:?}"), 12, 3., of).holds(12, 3.);
}

#[test]
fn a_cut_birch_bears_leaves_of_its_size() {
    holds(Preset::SilverBirch);
}

#[test]
fn a_cut_willow_bears_leaves_of_its_size() {
    holds(Preset::WeepingWillow);
}

#[test]
fn a_cut_beech_bears_leaves_of_its_size() {
    holds(Preset::EuropeanBeech);
}

#[test]
fn a_cut_oak_bears_leaves_of_its_size() {
    holds(Preset::OregonWhiteOak);
}

#[test]
fn a_cut_spruce_bears_needles_of_its_size() {
    holds(Preset::NorwaySpruce);
}
