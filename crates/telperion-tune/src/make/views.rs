//! What the maker looks at: one sheet with the photographs beside the tree,
//! whole and close, at two seeds. The whole trees share one camera at a
//! person's eye level; the close shots stand as near as their photographs.
use std::path::Path;
use std::sync::{Mutex, PoisonError};

use serde_json::Value;
use telperion_core::{mesh::TreeMesh, surface::Bounds, Family};
use telperion_render::{Shot, View};
use zune_jpeg::{zune_core::bytestream::ZCursor, JpegDecoder};

use super::aims::read;
use super::card::{Card, Turn};
use super::record;
use super::room::Room;
use super::starts::Start;
use super::sweep::{grown, nodes, HEAVY};
use crate::measure::Flat;
use crate::pictures::{seeded, Tile};
use crate::reply::{refuse, Refusal, Stop};
use crate::sheet::{self, Image, Sheet};
use crate::stage::{self, TILE};

/// The photograph in the JPEG or PNG file at `path`.
pub fn photograph(path: &Path) -> Result<Image, String> {
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    if bytes.starts_with(&[0x89, b'P']) {
        return sheet::read(path);
    }
    let mut decoder = JpegDecoder::new(ZCursor::new(&bytes));
    let pixels = decoder.decode().map_err(|e| format!("not a JPEG: {e}"))?;
    let (width, height) = decoder.dimensions().ok_or("a JPEG without a size")?;
    let channels = pixels.len() / (width * height);
    let rgba = (pixels.chunks_exact(channels))
        .flat_map(|p| match channels {
            1 => [p[0], p[0], p[0], 255],
            _ => [p[0], p[1], p[2], 255],
        })
        .collect();
    Ok(Image {
        width: width as u32,
        height: height as u32,
        rgba,
    })
}

const QUALITY: u8 = 88;

/// Writes `image` to `path` as a JPEG, whose bytes come back.
pub fn save(image: &Image, path: &Path) -> Result<Vec<u8>, Stop> {
    let io = |why: String| refuse("io", format!("{}: {why}", path.display()));
    let mut bytes = Vec::new();
    let (width, height) = (image.width as u16, image.height as u16);
    jpeg_encoder::Encoder::new(&mut bytes, QUALITY)
        .encode(&image.rgba, width, height, jpeg_encoder::ColorType::Rgba)
        .map_err(|e| io(e.to_string()))?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| io(e.to_string()))?;
    }
    std::fs::write(path, &bytes).map_err(|e| io(e.to_string()))?;
    Ok(bytes)
}

/// The photographs of a target sheet, in the order they are looked at.
const SLOTS: [&str; 5] = ["whole1", "whole2", "trunk", "leaves", "stand"];

pub fn photographs(folder: &Path, target: &Value) -> Vec<Tile> {
    let mut out = Vec::new();
    for slot in SLOTS {
        let Some(file) = target["photographs"][slot]["file"].as_str() else {
            continue;
        };
        let read = match record::plain(file) {
            Ok(()) => photograph(&folder.join(file)),
            Err(_) => Err("it is no plain file name".into()),
        };
        match read {
            Ok(image) => out.push((slot.to_string(), image.within(TILE.0, TILE.1))),
            Err(why) => eprintln!("tune: {file} is left out: {why}"),
        }
    }
    out
}

/// The share of the frame a whole tree fills, up and across.
const FILL: f64 = 0.86;

/// The whole tree from a person's eye level.
fn level(bounds: Bounds) -> Shot {
    let size = bounds.max - bounds.min;
    let shape = f64::from(TILE.0) / f64::from(TILE.1);
    let across = shape * size.y / size.x.max(size.z).max(1e-6);
    Shot {
        elevation: 2.0,
        fill: (FILL * across.min(1.0)).max(0.2),
        ..Shot::default()
    }
}

/// Bark as a photograph of a trunk shows it: the stem fills over half the
/// frame, at breast height or, on a shrub, at a quarter of its height.
fn bark(metrics: &Flat) -> Shot {
    let height = read(metrics, "height_m").unwrap_or(5.0).max(0.1);
    let thick = read(metrics, "trunk_m").unwrap_or(0.02 * height);
    Shot {
        elevation: 0.0,
        fill: 1.0,
        target_height: (1.3 / height).min(0.25),
        distance: (3.2 * thick).clamp(0.12, 6.0),
        ..Shot::default()
    }
}

/// A spray at the crown's edge, about `leaves` leaves high.
fn spray(metrics: &Flat, leaves: f64) -> Shot {
    let width = read(metrics, "crown_width_m").unwrap_or(2.0);
    let leaf = read(metrics, "leaf_length_m").unwrap_or(0.08);
    let near = 1.45 * (leaves * leaf).clamp(0.15, 5.0);
    let clear = read(metrics, "clear_share").unwrap_or(0.0);
    Shot {
        elevation: 0.0,
        fill: 1.0,
        target_height: (0.5 + 0.5 * clear).min(0.9),
        distance: 0.42 * width + near,
        ..Shot::default()
    }
}

pub fn trees(families: &[Family], nodes: f64, room: &Room) -> Result<Vec<TreeMesh>, Stop> {
    let grown = room.each(nodes, families, stage::grown);
    Ok(grown.into_iter().collect::<Result<_, _>>()?)
}

/// The bark of a tree and a spray of it, from as near as their photographs.
pub fn near(
    card: &mut Turn,
    mesh: &TreeMesh,
    family: &Family,
    metrics: &Flat,
) -> Result<Near, Stop> {
    card.draw(|stage| {
        let bounds = stage.show(mesh, family, View::Whole)?;
        let spray = stage.close(bounds, &spray(metrics, 9.0))?.into();
        let bark = stage.wood(bounds, &bark(metrics))?.into();
        Ok(Near { bark, spray })
    })
}

pub struct Near {
    pub bark: Image,
    pub spray: Image,
}

/// Two trees whole, before one camera.
pub fn whole(
    card: &mut Turn,
    meshes: &[TreeMesh],
    families: &[Family; 2],
) -> Result<Vec<Tile>, Stop> {
    let around = stage::union(meshes[0].bounds, meshes[1].bounds);
    let camera = stage::shot(around, &level(around));
    card.draw(|stage| {
        let mut whole = |at: usize| -> Result<Tile, Refusal> {
            stage.show(&meshes[at], &families[at], View::Whole)?;
            Ok(("ours".to_string(), stage.still(&camera)?.into()))
        };
        Ok(vec![whole(0)?, whole(1)?])
    })
}

/// The sheet of one look. Above: a whole photograph, the tree at two seeds,
/// the other whole photograph. Below: a trunk's photograph, our bark, a spray
/// of ours, the leaves' photograph.
pub fn look(photographs: &[Tile], whole: Vec<Tile>, near: Near) -> Image {
    let photo = |slots: &[&str]| -> Option<Tile> {
        let held = |s: &&str| photographs.iter().find(|(name, _)| name == s);
        slots.iter().find_map(held).cloned()
    };
    let beside = |left: Option<Tile>, ours: Vec<Tile>, right: Option<Tile>| -> Vec<Tile> {
        left.into_iter().chain(ours).chain(right).collect()
    };
    let near = [near.bark, near.spray].map(|image| ("ours".to_string(), image));
    let above = beside(photo(&["whole1"]), whole, photo(&["whole2", "stand"]));
    let below = beside(photo(&["trunk"]), near.to_vec(), photo(&["leaves"]));
    Sheet::default().row(above).row(below).compose().0
}

/// How many starts stand in one row, and how large each of their pictures is.
const ACROSS: usize = 5;
const SMALL: (u32, u32) = (102, 128);

/// Every start at its own age, each framed by itself and numbered from 1,
/// with its bark and a spray beside it.
fn gallery(card: &Card, starts: &[Start], room: &Room) -> Result<(Image, f64), Stop> {
    let mut waited = 0.0;
    let families: Vec<Family> = starts.iter().map(|s| seeded(&s.family, 1)).collect();
    let mut tiles: Vec<Image> = Vec::new();
    for (n, (family, start)) in families.iter().zip(starts).enumerate() {
        let read = start.sweep.get().map(|s| s.base.clone());
        let read = read.or_else(|| room.one(HEAVY, || grown(family, true)));
        let metrics = read.unwrap_or_default();
        let meshes = trees(std::slice::from_ref(family), nodes(&metrics), room)?;
        let mut turn = card.turn()?;
        waited += turn.waited;
        tiles.extend(turn.draw(|stage| {
            let bounds = stage.show(&meshes[0], family, View::Whole)?;
            let still = Image::from(stage.still(&stage::shot(bounds, &level(bounds)))?);
            let mut three = vec![still.numbered(n + 1)];
            let leaves = stage.close(bounds, &spray(&metrics, 5.0))?.into();
            three.push(stage.wood(bounds, &bark(&metrics))?.into());
            three.push(leaves);
            Ok(three)
        })?);
    }
    let small = |image: Image| (String::new(), image.resized(SMALL.0, SMALL.1));
    let tiles: Vec<Tile> = tiles.into_iter().map(small).collect();
    let rows = tiles.chunks(3 * ACROSS);
    let sheet = rows.fold(Sheet::default(), |sheet, row| sheet.row(row.to_vec()));
    Ok((sheet.compose().0, waited))
}

/// The picture of every start, drawn once and kept at `at`, and the seconds
/// waited for the card.
pub fn kept(card: &Card, starts: &[Start], at: &Path, room: &Room) -> Result<(Image, f64), Stop> {
    // Whoever comes while it is drawn waits for that one.
    static DRAWING: Mutex<()> = Mutex::new(());
    let _drawing = DRAWING.lock().unwrap_or_else(PoisonError::into_inner);
    if let Ok(image) = photograph(at) {
        return Ok((image, 0.0));
    }
    let (image, waited) = gallery(card, starts, room)?;
    save(&image, at)?;
    Ok((image, waited))
}

/// The photographs in one row over the starts, and the seconds waited for the
/// card.
pub fn first(
    card: &Card,
    photographs: &[Tile],
    starts: &[Start],
    gallery_at: &Path,
    room: &Room,
) -> Result<(Image, f64), Stop> {
    let (below, waited) = kept(card, starts, gallery_at, room)?;
    let wide = (below.width / photographs.len().max(1) as u32).min(TILE.0) - 8;
    let small = |(name, image): &Tile| {
        let tall = wide * TILE.1 / TILE.0;
        (name.clone(), image.resized(wide, tall))
    };
    let above = photographs.iter().map(small).collect();
    let below = vec![("starts".to_string(), below)];
    let sheet = Sheet::default().row(above).row(below).compose().0;
    Ok((sheet, waited))
}
