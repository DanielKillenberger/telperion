//! Every leaf of a shoot stands on its twig, whatever its base.
use super::{build_composite_spray, element_optical_area, SHOOTLET_TARGET_AREA};
use crate::math::Vec3;
use crate::pipeline::foliage::{build_element, CanopyParams, Element, ElementParams};
use crate::presets::Preset;

/// A shoot of a willow's leaves, small and on long stalks, grown `cordation`
/// back past them.
fn shoot(cordation: f64) -> Element {
    let f = Preset::WeepingWillow.parameters();
    let leaf = ElementParams {
        length: 0.05,
        width: 0.01,
        connector_length: 0.02,
        cordation,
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

/// The blade's foot leaves the twig as the notch opens, not at once.
#[test]
fn a_shoots_leaves_let_go_of_the_twig_by_degree() {
    let mut last = shoot(0.);
    let blades = stood(&last)
        .iter()
        .map(|(blades, _)| *blades)
        .max()
        .unwrap();
    for step in 1..=30 {
        let next = shoot(0.001 * f64::from(step));
        let own = blades
            * build_element(ElementParams::default())
                .unwrap()
                .positions
                .len();
        let moved = last.positions.iter().zip(&next.positions).take(own);
        let most = moved.map(|(a, b)| (*a - *b).length()).fold(0., f64::max);
        assert!(most < 0.002, "{step}: {most}");
        last = next;
    }
}
