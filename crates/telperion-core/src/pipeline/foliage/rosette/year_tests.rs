//! A crown played through a year (Studio, Play Year): nothing in it jumps.
use super::placed;
use crate::{
    math::Vec3, mesh::GrowthSession, params::saved, pipeline::executor, presets::Preset, Family,
};
use std::collections::BTreeMap;

const STEPS: u32 = 240;

/// The crowns: a palm's of feathers, the start's of fans, and a tree fern's,
/// which makes half its fronds anew each year and keeps the dead.
fn crowns() -> [(&'static str, Family); 3] {
    let mut date = Preset::DatePalm.parameters();
    date.age = 12.;
    let start = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/studio/maker/starts/chinese-windmill-palm.tree.json"
    );
    let windmill = saved::read(&std::fs::read(start).unwrap()).unwrap();
    let mut fern = date.clone();
    let c = &mut fern.canopy;
    (c.rosette_fronds, c.frond_life, c.frond_establishment) = (36., 2., 0.);
    (c.skirt_fronds, c.skirt_length, c.skirt_pitch) = (10., 0.65, 100.);
    (c.skirt_wilt, c.frond_sag, c.frond_unrolling) = (25., 0.12, 0.3);
    [
        ("date palm", date),
        ("windmill palm", windmill),
        ("tree fern", fern),
    ]
}

/// Each frond by its serial: where its tip stands from its foot, and its
/// length, in lengths of a whole one.
type Tips = BTreeMap<i64, (Vec3, f64)>;

/// The crown at each step of the tree's last year.
fn year(family: &Family) -> Vec<Tips> {
    let blade = super::super::blade(&executor::element(family.element).unwrap());
    let whole = family.canopy.rachis_length;
    let mut session = GrowthSession::begin(family.clone()).unwrap();
    let tips = |step: u32| {
        let at = family.age - 1. + f64::from(step) / f64::from(STEPS);
        session.grow_to(at).unwrap();
        let tree = session.tree(at).unwrap();
        let tip = |p: super::Placed| {
            let (foot, long) = (p.frond.at, p.table.rachis_length);
            let straight = foot + p.frond.heading * long;
            let tip = p.stalk.course.map_or(straight, |course| course.at(1.)[0]);
            (p.frond.serial, ((tip - foot) * (1. / whole), long / whole))
        };
        placed(&tree, &family.canopy, blade).map(tip).collect()
    };
    (0..=STEPS).map(tips).collect()
}

/// A frond grows from nothing and is gone when nothing is left of it. Every
/// one of a year's stood whole on the day the buds opened, and as many old
/// ones were gone.
#[test]
fn a_years_fronds_come_and_go_by_degree() {
    for (name, family) in crowns() {
        let year = year(&family);
        let only = |a: &Tips, b: &Tips| {
            let alone = a.iter().filter(|(serial, _)| !b.contains_key(serial));
            alone.map(|(_, frond)| frond.1).fold(0., f64::max)
        };
        let steps = year
            .windows(2)
            .map(|w| only(&w[0], &w[1]).max(only(&w[1], &w[0])));
        let most = steps.fold(0., f64::max);
        let new = year[STEPS as usize]
            .keys()
            .filter(|k| !year[0].contains_key(k));
        let new = new.count();
        println!("{name}: {new} new fronds, the largest step {most:.3} of a frond");
        assert!(new > 5, "{name}: {new} new fronds");
        assert!(most < 0.1, "{name}: {most:.3} of a frond in one step");
    }
}

/// A new shoot leans another way than the last, on an upright stem by next to
/// nothing, and the crown stands still on it. It turned about the stem by as
/// much as the side the stem leans to. What is left is the shoot's own tilt,
/// under two degrees on the windmill palm.
#[test]
fn a_new_shoot_turns_no_crown() {
    for (name, family) in crowns() {
        let moved = |w: &[Tips]| {
            let both = w[0].iter().filter_map(|(k, a)| Some((a.0, w[1].get(k)?.0)));
            let moved: Vec<_> = both.map(|(a, b)| a.distance(b)).collect();
            moved.iter().sum::<f64>() / moved.len() as f64
        };
        let steps = year(&family);
        let most = steps.windows(2).map(moved).fold(0., f64::max);
        println!("{name}: a step moves the tips by up to {most:.4} of a frond");
        assert!(most < 0.03, "{name}: {most:.4} of a frond in one step");
    }
}
