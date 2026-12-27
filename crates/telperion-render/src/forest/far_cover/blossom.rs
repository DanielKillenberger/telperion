//! A cherry in blossom is as full, and of the same colour, far away as it is
//! with every petal drawn: through its season, and on the way to it.
use super::{a_far_tree_is_as_full, drawn, glide::gliding, settle, under, Shown, Subject};
use super::{past_its_bar, Sun, TierPolicy, COARSER, DISTANCES, SUNS};
use crate::forest::{
    tree::{blossoms, Part},
    ForestRenderer, ForestTier, TreePlacement,
};
use crate::over_seeds::{over_seeds, worst_of};
use crate::{Gpu, STILL_FORMAT};
use std::sync::Arc;
use telperion_core::{math::Vec3, mesh::TreeMesh, params, presets::Preset, Family};

/// The Sargent cherry of Studio, as its page saves it.
fn sargent() -> Family {
    let saved = include_str!("sargent-cherry.family.json");
    params::parse(&serde_json::from_str(saved).unwrap()).unwrap()
}

/// A known limit, counted so that it grows no worse. The bars are the other
/// trees', and most Sargent cherries missed one, the most of them by less than
/// half of it, while past 50 m the groups stood for the twigs left out too and
/// hid 1.08 of what the tree hides on average. Those twigs have strips of
/// their own since, and the larger picture is taken from where the tree is
/// seen: against the sun none of eight misses a bar now, so these limits are
/// wider than they need be.
///
/// `most` is what four such trees' furthest readings average over by chance
/// one time in twenty, a reading of 1 lying at its bar, as eight of them stood
/// before the trunk lost its hidden rules.
fn far_sargent_cherries_go_no_further(sun: Sun, most: f64) {
    if pollster::block_on(Gpu::request(None)).is_err() {
        return;
    }
    let survey = over_seeds("far Sargent cherries", 4, 1.0, |seed| {
        let mut family = sargent();
        family.skeleton.seed = seed;
        let subject = Subject::of(family).unwrap();
        let begun = [0.95..=1.08, 0.8..=1.2];
        let wrong = past_its_bar("Sargent cherry", &subject, &[sun], &DISTANCES, begun, None);
        println!("seed {seed}: {wrong:.3?}");
        worst_of(wrong.into_iter().map(|one| one.2).chain([0.0]))
    });
    assert!(survey.mean < most, "{} on average", survey.mean);
    survey.holds(0, 3.0);
}

/// 6 of 8 missed a bar, at 1.25 of it on average, give or take 0.37; since
/// then 7 do, at 1.20 (27 Dec 2026).
#[test]
fn a_far_sargent_cherry_in_blossom_is_as_full_as_the_tree_it_is() {
    far_sargent_cherries_go_no_further(SUNS[0], 1.55);
}

/// 5 of 8, at 1.29, give or take 0.52; then 6, at 1.26; none since the twigs
/// have strips and the picture its place.
#[test]
fn a_far_sargent_cherry_is_as_full_against_the_sun() {
    far_sargent_cherries_go_no_further(SUNS[1], 1.71);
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
///
/// Five trees, each by its furthest reading of any stage, 1 at the bar. Few
/// keep every bar by themselves: of the seeds 1 to 16, 9 missed one before the
/// trunk lost its hidden rules and 10 since. They went to 1.13 of their bar on
/// average, give or take 0.42, and to 1.13 since (27 Dec 2026): five average
/// over 1.44 by chance one time in twenty.
#[test]
fn a_far_cherry_goes_through_its_season_as_the_tree_it_is() {
    if pollster::block_on(Gpu::request(None)).is_err() {
        return;
    }
    let survey = over_seeds("cherries in season", 5, 1.0, |seed| {
        let mut most = [0.0; 2];
        let mut read = Vec::new();
        for (stage, phase, part) in [
            ("in blossom", 0.275, Part::Petals),
            ("in bud", 0.24, Part::Petals),
            ("dropping petals", 0.305, Part::Petals),
            ("with its last petals", 0.315, Part::Petals),
        ] {
            for seen in in_season(seed, phase, part, &mut most).unwrap() {
                let furthest = seen.furthest(part);
                println!("{seed} {stage} {} m: {furthest:.2}", seen.distance);
                read.push(furthest);
            }
        }
        worst_of(read)
    });
    assert!(survey.mean < 1.44, "{} on average", survey.mean);
    survey.holds(0, 3.0);
}

/// The mean of three trees, the page's own seed first: they may stray as far
/// as the bar on average, up or down, and none alone more than twice as far.
#[test]
fn a_far_cherry_in_fruit_is_the_tree_it_is() {
    let mut trees = Vec::new();
    for seed in [sargent().skeleton.seed, 1, 2] {
        let Some(seen) = in_season(seed, 0.7, Part::Fruit, &mut [0.0; 2]) else {
            return;
        };
        trees.push(seen);
    }
    let mut wrong = Vec::new();
    for i in 0..trees[0].len() {
        // Each colour and the cover by itself.
        for (k, name) in ["red", "green", "blue", "cover"].iter().enumerate() {
            let far = |tree: &Vec<InSeason>| tree[i].past(Part::Fruit)[k];
            let mean = trees.iter().map(far).sum::<f64>() / trees.len() as f64;
            let InSeason {
                distance, coarser, ..
            } = trees[0][i];
            println!("in fruit {distance} m x{coarser}: {name} at {mean:.2} of its bar");
            let astray = |tree| !(0.0..=2.0).contains(&far(tree));
            if !(0.0..=1.0).contains(&mean) || trees.iter().any(astray) {
                wrong.push((distance, coarser, name, mean));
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
    /// Neither picture shows any of it.
    nothing: bool,
}

impl InSeason {
    /// How far each colour and the cover are off, 1 at the bar.
    ///
    /// A few closed buds hide no pixel at 100 m even of the tree drawn whole:
    /// where neither picture shows any there is nothing to be off. Where only
    /// one does, the cover is, and a colour that is no number is too.
    fn past(&self, part: Part) -> [f64; 4] {
        if self.nothing {
            return [0.0; 4];
        }
        let [red, green, blue] = self.discoloured(part);
        let cover = ((self.cover - 1.0) * self.share).abs() / 0.07;
        [red, green, blue, cover]
    }

    /// The furthest of them; infinite where one is no number.
    fn furthest(&self, part: Part) -> f64 {
        worst_of(self.past(part))
    }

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
        let (bare, whole) = subject.bounds(scene, distance);
        most[at] = whole.hides.max(most[at]);
        for coarser in [1.0, COARSER] {
            forest.coarser = coarser;
            let seen = drawn(&mut forest, subject.tall(), distance);
            let seen = Shown::of(&bare, &seen);
            let shown = seen.beside(&whole);
            stages.push(InSeason {
                distance,
                coarser,
                share: whole.hides / most[at],
                cover: shown.hides,
                hue: shown.colour,
                nothing: whole.hides == 0.0 && seen.hides == 0.0,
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
    let (bare, whole) = subject.bounds(scene, 30.0);
    let (mut wrong, mut before) = (Vec::new(), None);
    let steps = [1.0, COARSER].map(|c| (0..=16).map(move |step| (c, step)));
    for (coarser, step) in steps.into_iter().flatten() {
        let blend = step as f32 / 16.0;
        forest.coarser = coarser;
        if step == 0 {
            before = None;
        }
        settle(&mut forest, subject.tall(), 30.0);
        forest.trees[0].detail_blend = blend;
        let seen = drawn(&mut forest, subject.tall(), 30.0);
        assert!((forest.trees[0].detail_blend - blend).abs() < 1e-6);
        let shown = Shown::of(&bare, &seen).beside(&whole);
        let (cover, hue) = (shown.hides, shown.colour);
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
///
/// While its groups stood for its twigs too, which were in already, it covered
/// 1.08 on average, its bar: of 24 trees 13 passed it before the trunk lost
/// its hidden rules, by up to 1.107, and 11 since. Read as shares of the bar,
/// those trees average 0.98, give or take 0.14, so eight of them average over
/// 1.063 by chance one time in twenty. None is off by more than twice the bar.
#[test]
fn a_cherry_that_waits_for_its_near_place_keeps_its_flowers() {
    if pollster::block_on(Gpu::request(None)).is_err() {
        return;
    }
    let survey = over_seeds("waiting cherries", 8, 1.0, |seed| {
        let mut family = sargent();
        (family.age, family.skeleton.seed) = (12.0, seed);
        worst_of(waiting(&Subject::of(family).unwrap()).map(|cover| {
            let bar = if cover > 1.0 { 1.08 } else { 0.95 };
            (cover - 1.0) / (bar - 1.0)
        }))
    });
    assert!(survey.mean < 1.063, "{}", survey.mean);
    survey.holds(0, 2.0);
}

/// What it covers while it waits, at either detail factor.
fn waiting(subject: &Subject) -> [f64; 2] {
    let scene = under(SUNS[0]);
    let mut forest = ForestRenderer::new(subject.gpu.clone(), STILL_FORMAT);
    let at = TreePlacement::new(Vec3::ZERO, 0.4);
    let (tree, family) = (&subject.tree, &subject.family);
    let id = forest.add_tree_streaming(tree, family, at).unwrap();
    forest.submit_hero_mesh(id, Arc::new(tree.clone())).unwrap();
    forest.set_tier_policy(gliding());
    forest.set_scene(scene);
    settle(&mut forest, subject.tall(), 30.0);
    assert_eq!(forest.trees[id].last_tier, ForestTier::Hero);
    forest.policy.max_heroes = 0;
    let (bare, whole) = subject.bounds(scene, 30.0);
    [1.0, COARSER].map(|coarser| {
        forest.coarser = coarser;
        forest.trees[id].detail_blend = 0.94;
        let seen = drawn(&mut forest, subject.tall(), 30.0);
        assert_ne!(forest.trees[id].last_tier, ForestTier::Hero);
        assert!(forest.hero_pool.get(id).is_some() && forest.trees[id].detail_blend > 0.9);
        let cover = Shown::of(&bare, &seen).beside(&whole).hides;
        println!("waiting at 30 m x{coarser}: cover {cover:.3}");
        cover
    })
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
