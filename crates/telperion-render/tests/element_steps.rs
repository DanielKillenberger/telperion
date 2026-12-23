//! Every step of a shoot, a compound leaf and a flower against the finest, at
//! the distance it is drawn from: it keeps the light and the cover.
mod common;
use telperion_core::math::Vec3;
use telperion_core::mesh::{self, TreeMesh};
use telperion_core::presets::Preset;
use telperion_core::Family;
use telperion_render::{
    render, Camera, Level, Renderer, SceneRow, Still, FIELD_OF_VIEW, STILL_FORMAT,
};

const SIZE: (u32, u32) = (640, 480);
const FINEST: Level = Level::Forced(1_000);

fn linear(v: u8) -> f64 {
    let c = f64::from(v) / 255.0;
    match c <= 0.04045 {
        true => c / 12.92,
        false => ((c + 0.055) / 1.055).powf(2.4),
    }
}

/// How far a step's mean light may stand from the finest level's.
const APART: f64 = 0.06;
/// The sun low behind the eye, high, and low before it: azimuth, elevation.
const SUNS: [(f64, f64); 3] = [(20.0, 10.0), (20.0, 70.0), (180.0, 20.0)];

/// The mean light of the frame, linear.
fn mean(still: &Still) -> [f64; 3] {
    let pixels = still.rgba.as_chunks::<4>().0;
    let sum = |k: usize| pixels.iter().map(|p| linear(p[k])).sum::<f64>();
    [0, 1, 2].map(|k| sum(k) / pixels.len() as f64)
}

fn grown(preset: Preset, age: f64) -> (Family, TreeMesh) {
    let mut f = preset.parameters();
    f.age = age;
    let tree = mesh::drawn(&f).unwrap();
    (f, tree)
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

#[test]
fn every_step_keeps_the_mean_colour_of_the_finest() {
    let Some(gpu) = common::gpu() else { return };
    let mut renderer = Renderer::new(gpu, STILL_FORMAT);
    let mut steps = 0;
    for (preset, age) in [
        (Preset::ScotsPine, 30.0),
        (Preset::NorwaySpruce, 30.0),
        (Preset::YoshinoCherry, 20.0),
    ] {
        let (family, mut tree) = grown(preset, age);
        // One kind of organ a frame: a flowering tree's leaves are not out.
        if tree.organ.is_some() {
            tree.foliage.instances.leaves.clear();
        }
        let element = tree.organ.as_ref().map(|o| &o.element);
        let element = element.unwrap_or(&tree.foliage.element);
        let below = |l: &&(usize, f64)| l.1 > 0.0 && l.1 < 1.0;
        let levels = element.levels.iter().map(|l| l.deviation).enumerate();
        let levels: Vec<_> = levels.collect();
        for &(level, deviation) in levels.iter().filter(below) {
            let camera = camera(&tree, 0.5 / deviation);
            for (sun_azimuth, sun_elevation) in SUNS {
                renderer.set_scene(SceneRow {
                    sun_azimuth,
                    sun_elevation,
                    ..Default::default()
                });
                let [step, finest] = [Level::Forced(level as u32), FINEST].map(|level| {
                    renderer.submit_at(&tree, level).unwrap();
                    renderer.set_family(&family);
                    renderer.set_figure(false);
                    mean(&render(&mut renderer, &camera, SIZE.0, SIZE.1).unwrap())
                });
                let ratio = [0, 1, 2].map(|k| step[k] / finest[k]);
                assert!(
                    ratio.iter().all(|r| (r - 1.0).abs() < APART),
                    "{preset:?} level {level} under {sun_azimuth}, {sun_elevation}: {ratio:.3?}"
                );
                steps += 1;
            }
        }
    }
    assert!(steps > 30, "{steps} steps");
}
