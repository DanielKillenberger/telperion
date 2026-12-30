//! How far a joined leaf's coarser levels stand from the leaf.
use super::*;
use crate::pipeline::foliage::{build_element, complete, levels::distance_to_triangle};
use crate::rng::Rng;
use std::collections::HashSet;

/// How far the farthest corner that level `k` draws stands off the finest.
fn off(e: &Element, k: usize) -> f64 {
    let finest = e.indices.as_chunks::<3>().0;
    let on: HashSet<_> = e.indices.iter().map(|&i| bits(e, i)).collect();
    let level = &e.levels[k].indices;
    let own: HashSet<u32> = e.level_indices[level.start as usize..level.end as usize]
        .iter()
        .copied()
        .filter(|&i| !on.contains(&bits(e, i)))
        .collect();
    let at = |i: u32| e.positions[i as usize];
    let near = |i: u32| {
        let far = finest.iter().map(|t| {
            let [a, b, c] = t.map(at);
            distance_to_triangle(at(i), a, b, c)
        });
        far.fold(f64::INFINITY, f64::min)
    };
    own.into_iter().map(near).fold(0., f64::max)
}

fn bits(e: &Element, i: u32) -> [u64; 3] {
    let p = e.positions[i as usize];
    [p.x, p.y, p.z].map(f64::to_bits)
}

/// A joined leaf of leaflets 0.1 m long, anywhere in what its rows span.
fn anywhere(rng: &mut Rng) -> (ElementParams, CanopyParams) {
    let leaf = ElementParams {
        length: 0.1,
        width: rng.range(0.02, 0.09),
        curl: rng.range(0., 0.6),
        cup: rng.range(0., 0.4),
        widest_at: rng.range(0.25, 0.6),
        connector_length: 0.01,
        // Every third grows back past its stalk.
        cordation: rng.range(-0.6, 0.3).max(0.),
        axial_segments: rng.range(6., 20.) as u32,
        cross_segments: 4,
        ..ElementParams::default()
    };
    let costa = rng.range(0., 1.) < 0.5;
    let canopy = CanopyParams {
        size: 1.,
        rosette_fronds: 5.,
        leaflet_count: rng.range(3., 24.).floor(),
        leaflet_fan_arc: rng.range(0., 360.),
        leaflet_fan_spread: rng.range(0., 1.),
        leaflet_pitch: rng.range(20., 80.),
        leaflet_taper: rng.range(0., 0.5),
        leaflet_join: 10_f64.powf(rng.range(-2.7, -0.1)),
        // Without a costa nothing groups the leaflets: a palmate leaf's is short.
        rachis_length: rng.range(0.001, if costa { 0.2 } else { 0.01 }),
        ..CanopyParams::default()
    };
    (leaf, canopy)
}

/// The levels of `e` that a corner stands farther off the leaf than they say,
/// and those that say farther than the leaf itself reaches.
fn astray(e: &Element, name: &str) -> Vec<String> {
    let corners = e.indices.iter().map(|&i| e.positions[i as usize]);
    let reach = corners.map(Vec3::length).fold(0., f64::max);
    let levels = e.levels.iter().enumerate();
    let astray = levels.filter_map(|(k, level)| {
        let (off, states) = (off(e, k), level.deviation);
        let told = format!("{name} level {k}: {off:.4} m, states {states:.4}, the leaf {reach:.4}");
        (off > states + 1e-9 || states > reach).then_some(told)
    });
    astray.collect()
}

/// No corner of a level stands farther off the leaf than the level says,
/// whatever the leaf.
#[test]
fn no_level_reaches_farther_than_it_states() {
    let mut rng = Rng::new(7);
    let all: Vec<_> = (0..400)
        .flat_map(|n| {
            let (leaf, canopy) = anywhere(&mut rng);
            let e = frond(build_element(leaf).unwrap(), &leaf, &canopy).unwrap();
            assert!(whole(&canopy, false).0 > 1);
            let mut all = astray(&e, &n.to_string());
            all.extend(astray(&complete(e, 1, true), &format!("{n} as drawn")));
            all
        })
        .collect();
    assert!(all.is_empty(), "{} stray: {all:#?}", all.len());
}

/// Nor where a hundred broad leaflets lie over one another all round.
#[test]
fn overlapping_leaflets_make_no_level_wider_than_the_leaf() {
    let leaf = ElementParams {
        length: 0.1,
        width: 0.08,
        base_fullness: 3.,
        tip_sharpness: 1.,
        widest_at: 0.5,
        cup: 0.,
        curl: 0.,
        ..ElementParams::default()
    };
    for leaflet_count in [40., 100., 256.] {
        let canopy = CanopyParams {
            size: 1.,
            rosette_fronds: 5.,
            leaflet_count,
            leaflet_fan_spread: 1.,
            leaflet_fan_arc: 360.,
            leaflet_join: 0.01,
            rachis_length: 0.001,
            scatter: 0.,
            size_variation: 0.,
            ..CanopyParams::default()
        };
        let e = frond(build_element(leaf).unwrap(), &leaf, &canopy).unwrap();
        let mut all = astray(&e, "built");
        all.extend(astray(&complete(e, 1, true), "drawn"));
        assert!(all.is_empty(), "{leaflet_count}: {all:#?}");
    }
}

/// The same of the windmill palm the tree maker starts from.
#[test]
fn the_windmill_palms_levels_say_how_far_they_reach() {
    let start = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/studio/maker/starts/chinese-windmill-palm.tree.json"
    );
    let palm = crate::params::saved::read(&std::fs::read(start).unwrap()).unwrap();
    assert!(palm.canopy.leaflet_join > 0.);
    let raw = build_element(palm.element).unwrap();
    let e = complete(frond(raw, &palm.element, &palm.canopy).unwrap(), 1, true);
    let all = astray(&e, "palm");
    assert!(all.is_empty(), "{all:#?}");
}
