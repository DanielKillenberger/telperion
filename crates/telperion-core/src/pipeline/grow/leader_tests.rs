//! A leader as it nears what it can carry, and a tip in a year of loss.
use super::arena::{Arena, Segment, FLAG_TERMINAL_ALIVE};
use super::light::LightField;
use super::pass2::{run_pass2a_summer, run_pass2b_turnover, SummerAssimilate};
use super::{GrowthSession, ModelConstants, Traits};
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

/// What a square metre of leaf at each living end of `arena` earned and cost in
/// `year`, which had the light `light`, and which end it is.
fn balances(
    arena: &mut Arena,
    light: &LightField,
    t: &Traits,
    year: u32,
) -> (SummerAssimilate, Vec<(usize, f64, f64)>) {
    let mc = ModelConstants::default();
    let living = arena.segs.iter().filter(|s| s.alive());
    let height = living.map(|s| s.tip_v3()[2]).fold(0., f64::max);
    let (r, n) = (t.r_ls(height, &mc), t.n_sap(year, &mc));
    let summer = run_pass2a_summer(arena, light, r, n, t, &mc);
    let balance = |i: usize| {
        let (tip, path) = (arena.segs[i].tip_v3(), arena.segs[i].path_len);
        let earned = t.gross_per_m2(light.sample(tip), tip[2], path, &mc);
        let cost = t.break_even_c(summer.path_sap_tip[i], r, n) - summer.shared_renewal[i];
        (i, earned, cost)
    };
    let ends = living_tips(arena).into_iter().map(balance).collect();
    (summer, ends)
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

/// In its first 20 years no top of a tree is held back by its surplus. It earns
/// twice its cost, or its carbon lets it grow less than its surplus would. It is
/// asked as the grower asks it: of the tree before the year's growth, in that
/// year's light.
#[test]
fn a_young_leader_grows_as_fast_as_it_is_fed() {
    let mc = ModelConstants::default();
    for preset in [Preset::SilverBirch, Preset::NorwaySpruce, Preset::ScotsPine] {
        let name = format!("{preset:?}: what it grows of what its surplus allows");
        let held = over_seeds(&name, 8, 0.99, |seed| {
            let mut tree = session(preset, seed);
            worst_of((1..=20).map(|year| {
                let mut before = tree.arena().clone();
                tree.grow_to(year);
                let (t, light) = (*tree.traits(), tree.last_light());
                let (summer, ends) = balances(&mut before, light, &t, year);
                let high = |end: &(usize, f64, f64)| before.segs[end.0].tip[2];
                let top = ends.iter().max_by(|a, b| high(a).total_cmp(&high(b)));
                let &(i, earned, cost) = top.unwrap();
                let share = t.opened_share(earned, cost);
                if share == 1. {
                    return 0.;
                }
                let vigour = before.segs[i].extension_with_reiter(before.seg_reiter(i), &t, &mc);
                let full = t.extension_m(vigour, summer.tip_g(i, &before, &t, &mc));
                let segs = &tree.arena().segs;
                let new = |s: &&Segment| {
                    let bearer = segs.get(s.parent as usize).map(|p| p.key);
                    bearer == Some(before.segs[i].key) && u32::from(s.birth_year) == year
                };
                let long = |s: &Segment| {
                    let along = (0..3).map(|k| f64::from(s.tip[k] - s.base[k]).powi(2));
                    along.sum::<f64>().sqrt()
                };
                let grown = segs.iter().filter(new).map(long).fold(0., f64::max);
                println!(
                    "{preset:?} {seed}, year {year}: {grown:.3} m of {full:.3}, share {share:.3}"
                );
                assert!(grown > 0.);
                grown / (share * full)
            }))
        });
        held.holds(8, 0.99);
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
        let (summer, ends) = balances(&mut arena, light, &t, 41);
        let losing = ends.iter().filter(|(_, earned, cost)| earned <= cost);
        let losing: Vec<_> = losing.map(|end| end.0).collect();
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

/// A tip that stays at a loss ends, though the wood it ends pays for itself:
/// its leaves go by its own balance, a part of them each year.
#[test]
fn a_loss_that_lasts_ends_the_tip() {
    let mc = ModelConstants::default();
    let mut tree = session(Preset::SilverBirch, 1);
    tree.grow_to(40);
    let (t, light) = (*tree.traits(), tree.last_light());
    let mut arena = tree.arena().clone();
    let (mut summer, ends) = balances(&mut arena, light, &t, 41);
    // Each earns what its leaves cost and half of their wood's part, and the
    // middle of the piece it ends earns twice its cost.
    let (r, n) = (t.r_ls(height(&tree), &mc), t.n_sap(41, &mc));
    let own = t.break_even_c(0., r, n);
    for &(i, earned, _) in ends.iter().filter(|end| end.1 > own) {
        summer.shared_renewal[i] = 0.;
        summer.path_sap_tip[i] = (earned - own) / (0.5 * t.path_unit_cost(n));
        summer.p_mid[i] = 2. * summer.c_be_mid[i];
    }
    let (first, mut left) = (living_tips(&arena).len(), Vec::new());
    for year in 41..61 {
        let end = run_pass2b_turnover(&mut arena, &summer, light, r, n, year, &t, &mc);
        let (a_f, v_f) = (t.fine_shoot_leaf_m2, t.fine_shoot_wood_vol(r));
        arena.commit_flat_cohorts(&end.cohorts, &end.n_rep, year as u16, a_f, v_f);
        let tips = living_tips(&arena);
        let full = |&i: &usize| end.n_cap_by_seg[i] <= arena.seg_shoots(i);
        assert!(tips.iter().all(full), "no new shoot opens on one");
        left.push(tips.len());
    }
    println!("of {first} tips at a loss live on, year by year: {left:?}");
    assert!(left[0] > 100 && left[19] == 0, "{left:?}");
}

/// The wood a tip ends renews its leaves by its own balance again from the year
/// the tip is given up: as many as if the tip had been gone before.
#[test]
fn wood_renews_as_before_once_its_tip_is_gone() {
    let mc = ModelConstants::default();
    let mut tree = session(Preset::SilverBirch, 1);
    tree.grow_to(40);
    tree.traits_mut().p_max *= 0.2;
    let (t, light) = (*tree.traits(), tree.last_light());
    let (r, n) = (t.r_ls(height(&tree), &mc), t.n_sap(41, &mc));
    let mut arena = tree.arena().clone();
    let (mut summer, _) = balances(&mut arena, light, &t, 41);
    for (mid, cost) in summer.p_mid.iter_mut().zip(&summer.c_be_mid) {
        *mid = 2. * cost;
    }
    let mut gone = arena.clone();
    for s in &mut gone.segs {
        s.flags &= !FLAG_TERMINAL_ALIVE;
    }
    let [ended, before] = [&mut arena, &mut gone]
        .map(|a| run_pass2b_turnover(a, &summer, light, r, n, 41, &t, &mc).n_rep);
    assert!(living_tips(&arena).is_empty(), "no tip pays for its leaves");
    assert!(ended.iter().sum::<u32>() > 100 && ended == before);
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
                let end = run_pass2b_turnover(a, &summer, light, r, n, year, &t, &mc);
                let (a_f, v_f) = (t.fine_shoot_leaf_m2, t.fine_shoot_wood_vol(r));
                a.commit_flat_cohorts(&end.cohorts, &end.n_rep, year as u16, a_f, v_f);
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
