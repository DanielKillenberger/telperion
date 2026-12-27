use super::arena::{mark_main_stem, Arena, Segment, FLAG_SEVERED};
use super::engine::GrowthSession;
use super::lean_year::{drop_darkest, shed_costliest, Lit, Turn};
use super::light::LightField;
use super::pass2::{run_pass2a_summer, run_pass2b_turnover, shoot_room, upkeep, SummerAssimilate};
use super::traits::{ModelConstants, Traits};
use crate::presets::{Family, Preset};

fn rosemary() -> Family {
    crate::params::overlay(
        &Preset::OregonWhiteOak.parameters(),
        &serde_json::from_str(include_str!("../../../tests/rosemary.json")).unwrap(),
    )
    .unwrap()
}

/// A rosemary of many canes, and what it earns under an open sky.
fn stool() -> (Arena, SummerAssimilate, LightField, Traits) {
    let f = rosemary();
    let mc = ModelConstants::default();
    let mut s = GrowthSession::begin(f.traits.to_traits(), mc, 4);
    s.grow_to(6);
    let (traits, mut arena) = (*s.traits(), s.arena().clone());
    let light = s.snapshot().light;
    let h = arena.segs.iter().map(|s| s.tip_v3()[2]).fold(0., f64::max);
    let (r, n) = (traits.r_ls(h, &mc), traits.n_sap(7, &mc));
    let summer = run_pass2a_summer(&mut arena, &light, h, r, n, &traits, &mc);
    (arena, summer, light, traits)
}

/// The child of the collar that each living segment stands on.
fn stem_of(arena: &Arena, mut i: usize) -> usize {
    while arena.segs[i].parent != 0 {
        i = arena.segs[i].parent as usize;
    }
    i
}

fn stems(arena: &Arena) -> Vec<usize> {
    (1..arena.segs.len())
        .filter(|&i| arena.segs[i].alive() && arena.segs[i].parent == 0)
        .collect()
}

/// This seed's seventh summer earns less than its leaves and wood respire.
#[test]
fn a_bush_outlives_its_lean_year() {
    let f = rosemary();
    let mut s = GrowthSession::begin(f.traits.to_traits(), ModelConstants::default(), 12);
    for year in 1..=20 {
        s.grow_to(year);
        let grown = s.snapshot();
        let leaf: f64 = (0..grown.arena.segs.len())
            .map(|i| grown.arena.seg_leaf_area(i))
            .sum();
        assert!(grown.alive && leaf > 0.05, "year {year}: {leaf} m2 of leaf");
        assert!(grown.max_eps_flow < 1e-11 && grown.max_eps_stock < 1e-11);
    }
}

#[test]
fn only_as_much_goes_as_the_year_lacks() {
    let (arena, open, _, traits) = stool();
    let mut before = 0;
    for lack in [0.002, 0.01, 0.03] {
        let mut summer = stool().1;
        // A summer so dull that the whole bush earns just its upkeep.
        let dull = open.r_maint_due / open.c_gross;
        summer.p_mid.iter_mut().for_each(|p| *p *= dull);
        let reserve = -lack * open.r_maint_due;
        assert!(shed_costliest(&arena, &mut summer, reserve, &traits));
        assert!(summer.c_gross + reserve >= summer.r_maint_due);
        let gone = summer.lean_shed.iter().filter(|&&s| s).count();
        assert!(!summer.lean_shed[0] && gone > before, "{gone} at {lack}");
        before = gone;
    }
}

#[test]
fn a_dark_cane_goes_whole_and_the_last_that_earns_stays() {
    let (arena, open, light, traits) = stool();
    let canes = stems(&arena);
    assert!(canes.len() > 2, "{} canes", canes.len());
    // Once the tallest cane is the one in light, once a lesser one is.
    let main = *canes.iter().find(|&&i| open.is_main[i]).unwrap();
    let lesser = *canes
        .iter()
        .filter(|&&i| i != main)
        .max_by(|&&a, &&b| open.a_above_summer[a].total_cmp(&open.a_above_summer[b]))
        .unwrap();
    // And once that one is in debt for the second year on end: no debt takes
    // the last stem.
    for (lit, poor) in [(main, false), (lesser, false), (lesser, true)] {
        let mut summer = stool().1;
        if poor {
            let on = |&i: &usize| arena.segs[i].alive() && stem_of(&arena, i) == lit;
            let limb: Vec<_> = (1..arena.segs.len()).filter(on).collect();
            let due = |&i: &usize| upkeep(&arena, i, &traits).iter().sum::<f64>();
            let due: f64 = limb.iter().map(due).sum();
            let earned = |&i: &usize| arena.seg_leaf_area(i) * summer.p_mid[i];
            let part = 0.5 * due / limb.iter().map(earned).sum::<f64>();
            limb.iter().for_each(|&i| summer.p_mid[i] *= part);
        }
        // What the lit cane and the collar cost and earn, to the last leaf.
        let (mut due, mut earned) = (1e-9, 0.);
        for i in (0..arena.segs.len()).filter(|&i| arena.segs[i].alive()) {
            if i == 0 || stem_of(&arena, i) == lit {
                due += upkeep(&arena, i, &traits).iter().sum::<f64>();
                earned += arena.seg_leaf_area(i) * summer.p_mid[i];
            } else {
                summer.p_mid[i] = 0.;
            }
        }
        let reserve = due - earned;
        assert!(shed_costliest(&arena, &mut summer, reserve, &traits));
        let mut grown = arena.clone();
        grown.segs[lit].debt_years = u8::from(poor);
        let mc = ModelConstants::default();
        let h = grown.segs.iter().map(|s| s.tip_v3()[2]).fold(0., f64::max);
        let (r, n) = (traits.r_ls(h, &mc), traits.n_sap(7, &mc));
        run_pass2b_turnover(&mut grown, &summer, &light, h, r, n, 7, &traits, &mc);
        assert_eq!(stems(&grown), [lit]);
    }
}

#[test]
fn a_plant_in_the_dark_still_dies() {
    let (arena, mut summer, _, traits) = stool();
    summer.p_mid.fill(0.);
    let due = summer.r_maint_due;
    assert!(!shed_costliest(&arena, &mut summer, 0., &traits));
    assert!(summer.lean_shed.is_empty() && summer.r_maint_due == due);
}

/// A spruce whose rosette holds `cap` m2 of leaf, in shoots of 3 m2 each.
fn dense_rosette(cap: f64) -> Traits {
    let mut traits = Preset::NorwaySpruce.parameters().traits.to_traits();
    traits.rosette_leaf_cap = cap;
    traits.fine_shoot_leaf_m2 = 3.0;
    traits
}

fn leaf_m2(arena: &Arena) -> f64 {
    let live = (0..arena.segs.len()).filter(|&i| arena.segs[i].alive());
    live.map(|i| arena.seg_leaf_area(i)).sum()
}

/// The clump shades itself below what its leaves cost: it thins to those that
/// pay, where it once lost all of them in one year.
#[test]
fn a_clump_in_its_own_shade_thins_and_lives() {
    for (cap, seed) in [(20.0, 1), (20.0, 2), (60.0, 2), (150.0, 1), (150.0, 2)] {
        let mc = ModelConstants::default();
        let mut s = GrowthSession::begin(dense_rosette(cap), mc, seed);
        for year in 1..=20 {
            s.grow_to(year);
            let grown = s.snapshot();
            let leaf = leaf_m2(&grown.arena);
            let at = format!("cap {cap} seed {seed} year {year}");
            assert!(grown.alive && leaf >= 2.9, "{at}: {leaf} m2 of leaf");
            assert!(
                grown.max_eps_flow < 1e-11 && grown.max_eps_stock < 1e-11,
                "{at}: {} {}",
                grown.max_eps_flow,
                grown.max_eps_stock
            );
        }
    }
}

/// Every leaf left stands in more light than any that went, and one shoot
/// more would not have held.
#[test]
fn the_darkest_leaves_go_first_and_no_more_than_must() {
    let (arena, summer, light, _) = stool();
    let shoots = |a: &Arena| (0..a.segs.len()).map(|i| a.seg_shoots(i)).sum::<u32>();
    let all = shoots(&arena);
    for most in [all - 1, all / 2, 1] {
        let relit = |arena: Arena| {
            let (light, summer) = (light.clone(), stool().1);
            Ok(Lit {
                arena,
                light,
                summer,
            })
        };
        let left = drop_darkest(&arena, &summer, relit, |lit| shoots(&lit.arena) <= most)
            .unwrap()
            .unwrap();
        assert_eq!(shoots(&left.arena), most);
        let bearing = |i: &usize| arena.seg_shoots(*i) > 0;
        let lit = |i: usize| summer.p_mid[i];
        let kept = |i: &usize| left.arena.seg_shoots(*i) > 0;
        let thinned = |i: &usize| left.arena.seg_shoots(*i) < arena.seg_shoots(*i);
        let all_segs = || (0..arena.segs.len()).filter(bearing);
        let dimmest = all_segs().filter(kept).map(lit).fold(f64::MAX, f64::min);
        let brightest = all_segs().filter(thinned).map(lit).fold(0.0, f64::max);
        assert!(brightest <= dimmest, "{brightest} went, {dimmest} stayed");
        let share = f64::from(most) / f64::from(all);
        let area = leaf_m2(&left.arena) / leaf_m2(&arena);
        assert!((area - share).abs() < 1e-9, "{area} of the leaf, {share}");
    }
    let none = drop_darkest(
        &arena,
        &summer,
        |arena| {
            Ok(Lit {
                arena,
                light: light.clone(),
                summer: stool().1,
            })
        },
        |_| false,
    );
    assert!(none.unwrap().is_none());
}

/// The turn is foreseen as it falls: by the draws each bearer will make, and
/// without the leaves of limbs the lean year has marked.
#[test]
fn a_bare_turn_is_foreseen_exactly() {
    let (arena, _, light, mut traits) = stool();
    traits.leaf_years = 1.5;
    let mc = ModelConstants::default();
    let h_tree = arena.segs.iter().map(|s| s.tip_v3()[2]).fold(0., f64::max);
    let (r_ls, n_sap) = (traits.r_ls(h_tree, &mc), traits.n_sap(7, &mc));
    let all: u64 = (0..arena.segs.len())
        .map(|i| u64::from(arena.seg_shoots(i)))
        .sum();
    let (mut bare, mut leafy) = (0, 0);
    for case in 0..240u32 {
        // From one shoot to a few, in light from none to twice the open sky.
        let mut few = arena.clone();
        let mut drop = all - u64::from(1 + case % 6);
        for i in 0..few.segs.len() {
            drop -= few.drop_shoots(i, drop);
        }
        let mut summer = stool().1;
        let dull = f64::from(case % 40) / 20.0;
        summer.p_mid.iter_mut().for_each(|p| *p *= dull);
        if case % 3 == 0 {
            summer.lean_shed = (0..few.segs.len())
                .map(|i| case % 2 == 0 && few.seg_shoots(i) > 0 && i > 0)
                .collect();
        }
        let turn = Turn {
            year: 6 + case % 3,
            h_tree,
            r_ls,
            n_sap,
            traits: &traits,
            mc: &mc,
        };
        let foreseen = turn.leaves_a_leaf(&few, &light, &summer);
        let mut turned = few.clone();
        let after = run_pass2b_turnover(
            &mut turned,
            &summer,
            &light,
            h_tree,
            r_ls,
            n_sap,
            turn.year,
            &traits,
            &mc,
        );
        let left =
            after.total_rep_shoots + after.surv_shoots.iter().map(|&s| u64::from(s)).sum::<u64>();
        assert_eq!(foreseen, left > 0, "case {case}: {left} left");
        if case % 6 == 0 && few.seg_shoots(0) == 0 {
            assert!(!foreseen, "case {case}: only marked limbs bear leaves");
        }
        bare += u32::from(left == 0);
        leafy += u32::from(left > 0);
    }
    assert!(bare > 20 && leafy > 20, "{bare} bare, {leafy} leafy");
}

/// A palm whose last piece of stem hangs below the one before it keeps its
/// rosette: the main stem runs to its tip.
#[test]
fn a_rosette_on_a_drooping_stem_keeps_its_leaves() {
    let mc = ModelConstants::default();
    let traits = Preset::DatePalm.parameters().traits.to_traits();
    let mut s = GrowthSession::begin(traits, mc, 1);
    s.grow_to(12);
    let light = s.snapshot().light;
    let upright = s.arena().clone();
    let last = (0..upright.segs.len())
        .rfind(|&i| upright.segs[i].alive() && upright.seg_shoots(i) > 0)
        .unwrap();
    let mut drooping = upright.clone();
    let bent = &mut drooping.segs[last];
    bent.tip[2] = 2.0 * bent.base[2] - bent.tip[2];
    assert!(bent.tip[2] < bent.base[2] && bent.terminal_alive());

    let h_tree = upright.segs[last].tip_v3()[2];
    let (r_ls, n_sap) = (traits.r_ls(h_tree, &mc), traits.n_sap(13, &mc));
    let left = |mut arena: Arena| {
        let summer = run_pass2a_summer(&mut arena, &light, h_tree, r_ls, n_sap, &traits, &mc);
        assert!(summer.is_main[last], "the tip is the main stem's");
        let room = shoot_room(&arena, last, &summer, &traits, &mc);
        let turned = run_pass2b_turnover(
            &mut arena, &summer, &light, h_tree, r_ls, n_sap, 13, &traits, &mc,
        );
        (room, turned.surv_shoots[last] + turned.n_rep[last])
    };
    let (stood, hung) = (left(upright), left(drooping));
    assert!(stood.0 > 1 && hung.0 == stood.0, "room {stood:?} {hung:?}");
    assert!(hung.1 > 0, "{hung:?} shoots of {stood:?}");
}

/// The main stem runs on past the highest tip by lineage, not by order: through
/// an apex a cut promoted and a sprout on a cut end, not into a side shoot.
#[test]
fn the_main_stem_follows_its_own_axis_after_a_cut() {
    let traits = Preset::DatePalm.parameters().traits.to_traits();
    let mut s = GrowthSession::begin(traits, ModelConstants::default(), 1);
    s.grow_to(12);
    let mut segs = s.arena().segs.clone();
    let last = segs.len() - 1;
    let before = segs[last].parent as usize;
    segs[last].tip[2] = segs[before].tip[2] - 0.5;
    let reaches = |segs: &[Segment]| mark_main_stem(segs)[last];
    assert!(reaches(&segs), "its own next piece");

    segs[before].order = 1;
    segs[last].order = 0;
    assert!(reaches(&segs), "promoted by a cut");

    segs[last].order = 1;
    segs[last].key ^= 1;
    assert!(!reaches(&segs), "a side shoot of the same order");

    segs[before].flags |= FLAG_SEVERED;
    assert!(reaches(&segs), "a sprout that repeats the axis");
}
