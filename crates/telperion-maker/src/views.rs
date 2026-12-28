//! Where the camera stands for a look: the whole tree from a person's eye
//! level, and bark and a spray from as near as their photographs.
use crate::aims::read;
use crate::measure::Flat;

/// The size one tree is drawn at, in pixels: upright, as a tree stands.
pub const TILE: (u32, u32) = (480, 600);
/// The leaves a spray of a look is high.
pub const SPRAY: f64 = 9.0;
/// The share of the frame a whole tree fills, up and across.
const FILL: f64 = 0.86;

/// A camera before a tree, in the terms of the renderer's `Shot`: degrees
/// above level, the share of the frame filled, the height looked at as a share
/// of the tree's, and metres away, 0 where the fill decides.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stand {
    pub elevation: f64,
    pub fill: f64,
    pub target_height: f64,
    pub distance: f64,
}

/// A tree `tall` and at most `wide` metres, whole, from a person's eye level.
pub fn level(tall: f64, wide: f64) -> Stand {
    let shape = f64::from(TILE.0) / f64::from(TILE.1);
    let across = shape * tall / wide.max(1e-6);
    Stand {
        elevation: 2.0,
        fill: (FILL * across.min(1.0)).max(0.2),
        target_height: 0.5,
        distance: 0.0,
    }
}

/// Bark as a photograph of a trunk shows it: the stem fills over half the
/// frame, at breast height or, on a shrub, at a quarter of its height.
pub fn bark(metrics: &Flat) -> Stand {
    let height = read(metrics, "height_m").unwrap_or(5.0).max(0.1);
    let thick = read(metrics, "trunk_m").unwrap_or(0.02 * height);
    Stand {
        elevation: 0.0,
        fill: 1.0,
        target_height: (1.3 / height).min(0.25),
        distance: (3.2 * thick).clamp(0.12, 6.0),
    }
}

/// A spray at the crown's edge, about `leaves` leaves high.
pub fn spray(metrics: &Flat, leaves: f64) -> Stand {
    let width = read(metrics, "crown_width_m").unwrap_or(2.0);
    let leaf = read(metrics, "leaf_length_m").unwrap_or(0.08);
    let near = 1.45 * (leaves * leaf).clamp(0.15, 5.0);
    let clear = read(metrics, "clear_share").unwrap_or(0.0);
    Stand {
        elevation: 0.0,
        fill: 1.0,
        target_height: (0.5 + 0.5 * clear).min(0.9),
        distance: 0.42 * width + near,
    }
}
