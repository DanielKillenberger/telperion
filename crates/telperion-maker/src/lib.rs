//! The tree of a named species, made by an agent that only looks: what is
//! solved, asked, told and kept. It holds no files, threads or graphics card;
//! `Hands` grow and draw for it, on a computer or in a page.
//! `docs/tree-maker.md` is how it works.
pub mod aims;
mod alike;
mod belief;
mod causes;
mod fit;
mod free;
mod hands;
pub mod layers;
mod making;
pub mod measure;
mod moves;
pub mod numbers;
mod parts;
pub mod readings;
pub mod record;
pub mod reply;
pub mod rows;
pub mod sheet;
pub mod sky;
mod solve;
pub mod starts;
mod steps;
pub mod sweep;
pub mod tint;
pub mod tools;
pub mod views;
mod wire;
mod words;

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;
use telperion_core::{params, Family};

use aims::Aim;
pub use hands::{Grower, Hands, Near, Scene};
use measure::Flat;
use sheet::Tile;
use starts::Start;
pub use steps::{builds, text, texts, Answer};
use sweep::Row;
use tint::Wanted;

/// How to make a tree, told by `begin` so any client's agent reads it once.
pub const STEPS: &str = include_str!("instructions.md");
/// The most looks a tree gets, the first included.
pub const LOOKS: usize = 6;
/// The seconds after which no further look is begun, waits for the card not
/// counted: a look and `finish` still fit into five minutes.
pub const LATE: f64 = 190.0;
/// The seeds a tree is judged at: the first two are looked at and solved, the
/// others are only checked at the end.
pub const SEEDS: [u32; 4] = [1, 2, 3, 4];
/// The seeds the solver proves its best tries at. The record's check stays with
/// seeds nothing was chosen by.
const PROOF: [u32; 4] = [5, 6, 7, 8];
/// The seconds the solver may take at first and after a move.
const FIRST: f64 = 16.0;
const AGAIN: f64 = 8.0;

/// A tree after a look: what `improve` steps from and `finish` writes.
#[derive(Clone)]
pub struct Step {
    pub family: Family,
    pub metrics: Flat,
    /// The rows moved by hand, which the solver hardly moves.
    pub held: BTreeSet<String>,
    /// What it keeps of the start where no aim says otherwise.
    pub kept: Vec<Aim>,
    pub said: Value,
    pub set: Setting,
}

/// What a tree is grown and shown by besides its rows. Each look keeps its own,
/// so a step back to one takes all of it back.
#[derive(Clone)]
pub struct Setting {
    pub from: Vec<(String, f64)>,
    /// When it is shown in flower, a share of the year.
    pub flowers: Option<f64>,
    /// When its fruit hangs ripe, a share of the year.
    pub fruit: Option<f64>,
    /// How its bark and leaves shall look.
    pub wanted: Wanted,
    /// Whether its bark stays as the start named for it has it: no colour is
    /// fitted, no length and no row moved.
    pub bark_kept: bool,
    /// Whether its twigs and leafy shoots stay as its start has them.
    pub twigs_kept: bool,
    /// The years it is grown to.
    pub age: f64,
    /// Whether its trees are read without their finest twigs.
    pub heavy: bool,
    /// Whether the last asked for of its flowers and fruit does not show.
    pub barren: bool,
    /// Whether it bore nothing at all though it was asked to.
    pub bare: bool,
}

/// One species being made.
#[derive(Clone)]
pub struct Making {
    pub slug: String,
    pub target: Value,
    pub photographs: Vec<Tile>,
    pub aims: Vec<Aim>,
    pub set: Setting,
    /// How thick the trunk was that its bark comes from, until the bark is
    /// fitted to its own.
    girth: Option<f64>,
    pub steps: Vec<Step>,
    /// The rows `causes` has told of.
    told: BTreeSet<String>,
    /// When it was begun, by the clock of who grows it.
    pub begun: f64,
    /// Seconds spent in each kind of work.
    pub spent: BTreeMap<String, f64>,
}

/// What a maker starts from and may move.
pub struct Shelf {
    pub starts: Vec<Start>,
    pub rows: Vec<Row>,
}

/// One maker: what it starts from, and who grows and draws for it.
pub struct Maker<'a, H> {
    pub shelf: &'a Shelf,
    pub hands: &'a H,
}

/// `family` at `seed`.
pub fn seeded(family: &Family, seed: u32) -> Family {
    let mut specimen = family.clone();
    specimen.skeleton.seed = seed;
    specimen
}

/// `specimen` as every reader of a family file takes it.
pub fn encoded(mut specimen: Family) -> Value {
    // The unlimited budget is usize::MAX on both targets. The native
    // sentinel rounds in JavaScript and cannot be decoded by wasm32.
    if specimen.canopy.max_instances == usize::MAX {
        specimen.canopy.max_instances = u32::MAX as usize;
    }
    params::metadata(&specimen)
}

/// `family` with the wire's word for no limit read as none.
pub fn unlimited(mut family: Family) -> Family {
    if family.canopy.max_instances == u32::MAX as usize {
        family.canopy.max_instances = usize::MAX;
    }
    family
}
