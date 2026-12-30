//! A leaf is told from the others by a number it keeps for life.
use super::*;
use crate::{
    foliage::{Element, Instances, Wedge},
    mesh::GrowthSession,
    params::saved,
    pipeline::{executor, foliage::rosette, Detail},
    presets::Preset,
    Family,
};
use std::collections::HashMap;

/// The low bits of a stored leaf's place and size.
fn key(leaf: Leaf) -> u32 {
    let place = leaf[1] & 3 | (leaf[1] >> 16 & 3) << 2 | (leaf[2] & 3) << 4;
    place | (leaf[2] >> 16 & 15) << 6
}

/// A year in twelve pictures, as Play Year shows it.
fn year(age: f64) -> impl Iterator<Item = f64> {
    (0..=12).map(move |month| age - 1. + f64::from(month) / 12.)
}

/// The leaves of `now` that `last` had too, and how many of them kept `key`.
fn kept(last: &HashMap<u64, u32>, now: &HashMap<u64, u32>) -> [usize; 2] {
    let both = now
        .iter()
        .filter_map(|(leaf, key)| Some((last.get(leaf)?, key)));
    both.fold([0, 0], |[all, same], (a, b)| {
        [all + 1, same + usize::from(a == b)]
    })
}

/// Every pair of pictures: all that stay keep theirs.
fn holds(name: &str, pictures: Vec<HashMap<u64, u32>>, least: usize) {
    let pairs = pictures.windows(2).map(|w| kept(&w[0], &w[1]));
    let [all, same] = pairs.fold([0, 0], |a, b| [a[0] + b[0], a[1] + b[1]]);
    assert!(all > least, "{name}: only {all} leaves stay");
    assert_eq!(
        same, all,
        "{name}: leaves that keep their key, of those that stay"
    );
}

#[test]
fn a_leaf_keeps_its_key_through_a_year() {
    let mut birch = Preset::SilverBirch.parameters();
    birch.age = 12.;
    let mut session = GrowthSession::begin(birch).unwrap();
    let pictures = year(12.).map(|at| {
        session.unfold_to(at).unwrap();
        let full = session.mesh_with_growth(at, Detail::FULL, None).unwrap();
        let leaves = full.0.foliage.instances.leaves;
        let keys = full.3.leaf_keys.into_iter();
        keys.zip(leaves.into_iter().map(key)).collect()
    });
    holds("birch", pictures.collect(), 1000);
}

/// The leaflets of a tree's fronds, each by its frond's serial and its own.
fn fronds(
    session: &GrowthSession,
    family: &Family,
    element: &Element,
    at: f64,
) -> HashMap<u64, u32> {
    let (tree, wedge) = (session.tree(at).unwrap(), Wedge::of(element));
    let blade = crate::pipeline::foliage::blade(element);
    let mut out = Instances::new(session.drawn(at).unwrap().foliage.instances.reference);
    let (canopy, to) = (&family.canopy, (blade, &wedge));
    rosette::clothe(&tree, 1, canopy, to, &mut out, None).unwrap();
    let whole = crate::pipeline::foliage::joined::sheeted(canopy) > 0.;
    let names = rosette::placed(&tree, canopy, blade).flat_map(|p| {
        let count = if whole { 1 } else { p.count as u64 };
        (0..count).map(move |leaflet| (p.frond.serial as u64) << 32 | leaflet)
    });
    let stored = names.zip(out.leaves);
    // One that has fallen is drawn at no size.
    let drawn = stored.filter(|(_, leaf)| leaf[2] >> 16 & 0x7fff != 0);
    drawn.map(|(name, leaf)| (name, key(leaf))).collect()
}

#[test]
fn a_frond_keeps_its_key_through_a_year() {
    let mut date = Preset::DatePalm.parameters();
    date.age = 12.;
    let start = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/studio/maker/starts/chinese-windmill-palm.tree.json"
    );
    let windmill = saved::read(&std::fs::read(start).unwrap()).unwrap();
    for (name, family, least) in [("date palm", date, 1000), ("windmill palm", windmill, 100)] {
        let element = executor::element(family.element).unwrap();
        let mut session = GrowthSession::begin(family.clone()).unwrap();
        let pictures = year(family.age).map(|at| {
            session.grow_to(at).unwrap();
            fronds(&session, &family, &element, at)
        });
        holds(name, pictures.collect(), least);
    }
}
