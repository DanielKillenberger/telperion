//! The pictures an iteration is judged by: several trees under one camera,
//! so a size or a spread that moved reads as moved, and the contact sheet
//! made of them.
use serde_json::Value;
use telperion_core::{mesh::TreeMesh, Family};
use telperion_render::View;

use crate::reply::Refusal;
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
    let meshes = grown(trees)?;
    let around = meshes.iter().map(|m| m.bounds).reduce(stage::union);
    let camera =
        stage::hero(around.ok_or_else(|| Refusal::new("render-failed", "no tree to draw"))?);
    let mut tiles = Vec::new();
    for ((label, family), mesh) in trees.iter().zip(&meshes) {
        stage.show(mesh, family, View::Whole)?;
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
