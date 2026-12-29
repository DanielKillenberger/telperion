//! A shoot on twigs too short for a whole one carries fewer leaves by degree.
use super::*;
use crate::{params, presets::Preset, Family};

fn sagebrush() -> Family {
    let recipe = serde_json::from_str(include_str!("../../../../tests/sagebrush.json")).unwrap();
    params::overlay(&Preset::EuropeanBeech.parameters(), &recipe).unwrap()
}

/// The shoot of `f` in a year `reach` as good for its shoots as its own, and
/// the share of a whole one it is.
fn shoot(f: &Family, blade: &Element, reach: f64, opposite: f64) -> (Element, Shoot, f64) {
    let mut traits = f.traits.to_traits();
    traits.shoot_max_m *= reach;
    let area = element_optical_area(blade);
    let (drawn, run) = build_composite_spray(
        blade.clone(),
        SHOOTLET_TARGET_AREA,
        &traits,
        &f.element,
        &CanopyParams {
            spray_flatten: f.canopy.spray_flatten,
            opposite_leaves: opposite,
            ..Default::default()
        },
        None,
    )
    .unwrap();
    drawn.validate().unwrap();
    let share = shoot_share(&traits, &f.element, SHOOTLET_TARGET_AREA / area);
    (drawn, run, share)
}

/// The leaf area a shoot carries, in leaves.
fn carried((drawn, shoot): (&Element, &Shoot), blade: &Element) -> f64 {
    let seats = shoot.seats().map(|s| s.size * s.size);
    let copies = seats.reduce(|a, b| a + b).unwrap_or(1.);
    copies * element_optical_area(drawn) / element_optical_area(blade)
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

/// The same with the scales of a cedar, pressed on and set in a flat fan.
fn scaled(years: f64, reach: f64) -> Family {
    let mut f = needled(years, reach);
    let e = &mut f.element;
    (e.length, e.width, e.scale_appress) = (0.004, 0.0027, 0.92);
    f.canopy.spray_flatten = 0.88;
    f
}

#[test]
fn a_shoot_gains_leaves_and_length_by_degree_as_twigs_lengthen() {
    // Each family, and the reach from one step to the next.
    for (f, pace) in [
        (sagebrush(), 0.01),
        (needled(6., 0.15), 1e-3),
        (needled(15., 0.35), 6e-4),
        (scaled(6., 0.15), 1e-3),
    ] {
        let blade = crate::pipeline::foliage::build_element(f.element).unwrap();
        // Where a leaf sits: its vertex nearest the point it turns about.
        let foot = (0..blade.positions.len())
            .min_by(|&a, &b| {
                let far = |i: usize| blade.positions[i].length();
                far(a).total_cmp(&far(b))
            })
            .unwrap();
        for opposite in [0., 0.5, 1.] {
            let mut last: Option<(f64, f64)> = None;
            let mut began = None;
            // From no twig to the first that bears a whole shoot; below its
            // own reach a family's shoot can be whole because it is short.
            for step in 0.. {
                let reach = pace * f64::from(step);
                let (drawn, run, share) = shoot(&f, &blade, reach, opposite);
                let area = carried((&drawn, &run), &blade);
                let run = run.length;
                let first = drawn.positions[foot].y;
                // A fan of scales starts at its seat, 3 mm up the twig.
                let end = run.max(0.003) + 1e-3;
                assert!(first > -1e-3 && first <= end, "{first} on {run}");
                if let Some((a, r)) = last {
                    assert!((area - a).abs() < 0.5, "{a} to {area} leaves at {step}");
                    assert!((run - r).abs() < 2e-3, "{r} to {run} m at {step}");
                }
                last = Some((area, run));
                began.get_or_insert(area);
                if share >= 1. && reach > 1. {
                    break;
                }
            }
            let (began, whole) = (began.unwrap(), last.unwrap().0);
            assert!(began < 0.45 * whole, "{began} of {whole} leaves");
        }
    }
}

/// However short the shoot, its first leaf, or pair of them, is whole. A
/// shoot's own leaves differ by 0.70 to 1.13; one growing in goes below.
#[test]
fn the_basal_leaves_keep_their_length_on_the_shortest_shoot() {
    for f in [needled(15., 0.35), needled(6., 0.15), scaled(6., 0.15)] {
        let blade = crate::pipeline::foliage::build_element(f.element).unwrap();
        let n = blade.positions.len();
        let long = |leaf: &[Vec3]| {
            let from = |p: &Vec3| leaf.iter().map(|q| (*q - *p).length()).fold(0., f64::max);
            leaf.iter().map(from).fold(0., f64::max)
        };
        let set = long(&blade.positions);
        for opposite in [0, 1] {
            for step in 0..200 {
                let reach = 0.01 * f64::from(step);
                let (drawn, ..) = shoot(&f, &blade, reach, opposite as f64);
                // Its partner stands on the foot of the first.
                let foot = drawn.positions[0];
                let leaves = drawn.positions.chunks(n);
                for leaf in leaves
                    .filter(|l| l.len() == n && l[0].distance(foot) < 1e-9)
                    .take(1 + opposite)
                {
                    let of = long(leaf) / set;
                    assert!(
                        of > 0.69,
                        "{of} of its length at {reach}, opposite {opposite}"
                    );
                }
            }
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
        let (drawn, run, share) = shoot(&f, &blade, reach, 0.);
        (carried((&drawn, &run), &blade), share)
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
