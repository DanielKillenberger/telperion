//! Shade at the side strengthens a trunk over its boughs, and leaves a bough's
//! hold over its own branches alone.
use super::arena::{mark_main_stem, Segment, FLAG_ALIVE, FLAG_TERMINAL_ALIVE};
use super::environment_tests::{above, canopy_of, height, session, traits_of};
use super::hold::{holds, Hold};
use super::propose::continuation_key;
use super::traits::{ModelConstants, Traits};
use super::GrowthSession;
use crate::over_seeds::over_seeds;
use crate::presets::{self, Preset, CATALOGUE};
use rayon::prelude::*;

/// The living end of an axis on `parent`, aged `pa`.
fn piece(parent: u32, key: u64, pa: f64) -> Segment {
    Segment {
        parent,
        key,
        pa,
        birth_year: if parent == u32::MAX { 1 } else { 2 },
        recruitment: 1.,
        flags: FLAG_ALIVE | FLAG_TERMINAL_ALIVE,
        ..Segment::default()
    }
}

/// A leader's next piece, and a branch born `back` of a step behind it.
fn fork(back: f64) -> [Hold; 2] {
    let (traits, mc) = (traits_of(Preset::EuropeanBeech), ModelConstants::default());
    let mut arena = session(traits, 1).arena().clone();
    let behind = back * traits.pa_step_eff(&mc);
    arena.segs = vec![
        piece(u32::MAX, 7, 0.1),
        piece(0, continuation_key(7, 2u16), 0.12),
        piece(0, 9, 0.1 + behind),
    ];
    let held = holds(&arena, &[true, true, false], &traits, &mc);
    [held[1], held[2]]
}

/// A bud that runs on leads, and so does each of two equal stems. From there to
/// a whole step behind, which is a bough, the hold slides.
#[test]
fn how_far_a_branch_is_a_trunk_slides_with_its_set_back() {
    let equal = ModelConstants::default().relay_pa_frac;
    let mut before = 1.;
    for k in 0..=100 {
        let back = f64::from(k) / 100.;
        let [leader, branch] = fork(back);
        assert_eq!((leader.stem, leader.own), (1., 0.));
        assert!(
            branch.stem <= before && before - branch.stem < 0.02,
            "{back}"
        );
        assert_eq!(branch.own, 0., "the trunk gave the branch its age");
        assert!(back >= equal || branch.stem == 1., "{back}: {branch:?}");
        before = branch.stem;
    }
    assert!(before < 1e-9, "a whole step behind is a bough: {before}");
}

/// Shade weakens a branch only for the age its trunk gave it. What a bough gave
/// is held as in the open, and in the open nothing changes.
#[test]
fn shade_leaves_a_boughs_own_hold_alone() {
    let mc = ModelConstants::default();
    for (_, id, ..) in CATALOGUE {
        let open = traits_of(Preset::from_id(id).unwrap());
        let shaded = open.shaded(0.7, &mc);
        assert_eq!(open.shaded(0., &mc).shade_lift, 0.);
        for k in 0..=50 {
            let pa = f64::from(k) / 50.;
            let of = |t: &Traits, own| t.vigor_held(pa, own, &mc);
            let (bare, dark) = (open.vigor(pa, &mc), shaded.vigor(pa, &mc));
            assert_eq!(of(&open, pa).to_bits(), bare.to_bits(), "{id}");
            assert_eq!(of(&shaded, 0.).to_bits(), dark.to_bits(), "{id}");
            assert!((of(&shaded, pa) - bare).abs() < 1e-9, "{id} at {pa}");
            let half = of(&shaded, 0.5 * pa);
            assert!(dark - 1e-9 <= half && half <= bare + 1e-9, "{id} at {pa}");
        }
    }
}

/// How far the way up to the highest tip is a trunk, where it is so least. This
/// year's wood is left out: a side shoot may end a hand above its leader.
fn least_trunk(tree: &GrowthSession) -> f64 {
    let (arena, mc) = (tree.arena(), ModelConstants::default());
    let main = mark_main_stem(&arena.segs);
    let held = holds(arena, &main, tree.traits(), &mc);
    let old = |&i: &usize| main[i] && u32::from(arena.segs[i].birth_year) < tree.committed();
    (0..held.len())
        .filter(old)
        .map(|i| held[i].stem)
        .fold(1., f64::min)
}

/// A side branch that took over from a topped trunk is the trunk from then on.
#[test]
fn a_topped_trees_new_leader_is_its_trunk() {
    for preset in [Preset::NorwaySpruce, Preset::EuropeanBeech] {
        let short = |seed: u32| {
            let mut tree = session(traits_of(preset), seed.into());
            tree.grow_to(20);
            let cut = above(0.6 * height(&tree));
            tree.cut(&cut, &canopy_of(preset)).unwrap();
            tree.grow_to(35);
            1. - least_trunk(&tree)
        };
        over_seeds("what a new leader lacks of a trunk", 12, 0.05, short).holds(12, 0.05);
    }
}

/// Its longest side branch over a bough's own length, in the middle one of the
/// twelve boughs with the most wood: those over 1.5 m, above .3 of the height.
fn longest_side(tree: &GrowthSession) -> f64 {
    let segs = &tree.arena().segs;
    let (n, long) = (segs.len(), |i: usize| f64::from(segs[i].length));
    // The wood beyond each piece, the way to its furthest end, and its next one.
    let (mut wood, mut far, mut next) = (vec![0.; n], vec![0f64; n], vec![n; n]);
    let living = |&i: &usize| i > 0 && segs[i].alive();
    let on = |i: usize| segs[i].parent as usize;
    for i in (0..n).rev().filter(living) {
        (wood[i], far[i]) = (wood[i] + long(i), far[i] + long(i));
        let p = on(i);
        (wood[p], far[p]) = (wood[p] + wood[i], far[p].max(far[i]));
        if next[p] == n || wood[next[p]] < wood[i] {
            next[p] = i;
        }
    }
    let axis = |i: usize| {
        let ahead = std::iter::successors(Some(i), |&i| Some(next[i]).filter(|&i| i < n));
        ahead.collect::<Vec<_>>()
    };
    let sides = |axis: &[usize]| -> Vec<usize> {
        let mut member = vec![false; n];
        axis.iter().for_each(|&i| member[i] = true);
        let side = |i: &usize| living(i) && !member[*i] && member[on(*i)];
        (0..n).filter(side).collect()
    };
    let low = 0.3 * height(tree);
    let mut boughs = sides(&axis(0));
    boughs.retain(|&i| far[i] > 1.5 && f64::from(segs[i].base[2]) > low);
    boughs.sort_by(|&a, &b| f64::total_cmp(&wood[b], &wood[a]));
    boughs.truncate(12);
    let share = boughs.iter().map(|&bough| {
        let axis = axis(bough);
        let longest = sides(&axis).into_iter().map(|i| far[i]).fold(0., f64::max);
        longest / axis.iter().map(|&i| long(i)).sum::<f64>()
    });
    let mut share: Vec<f64> = share.collect();
    share.sort_by(f64::total_cmp);
    share[share.len() / 2]
}

/// A beech grown up in a close wood carries boughs that branch, not bottle
/// brushes.
#[test]
fn a_shaded_beechs_boughs_spread() {
    let rows = include_str!("../../../tests/forest-beech.json");
    let beech = presets::by_identity("european-beech").unwrap();
    let beech = crate::params::overlay(&beech, &serde_json::from_str(rows).unwrap()).unwrap();
    let grown = (1..=12u64).into_par_iter().map(|seed| {
        let mut tree = session(beech.traits.to_traits(), seed);
        tree.grow_to(100);
        longest_side(&tree)
    });
    let grown: Vec<f64> = grown.collect();
    let mean = grown.iter().sum::<f64>() / 12.;
    println!("the longest side branch over its bough: mean {mean:.3}, {grown:.2?}");
    assert!(mean >= 0.5, "{mean:.3}: {grown:.2?}");
}
