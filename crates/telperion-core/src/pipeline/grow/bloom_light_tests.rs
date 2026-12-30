use super::bloom_light::{well_lit, FULL, NONE};
use super::convert::tree_with_owners;
use super::engine::GrowthSession;
use super::light::LightField;
use super::traits::ModelConstants;
use super::Buds;
use crate::over_seeds::over_seeds;
use crate::pipeline::input::GrowInput;
use crate::presets::Preset;

/// A dense rosemary that flowers at its tips and from the side buds of its shoots.
#[test]
fn a_shoot_in_deep_shade_does_not_flower_and_one_in_the_sun_flowers_as_before() {
    let mut sunny = [0; 2];
    let short = |seed| 21. / dark_ends(seed, &mut sunny);
    over_seeds("a rosemary's 21 dark ends", 24, 1., short).holds(17, f64::INFINITY);
    // A hundred flowers in the sun a tree, and a hundred of them laid in part.
    assert!(sunny.iter().all(|&n| n > 2400), "{sunny:?}");
}

/// The ends in deep shade of a rosemary none of whose flowers is on one. A
/// climber has just overrun one side of it: what stood in such shade for years
/// it has shed itself. `sunny` counts its flowers in full light, and those of
/// them a bent end bears in part.
fn dark_ends(seed: u32, sunny: &mut [usize; 2]) -> f64 {
    let mut f = crate::params::overlay(
        &Preset::OregonWhiteOak.parameters(),
        &serde_json::from_str(include_str!("../../../tests/rosemary.json")).unwrap(),
    )
    .unwrap();
    f.age = 12.;
    f.bloom.flowering = 0.6;
    f.bloom.lateral_flowering = 0.4;
    let mut s = GrowthSession::begin(f.traits.to_traits(), ModelConstants::default(), seed.into());
    s.grow_to(12);
    let mut g = s.snapshot();
    let leaf = |i: usize| (g.arena.segs[i].midpoint_v3(), g.arena.seg_leaf_area(i));
    let living = (0..g.arena.segs.len()).filter(|&i| g.arena.segs[i].alive());
    let mut leaf: Vec<_> = living.map(leaf).collect();
    leaf.sort_by(|a, b| a.0[0].total_cmp(&b.0[0]));
    let side = leaf.len() / 7;
    leaf[..side].iter_mut().for_each(|leaf| leaf.1 += 0.2);
    g.light = LightField::build(&leaf, s.traits().extinction_k);
    let input = GrowInput::of(&f).unwrap();
    let (tree, owners) =
        tree_with_owners(&g.arena, &g.light, &g.sagged, 12, s.traits(), &input).unwrap();

    let light = |i: usize| g.light.sample(g.arena.segs[i].midpoint_v3());
    let leaves: Vec<_> = (0..g.arena.segs.len())
        .filter(|&i| g.arena.segs[i].alive())
        .map(|i| (light(i), g.arena.seg_leaf_area(i)))
        .collect();
    let mark = well_lit(&leaves).unwrap();
    let of = |node: u32| {
        let mut n = node as usize;
        while n >= tree.crossover {
            n = tree.nodes[n].parent.unwrap() as usize;
        }
        light(owners[n].0 as usize) / mark
    };
    let mut bearing = vec![true; g.arena.segs.len()];
    for s in g
        .arena
        .segs
        .iter()
        .filter(|s| s.alive() && s.parent != u32::MAX)
    {
        bearing[s.parent as usize] = false;
    }
    let dark = (0..g.arena.segs.len())
        .filter(|&i| g.arena.segs[i].alive() && bearing[i] && light(i) < NONE * mark)
        .count();

    let lit = tree.blooms.iter().filter(|b| of(b.node) >= FULL);
    sunny[0] += lit.clone().count();
    sunny[1] += lit.filter(|b| b.share == 0.6).count();
    let buds = tree.wood_blooms.iter().map(|b| b.bloom);
    for b in tree.blooms.iter().copied().chain(buds) {
        assert!(of(b.node) > NONE, "a flower at {} of the light", of(b.node));
    }
    dark as f64
}

#[test]
fn old_wood_flowers_without_light_of_its_own() {
    let old = Buds {
        lateral: 0.,
        old: 0.8,
        ..Buds::default()
    };
    assert_eq!(old.share(0.1, 20., 0.), old.share(0.1, 20., 1.));
    assert!(old.share(0.1, 20., 0.) > 0.5);
    let young = Buds {
        lateral: 0.8,
        old: 0.,
        ..Buds::default()
    };
    assert_eq!(young.share(0.002, 1., 0.), 0.);
    assert!(young.share(0.002, 1., 0.5) < young.share(0.002, 1., 1.));
}

#[test]
fn one_leader_above_the_crown_does_not_set_the_mark() {
    let leaves = [(0.98, 0.1), (0.4, 1.0), (0.38, 1.0), (0.1, 5.0)];
    assert_eq!(well_lit(&leaves).unwrap(), 0.4);
}
