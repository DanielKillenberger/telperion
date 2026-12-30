//! The parts of the load law on their own: what a moment, a ring and a cut do.
use super::*;
#[cfg(feature = "geometry")]
use crate::pipeline::grow::environment_tests::{above, height};
use crate::pipeline::grow::{GrowthSession, ModelConstants};
use crate::presets::Preset;

const UP: V3 = [0.0, 0.0, 1.0];

#[test]
fn a_crown_to_one_side_bends_an_upright_stem() {
    let turn = yielded([0.0, GRAVITY, 0.0], UP, [1.0, 0.0, 0.0], 0.01, 0.0);
    let small = 0.01 * GRAVITY;
    assert!((turn[1] - small).abs() < 0.05 * small, "{turn:?}");
    // A near plumb stem is no softer than an upright one.
    let lean = unit_or([-0.01, 0.0, 1.0], UP);
    let leaning = yielded([0.0, GRAVITY, 0.0], lean, [1.0, 0.0, 0.0], 0.01, 0.0);
    assert!((leaning[1] - turn[1]).abs() < 1e-3, "{leaning:?}");
}

#[test]
fn a_load_that_comes_and_goes_leaves_only_the_creep() {
    let level = [1.0, 0.0, 0.0];
    let moment = |kg: f64| [0.0, kg * GRAVITY, 0.0];
    let down = yielded(moment(1.0), level, level, 0.001, 0.5)[1];
    let back = yielded(moment(-1.0), level, [0.0; 3], 0.001, 0.5)[1];
    assert!(down > 0.0 && back < 0.0);
    assert!(
        (down + back - 0.5 * -back).abs() < 0.02 * down,
        "{down} {back}"
    );
}

#[test]
fn a_big_cut_lets_a_limb_spring_by_all_it_took_off() {
    for off in [0.2_f64, 0.8, 1.5, 1.6, 2.6179938779914944, 3.0] {
        let arm = [off.sin(), 0.0, -off.cos()];
        let moment = [0.0, -2.0 * GRAVITY, 0.0];
        for left in [1e-3, 0.1, 1.0, 10.0] {
            let turn = yielded(moment, arm, scale(arm, left), 1e-4, 0.0)[1];
            let small = -2.0 * GRAVITY * 1e-4;
            assert!((turn / small - 1.0).abs() < 0.02, "{off} {left}: {turn}");
        }
    }
}

#[test]
fn a_side_shoot_bends_with_its_whole_first_body() {
    let mut traits = Preset::SilverBirch.parameters().traits.to_traits();
    traits.primary_radius_m = 0.06;
    let whole = 0.024_f64.powi(2);
    for share in [0.0, 0.5, 1.0] {
        traits.secondary_growth = share;
        assert!((traits.first_body_m2(1) - whole).abs() < 1e-12);
        // A stem's section holds the rest already.
        assert!((traits.first_body_m2(0) - share * whole).abs() < 1e-12);
    }
}

#[test]
fn a_ring_turns_wood_to_its_pitch_and_never_past_it() {
    for off in [-2.0, -0.6, -0.1, 0.0, 0.01, 0.5236, 1.5] {
        let mut last = 0.0;
        for lift in [0.0, 1e-4, 0.01, 0.3, 1.0, 3.68, 1e3] {
            let turned = righted(off, lift) * off.signum();
            assert!(turned >= last && turned <= off.abs() && turned <= lift);
            last = turned;
        }
        assert!((last - off.abs()).abs() < 1e-9);
    }
    // A little ring pulls by its share of the lean.
    let small = righted(0.1, 1e-4);
    assert!((small - 1e-4 * 0.1 / FULL_LEAN).abs() < 1e-8);
}

/// A cut leaves the wood as it hangs, as whoever cut it sees it. The next
/// yearly bend lifts what the cut took a load off, and a whole tree not at all.
#[cfg(feature = "geometry")]
#[test]
fn wood_springs_back_in_the_year_after_a_cut() {
    let traits = Preset::SilverBirch.parameters().traits.to_traits();
    let mut g = GrowthSession::begin(traits, ModelConstants::default(), 1);
    g.grow_to(20);
    let whole = g.clone();
    let canopy = Preset::SilverBirch.parameters().canopy;
    let cut = g.cut(&above(0.6 * height(&g)), &canopy).unwrap();
    assert!(cut.removed_segments > 0);
    let headings = |arena: &Arena| -> std::collections::HashMap<u64, V3> {
        let segs = arena.segs.iter();
        segs.map(|s| (s.key, s.heading_v3())).collect()
    };
    let turned = |now: &Arena, then: &Arena| {
        let then = headings(then);
        let turns = headings(now).into_iter();
        let turns = turns.map(|(key, now)| norm(sub(now, then[&key])));
        turns.fold(0.0, f64::max)
    };
    assert_eq!(turned(g.arena(), whole.arena()), 0.0);
    let springs = |g: &GrowthSession| {
        let (mut arena, mut borne) = (g.arena().clone(), g.borne.clone());
        bend_year(
            &mut arena,
            g.traits(),
            &mut borne,
            &mut SagScratch::default(),
        )
        .unwrap();
        turned(&arena, g.arena())
    };
    let (cut, whole) = (springs(&g), springs(&whole));
    println!("the cut tree turns by {cut:.4}, the whole one by {whole:.5}");
    assert!(cut > 1e-3 && cut < 1.0 && whole < 0.1 * cut);
}

#[test]
fn a_limb_counts_its_flank_past_one_whole_turn() {
    let traits = Preset::SilverBirch.parameters().traits.to_traits();
    let g = GrowthSession::begin(traits, ModelConstants::default(), 1);
    let mut limb = g.arena().segs[0];
    let side = |a: f64| [0.0, a.cos(), a.sin()];
    limb.face([1.0, 0.0, 0.0], side(0.0));
    let mut was = limb.flank_turned();
    let first = was;
    for k in 1..=1_000 {
        limb.face([1.0, 0.0, 0.0], side(0.02 * f64::from(k)));
        let now = limb.flank_turned();
        assert!((now - was).abs() < 0.03, "step {k}: {was} to {now}");
        was = now;
    }
    assert!((was - first).abs() > 19.0);
    assert_eq!(limb.debt(), 0);
}

/// Its list is as long as the wood, so it is reserved once, by its count, and
/// never grown: the one place a machine without the room can refuse it.
#[test]
fn what_hangs_is_every_living_limb_once_by_its_key() {
    let traits = Preset::SilverBirch.parameters().traits.to_traits();
    let mut g = GrowthSession::begin(traits, ModelConstants::default(), 1);
    g.grow_to(20);
    let mut arena = g.arena().clone();
    // The wood stands by its place in the tree, not by its key.
    for s in &mut arena.segs {
        s.key = s.key.reverse_bits();
    }
    assert!(!arena.segs.is_sorted_by_key(|s| s.key));
    arena.segs.last_mut().unwrap().flags = 0;
    let hung = hung(&arena, g.traits()).unwrap();
    let living = arena.segs.iter().filter(|s| s.alive());
    let living: std::collections::BTreeMap<_, _> = living.map(|s| (s.key, s)).collect();
    let (alive, all) = (living.len(), arena.segs.len());
    assert!(alive > 100 && alive < all, "{alive} of {all}");
    assert!(hung.iter().map(|h| h.key).eq(living.keys().copied()));
    assert_eq!(hung.capacity(), hung.len());
    for h in &hung {
        let limb = living[&h.key];
        assert_eq!((h.length, h.order), (limb.length as f32, limb.order));
    }
}
