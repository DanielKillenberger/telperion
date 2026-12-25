//! A far tree hides as much of the sky as the tree it is: every tree is drawn
//! as the forest draws it, then with every leaf by itself in its finest mesh
//! and every twig, from the same place at the same size.
use super::{foliage_select::NEARER, ForestRenderer, TierPolicy, TreePlacement};
use crate::{Camera, Gpu, SceneRow, Still, FIELD_OF_VIEW, STILL_FORMAT};
use telperion_core::{math::Vec3, mesh, presets::Preset};

const DISTANCES: [f64; 4] = [25.0, 50.0, 100.0, 200.0];
/// The sun behind the eye and ahead of it: azimuth and elevation in degrees.
const SUNS: [(&str, f64, f64); 2] = [("behind", 25.0, 35.0), ("ahead", 165.0, 14.0)];
/// Pixels a screen's height has, for the size of the tree on it.
const SCREEN: f64 = 1080.0;

type Picture = Vec<[f64; 3]>;

fn linear(still: &Still) -> Picture {
    let one = |byte: u8| match f64::from(byte) / 255.0 {
        v if v <= 0.04045 => v / 12.92,
        v => ((v + 0.055) / 1.055).powf(2.4),
    };
    let pixels = still.rgba.chunks_exact(4);
    pixels.map(|p| [one(p[0]), one(p[1]), one(p[2])]).collect()
}

/// How much of the sky behind the tree `seen` hides for what `full` hides, and
/// how bright what hides it is. Leaves give back next to no blue, so blue
/// tells how much of a pixel is sky, against the full tree's own insides.
fn hidden(empty: &Picture, full: &Picture, seen: &Picture) -> [f64; 2] {
    let sky = (0..empty.len()).filter(|&i| empty[i][2] > empty[i][1]);
    let sky: Vec<usize> = sky.collect();
    let lost = |of: &Picture, i: usize| 1.0 - of[i][2] / empty[i][2];
    let mut inner: Vec<f64> = sky.iter().map(|&i| lost(full, i)).collect();
    inner.retain(|&v| v > 0.3);
    inner.sort_by(f64::total_cmp);
    let whole = inner[inner.len() * 4 / 5];
    let share = |of: &Picture| -> f64 {
        let part = |&i: &usize| (lost(of, i) / whole).clamp(0.0, 1.0);
        sky.iter().map(part).sum()
    };
    let light = |of: &Picture| {
        let inside = sky.iter().filter(|&&i| lost(of, i) > 0.8 * whole);
        let (sum, n) = inside.fold((0.0, 0), |(s, n), &i| {
            (s + of[i].iter().sum::<f64>(), n + 1)
        });
        sum / f64::from(n.max(1))
    };
    [share(seen) / share(full), light(seen) / light(full)]
}

/// The forest of one tree, `tall` metres, seen from `distance` metres.
fn drawn(forest: &mut ForestRenderer, tall: f64, distance: f64) -> Picture {
    let screen = SCREEN / (2.0 * (FIELD_OF_VIEW.to_radians() / 2.0).tan());
    let side = (1.3 * tall / distance * screen).round();
    let camera = Camera {
        position: Vec3::new(0.0, 1.7, distance),
        target: Vec3::new(0.0, 0.5 * tall, 0.0),
        field_of_view: 2.0 * (side / (2.0 * screen)).atan().to_degrees(),
        near: 0.1,
        far: 1200.0,
    };
    let mut frame = || forest.render(&camera, side as u32, side as u32).unwrap();
    for _ in 0..6 {
        frame();
    }
    let still = frame();
    assert!(forest.frame_error().is_none(), "{:?}", forest.frame_error());
    linear(&still)
}

fn a_far_tree_is_as_full(preset: Preset, age: f64) {
    let Ok(gpu) = pollster::block_on(Gpu::request(None)) else {
        return;
    };
    let mut family = preset.parameters();
    family.age = age;
    let tree = mesh::drawn(&family).unwrap();
    let tall = tree.bounds.max.y;
    let forest = |away: f64, policy: TierPolicy| {
        let mut forest = ForestRenderer::new(gpu.clone(), STILL_FORMAT);
        let at = TreePlacement::new(Vec3::new(0.0, 0.0, away), 0.4);
        forest.add_tree(&tree, &family, at).unwrap();
        forest.set_tier_policy(policy);
        forest
    };
    let policy = TierPolicy::default();
    let every = TierPolicy {
        hero_px: 0.0,
        ..policy
    };
    let alone = TierPolicy {
        max_heroes: 0,
        ..policy
    };
    let mut empty = forest(900.0, policy);
    let mut full = forest(0.0, every);
    // Among many others a tree has no place among the near ones. Up close its
    // leaves are then drawn one by one, and no group stands for the twigs that
    // only the near ones draw.
    let mut ways = [
        ("near", 0.0, forest(0.0, policy)),
        ("far", 50.0, forest(0.0, alone)),
    ];
    let mut wrong = Vec::new();
    for (sun, sun_azimuth, sun_elevation) in SUNS {
        let scene = SceneRow {
            sun_azimuth,
            sun_elevation,
            wind_strength: 0.0,
            ..SceneRow::default()
        };
        empty.set_scene(scene);
        full.set_scene(scene);
        ways.iter_mut().for_each(|w| w.2.set_scene(scene));
        for distance in DISTANCES {
            let bare = drawn(&mut empty, tall, distance);
            NEARER.set(1e4);
            let whole = drawn(&mut full, tall, distance);
            NEARER.set(1.0);
            for (way, from, forest) in &mut ways {
                if distance < *from {
                    continue;
                }
                let seen = drawn(forest, tall, distance);
                let [cover, light] = hidden(&bare, &whole, &seen);
                println!("{preset:?} {distance} m {sun} {way}: cover {cover:.3}, light {light:.2}");
                if !(0.95..=1.05).contains(&cover) {
                    wrong.push((distance, sun, *way, cover));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{preset:?}: {wrong:?}");
}

#[test]
fn a_far_norway_spruce_is_as_full_as_the_tree_it_is() {
    a_far_tree_is_as_full(Preset::NorwaySpruce, 30.0);
}

#[test]
fn a_far_scots_pine_is_as_full_as_the_tree_it_is() {
    a_far_tree_is_as_full(Preset::ScotsPine, 40.0);
}

#[test]
fn a_far_silver_birch_is_as_full_as_the_tree_it_is() {
    a_far_tree_is_as_full(Preset::SilverBirch, 40.0);
}

#[test]
fn a_far_european_beech_is_as_full_as_the_tree_it_is() {
    a_far_tree_is_as_full(Preset::EuropeanBeech, 40.0);
}

#[test]
fn a_far_oregon_white_oak_is_as_full_as_the_tree_it_is() {
    a_far_tree_is_as_full(Preset::OregonWhiteOak, 40.0);
}
