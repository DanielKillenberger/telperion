//! A leader as it nears what it can carry, and a tip in a year of loss.
use super::arena::{Arena, Segment, FLAG_TERMINAL_ALIVE};
use super::pass2::{run_pass2a_summer, run_pass2b_turnover};
use super::{GrowthSession, ModelConstants};
use crate::over_seeds::{over_seeds, worst_of, UNDER_ONE};
use crate::presets::Preset;
use std::collections::HashSet;

fn session(preset: Preset, seed: u32) -> GrowthSession {
    let traits = preset.parameters().traits.to_traits();
    GrowthSession::begin(traits, ModelConstants::default(), u64::from(seed))
}

fn height(tree: &GrowthSession) -> f64 {
    let living = tree.arena().segs.iter().filter(|s| s.alive());
    living.map(|s| s.tip_v3()[2]).fold(0., f64::max)
}

/// What a square metre of leaf at the end of `i` earned and cost that year.
fn balance(tree: &GrowthSession, i: usize) -> (f64, f64) {
    let (t, mc, s) = (
        tree.traits(),
        ModelConstants::default(),
        &tree.arena().segs[i],
    );
    let (r, n) = (t.r_ls(height(tree), &mc), t.n_sap(tree.committed(), &mc));
    let (tip, light) = (s.tip_v3(), tree.last_light());
    let earned = t.gross_per_m2(light.sample(tip), tip[2], s.path_len, &mc);
    (earned, t.break_even_c(s.path_len / (r * 1e4), r, n))
}

/// A birch ends its growth in height by degrees. The steepest fall from one
/// five years' growth to the next was half to all of its best five years', and
/// is a fifth to a third since a leader grows no more than its surplus lets it.
#[test]
fn a_leader_slows_before_it_stops() {
    let fall = over_seeds("steepest fall of a birch's growth", 8, 0.4, |seed| {
        let mut tree = session(Preset::SilverBirch, seed);
        let mut heights = vec![0.];
        for year in (5..=110).step_by(5) {
            tree.grow_to(year);
            heights.push(height(&tree));
        }
        let grown: Vec<_> = heights.windows(2).map(|h| h[1] - h[0]).collect();
        let falls = grown.windows(2).map(|g| g[0] - g[1]);
        worst_of(falls) / worst_of(grown.iter().copied())
    });
    fall.holds(8, 0.4);
}

/// In its first 20 years the top of a tree earns twice its cost and more, so
/// nothing holds a young leader back.
#[test]
fn a_young_leader_grows_as_fast_as_it_is_fed() {
    for preset in [Preset::SilverBirch, Preset::NorwaySpruce, Preset::ScotsPine] {
        let name = format!("{preset:?}: twice the cost over the earnings");
        let held = over_seeds(&name, 8, 1., |seed| {
            let mut tree = session(preset, seed);
            worst_of((1..=20).map(|year| {
                tree.grow_to(year);
                let segs = &tree.arena().segs;
                let ends = (0..segs.len()).filter(|&i| segs[i].alive() && segs[i].terminal_alive());
                let top = ends
                    .max_by(|&a, &b| segs[a].tip[2].total_cmp(&segs[b].tip[2]))
                    .unwrap();
                let (earned, cost) = balance(&tree, top);
                2. * cost / earned
            }))
        });
        held.holds(8, 1.);
    }
}

/// One summer that brings an oak six tenths of its light's worth costs it about
/// that year's growth: 23 of 24 are less than a year behind, one is by 1.7. It
/// once ended nine tips of ten, and most oaks stood still for ten years.
#[test]
fn one_bad_year_costs_about_a_year() {
    let lost = over_seeds("years an oak is behind, five years on", 24, 1., |seed| {
        let [good, bad] = [1., 0.6].map(|share| {
            let mut tree = session(Preset::OregonWhiteOak, seed);
            tree.grow_to(39);
            let full = tree.traits().p_max;
            tree.traits_mut().p_max = share * full;
            tree.grow_to(40);
            tree.traits_mut().p_max = full;
            tree.grow_to(45);
            let to = height(&tree);
            tree.grow_to(50);
            (to, (height(&tree) - to) / 5.)
        });
        (good.0 - bad.0) / good.1
    });
    lost.holds(20, 3.4);
}

fn living_tips(arena: &Arena) -> Vec<usize> {
    let lives = |&i: &usize| arena.segs[i].alive() && arena.segs[i].terminal_alive();
    (0..arena.segs.len()).filter(lives).collect()
}

/// A lean summer leaves most tips of a tree alive, to grow the year after.
#[test]
fn a_lean_summer_ends_few_tips() {
    let presets = [
        Preset::SilverBirch,
        Preset::NorwaySpruce,
        Preset::OregonWhiteOak,
    ];
    for preset in presets {
        let name = format!("{preset:?}: share of its tips a lean summer ends");
        let ended = over_seeds(&name, 8, 0.4, |seed| {
            let mut tree = session(preset, seed);
            tree.grow_to(39);
            let before: Vec<_> = living_tips(tree.arena());
            let before: HashSet<_> = before.iter().map(|&i| tree.arena().segs[i].key).collect();
            tree.traits_mut().p_max *= 0.6;
            tree.grow_to(40);
            let segs = &tree.arena().segs;
            let gone = |key: &&u64| {
                // A tip that grew has handed its life to the piece it grew.
                let own = segs.iter().position(|s| s.key == **key);
                let lives = |s: &Segment| s.alive() && s.terminal_alive();
                !own.is_some_and(|i| {
                    lives(&segs[i]) || segs.iter().any(|s| s.parent as usize == i && lives(s))
                })
            };
            before.iter().filter(gone).count() as f64 / before.len() as f64
        });
        ended.holds(8, 0.4);
    }
}

/// A tip at a loss lives on the leaves it has: the same tips, bare, are given up.
#[test]
fn a_tip_at_a_loss_rests_on_its_leaves() {
    let mc = ModelConstants::default();
    let mut tree = session(Preset::NorwaySpruce, 1);
    tree.grow_to(40);
    tree.traits_mut().p_max *= 0.6;
    let (t, light) = (*tree.traits(), tree.last_light());
    let (r, n) = (t.r_ls(height(&tree), &mc), t.n_sap(41, &mc));
    let left = |bare: bool| {
        let mut arena = tree.arena().clone();
        let summer = run_pass2a_summer(&mut arena, light, r, n, &t, &mc);
        let loses = |&i: &usize| {
            let s = &arena.segs[i];
            let earned = t.gross_per_m2(light.sample(s.tip_v3()), s.tip_v3()[2], s.path_len, &mc);
            earned <= t.break_even_c(summer.path_sap_tip[i], r, n) - summer.shared_renewal[i]
        };
        let mut losing = living_tips(&arena);
        losing.retain(loses);
        for s in losing.iter().map(|&i| &arena.segs[i]).filter(|_| bare) {
            let from = s.cohort_start as usize;
            for c in &mut arena.cohorts[from..from + s.cohort_len as usize] {
                (c.shoot_count, c.leaf_area) = (0, 0.);
            }
        }
        run_pass2b_turnover(&mut arena, &summer, light, r, n, 41, &t, &mc);
        let after: HashSet<_> = living_tips(&arena).into_iter().collect();
        let stay = losing.iter().filter(|i| after.contains(i)).count();
        println!("{stay} of {} stay, bare {bare}", losing.len());
        (stay, losing.len())
    };
    let ((leafy, of), (bare, _)) = (left(false), left(true));
    assert!(
        of > 100 && 2 * leafy > of && bare == 0,
        "{leafy}, {bare} of {of}"
    );
}

/// A limb in the dark is given up in the year it always was: whether its tips
/// still live is nothing its account asks.
#[test]
fn a_shaded_limb_goes_as_soon_with_its_tips_resting() {
    let mc = ModelConstants::default();
    let one = over_seeds("limbs that go in another year", 6, UNDER_ONE, |seed| {
        let mut tree = session(Preset::EuropeanBeech, seed);
        tree.grow_to(25);
        let t = *tree.traits();
        let (mut arena, light) = (tree.arena().clone(), tree.last_light());
        let (r, n) = (t.r_ls(height(&tree), &mc), t.n_sap(26, &mc));
        let mut summer = run_pass2a_summer(&mut arena, light, r, n, &t, &mc);
        // The half of the crown on one side earns nothing.
        for (i, s) in arena.segs.iter().enumerate() {
            if s.tip_v3()[0] > 0.3 {
                summer.p_mid[i] = 0.;
            }
        }
        let mut dead = arena.clone();
        for s in &mut dead.segs {
            s.flags &= !FLAG_TERMINAL_ALIVE;
        }
        let gone = |a: &Arena| a.segs.iter().filter(|s| !s.alive()).count();
        let (before, mut other) = (gone(&arena), 0);
        for year in 26..30 {
            for a in [&mut arena, &mut dead] {
                run_pass2b_turnover(a, &summer, light, r, n, year, &t, &mc);
            }
            let same = |(a, b): (&Segment, &Segment)| a.alive() == b.alive();
            other += arena
                .segs
                .iter()
                .zip(&dead.segs)
                .filter(|&(a, b)| !same((a, b)))
                .count();
        }
        assert!(gone(&arena) > before + 20, "{} go", gone(&arena) - before);
        other as f64
    });
    one.holds(6, 0.);
}
