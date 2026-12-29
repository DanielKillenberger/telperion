//! Every leaf of a shoot stands on its twig, whatever its base.
use super::{build_composite_spray, element_optical_area, SHOOTLET_TARGET_AREA};
use crate::math::Vec3;
use crate::pipeline::foliage::{build_element, CanopyParams, Element, ElementParams};
use crate::presets::Preset;

/// A shoot of a willow's leaves, small and on long stalks, grown `cordation`
/// back past them.
fn shoot(cordation: f64) -> Element {
    grown(cordation, 1., 0.)
}

/// The same with every leaf `size` as large and closed on it by `appress`: a
/// shoot of short ones forks by that.
fn grown(cordation: f64, size: f64, appress: f64) -> Element {
    let f = Preset::WeepingWillow.parameters();
    let leaf = ElementParams {
        length: 0.05 * size,
        width: 0.01 * size,
        connector_length: 0.02 * size,
        cordation,
        scale_appress: appress,
        ..f.element
    };
    let base = build_element(leaf).unwrap();
    let (area, traits) = (element_optical_area(&base), f.traits.to_traits());
    let canopy = CanopyParams::default();
    let target = SHOOTLET_TARGET_AREA;
    build_composite_spray(base, target, &traits, &leaf, &canopy, Some(area))
        .unwrap()
        .0
}

/// A shoot that does not fork, and one that does.
const WAYS: [(f64, f64); 2] = [(1., 0.), (0.1, 0.5)];

/// How many blades each level but the card draws, and how many of them have a
/// stalk the mask never cuts from the twig's axis on.
fn stood(e: &Element) -> Vec<(usize, usize)> {
    let on = e.coords.as_chunks::<2>().0;
    let each = e.levels[1..].iter().map(|l| {
        let drawn = &e.level_indices[l.indices.start as usize..l.indices.end as usize];
        let count = |least: &dyn Fn(usize) -> bool| {
            let mut met: Vec<_> = drawn.iter().map(|&i| i as usize).collect();
            met.sort_unstable();
            met.dedup();
            met.into_iter().filter(|&i| least(i)).count()
        };
        let stalks = drawn.as_chunks::<3>().0.iter();
        let stalks = stalks.filter(|t| t.iter().all(|&i| on[i as usize] == [0.; 2]));
        let stalks: Vec<_> = stalks.flatten().map(|&i| i as usize).collect();
        let axis = |i: usize| Vec3::new(e.positions[i].x, 0., e.positions[i].z).length() < 1e-9;
        let tips = count(&|i| on[i] == [1., 0.]);
        (tips, count(&|i| stalks.contains(&i) && axis(i)))
    });
    each.collect()
}

#[test]
fn every_notched_leaf_of_a_shoot_has_its_stalk() {
    for cordation in [0.01, 0.15, 0.3] {
        let stood = stood(&shoot(cordation));
        assert_eq!(stood.len(), 3);
        for (blades, stalks) in stood {
            assert!(
                blades > 5 && stalks == blades,
                "{cordation}: {stalks} of {blades}"
            );
        }
    }
}

/// The blade's foot leaves the twig as the notch opens, not at once, on every
/// level but the card and from the first trace of a notch on.
#[test]
fn a_shoots_leaves_let_go_of_the_twig_by_degree() {
    let moved = |a: &Element, b: &Element| {
        assert_eq!(a.positions.len(), b.positions.len());
        // But the card's, whose width is counted in cells.
        let drawn = &a.level_indices[a.levels[1].indices.start as usize..];
        let drawn = drawn.iter().map(|&i| i as usize);
        let each = drawn.map(|i| (a.positions[i] - b.positions[i]).length());
        each.fold(0., f64::max)
    };
    let mut last = shoot(0.);
    for (size, appress) in WAYS {
        let trace = moved(&grown(0., size, appress), &grown(1e-9, size, appress));
        assert!(trace < 1e-6, "{size}, a trace of a notch: {trace}");
    }
    for step in 1..=30 {
        let next = shoot(0.001 * f64::from(step));
        let most = moved(&last, &next);
        assert!(most < 0.002, "{step}: {most}");
        last = next;
    }
}

/// A stalk that is hardly there yet has no triangle without an area.
#[test]
fn a_trace_of_a_notch_is_a_sound_shoot() {
    for cordation in [1e-300, 1e-20, 1e-12, 1e-9, 1e-6, 1e-3] {
        for (size, appress) in WAYS {
            let sound = grown(cordation, size, appress).validate();
            sound.expect("a sound shoot");
        }
    }
}
