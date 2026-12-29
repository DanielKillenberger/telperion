//! A lobed leaf keeps its points where it is ten to twenty-five pixels wide: the
//! cut round it is asked at each of a pixel's samples, not once for all of them.
//! The yardstick is the same leaves drawn eight times as sharp.
use crate::common;
use telperion_core::pipeline::executor;
use telperion_core::{
    foliage::{Instances, Reference},
    math::Vec3,
    mesh::{Foliage, TreeMesh},
    presets::Preset,
    surface::Bounds,
};
use telperion_render::{render, Camera, Level, Renderer, View, STILL_FORMAT};

/// Past the last level, so the finest: the one a tree at ten metres draws.
const FINEST: Level = Level::Forced(1_000);
const SIZE: u32 = 256;
const SHARPER: u32 = 8;
/// How high the wall hangs over the ground.
const HIGH: f64 = 40.0;
const FIELD: f64 = 10.0;

/// A wall of single leaves facing the eye, none before another, on open sky.
fn wall(preset: Preset, side: u32, apart: f64) -> TreeMesh {
    let half = apart * f64::from(side) / 2.0;
    let (min, max) = (
        Vec3::new(-half, HIGH - half, -0.5),
        Vec3::new(half, HIGH + half, 0.5),
    );
    let mut instances = Instances::new(Reference::spanning(min, max));
    for k in 0..side * side {
        let at = |cell: u32| (f64::from(cell) + 0.3) * apart - half;
        let (x, y) = (at(k % side) + 0.2 * apart, HIGH + at(k / side));
        instances.push(
            &[
                1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, x, y, 0.0, 1.0,
            ]
            .map(|v: f64| v as f32),
        );
    }
    TreeMesh {
        wood: None,
        curve: Default::default(),
        foliage: Foliage {
            element: executor::element(preset.parameters().element).unwrap(),
            instances,
        },
        organ: None,
        thorns: None,
        bounds: Bounds { min, max },
        motion: Default::default(),
    }
}

/// How far a picture of leaves `wide` pixels across stands from the sharper one
/// over the same pixels, against how far that one's own pixels stand apart.
fn error(renderer: &mut Renderer, preset: Preset, wide: f64) -> f64 {
    let leaf = wall(preset, 1, 1.0).foliage.element;
    let span = leaf.positions.iter().map(|p| p.x);
    let across = span.clone().fold(f64::MIN, f64::max) - span.fold(f64::MAX, f64::min);
    // An oak's leaf is a third longer than it is wide: room for that and air.
    let side = (f64::from(SIZE) / (1.8 * wide)).min(8.0).floor();
    let tree = wall(
        preset,
        side as u32,
        across * f64::from(SIZE) / side / wide * 0.9,
    );
    let view = across * f64::from(SIZE) / wide;
    let away = view / 2.0 / (FIELD / 2.0).to_radians().tan();
    let camera = Camera {
        position: Vec3::new(0.0, HIGH, away),
        target: Vec3::new(0.0, HIGH, 0.0),
        field_of_view: FIELD,
        near: 0.1,
        far: 1000.0,
    };
    renderer.submit_at(&tree, FINEST).unwrap();
    renderer.set_material(preset.parameters().material);
    let drawn = render(renderer, &camera, SIZE, SIZE).unwrap().rgba;
    let sharp = render(renderer, &camera, SIZE * SHARPER, SIZE * SHARPER)
        .unwrap()
        .rgba;
    let green = |rgba: &[u8], x: u32, y: u32, width: u32| {
        f64::from(rgba[((y * width + x) * 4 + 1) as usize])
    };
    let mut told = Vec::new();
    for y in 0..SIZE {
        for x in 0..SIZE {
            let mut sum = 0.0;
            for j in 0..SHARPER * SHARPER {
                let (dx, dy) = (j % SHARPER, j / SHARPER);
                sum += green(&sharp, x * SHARPER + dx, y * SHARPER + dy, SIZE * SHARPER);
            }
            let should = sum / f64::from(SHARPER * SHARPER);
            told.push((green(&drawn, x, y, SIZE), should));
        }
    }
    let count = told.len() as f64;
    let mean = told.iter().map(|t| t.1).sum::<f64>() / count;
    let spread = told.iter().map(|t| (t.1 - mean).powi(2)).sum::<f64>() / count;
    let off = told.iter().map(|t| (t.0 - t.1).powi(2)).sum::<f64>() / count;
    (off / spread).sqrt()
}

#[test]
fn a_lobed_leaf_keeps_its_points_from_ten_pixels_up() {
    let Some(gpu) = common::gpu() else { return };
    let mut renderer = Renderer::new(gpu, STILL_FORMAT);
    renderer.set_view(View::Whole);
    renderer.set_figure(false);
    // With one cut for all four samples the maple stood at 0.328, 0.231 and 0.205,
    // the oak at 0.228, 0.236 and 0.195; with a cut for each at 0.259, 0.209 and
    // 0.165, and at 0.217, 0.205 and 0.178. Measured on an RTX 3080.
    for (preset, wide, bar) in [
        (Preset::JapaneseMaple, 10.0, 0.29),
        (Preset::JapaneseMaple, 16.0, 0.22),
        (Preset::JapaneseMaple, 25.0, 0.185),
        (Preset::OregonWhiteOak, 10.0, 0.2225),
        (Preset::OregonWhiteOak, 16.0, 0.22),
        (Preset::OregonWhiteOak, 25.0, 0.1865),
    ] {
        let off = error(&mut renderer, preset, wide);
        assert!(off < bar, "{preset:?}, {wide} pixels wide: {off:.3} off");
    }
}
