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

#[test]
fn a_shoot_gains_leaves_and_length_by_degree_as_twigs_lengthen() {
    let broad = sagebrush();
    let mut needled = sagebrush();
    needled.element = Preset::NorwaySpruce.parameters().element;
    // A dwarf pine's, whose whole shoot is a tenth of a metre in every year
    // the sweep takes it through.
    (
        needled.traits.wood.leaf_years,
        needled.traits.form.twig_reach_m,
    ) = (6., 0.41);
    for (f, poorest) in [(&broad, 0.), (&needled, 1.4)] {
        let blade = crate::pipeline::foliage::build_element(f.element).unwrap();
        for opposite in [0., 0.5, 1.] {
            let (whole, whole_run, one) = shoot(f, &blade, 40., opposite);
            assert_eq!(one, 1.);
            let full = element_optical_area(&whole);
            let mut last: Option<(f64, f64)> = None;
            for step in 0..=3000 {
                let (drawn, run, share) = {
                    let reach = poorest + f64::from(step) / 75.;
                    shoot(f, &blade, reach, opposite)
                };
                let area = element_optical_area(&drawn) / full;
                let run = run / whole_run;
                assert!(run <= share.max(0.02) * 1.05, "{run} of a run on {share}");
                if let Some((a, r)) = last {
                    // A leaf in five grows in over a quarter of its spacing.
                    assert!((area - a).abs() < 0.05, "{a} to {area} at {share}");
                    assert!((run - r).abs() < 0.05, "{r} to {run} at {share}");
                }
                last = Some((area, run));
                if step == 0 {
                    assert!(area < 0.45, "{area} of the leaves on the shortest twigs");
                }
            }
            assert_eq!(last.unwrap().0, 1.);
        }
    }
}
