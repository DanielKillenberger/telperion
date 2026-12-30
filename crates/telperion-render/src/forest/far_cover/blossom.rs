//! A cherry in blossom is as full, and of the same colour, far away as it is
//! with every petal drawn: through its season, and on the way to it.
use super::lent::{gpu, Lent};
use super::{a_far_tree_is_as_full, drawn, glide::gliding, settle, under, Shown, Subject};
use super::{TierPolicy, COARSER, DISTANCES, SUNS};
use crate::forest::{
    tree::{blossoms, Part},
    ForestTier, TreePlacement,
};
use crate::over_seeds::{over_seeds, worst_of};
use std::sync::Arc;
use telperion_core::{math::Vec3, mesh::TreeMesh, params, presets::Preset, Family};

/// The Sargent cherry of Studio, as its page saves it. Shade alone would let it
/// carry four times the wood and flowers at 12 years, so five of its rows are set
/// to the size and the bloom it had by its clear trunk (28 Dec 2026).
fn sargent() -> Family {
    let saved = include_str!("sargent-cherry.family.json");
    params::parse(&serde_json::from_str(saved).unwrap()).unwrap()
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
    if gpu().is_none() {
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
            for seen in in_season(cherry(seed, phase), part, &mut most).unwrap() {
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

/// The mean of several trees, here three with the page's own first: they may
/// stray as far as the bar on average, up or down, and none alone more than
/// twice as far.
#[test]
fn a_far_cherry_in_fruit_is_the_tree_it_is() {
    let seeds = [sargent().skeleton.seed, 1, 2];
    in_the_mean(Part::Fruit, seeds, |seed| cherry(seed, 0.7));
}

/// The same of a pine's cones, shut and open: they are drawn from as few
/// triangles as a flower and its fruit are, on groups of their own. Three trees
/// came out anywhere from half their bar to 1.01 of it where twelve were at 0.72.
#[test]
fn a_far_pine_in_cone_is_the_tree_it_is() {
    for phase in [0.6, 0.85] {
        in_the_mean(Part::Scales, 1..=12, |seed| pine(seed, phase));
    }
}

fn in_the_mean(part: Part, seeds: impl IntoIterator<Item = u32>, family: impl Fn(u32) -> Family) {
    let mut trees = Vec::new();
    for seed in seeds {
        let Some(seen) = in_season(family(seed), part, &mut [0.0; 2]) else {
            return;
        };
        trees.push(seen);
    }
    let mut wrong = Vec::new();
    for i in 0..trees[0].len() {
        // Each colour and the cover by itself.
        for (k, name) in ["red", "green", "blue", "cover"].iter().enumerate() {
            let far = |tree: &Vec<InSeason>| tree[i].past(part)[k];
            let mean = trees.iter().map(far).sum::<f64>() / trees.len() as f64;
            let InSeason {
                distance, coarser, ..
            } = trees[0][i];
            println!("{part:?} {distance} m x{coarser}: {name} at {mean:.2} of its bar");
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
        // Eleven scales stand for a cone's 64, and at 100 m it is a pixel or two
        // wide. Three trees covered 0.96 to 1.07 of the full ones with their
        // cones shut and 1.05 to 1.15 with them open (29 Dec 2026).
        let bar = if part == Part::Scales { 0.2 } else { 0.07 };
        let cover = ((self.cover - 1.0) * self.share).abs() / bar;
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
            // And a far cone shows more of its inside.
            Part::Scales => (0.85, 1.3),
        };
        [0, 1, 2].map(|c| match self.hue[c] {
            // Too few to see have no colour to speak of.
            _ if self.share < 0.01 => 0.0,
            _ if part != Part::Petals && c == 2 => 0.0,
            hue if hue < 1.0 => (1.0 - hue) / (1.0 - least),
            hue => (hue - 1.0) / (most - 1.0),
        })
    }
}

fn cherry(seed: u32, phase: f64) -> Family {
    let mut family = sargent();
    (family.age, family.skeleton.seed) = (12.0, seed);
    family.bloom.fruit_set = 0.6;
    family.bloom.display_phase = phase;
    family
}

/// A Scots pine whose twigs end in cones, `past` of a year after they flowered:
/// more to a twig than it bears, and paler, so that enough of them shows.
fn pine(seed: u32, past: f64) -> Family {
    let mut family = Preset::ScotsPine.parameters();
    (family.age, family.skeleton.seed) = (40.0, seed);
    let b = &mut family.bloom;
    (b.flowering, b.florets, b.rachis, b.pedicel) = (1.0, 3.0, 0.03, 0.03);
    (b.petals, b.stamens, b.petalody, b.fruit_set) = (1.0, 64.0, 1.0, 1.0);
    (b.axis_growth, b.persistence) = (1.0, 1.0);
    (b.lasts, b.stagger, b.fruit_ripening, b.fruit_hang) = (0.05, 0.0, 0.6, 0.4);
    (b.petal_length, b.petal_width, b.ovary_expansion) = (0.0018, 0.0018, 1.0);
    (b.stamen_length, b.stamen_width, b.open) = (0.018, 0.017, 88.0);
    (b.petal_widest, b.petal_cup, b.petal_notch) = (0.5, 0.45, 0.0);
    b.ovary_elongation = 0.044 / b.petal_length - 1.9;
    b.display_phase = (b.opens + 0.04 + 0.96 * past).rem_euclid(1.0);
    let m = &mut family.material;
    (m.fruit_red, m.fruit_green, m.fruit_blue) = (0.2, 0.12, 0.06);
    m.fruit_roughness = 0.9;
    family
}

/// What `family` bears, from 50 and from 100 m.
fn in_season(family: Family, part: Part, most: &mut [f64; 2]) -> Option<Vec<InSeason>> {
    let alone = TierPolicy {
        max_heroes: 0,
        ..TierPolicy::default()
    };
    let scene = under(SUNS[0]);
    let mut subject = Subject::of(family)?;
    let borne = blossoms(&subject.tree);
    assert!(borne.iter().any(|b| b.part == part), "{part:?}");
    without_wood_and_leaves(&mut subject.tree);
    let mut forest = subject.stood(0.0, alone, scene);
    without_stalks(&mut subject.tree);
    let mut stages = Vec::new();
    for (at, distance) in [50.0, 100.0].into_iter().enumerate() {
        let (bare, whole) = subject.bounds(scene, distance);
        most[at] = whole.hides.max(most[at]);
        for coarser in [1.0, COARSER] {
            forest.coarser = coarser;
            let seen = drawn(&mut forest, &subject, distance);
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
        settle(&mut forest, &subject, 30.0);
        forest.come_in(blend);
        let seen = drawn(&mut forest, &subject, 30.0);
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
/// after: its flowers are not drawn there yet, so its groups stay whole. It
/// hides what the same tree hides without a place, and since that one is
/// streamed too, about what the full tree does.
///
/// A tree without a place is drawn as coarsely as the forest's detail factor
/// says, or less so the fewer flowers it has, a near one grown this large on
/// screen as at a factor of 1, and `detail_blend` carries the one into the
/// other. This one is nearly all the way
/// in, so at either factor it is held to the tree without a place at 1. Until
/// 28 Dec 2026 that one was drawn at the forest's: at x2 three of 16 cherries
/// covered more than 1.02 of it, being finer.
///
/// While its groups stood for its twigs too, which were in already, it covered
/// 1.08 on average, its bar: of 24 trees 13 passed it before the trunk lost
/// its hidden rules, by up to 1.107, and 11 since. Read as shares of the bar,
/// those trees average 0.98, give or take 0.14, so eight of them average over
/// 1.063 by chance one time in twenty. None is off by more than twice the bar.
#[test]
fn a_cherry_that_waits_for_its_near_place_keeps_its_flowers() {
    if super::lent::gpu().is_none() {
        return;
    }
    let survey = over_seeds("waiting cherries", 8, 1.0, |seed| {
        let mut family = sargent();
        (family.age, family.skeleton.seed) = (12.0, seed);
        worst_of(waiting(&Subject::of(family).unwrap()).map(|full| {
            let bar = if full > 1.0 { 1.08 } else { 0.95 };
            (full - 1.0) / (bar - 1.0)
        }))
    });
    assert!(survey.mean < 1.063, "{}", survey.mean);
    survey.holds(0, 2.0);
}

/// What it covers of the full tree while it waits, at either detail factor.
fn waiting(subject: &Subject) -> [f64; 2] {
    let scene = under(SUNS[0]);
    let [mut waiting, mut placeless] = [true, false].map(|place| {
        let mut forest = Lent::new(&subject.gpu);
        let at = TreePlacement::new(Vec3::ZERO, 0.4);
        let (tree, family) = (&subject.tree, &subject.family);
        let id = forest.add_tree_streaming(tree, family, at).unwrap();
        forest.set_tier_policy(gliding());
        forest.set_scene(scene);
        if place {
            forest.submit_hero_mesh(id, Arc::new(tree.clone())).unwrap();
            settle(&mut forest, subject, 30.0);
            assert_eq!(forest.trees[id].last_tier, ForestTier::Hero);
        }
        forest.policy.max_heroes = 0;
        forest
    });
    let (bare, whole) = subject.bounds(scene, 30.0);
    [1.0, COARSER].map(|coarser| {
        (waiting.coarser, placeless.coarser) = (coarser, 1.0);
        waiting.trees[0].detail_blend = 0.94;
        let [seen, meant] = [&mut waiting, &mut placeless]
            .map(|forest| Shown::of(&bare, &drawn(forest, subject, 30.0)));
        assert_ne!(waiting.trees[0].last_tier, ForestTier::Hero);
        assert!(waiting.hero_pool.get(0).is_some() && waiting.trees[0].detail_blend > 0.9);
        let cover = seen.beside(&meant).hides;
        let full = seen.beside(&whole).hides;
        println!("waiting at 30 m x{coarser}: cover {cover:.3}, {full:.3} of the full tree");
        assert!((0.98..=1.02).contains(&cover), "x{coarser}: {cover}");
        full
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
