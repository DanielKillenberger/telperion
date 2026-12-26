use super::arena::Arena;
use super::engine::GrowthSession;
use super::lean_year::shed_costliest;
use super::light::LightField;
use super::pass2::{run_pass2a_summer, run_pass2b_turnover, upkeep, SummerAssimilate};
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
    let mut s = GrowthSession::begin(f.traits.to_traits(), mc, 7);
    s.grow_to(5);
    let (traits, mut arena) = (*s.traits(), s.arena().clone());
    let light = s.snapshot().light;
    let h = arena.segs.iter().map(|s| s.tip_v3()[2]).fold(0., f64::max);
    let (r, n) = (traits.r_ls(h, &mc), traits.n_sap(6, &mc));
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
        assert!(grown.alive && leaf > 0.1, "year {year}: {leaf} m2 of leaf");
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
    // And once it earns all its keep, once only its upkeep, for the second
    // year on end: no debt takes the last stem.
    for (lit, poor) in [(main, false), (lesser, false), (lesser, true)] {
        let mut summer = stool().1;
        if poor {
            let on = |&i: &usize| arena.segs[i].alive() && stem_of(&arena, i) == lit;
            let limb: Vec<_> = (1..arena.segs.len()).filter(on).collect();
            let due = |&i: &usize| upkeep(&arena, i, &traits).iter().sum::<f64>();
            let due: f64 = limb.iter().map(due).sum();
            let earned = |&i: &usize| arena.seg_leaf_area(i) * summer.p_mid[i];
            let part = 1.0001 * due / limb.iter().map(earned).sum::<f64>();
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
        let (r, n) = (traits.r_ls(h, &mc), traits.n_sap(6, &mc));
        run_pass2b_turnover(&mut grown, &summer, &light, h, r, n, 6, &traits, &mc);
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
