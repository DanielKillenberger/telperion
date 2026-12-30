use pollster::block_on;
use serde_json::json;
use telperion_core::params;

use super::*;
use crate::sweep::Row;
use crate::{Grower, Shelf};

/// Hands whose card is held by others for a while and then breaks.
struct Broken;
struct Stood;

impl Grower for Broken {
    fn now(&self) -> f64 {
        0.0
    }

    fn fits(&self, _: f64) -> usize {
        1
    }

    async fn grown(&self, _: f64, _: &[Family], _: bool, _: Option<f64>) -> Vec<Option<Flat>> {
        Vec::new()
    }
}

impl Hands for Broken {
    type Scene<'a> = Stood;

    async fn learn(&self, _: &Start, _: &[Row]) -> Result<(), Stop> {
        Ok(())
    }

    async fn stand(&self, _: Vec<Family>, _: f64) -> Result<Stood, Stop> {
        Ok(Stood)
    }
}

impl Scene for Stood {
    fn bears(&self) -> Vec<bool> {
        vec![false, false]
    }

    async fn near(&mut self, _: usize, _: &Family, _: &Flat) -> Result<Near, Stop> {
        Err(refuse("render-failed", "the card is gone"))
    }

    async fn whole(&mut self, _: &[Family; 2]) -> Result<Vec<Tile>, Stop> {
        unreachable!("the near pictures failed")
    }

    fn waited(&self) -> f64 {
        150.0
    }
}

#[test]
fn a_look_that_fails_still_books_what_others_kept_the_card() {
    let shelf = Shelf {
        starts: Vec::new(),
        rows: Vec::new(),
    };
    let (hands, shelf) = (&Broken, &shelf);
    let mut making = Making::new("a-tree", json!({}), Vec::new(), 0.0);
    let family = params::by_identity(params::CATALOGUE[0].1).unwrap();
    let measures = Flat::new();
    let maker = Maker { shelf, hands };
    let drawn = block_on(maker.drawn(&mut making, family, &measures, false));
    assert!(matches!(drawn, Err(Stop::Refused(_))));
    assert_eq!(making.own(200.0), 50.0);
}

/// Hands that draw every bark and leaf in one plain colour.
struct Plain;

fn plain(colour: [u8; 3]) -> Image {
    let [r, g, b] = colour;
    Image {
        width: 100,
        height: 100,
        rgba: [r, g, b, 255].repeat(100 * 100),
    }
}

impl Grower for Plain {
    fn now(&self) -> f64 {
        0.0
    }

    fn fits(&self, _: f64) -> usize {
        1
    }

    async fn grown(&self, _: f64, _: &[Family], _: bool, _: Option<f64>) -> Vec<Option<Flat>> {
        Vec::new()
    }
}

impl Hands for Plain {
    type Scene<'a> = Plain;

    async fn learn(&self, _: &Start, _: &[Row]) -> Result<(), Stop> {
        Ok(())
    }

    async fn stand(&self, _: Vec<Family>, _: f64) -> Result<Plain, Stop> {
        Ok(Plain)
    }
}

impl Scene for Plain {
    fn bears(&self) -> Vec<bool> {
        vec![false, false]
    }

    async fn near(&mut self, _: usize, _: &Family, _: &Flat) -> Result<Near, Stop> {
        Ok(Near {
            bark: plain([100, 100, 100]),
            spray: plain([60, 120, 40]),
        })
    }

    async fn whole(&mut self, _: &[Family; 2]) -> Result<Vec<Tile>, Stop> {
        Ok(Vec::new())
    }

    fn waited(&self) -> f64 {
        0.0
    }
}

#[test]
fn a_kept_bark_is_neither_coloured_nor_sized_nor_moved() {
    let all = params::CATALOGUE
        .iter()
        .filter_map(|known| params::by_identity(known.1).ok());
    let ridged = all.filter(|f| f.material.ridge_scale > 0.0 && f.age > 0.0);
    let known: Vec<Family> = ridged.take(2).collect();
    let rows = sweep::rows_of(&known);
    let tree = known[0].clone();
    let starts = vec![Start::new("a-tree", tree.clone())];
    let shelf = &Shelf { starts, rows };
    let maker = Maker {
        shelf,
        hands: &Plain,
    };
    let brown = vec![("trunk".to_string(), plain([150, 90, 60]))];
    let measures = Flat::from([("dbh_m".to_string(), Some(0.2))]);
    let drawn = |kept: bool| {
        let mut making = Making::new("a-tree", json!({}), brown.clone(), 0.0);
        (making.girth, making.set.bark_kept) = (Some(1.0), kept);
        let drawn = block_on(maker.drawn(&mut making, tree.clone(), &measures, true));
        let family = drawn.ok().unwrap().0;
        making.steps.push(Step {
            family: family.clone(),
            metrics: measures.clone(),
            held: BTreeSet::new(),
            kept: Vec::new(),
            said: json!({}),
            set: making.set.clone(),
        });
        (family, making)
    };
    let bark = |f: &Family| -> Vec<Option<f64>> {
        let rows = crate::rows::live().filter(|e| parts::of(e) == Some(Part::Bark));
        rows.map(|e| e.get(f).number()).collect()
    };
    let (kept, mut making) = drawn(true);
    assert_eq!(bark(&kept), bark(&tree));
    let (fitted, _) = drawn(false);
    assert!(fitted.material.bark_red != tree.material.bark_red);
    assert!(fitted.material.ridge_scale < tree.material.ridge_scale);
    for parameter in ["/material/bark", "/material/ridgeScale"] {
        let moved = json!({"moves": [{"parameter": parameter, "by": 1}]});
        let refused = block_on(maker.improve(&mut making, &moved));
        assert!(matches!(refused, Err(Stop::Refused(why)) if why.code == "bark-kept"));
    }
}

#[test]
fn kept_twigs_are_moved_by_no_measure_and_by_no_hand() {
    let known = [0, 1].map(|n| params::by_identity(params::CATALOGUE[n].1).unwrap());
    let rows = sweep::rows_of(&known);
    let starts = Vec::new();
    let maker = Maker {
        shelf: &Shelf { starts, rows },
        hands: &Plain,
    };
    let paths = |kept: bool| -> Vec<String> {
        let rows = maker.free(kept);
        rows.iter().map(|r| r.entry.path().to_string()).collect()
    };
    let (free, all) = (paths(true), paths(false));
    let gone: Vec<_> = all.iter().filter(|p| !free.contains(p)).collect();
    for row in [
        "fineShootLenM",
        "fineShootLeafM2",
        "shootMaxM",
        "twigReachM",
    ] {
        assert!(gone.contains(&&format!("/traits/form/{row}")), "{row}");
    }
    assert!(gone.iter().all(|p| crate::free::twigs(p)) && free.len() > 40);
    let [tree, _] = known;
    let mut making = Making::new("a-tree", json!({}), Vec::new(), 0.0);
    making.set.twigs_kept = true;
    making.steps.push(Step {
        family: tree,
        metrics: Flat::new(),
        held: BTreeSet::new(),
        kept: Vec::new(),
        said: json!({}),
        set: making.set.clone(),
    });
    let moved = json!({"moves": [{"parameter": "/traits/form/twigReachM", "by": 1}]});
    let refused = block_on(maker.improve(&mut making, &moved));
    assert!(matches!(refused, Err(Stop::Refused(why)) if why.code == "twigs-kept"));
}

#[test]
fn a_tree_whose_start_has_gone_is_refused_when_taken_up_again() {
    let shelf = Shelf {
        starts: Vec::new(),
        rows: Vec::new(),
    };
    let (shelf, hands) = (&shelf, &Plain);
    let mut making = Making::new("a-tree", json!({}), Vec::new(), 0.0);
    making.set.from = vec![("gone".into(), 1.0)];
    let refused = block_on(Maker { shelf, hands }.learnt(&mut making));
    assert!(matches!(refused, Err(Stop::Refused(why)) if why.code == "unknown-start"));
}

#[test]
fn a_start_that_names_no_timber_is_asked_for_it() {
    let tree = params::by_identity(params::CATALOGUE[0].1).unwrap();
    let starts = vec![Start::new("a-tree", tree)];
    let shelf = &Shelf {
        starts,
        rows: Vec::new(),
    };
    let maker = Maker {
        shelf,
        hands: &Plain,
    };
    let mut making = Making::new("a-tree", json!({}), Vec::new(), 0.0);
    let said = json!({"from": {"a-tree": 1}, "fruit": {"none": "season"}});
    let refused = block_on(maker.start(&mut making, &said));
    assert!(matches!(refused, Err(Stop::Refused(why)) if why.code == "no-wood"));
}
