//! The pictures an iteration is judged by: several trees under one camera,
//! so a size or a spread that moved reads as moved, and the contact sheet
//! made of them.
use std::collections::BTreeMap;

use serde_json::Value;
use telperion_core::{mesh::TreeMesh, Family};
use telperion_render::{Camera, View};

use crate::reply::{Refusal, Stop};
use crate::sheet::{Image, Sheet};
use crate::stage::{self, Stage};

/// A labelled picture.
pub type Tile = (String, Image);

/// `family` at `seed`.
pub fn seeded(family: &Family, seed: u32) -> Family {
    let mut specimen = family.clone();
    specimen.skeleton.seed = seed;
    specimen
}

/// Every tree grown side by side, in the order given.
fn grown(trees: &[(String, Family)]) -> Result<Vec<TreeMesh>, Refusal> {
    std::thread::scope(|scope| {
        let growing: Vec<_> = trees
            .iter()
            .map(|(_, family)| scope.spawn(move || stage::grown(family)))
            .collect();
        growing
            .into_iter()
            .map(|g| {
                g.join().unwrap_or_else(|_| {
                    Err(Refusal::new("build-refused", "the generator panicked"))
                })
            })
            .collect()
    })
}

/// Each tree drawn whole from one camera, the hero pose of the box round
/// all of them.
pub fn lineup(stage: &mut Stage, trees: &[(String, Family)]) -> Result<Vec<Tile>, Refusal> {
    beside(stage, trees, View::Whole)
}

fn beside(stage: &mut Stage, trees: &[(String, Family)], view: View) -> Result<Vec<Tile>, Refusal> {
    let meshes = grown(trees)?;
    let around = meshes.iter().map(|m| m.bounds).reduce(stage::union);
    let camera =
        stage::hero(around.ok_or_else(|| Refusal::new("render-failed", "no tree to draw"))?);
    let mut tiles = Vec::new();
    for ((label, family), mesh) in trees.iter().zip(&meshes) {
        stage.show(mesh, family, view)?;
        tiles.push((label.clone(), stage.still(&camera)?.into()));
    }
    Ok(tiles)
}

/// Tiles in one row, as one image.
pub fn row(tiles: Vec<Tile>) -> Image {
    Sheet::default().row(tiles).compose().0
}

/// The point at each of the brief's seeds.
pub fn seeds(family: &Family, seeds: &[u32]) -> Vec<(String, Family)> {
    seeds
        .iter()
        .map(|&s| (format!("seed {s}"), seeded(family, s)))
        .collect()
}

/// What a default patch draws of an iteration.
pub struct Drawn {
    pub sheet: Image,
    /// Each tile's label and rectangle in the sheet.
    pub tiles: Value,
    /// The point at the first seed.
    pub whole: Image,
    /// The point at every seed.
    pub strip: Image,
}

/// The contact sheet of `family`: the references, the point and its parent
/// at the first seed, and below them the point at every seed, all the trees
/// under one camera.
pub fn contact(
    stage: &mut Stage,
    references: &[Image],
    family: &Family,
    parent: Option<&Family>,
    brief_seeds: &[u32],
) -> Result<Drawn, Refusal> {
    let mut trees = seeds(family, brief_seeds);
    if let Some(parent) = parent {
        trees.push(("parent".into(), seeded(parent, brief_seeds[0])));
    }
    let mut tiles = lineup(stage, &trees)?;
    let parent = parent.and_then(|_| tiles.pop());
    let whole = tiles[0].1.clone();
    let mut top: Vec<Tile> = references
        .iter()
        .enumerate()
        .map(|(i, image)| (format!("reference {}", i + 1), image.tall(stage::TILE.1)))
        .collect();
    top.push(("current".into(), whole.clone()));
    top.extend(parent);
    let below = match tiles.len() > 1 {
        true => tiles.clone(),
        false => Vec::new(),
    };
    let (sheet, placed) = Sheet::default().row(top).row(below).compose();
    Ok(Drawn {
        sheet,
        tiles: placed,
        whole,
        strip: row(tiles),
    })
}

/// The views in which a tree's size shows, so all trees share one camera.
fn shared(view: &str) -> Option<View> {
    let sized = ["whole", "bare", "clay"].contains(&view);
    View::from_id(view).filter(|_| sized)
}

/// The most tiles in one row of a candidate sheet.
const ACROSS: usize = 4;

/// The photograph, then each tree under `view`, today's marked 0 and the
/// candidates 1 and on.
pub fn candidates(
    stage: &mut Stage,
    photo: Option<&Image>,
    trees: &[(String, Family)],
    view: &str,
) -> Result<Image, Refusal> {
    let drawn = match shared(view) {
        Some(view) => beside(stage, trees, view)?,
        None => (trees.iter())
            .map(|(label, family)| {
                let still = stage.view(&stage::grown(family)?, family, view)?;
                Ok((label.clone(), still.into()))
            })
            .collect::<Result<_, Refusal>>()?,
    };
    let fitted = photo.map(|p| {
        (
            "photograph".to_string(),
            p.within(stage::TILE.0, stage::TILE.1),
        )
    });
    let numbered =
        (drawn.into_iter().enumerate()).map(|(n, (label, tile))| (label, tile.numbered(n)));
    let tiles: Vec<Tile> = fitted.into_iter().chain(numbered).collect();
    let rows = tiles.chunks(ACROSS);
    Ok(rows
        .fold(Sheet::default(), |sheet, row| sheet.row(row.to_vec()))
        .compose()
        .0)
}

/// Below this mean difference a channel, of 255, two pictures look the same.
const ALIKE: f64 = 0.5;

/// A small picture of `tree` under `view`, by `camera` where its size shows.
fn look(
    stage: &mut Stage,
    tree: &TreeMesh,
    family: &Family,
    view: &str,
    camera: &Camera,
) -> Result<Image, Refusal> {
    let still = match shared(view) {
        Some(view) => {
            stage.show(tree, family, view)?;
            stage.still(camera)?
        }
        None => stage.view(tree, family, view)?,
    };
    Ok(Image::from(still).resized(stage::TILE.0 / 4, stage::TILE.1 / 4))
}

/// What a search has drawn so far, to tell trees that look the same.
pub struct Looks<'a> {
    view: &'a str,
    camera: Camera,
    today: Image,
    seen: BTreeMap<usize, Image>,
}

impl<'a> Looks<'a> {
    pub fn new(stage: &mut Stage, view: &'a str, today: &Family) -> Result<Self, Refusal> {
        let tree = stage::grown(today)?;
        let camera = stage::hero(tree.bounds);
        Ok(Self {
            view,
            camera,
            today: look(stage, &tree, today, view, &camera)?,
            seen: BTreeMap::new(),
        })
    }

    /// Whether try `n` looks like today's tree or one of the tries `taken`.
    pub fn alike(
        &mut self,
        stage: &mut Stage,
        n: usize,
        family: &Family,
        taken: &[usize],
    ) -> Result<bool, Stop> {
        let tree = stage::grown(family)?;
        let look = look(stage, &tree, family, self.view, &self.camera)?;
        let others = taken.iter().filter_map(|t| self.seen.get(t));
        let alike = (others.chain([&self.today])).any(|other| look.apart(other) < ALIKE);
        self.seen.insert(n, look);
        Ok(alike)
    }
}
