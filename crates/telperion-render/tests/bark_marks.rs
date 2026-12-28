//! The marks of a trunk follow its tree's seed: on one and the same bole,
//! another seed shows other bark at every height, the same seed the same,
//! in the Studio and in the forest.
use crate::bole;
use crate::common;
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

/// Draws each of `families` on one bole, all with one renderer.
fn studio(gpu: &Gpu, families: &[Family]) -> Vec<Still> {
    let mut renderer = Renderer::new(gpu.clone(), STILL_FORMAT);
    renderer.submit(&vertical_trunk(0.2)).unwrap();
    renderer.set_view(View::Bare);
    renderer.set_figure(false);
    let draw = |family| {
        renderer.set_family(family);
        render(&mut renderer, &camera(), SIZE.0, SIZE.1).unwrap()
    };
    families.iter().map(draw).collect()
}

fn forest(gpu: &Gpu, families: &[Family]) -> Vec<Still> {
    let mut forest = ForestRenderer::new(gpu.clone(), STILL_FORMAT);
    forest.set_tier_policy(TierPolicy {
        forced: Some(ForestTier::Mid),
        ..Default::default()
    });
    let place = TreePlacement::new(Vec3::new(0.0, 0.0, 0.0), 0.0);
    let draw = |family: &Family| {
        forest.clear();
        forest
            .add_tree_with_recipe(&vertical_trunk(0.2), family.clone(), place)
            .unwrap();
        forest.render(&camera(), SIZE.0, SIZE.1).unwrap()
    };
    families.iter().map(draw).collect()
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

/// Seed 1 is drawn first, and again once the others were drawn between.
const SEEDS: [u32; 5] = [1, 2, 3, 4, 1];

fn seeds_carry_their_own_marks(draw: fn(&Gpu, &[Family]) -> Vec<Still>) {
    let Some(gpu) = common::gpu() else { return };
    let families: Vec<Family> = (SPECIES.iter())
        .flat_map(|&species| SEEDS.map(|seed| seeded(species, seed)))
        .collect();
    let drawn = draw(&gpu, &families);
    for (species, stills) in SPECIES.iter().zip(drawn.chunks_exact(SEEDS.len())) {
        let [first, others @ .., again] = stills else {
            unreachable!()
        };
        assert!(first.rgba == again.rgba, "{species:?}: one seed, two barks");
        for (other, seed) in others.iter().zip(&SEEDS[1..]) {
            let same = alike(first, other);
            assert!(
                same < 0.5,
                "{species:?}: seeds 1 and {seed} carry the same marks ({same:.2})"
            );
        }
    }
}

#[test]
fn another_seed_carries_other_marks_in_the_studio() {
    seeds_carry_their_own_marks(studio);
}

#[test]
fn another_seed_carries_other_marks_in_the_forest() {
    seeds_carry_their_own_marks(forest);
}

/// Layered bark moves the surface by a rule of its own, and the forest draws a
/// colour only where the depth is exactly its own: moved in one and not in the
/// other, the trunk would open on the sky.
#[test]
fn a_layered_trunk_in_a_forest_has_no_holes() {
    let Some(gpu) = common::gpu() else { return };
    let empty = ForestRenderer::new(gpu.clone(), STILL_FORMAT)
        .render(&camera(), SIZE.0, SIZE.1)
        .unwrap();
    let pines = [1, 2, 3].map(|seed| seeded(Preset::ScotsPine, seed));
    for (seed, still) in forest(&gpu, &pines).iter().enumerate() {
        let sky = |(a, b): &(&[u8], &[u8])| a.iter().zip(*b).all(|(a, b)| a.abs_diff(*b) < 4);
        let (drawn, empty) = (still.rgba.chunks_exact(4), empty.rgba.chunks_exact(4));
        let seen = drawn.zip(empty).filter(sky).count();
        assert!(
            seen < 20,
            "seed {}: the sky shows in {seen} pixels",
            seed + 1
        );
    }
}
