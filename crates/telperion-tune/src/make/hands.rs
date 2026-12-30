//! How a maker grows and draws on this computer: each tree in a process of its
//! own, as many side by side as the room holds, and one look on the card at a
//! time.
use std::path::PathBuf;
use std::sync::LazyLock;
use std::time::Instant;

use telperion_core::{mesh::TreeMesh, Family};
use telperion_maker::starts::Start;
use telperion_maker::sweep::Row;
use telperion_maker::{Grower, Hands, Near, Scene};

use super::card::{Card, Turn};
use super::room::Room;
use super::{apart, shelf, views};
use crate::measure::Flat;
use crate::reply::Stop;
use crate::sheet::Tile;

/// What every agent of one server shares.
pub struct Shop {
    pub species: PathBuf,
    pub room: Room,
    pub card: Card,
    pub starts: shelf::Live,
}

/// The seconds since this process first asked.
pub fn now() -> f64 {
    static BEGUN: LazyLock<Instant> = LazyLock::new(Instant::now);
    BEGUN.elapsed().as_secs_f64()
}

impl Grower for Room {
    fn now(&self) -> f64 {
        now()
    }

    fn fits(&self, nodes: f64) -> usize {
        Room::fits(self, nodes)
    }

    async fn grown(
        &self,
        nodes: f64,
        trees: &[Family],
        sparing: bool,
        until: Option<f64>,
    ) -> Vec<Option<Flat>> {
        self.each(nodes, trees, |tree| {
            let late = until.is_some_and(|until| now() > until);
            (!late).then(|| apart::grown(tree, sparing)).flatten()
        })
    }
}

impl Grower for Shop {
    fn now(&self) -> f64 {
        now()
    }

    fn fits(&self, nodes: f64) -> usize {
        self.room.fits(nodes)
    }

    async fn grown(
        &self,
        nodes: f64,
        trees: &[Family],
        sparing: bool,
        until: Option<f64>,
    ) -> Vec<Option<Flat>> {
        self.room.grown(nodes, trees, sparing, until).await
    }
}

impl Hands for Shop {
    type Scene<'a> = Stood<'a>;

    async fn learn(&self, start: &Start, rows: &[Row]) -> Result<(), Stop> {
        let folder = self.species.join(shelf::FOLDER);
        shelf::learn(start, rows, &folder, &self.room, false)
    }

    async fn stand(&self, trees: Vec<Family>, nodes: f64) -> Result<Stood<'_>, Stop> {
        Ok(Stood {
            meshes: views::trees(&trees, nodes, &self.room)?,
            card: &self.card,
            turn: None,
        })
    }
}

/// Trees that stand, and the card from the first picture of them to the last.
pub struct Stood<'a> {
    meshes: Vec<TreeMesh>,
    card: &'a Card,
    turn: Option<Turn<'a>>,
}

impl<'a> Stood<'a> {
    fn drawing(&mut self) -> Result<(&[TreeMesh], &mut Turn<'a>), Stop> {
        let turn = match self.turn.take() {
            Some(turn) => turn,
            None => self.card.turn()?,
        };
        Ok((&self.meshes, self.turn.insert(turn)))
    }
}

impl Scene for Stood<'_> {
    fn bears(&self) -> Vec<bool> {
        let organs = self.meshes.iter().map(|mesh| mesh.organ.as_ref());
        organs
            .map(|o| o.is_some_and(|o| !o.instances.is_empty()))
            .collect()
    }

    async fn near(&mut self, at: usize, family: &Family, metrics: &Flat) -> Result<Near, Stop> {
        let (meshes, turn) = self.drawing()?;
        views::near(turn, &meshes[at], family, metrics)
    }

    async fn whole(&mut self, families: &[Family; 2]) -> Result<Vec<Tile>, Stop> {
        let (meshes, turn) = self.drawing()?;
        views::whole(turn, meshes, families)
    }

    fn waited(&self) -> f64 {
        self.turn.as_ref().map_or(0.0, |turn| turn.waited)
    }
}
