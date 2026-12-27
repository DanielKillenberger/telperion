//! A cherry in blossom is as full, and of the same colour, far away as it is
//! with every petal drawn: through its season, and on the way to it.
use super::{a_far_tree_is_as_full, colour, drawn, glide::gliding, hidden, hides, under, Subject};
use super::{TierPolicy, COARSER, DISTANCES, SUNS};
use crate::forest::{
    tree::{blossoms, Part},
    ForestRenderer, ForestTier, TreePlacement,
};
use crate::STILL_FORMAT;
use std::sync::Arc;
use telperion_core::{math::Vec3, mesh::TreeMesh, params, presets::Preset, Family};

/// The Sargent cherry of Studio, as its page saves it.
fn sargent() -> Family {
    let saved = include_str!("sargent-cherry.family.json");
    params::parse(&serde_json::from_str(saved).unwrap()).unwrap()
}

#[test]
fn a_far_sargent_cherry_in_blossom_is_as_full_as_the_tree_it_is() {
    let begun = [0.95..=1.08, 0.8..=1.2];
    a_far_tree_is_as_full("Sargent cherry", Subject::of(sargent()), &DISTANCES, begun);
}

#[test]
fn a_far_yoshino_cherry_in_blossom_is_as_full_as_the_tree_it_is() {
    let family = Preset::YoshinoCherry.parameters();
    let begun = [0.95..=1.08, 0.8..=1.2];
    a_far_tree_is_as_full("Yoshino cherry", Subject::of(family), &DISTANCES, begun);
}

/// Open flowers, closed buds, falling petals, the last ones left and ripe
/// fruit, by themselves: a few buds do not stand for the twigs a far tree is
/// drawn without, nor did its few leaves. Their stalks are drawn near by only.
#[test]
fn a_far_cherry_goes_through_its_season_as_the_tree_it_is() {
    a_far_cherry_bears_as_the_tree_it_is(&[
        ("in blossom", 0.275, Part::Petals),
        ("in bud", 0.24, Part::Petals),
        ("dropping petals", 0.305, Part::Petals),
        ("with its last petals", 0.315, Part::Petals),
    ]);
}

#[test]
fn a_far_cherry_in_fruit_is_the_tree_it_is() {
    a_far_cherry_bears_as_the_tree_it_is(&[("in fruit", 0.7, Part::Fruit)]);
}

/// Each stage by its name, its phase and what the tree bears then.
fn a_far_cherry_bears_as_the_tree_it_is(stages: &[(&str, f64, Part)]) {
    // The mean of three trees, the page's own seed first. The last petals are
    // few: alone, 7 of 25 trees missed their colour at 100 m and 4 did before
    // leaves were renewed by share, with the same mean, 0.98, on both. So the
    // trees may stray as far as the bar on average, up or down, and none alone
    // more than twice as far.
    let mut trees = Vec::new();
    for seed in [sargent().skeleton.seed, 1, 2] {
        let mut most = [0.0; 2];
        for &(stage, phase, part) in stages {
            let Some(seen) = in_season(seed, phase, part, &mut most) else {
                return;
            };
            trees.push((stage, seen));
        }
    }
    let mut wrong = Vec::new();
    for &(stage, _, part) in stages {
        let same: Vec<_> = trees.iter().filter(|tree| tree.0 == stage).collect();
        for (
            i,
            &InSeason {
                distance, coarser, ..
            },
        ) in same[0].1.iter().enumerate()
        {
            let mean = |of: &dyn Fn(&InSeason) -> f64| -> f64 {
                same.iter().map(|tree| of(&tree.1[i])).sum::<f64>() / same.len() as f64
            };
            let (share, cover) = (mean(&|one| one.share), mean(&|one| one.cover));
            let hue = [0, 1, 2].map(|c| mean(&|one| one.hue[c]));
            println!(
                "{stage} {distance} m x{coarser}: {share:.3} of all, \
                 cover {cover:.3}, colour {hue:.2?}"
            );
            // A colour that is no number, of petals that are gone, is off too.
            let off = |of: &dyn Fn(&InSeason) -> f64| -> bool {
                !(0.0..=1.0).contains(&mean(of))
                    || !same
                        .iter()
                        .all(|tree| (0.0..=2.0).contains(&of(&tree.1[i])))
            };
            let hues = (0..3).any(|c| off(&|one| one.discoloured(part)[c]));
            if hues || off(&|one| ((one.cover - 1.0) * one.share).abs() / 0.07) {
                wrong.push((stage, distance, coarser, cover, hue));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}

/// What one cherry bears at a stage, far away.
struct InSeason {
    distance: f64,
    /// The detail factor.
    coarser: f32,
    /// How much it hides of the most this tree hid so far.
    share: f64,
    cover: f64,
    hue: [f64; 3],
}

impl InSeason {
    /// How far each colour is off, 1 at the bar.
    fn discoloured(&self, part: Part) -> [f64; 3] {
        // The last petals cover a fourteenth of what all do. At 100 m coarser
        // groups show 0.24 of them where the finest show 0.37, and those left
        // have 0.84 of their green: too few pixels to see it by, so 0.8 is
        // enough for this stage.
        let few = self.coarser > 1.0 && self.share < 0.1;
        let (least, most) = match part {
            Part::Petals if few => (0.8, 1.1),
            Part::Petals => (0.9, 1.1),
            // Fruit near by darken as their mesh coarsens, and no haze lies
            // before them: hardly any blue is left to compare.
            Part::Fruit => (0.9, 1.3),
        };
        [0, 1, 2].map(|c| match self.hue[c] {
            // Too few to see have no colour to speak of.
            _ if self.share < 0.01 => 0.0,
            _ if part == Part::Fruit && c == 2 => 0.0,
            hue if hue < 1.0 => (1.0 - hue) / (1.0 - least),
            hue => (hue - 1.0) / (most - 1.0),
        })
    }
}

/// The cherry of `seed` at `phase`, from 50 and from 100 m.
fn in_season(seed: u32, phase: f64, part: Part, most: &mut [f64; 2]) -> Option<Vec<InSeason>> {
    let alone = TierPolicy {
        max_heroes: 0,
        ..TierPolicy::default()
    };
    let scene = under(SUNS[0]);
    let mut family = sargent();
    (family.age, family.skeleton.seed) = (12.0, seed);
    family.bloom.fruit_set = 0.6;
    family.bloom.display_phase = phase;
    let mut subject = Subject::of(family)?;
    let borne = blossoms(&subject.tree);
    assert!(borne.iter().any(|b| b.part == part), "{phase}");
    without_wood_and_leaves(&mut subject.tree);
    let mut forest = subject.stood(0.0, alone, scene);
    without_stalks(&mut subject.tree);
    let mut stages = Vec::new();
    for (at, distance) in [50.0, 100.0].into_iter().enumerate() {
        let [bare, whole] = subject.bounds(scene, distance);
        let full = hides(&bare, &whole);
        most[at] = full.max(most[at]);
        for coarser in [1.0, COARSER] {
            forest.coarser = coarser;
            let seen = drawn(&mut forest, subject.tall(), distance);
            let [cover, _] = hidden(&bare, &whole, &seen);
            stages.push(InSeason {
                distance,
                coarser,
                share: full / most[at],
                cover,
                hue: colour(&bare, &whole, &seen),
            });
        }
    }
    Some(stages)
}

/// What of `mesh` hangs on its twigs but is no leaf.
fn without_wood_and_leaves(mesh: &mut TreeMesh) {
    for point in &mut mesh.curve.points {
        point.radius *= 1e-3;
        point.centre = point.centre * 1e-3;
    }
    mesh.foliage.instances.leaves.clear();
    mesh.foliage.instances.sky_visibility.clear();
}

/// Draws every triangle of a stalk in one point.
fn without_stalks(mesh: &mut TreeMesh) {
    let Some(organ) = &mut mesh.organ else {
        return;
    };
    let element = &mut organ.element;
    let stalk = |v: &u32| element.coords[2 * *v as usize] < 0.0;
    for indices in [&mut element.indices, &mut element.level_indices] {
        for triangle in indices.as_chunks_mut::<3>().0 {
            if triangle.iter().any(stalk) {
                *triangle = [triangle[0]; 3];
            }
        }
    }
}

/// Its petals grow in as the groups that stand for them shrink away, and its
/// twigs' shadows with them: no step changes much of either.
#[test]
fn a_cherry_whose_flowers_glide_in_stays_as_full() {
    let mut family = sargent();
    family.age = 12.0;
    let Some(subject) = Subject::of(family) else {
        return;
    };
    let scene = under(SUNS[0]);
    let mut forest = subject.stood(0.0, gliding(), scene);
    let [bare, whole] = subject.bounds(scene, 30.0);
    let (mut wrong, mut before) = (Vec::new(), None);
    let steps = [1.0, COARSER].map(|c| (0..=16).map(move |step| (c, step)));
    for (coarser, step) in steps.into_iter().flatten() {
        let blend = step as f32 / 16.0;
        forest.coarser = coarser;
        if step == 0 {
            before = None;
        }
        drawn(&mut forest, subject.tall(), 30.0);
        forest.trees[0].detail_blend = blend;
        let seen = drawn(&mut forest, subject.tall(), 30.0);
        assert!((forest.trees[0].detail_blend - blend).abs() < 1e-6);
        let [cover, _] = hidden(&bare, &whole, &seen);
        let hue = colour(&bare, &whole, &seen);
        println!("{blend} in at 30 m x{coarser}: cover {cover:.3}, colour {hue:.2?}");
        let jump = before.is_some_and(|before: [f64; 3]| {
            let mut moved = hue.iter().zip(before);
            moved.any(|(now, then)| (now / then - 1.0).abs() > 0.12)
        });
        if jump || !(0.95..=1.05).contains(&cover) {
            wrong.push((coarser, blend, cover, hue));
        }
        before = Some(hue);
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}

/// A streamed tree may hold a place among the near ones before it is one, or
/// after: its flowers are not drawn there yet, so its groups stay whole.
#[test]
fn a_cherry_that_waits_for_its_near_place_keeps_its_flowers() {
    let mut family = sargent();
    family.age = 12.0;
    let Some(subject) = Subject::of(family) else {
        return;
    };
    let scene = under(SUNS[0]);
    let mut forest = ForestRenderer::new(subject.gpu.clone(), STILL_FORMAT);
    let at = TreePlacement::new(Vec3::ZERO, 0.4);
    let (tree, family) = (&subject.tree, &subject.family);
    let id = forest.add_tree_streaming(tree, family, at).unwrap();
    forest.submit_hero_mesh(id, Arc::new(tree.clone())).unwrap();
    forest.set_tier_policy(gliding());
    forest.set_scene(scene);
    drawn(&mut forest, subject.tall(), 30.0);
    assert_eq!(forest.trees[id].last_tier, ForestTier::Hero);
    forest.policy.max_heroes = 0;
    let [bare, whole] = subject.bounds(scene, 30.0);
    for coarser in [1.0, COARSER] {
        forest.coarser = coarser;
        forest.trees[id].detail_blend = 0.94;
        let seen = drawn(&mut forest, subject.tall(), 30.0);
        assert_ne!(forest.trees[id].last_tier, ForestTier::Hero);
        assert!(forest.hero_pool.get(id).is_some() && forest.trees[id].detail_blend > 0.9);
        let [cover, _] = hidden(&bare, &whole, &seen);
        println!("waiting at 30 m x{coarser}: cover {cover:.3}");
        // Its twigs are in already, and its groups stand for them still.
        assert!((0.95..=1.08).contains(&cover), "x{coarser}: {cover}");
    }
}

/// Fruit of one ripeness make one crown; the green and the red of a tree that
/// flowers for half a year keep their own.
#[test]
fn fruit_that_ripen_apart_keep_their_own_colour() {
    let ripe = |lasts: f64, stagger: f64| -> Vec<f32> {
        let mut family = sargent();
        family.age = 12.0;
        family.bloom.fruit_set = 1.0;
        (family.bloom.lasts, family.bloom.stagger) = (lasts, stagger);
        family.bloom.display_phase = family.bloom.opens + 0.55;
        let tree = telperion_core::mesh::drawn(&family).unwrap();
        let organ = &tree.organ.as_ref().unwrap().instances;
        let borne = blossoms(&tree);
        let fruit: Vec<_> = borne.iter().filter(|b| b.part == Part::Fruit).collect();
        let kept: usize = fruit.iter().map(|b| b.foliage.instances.len()).sum();
        let all = organ.development.iter().filter(|stage| stage[1] > 0);
        assert_eq!(kept, all.count());
        fruit.iter().map(|b| b.ripe).collect()
    };
    assert_eq!(ripe(0.05, 0.3).len(), 1);
    let apart = ripe(0.6, 1.0);
    println!("{apart:.2?}");
    assert!((2..=4).contains(&apart.len()));
    assert!(apart.windows(2).all(|w| w[1] > w[0]) && apart[apart.len() - 1] - apart[0] > 0.5);
}
