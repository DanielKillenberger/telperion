//! A shoot on twigs too short for a whole one carries fewer leaves by degree.
use super::*;
use crate::{params, presets::Preset, Family};

fn sagebrush() -> Family {
    let recipe = serde_json::from_str(include_str!("../../../../tests/sagebrush.json")).unwrap();
    params::overlay(&Preset::EuropeanBeech.parameters(), &recipe).unwrap()
}

/// The shoot of `f` in a year `reach` as good for its shoots as its own, its
/// length and the share of a whole one it is.
fn shoot(f: &Family, blade: &Element, reach: f64, opposite: f64) -> (Element, f64, f64) {
    let mut traits = f.traits.to_traits();
    traits.shoot_max_m *= reach;
    let area = element_optical_area(blade);
    let (drawn, run) = build_composite_spray(
        blade.clone(),
        SHOOTLET_TARGET_AREA,
        &traits,
        &f.element,
        0.,
        None,
        opposite,
        0.,
    )
    .unwrap();
    drawn.validate().unwrap();
    let share = shoot_share(&traits, &f.element, SHOOTLET_TARGET_AREA / area);
    (drawn, run, share)
}

#[test]
fn every_preset_has_room_for_whole_shoots() {
    for &(_, name, _, _) in crate::presets::CATALOGUE {
        let f = params::by_identity(name).unwrap();
        for ratio in [1., 2., 3., 5., 7., 12., 150.] {
            let share = shoot_share(&f.traits.to_traits(), &f.element, ratio);
            assert_eq!(share, 1., "{name} at {ratio}");
        }
    }
}

/// A shoot of needles that live `years`, on twigs of `reach`.
fn needled(years: f64, reach: f64) -> Family {
    let mut f = sagebrush();
    f.element = Preset::NorwaySpruce.parameters().element;
    f.traits.wood.leaf_years = years;
    f.traits.form.twig_reach_m = reach;
    f
}

#[test]
fn a_shoot_gains_leaves_and_length_by_degree_as_twigs_lengthen() {
    for f in [
        sagebrush(),
        needled(6., 0.41),
        needled(6., 0.15),
        needled(15., 0.35),
    ] {
        let blade = crate::pipeline::foliage::build_element(f.element).unwrap();
        let leaf = element_optical_area(&blade);
        // Where a leaf sits: its vertex nearest the point it turns about.
        let foot = (0..blade.positions.len())
            .min_by(|&a, &b| {
                let far = |i: usize| blade.positions[i].length();
                far(a).total_cmp(&far(b))
            })
            .unwrap();
        for opposite in [0., 0.5, 1.] {
            let mut last: Option<(f64, f64)> = None;
            for step in 0..=4000 {
                let (drawn, run, _) = shoot(&f, &blade, f64::from(step) / 1600., opposite);
                let area = element_optical_area(&drawn) / leaf;
                let first = drawn.positions[foot].y;
                assert!(first > -1e-3 && first <= run + 1e-3, "{first} on {run}");
                if let Some((a, r)) = last {
                    assert!((area - a).abs() < 0.5, "{a} to {area} leaves at {step}");
                    assert!((run - r).abs() < 2e-3, "{r} to {run} m at {step}");
                }
                last = Some((area, run));
            }
            let (whole, _, share) = shoot(&f, &blade, 40., opposite);
            assert_eq!(share, 1.);
            assert!(element_optical_area(&whole) >= last.unwrap().0 * leaf);
        }
    }
}

/// The leaves are placed by the share of a whole shoot each one carries, so
/// a shoot that carries more or fewer thins or crowds the tree.
#[test]
fn a_shoot_of_needles_carries_the_share_it_is_placed_by() {
    let f = needled(15., 1.32);
    let blade = crate::pipeline::foliage::build_element(f.element).unwrap();
    let needles = |reach| {
        let (drawn, _, share) = shoot(&f, &blade, reach, 0.);
        let count = element_optical_area(&drawn) / element_optical_area(&blade);
        (count, share)
    };
    let (whole, _) = needles(40.);
    let mut cut_short = 0;
    for step in 1..=400 {
        let reach = f64::from(step) / 100.;
        let mut traits = f.traits.to_traits();
        traits.shoot_max_m *= reach;
        if shootlet_spacing(&traits) < needled_axis(1.) {
            continue; // The whole shoot is a shorter one here.
        }
        let (count, share) = needles(reach);
        let placed = whole * share * share;
        assert!((count - placed).abs() < 0.03 * whole, "{count} of {placed}");
        cut_short += usize::from(share > 0.7 && share < 1.);
    }
    assert!(cut_short > 5, "{cut_short} shoots were cut a little");
}
