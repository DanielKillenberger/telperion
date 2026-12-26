//! The marks of a trunk follow its tree's seed: on one and the same bole,
//! another seed shows other bark at every height, the same seed the same,
//! in the Studio and in the forest.
#[path = "common/bole.rs"]
mod bole;
mod common;
use bole::vertical_trunk;

use telperion_core::{math::Vec3, presets::Preset, Family};
use telperion_render::{
    render, Camera, ForestRenderer, ForestTier, Gpu, Renderer, Still, TierPolicy, TreePlacement,
    View, STILL_FORMAT,
};

const SIZE: (u32, u32) = (200, 400);
/// Birch carries its marks in its lenticels, the others in the bark's map.
const SPECIES: [Preset; 4] = [
    Preset::WeepingWillow,
    Preset::ScotsPine,
    Preset::OregonWhiteOak,
    Preset::SilverBirch,
];

/// The bark alone fills the picture: 0.18 m across and 0.36 m up a 0.4 m bole.
fn camera() -> Camera {
    Camera {
        position: Vec3::new(0.0, 1.5, 1.2),
        target: Vec3::new(0.0, 1.5, 0.0),
        field_of_view: 20.0,
        near: 0.01,
        far: 100.0,
    }
}

fn seeded(species: Preset, seed: u32) -> Family {
    let mut family = species.parameters();
    family.skeleton.seed = seed;
    family
}

fn studio(gpu: &Gpu, family: &Family) -> Still {
    let mut renderer = Renderer::new(gpu.clone(), STILL_FORMAT);
    renderer.submit(&vertical_trunk(0.2)).unwrap();
    renderer.set_family(family);
    renderer.set_view(View::Bare);
    renderer.set_figure(false);
    render(&mut renderer, &camera(), SIZE.0, SIZE.1).unwrap()
}

fn forest(gpu: &Gpu, family: &Family) -> Still {
    let mut forest = ForestRenderer::new(gpu.clone(), STILL_FORMAT);
    forest.set_tier_policy(TierPolicy {
        forced: Some(ForestTier::Mid),
        ..Default::default()
    });
    let place = TreePlacement::new(Vec3::new(0.0, 0.0, 0.0), 0.0);
    forest
        .add_tree_with_recipe(&vertical_trunk(0.2), family.clone(), place)
        .unwrap();
    forest.render(&camera(), SIZE.0, SIZE.1).unwrap()
}

/// How alike two pictures' light and dark are, pixel by pixel: 1 for the same
/// marks in the same places, near 0 for unrelated ones.
fn alike(a: &Still, b: &Still) -> f64 {
    let grey = |s: &Still| -> Vec<f64> {
        let texels = s.rgba.chunks_exact(4);
        texels
            .map(|p| p[..3].iter().map(|&c| f64::from(c)).sum())
            .collect()
    };
    let (a, b) = (grey(a), grey(b));
    let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len() as f64;
    let (ma, mb) = (mean(&a), mean(&b));
    let (mut both, mut aa, mut bb) = (0.0, 0.0, 0.0);
    for (x, y) in a.iter().zip(&b) {
        both += (x - ma) * (y - mb);
        aa += (x - ma) * (x - ma);
        bb += (y - mb) * (y - mb);
    }
    both / (aa * bb).sqrt()
}

#[test]
fn another_seed_carries_other_marks_and_the_same_seed_the_same() {
    let Some(gpu) = common::gpu() else { return };
    for (place, draw) in [
        ("Studio", studio as fn(&Gpu, &Family) -> Still),
        ("forest", forest),
    ] {
        for species in SPECIES {
            let id = format!("{species:?}");
            let first = draw(&gpu, &seeded(species, 1));
            let again = draw(&gpu, &seeded(species, 1));
            assert!(
                first.rgba == again.rgba,
                "{place} {id}: one seed, two barks"
            );
            for seed in 2..=4 {
                let same = alike(&first, &draw(&gpu, &seeded(species, seed)));
                assert!(
                    same < 0.5,
                    "{place} {id}: seeds 1 and {seed} carry the same marks ({same:.2})"
                );
            }
        }
    }
}
