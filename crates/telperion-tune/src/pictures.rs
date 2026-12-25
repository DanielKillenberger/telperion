//! The pictures an iteration is judged by: several trees under one camera,
//! so a size or a spread that moved reads as moved, and the contact sheet
//! made of them.
use std::collections::BTreeMap;

use serde_json::Value;
use telperion_core::{mesh::TreeMesh, surface::Bounds, Family};
use telperion_render::{Camera, Shot, View};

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

/// The final sheet of a pick: the references, and below them two trees, each
/// a row of the brief's seeds under one camera and marked with its iteration.
pub fn against(
    stage: &mut Stage,
    references: &[Image],
    [start, now]: [(usize, &Family); 2],
    brief_seeds: &[u32],
) -> Result<Drawn, Refusal> {
    let mut trees = seeds(start.1, brief_seeds);
    trees.extend(seeds(now.1, brief_seeds));
    let mut before = lineup(stage, &trees)?;
    let after = before.split_off(brief_seeds.len());
    let (whole, strip) = (after[0].1.clone(), row(after.clone()));
    let marked = |tiles: Vec<Tile>, n: usize| -> Vec<Tile> {
        let mark = |(label, tile): Tile| (format!("{n}, {label}"), tile.numbered(n));
        tiles.into_iter().map(mark).collect()
    };
    let photographs = (references.iter().enumerate())
        .map(|(i, image)| (format!("reference {}", i + 1), image.tall(stage::TILE.1)));
    let (sheet, tiles) = Sheet::default()
        .row(photographs.collect())
        .row(marked(before, start.0))
        .row(marked(after, now.0))
        .compose();
    Ok(Drawn {
        sheet,
        tiles,
        whole,
        strip,
    })
}

/// How the trees of a search are looked at: one of the `SINGLE` views, or
/// that view from where a photograph was taken.
pub struct Look {
    pub view: String,
    pub shot: Option<Shot>,
}

impl Look {
    /// The one camera all trees share, set by the trees within `bounds`,
    /// where their size has to show; none where each is framed by itself.
    fn camera(&self, bounds: Bounds) -> Option<Camera> {
        let sized = ["whole", "bare", "clay"].contains(&self.view.as_str());
        match &self.shot {
            Some(shot) => Some(stage::shot(bounds, shot)),
            None => sized.then(|| stage::hero(bounds)),
        }
    }

    fn still(
        &self,
        stage: &mut Stage,
        tree: &TreeMesh,
        family: &Family,
        camera: Option<&Camera>,
    ) -> Result<Image, Refusal> {
        let Some(camera) = camera else {
            return Ok(stage.view(tree, family, &self.view)?.into());
        };
        let view = View::from_id(&self.view).unwrap_or(View::Whole);
        stage.show(tree, family, view)?;
        Ok(stage.still(camera)?.into())
    }
}

/// The most tiles in one row of a candidate sheet.
const ACROSS: usize = 4;

/// The photograph, then each tree as `look` says, today's marked 0 and the
/// candidates 1 and on. A photograph's camera stands where it would before
/// today's tree, the first; else the frame holds them all.
pub fn candidates(
    stage: &mut Stage,
    photo: Option<&Image>,
    trees: &[(String, Family)],
    look: &Look,
) -> Result<Image, Refusal> {
    let meshes = grown(trees)?;
    let framed = if look.shot.is_some() { 1 } else { meshes.len() };
    let around = (meshes[..framed].iter().map(|m| m.bounds)).reduce(stage::union);
    let camera = around.and_then(|bounds| look.camera(bounds));
    let mut tiles: Vec<Tile> = Vec::new();
    if let Some(photo) = photo {
        let fitted = photo.within(stage::TILE.0, stage::TILE.1);
        tiles.push(("photograph".to_string(), fitted));
    }
    for (n, ((label, family), mesh)) in trees.iter().zip(&meshes).enumerate() {
        let still = look.still(stage, mesh, family, camera.as_ref())?;
        tiles.push((label.clone(), still.numbered(n)));
    }
    let rows = tiles.chunks(ACROSS);
    let sheet = rows.fold(Sheet::default(), |sheet, row| sheet.row(row.to_vec()));
    Ok(sheet.compose().0)
}

/// Below this mean difference a channel, of 255, two pictures look the same.
const ALIKE: f64 = 0.5;

/// What a search has drawn so far, to tell trees that look the same: small
/// pictures from the camera that frames today's tree.
pub struct Looks<'a> {
    look: &'a Look,
    camera: Option<Camera>,
    today: Image,
    seen: BTreeMap<usize, Image>,
}

fn small(image: Image) -> Image {
    image.resized(stage::TILE.0 / 4, stage::TILE.1 / 4)
}

impl<'a> Looks<'a> {
    pub fn new(stage: &mut Stage, look: &'a Look, today: &Family) -> Result<Self, Refusal> {
        let tree = stage::grown(today)?;
        let camera = look.camera(tree.bounds);
        Ok(Self {
            look,
            today: small(look.still(stage, &tree, today, camera.as_ref())?),
            camera,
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
        let still = small(
            self.look
                .still(stage, &tree, family, self.camera.as_ref())?,
        );
        let others = taken.iter().filter_map(|t| self.seen.get(t));
        let alike = (others.chain([&self.today])).any(|other| still.apart(other) < ALIKE);
        self.seen.insert(n, still);
        Ok(alike)
    }
}
