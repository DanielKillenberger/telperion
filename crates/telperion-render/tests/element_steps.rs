//! Every step of a shoot, a compound leaf and a flower against the finest, at
//! the distance it is drawn from: it keeps the plant's cover and its colour.
mod common;
use telperion_core::foliage::Element;
use telperion_core::math::Vec3;
use telperion_core::mesh::{self, TreeMesh};
use telperion_core::presets::Preset;
use telperion_core::Family;
use telperion_render::{
    carded, render, Camera, Level, Renderer, SceneRow, Still, FIELD_OF_VIEW, STILL_FORMAT,
};

const SIZE: (u32, u32) = (640, 480);
const FINEST: Level = Level::Forced(1_000);
/// How far a step's mean colour may stand from the finest level's.
const COLOUR: f64 = 0.06;
/// How far the share of the frame it covers may.
const COVER: f64 = 0.05;
/// The sun low behind the eye, high, and low before it: azimuth, elevation.
const SUNS: [(f64, f64); 3] = [(20.0, 10.0), (20.0, 70.0), (180.0, 20.0)];

fn linear(v: u8) -> f64 {
    let c = f64::from(v) / 255.0;
    match c <= 0.04045 {
        true => c / 12.92,
        false => ((c + 0.055) / 1.055).powf(2.4),
    }
}

/// The share of each pixel the plant covers, of its white mask.
fn cover(mask: &Still) -> Vec<f64> {
    let pixels = mask.rgba.as_chunks::<4>().0;
    pixels.iter().map(|p| linear(p[1])).collect()
}

/// The mean light of the plant alone: no sky, ground or wood.
fn colour(still: &Still, cover: &[f64]) -> [f64; 3] {
    let pixels = still.rgba.as_chunks::<4>().0;
    let all: f64 = cover.iter().sum();
    let sum = |k: usize| {
        let each = pixels.iter().zip(cover);
        each.map(|(p, c)| linear(p[k]) * c).sum::<f64>()
    };
    [0, 1, 2].map(|k| sum(k) / all)
}

/// A crop of the crown from where a metre spans `scale` pixels.
fn camera(tree: &TreeMesh, scale: f64) -> Camera {
    let (lo, hi) = (tree.bounds.min, tree.bounds.max);
    let target = Vec3::new(0.0, lo.y + 0.6 * (hi.y - lo.y), 0.0);
    let half = 0.5 * f64::from(SIZE.1);
    let distance = half / (0.5 * FIELD_OF_VIEW).to_radians().tan() / scale;
    let reach = 0.25 * (hi.x - lo.x);
    Camera {
        position: target + Vec3::new(0.0, 0.2, 1.0).normalized() * (distance + reach),
        target,
        field_of_view: FIELD_OF_VIEW,
        near: 0.1,
        far: 2000.0,
    }
}

/// The trees: needles thin and broad, a leaf of leaflets, a flower of free
/// petals and one whose petals are joined into a tube.
fn families() -> [(&'static str, Family); 5] {
    let at = |preset: Preset, age| {
        let mut f = preset.parameters();
        f.age = age;
        f
    };
    let mut compound = at(Preset::EuropeanBeech, 15.0);
    compound.canopy.leaflet_count = 24.0;
    compound.canopy.leaflet_pitch = 80.0;
    (compound.element.length, compound.element.width) = (0.03, 0.008);
    let mut tube = at(Preset::YoshinoCherry, 15.0);
    tube.bloom.corolla_fusion = 0.7;
    tube.bloom.bilateral_symmetry = 0.7;
    tube.bloom.open = 39.0;
    (tube.bloom.petal_length, tube.bloom.petal_width) = (0.05, 0.025);
    [
        ("pine", at(Preset::ScotsPine, 30.0)),
        ("spruce", at(Preset::NorwaySpruce, 30.0)),
        ("compound leaf", compound),
        ("cherry", at(Preset::YoshinoCherry, 20.0)),
        ("tube", tube),
    ]
}

/// The place of the element's own level `own` in the ladder drawn; none
/// where a flower's card stands for it.
fn place(element: &Element, own: usize, flower: bool) -> Option<u32> {
    let drawn = match flower {
        true => carded(element),
        false => std::borrow::Cow::Borrowed(element),
    };
    let wanted = &element.levels[own].indices;
    let found = drawn.levels.iter().position(|l| l.indices == *wanted);
    found.map(|i| i as u32)
}

#[test]
fn every_step_keeps_the_cover_and_colour_of_the_finest() {
    let Some(gpu) = common::gpu() else { return };
    let mut renderer = Renderer::new(gpu, STILL_FORMAT);
    let mut failed = Vec::new();
    for (name, family) in families() {
        let mut tree = mesh::drawn(&family).unwrap();
        let flower = tree.organ.is_some();
        // The mask is drawn of flowers: the leaves stand in for them there.
        let mut masked = tree.clone();
        masked.foliage.instances.leaves.clear();
        if flower {
            tree.foliage.instances.leaves.clear();
        } else {
            masked.organ = Some(tree.foliage.clone());
        }
        let plant = tree.organ.as_ref().unwrap_or(&tree.foliage);
        let element = plant.element.clone();
        let mut steps = 0;
        for (own, level) in element.levels.iter().enumerate() {
            if !(1e-9..1.0).contains(&level.deviation) {
                continue;
            }
            let (Some(drawn), Some(mask)) =
                (place(&element, own, flower), place(&element, own, true))
            else {
                continue;
            };
            let camera = camera(&tree, 0.5 / level.deviation);
            let covers = [Level::Forced(mask), FINEST].map(|level| {
                renderer.set_organ_mask(true);
                renderer.submit_at(&masked, level).unwrap();
                renderer.set_family(&family);
                renderer.set_figure(false);
                let still = render(&mut renderer, &camera, SIZE.0, SIZE.1).unwrap();
                renderer.set_organ_mask(false);
                cover(&still)
            });
            let [step, finest] = covers.each_ref().map(|c| c.iter().sum::<f64>());
            let share = step / finest;
            println!("{name} level {own}: cover {share:.3} of {finest:.0} pixels");
            if (share - 1.0).abs() >= COVER {
                failed.push(format!("{name} level {own}: cover {share:.3}"));
            }
            for (sun_azimuth, sun_elevation) in SUNS {
                renderer.set_scene(SceneRow {
                    sun_azimuth,
                    sun_elevation,
                    ..Default::default()
                });
                let drawn = [Level::Forced(drawn), FINEST];
                let mut each = drawn.iter().zip(&covers).map(|(&level, cover)| {
                    renderer.submit_at(&tree, level).unwrap();
                    renderer.set_family(&family);
                    renderer.set_figure(false);
                    let still = render(&mut renderer, &camera, SIZE.0, SIZE.1).unwrap();
                    colour(&still, cover)
                });
                let (step, finest) = (each.next().unwrap(), each.next().unwrap());
                let ratio = [0, 1, 2].map(|k| step[k] / finest[k]);
                println!("  under {sun_azimuth}, {sun_elevation}: {ratio:.3?}");
                if ratio.iter().any(|r| (r - 1.0).abs() >= COLOUR) {
                    failed.push(format!(
                        "{name} level {own} under {sun_azimuth}, {sun_elevation}: {ratio:.3?}"
                    ));
                }
                steps += 1;
            }
        }
        assert!(steps >= 6, "{name}: {steps} steps");
    }
    assert!(failed.is_empty(), "{failed:#?}");
}
