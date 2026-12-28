use pollster::block_on;
use serde_json::json;
use telperion_core::params;

use super::*;
use crate::sheet::Tile;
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
