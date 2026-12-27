//! Cracks never add up to a ring: how far the bark at one height agrees with
//! itself around the stem.
use super::bark::{
    bake_bark_maps, bark_blend_cpu, bark_coords_collar_cpu, bark_tile_size,
    sample_bark_height_bilinear,
};
use crate::BarkBakeInputs;
use telperion_core::{material::MaterialParams, presets::Preset};

/// Samples a plate's width, and a plate's length, are read at.
const ACROSS: usize = 8;
const ALONG: usize = 48;
/// The stem a bark is read on, and the plates' lengths of it.
const RADIUS: f32 = 0.5;
const PLATES: usize = 12;
/// Photographs of western hemlock, English oak, Douglas fir and ponderosa pine
/// read 0.02 at most by this measure.
const MOST: f64 = 0.03;

/// One line's mean about each sample, `reach` samples either way.
fn mean(line: &[f64], reach: usize) -> Vec<f64> {
    (0..line.len())
        .map(|i| {
            let near = &line[i.saturating_sub(reach)..(i + reach + 1).min(line.len())];
            near.iter().sum::<f64>() / near.len() as f64
        })
        .collect()
}

/// The mean correlation of the bark's height along the stem between lines one
/// and a half to four plates apart around it. What is slower than a plate is
/// long, and each line's own level, are taken out: they are not cracks.
fn agreement(material: &MaterialParams) -> f64 {
    let inputs = BarkBakeInputs::from_material(material);
    let edge = 512;
    let maps = bake_bark_maps(&inputs, edge, false);
    let tile = bark_tile_size(inputs.values[0], material.plate_stretch as f32);
    // The map holds ten plates around by three along.
    let (wide, long) = (tile[0] / 10., tile[1] / 3.);
    let turn = std::f32::consts::TAU;
    let lines = (turn * RADIUS / wide) as usize * ACROSS;
    let read: Vec<Vec<f64>> = (0..lines)
        .map(|x| {
            let (sin, cos) = (x as f32 / lines as f32 * turn).sin_cos();
            let height = |y: usize| {
                let along = y as f32 / ALONG as f32 * long;
                let uv = bark_coords_collar_cpu([cos, sin], along, RADIUS, tile, 0.);
                let blend = bark_blend_cpu([cos, sin]);
                f64::from(sample_bark_height_bilinear(&maps.atlas_a, edge, uv, blend))
            };
            let line: Vec<f64> = (0..PLATES * ALONG).map(height).collect();
            let (fine, slow) = (mean(&line, 1), mean(&line, ALONG));
            let cracks: Vec<f64> = fine.iter().zip(slow).map(|(a, b)| a - b).collect();
            let level = cracks.iter().sum::<f64>() / cracks.len() as f64;
            let spread = cracks.iter().map(|v| (v - level).powi(2)).sum::<f64>().sqrt();
            cracks.iter().map(|v| (v - level) / spread).collect()
        })
        .collect();
    let apart = 3 * ACROSS / 2..=4 * ACROSS;
    let pairs = (0..lines).flat_map(|x| apart.clone().map(move |k| (x, (x + k) % lines)));
    let all: Vec<f64> = pairs
        .map(|(a, b)| read[a].iter().zip(&read[b]).map(|(a, b)| a * b).sum())
        .collect();
    all.iter().sum::<f64>() / all.len() as f64
}

/// Plates that started at shared heights lined their ends up around the stem,
/// and a hemlock's trunk looked wrapped in rings.
#[test]
fn cracks_never_line_up_around_a_stem() {
    let preset = |id: &str| Preset::from_id(id).unwrap().parameters().material;
    let hemlock = MaterialParams {
        ridge_scale: 0.0179,
        plate_scale: 0.0945,
        mature_furrow_strength: 0.9,
        bark_grain_strength: 0.4,
        bark_grain_scale: 0.00848,
        ..preset("norway-spruce")
    };
    let long = MaterialParams {
        plate_stretch: 9.,
        ..hemlock.clone()
    };
    let barks = [
        ("western hemlock", hemlock),
        ("a hemlock of long plates", long),
        ("Oregon white oak", preset("oregon-white-oak")),
        ("Norway spruce", preset("norway-spruce")),
        ("Scots pine", preset("scots-pine")),
        ("Laurelin", preset("laurelin")),
        ("weeping willow", preset("weeping-willow")),
    ];
    let read = barks.map(|(name, bark)| (name, agreement(&bark)));
    println!("{read:.3?}");
    assert!(read.iter().all(|(_, v)| *v <= MOST), "{read:.3?}");
}
