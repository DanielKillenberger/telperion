use std::cell::Cell;

use super::super::free::WIDTH;
use super::super::sweep::{rows_of, sweep};
use super::*;
use crate::hands::Threads;
use crate::PROOF;
use pollster::block_on;
use telperion_core::{catalogue::Entry, params};

const MOVED: [&str; 3] = [
    "/traits/form/shootMaxM",
    "/traits/form/twigReachM",
    "/element/length",
];

/// The trees of the catalogue with the shortest and the longest shoots, of
/// those without rosettes.
fn short_and_long() -> [Family; 2] {
    let all = params::CATALOGUE.iter().map(|p| params::by_identity(p.1));
    let mut all: Vec<_> = all.map(Result::unwrap).collect();
    all.retain(|f| f.traits.form.rosette_leaf_cap == 0.0);
    all.sort_by(|a, b| high(a).total_cmp(&high(b)));
    [all.remove(0), all.pop().unwrap()]
}

#[test]
fn the_solver_reaches_a_height_and_a_leaf_by_the_rows_given() {
    let all = short_and_long();
    let mut family = all[0].clone();
    family.age = 12.0;
    let mut rows = rows_of(&all);
    // The tree has no rosettes: the row is given and must stay.
    let absent = "/traits/form/rosetteLeafCap";
    rows.retain(|r| MOVED.contains(&r.entry.path()) || r.entry.path() == absent);
    assert_eq!(rows.len(), MOVED.len() + 1);
    let known = block_on(sweep(&family, &rows, 1, &Threads)).unwrap();
    let aim = |name: &str, by: f64| {
        let at = read(&known.base, name).unwrap() * by;
        Aim {
            name: name.into(),
            low: 0.95 * at,
            high: 1.05 * at,
            weight: 1.0,
            from: String::new(),
            estimate: false,
        }
    };
    let aims = [aim("height_m", 1.25), aim("leaf_length_m", 0.8)];
    let held = BTreeSet::from([MOVED[1].to_string()]);
    let known = [(1.0, &known)];
    let made = block_on(solve(
        &family,
        &aims,
        &rows,
        &known,
        &[],
        &held,
        &[1, 2],
        &[3],
        false,
        &Threads,
        20.0,
    ))
    .unwrap();
    for aim in &aims {
        let is = read(&made.metrics, &aim.name).unwrap();
        assert!((aim.low..=aim.high).contains(&is), "{} is {is}", aim.name);
    }
    let shape = |f: &Family| f.element.width / f.element.length;
    assert!((shape(&made.family) / shape(&family) - 1.0).abs() < 1e-6);
    let still = |e: &Entry| !MOVED.contains(&e.path()) && e.path() != *WIDTH;
    for e in rows::live().filter(still) {
        let (was, is) = (e.get(&family).number(), e.get(&made.family).number());
        assert!(was == is, "{} moved", e.path());
    }
}

/// Grows nothing: its trees are as high as their shoots are long. But at the
/// first two seeds one of flatter side shoots measures what is `asked` by luck.
struct Flattering {
    flat: Flat,
    angle: f64,
    asked: f64,
    clock: Cell<f64>,
}

fn high(family: &Family) -> f64 {
    10.0 * family.traits.form.shoot_max_m
}

impl Grower for Flattering {
    fn now(&self) -> f64 {
        self.clock.set(self.clock.get() + 0.01);
        self.clock.get()
    }
    fn fits(&self, _: f64) -> usize {
        16
    }
    async fn grown(&self, _: f64, trees: &[Family], _: bool, _: Option<f64>) -> Vec<Option<Flat>> {
        let grow = |tree: &Family| {
            let flatter = tree.traits.form.lateral_angle_target < self.angle - 0.02;
            let lucky = tree.skeleton.seed <= 2 && flatter;
            let is = if lucky { self.asked } else { high(tree) };
            let mut flat = self.flat.clone();
            flat.insert("height_m".into(), Some(is));
            Some(flat)
        };
        trees.iter().map(grow).collect()
    }
}

#[test]
fn a_tree_that_is_right_only_at_the_seeds_it_was_tried_at_is_not_kept() {
    let [other, mut family] = short_and_long();
    family.age = 6.0;
    let mut rows = rows_of(&[family.clone(), other]);
    let moved = [MOVED[0], "/traits/form/lateralAngleTarget"];
    rows.retain(|r| moved.contains(&r.entry.path()));
    let asked = 1.5 * high(&family);
    let hands = Flattering {
        flat: crate::measure::tree(&family, false).unwrap(),
        angle: family.traits.form.lateral_angle_target,
        asked,
        clock: Cell::new(0.0),
    };
    let aims = [Aim {
        name: "height_m".into(),
        low: 0.95 * asked,
        high: 1.05 * asked,
        weight: 1.0,
        from: String::new(),
        estimate: false,
    }];
    let known = block_on(sweep(&family, &rows, 1, &hands)).unwrap();
    let (known, none) = ([(1.0, &known)], BTreeSet::new());
    let made = solve(
        &family,
        &aims,
        &rows,
        &known,
        &[],
        &none,
        &[1, 2],
        &PROOF,
        false,
        &hands,
        1.0,
    );
    let is = high(&block_on(made).unwrap().family);
    assert!(
        (aims[0].low..=aims[0].high).contains(&is),
        "{is} m, asked {asked}"
    );
}
