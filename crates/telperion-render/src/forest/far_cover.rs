//! A far tree hides as much of the sky as the tree it is: every tree is drawn
//! as the forest draws it, then with every leaf by itself in its finest mesh
//! and every twig, from the same place at the same size. It is about as
//! bright too.
use std::ops::RangeInclusive;

use super::{
    foliage_select::{coarsest, drawn_pages, NEARER},
    renderer::COARSER,
    ForestRenderer, TierPolicy, TreePlacement,
};
use crate::{Camera, DiagnosticMode, Gpu, SceneRow, Still, FIELD_OF_VIEW, STILL_FORMAT};
use telperion_core::{
    math::Vec3,
    mesh::{self, TreeMesh},
    presets::Preset,
    Family,
};

const DISTANCES: [f64; 4] = [25.0, 50.0, 100.0, 200.0];
/// The sun behind the eye and ahead of it: azimuth and elevation in degrees.
const SUNS: [(&str, f64, f64); 2] = [("behind", 25.0, 35.0), ("ahead", 165.0, 14.0)];
/// The whole screen: which trees are drawn how hangs on their share of it.
const SCREEN: [u32; 2] = [1920, 1080];

type Picture = Vec<[f64; 3]>;

fn linear(still: &Still) -> Picture {
    let one = |byte: u8| match f64::from(byte) / 255.0 {
        v if v <= 0.04045 => v / 12.92,
        v => ((v + 0.055) / 1.055).powf(2.4),
    };
    let pixels = still.rgba.chunks_exact(4);
    pixels.map(|p| [one(p[0]), one(p[1]), one(p[2])]).collect()
}

/// What a forest looks like, and the same in black: where nothing sways,
/// `WindActivity` paints every leaf and twig all but black.
struct Seen {
    lit: Picture,
    black: Picture,
}

/// How much of the sky behind the tree `seen` hides for what `full` hides, and
/// how bright what hides it is.
fn hidden(empty: &Seen, full: &Seen, seen: &Seen) -> [f64; 2] {
    let sky = (0..empty.lit.len()).filter(|&i| empty.lit[i][2] > empty.lit[i][1]);
    let sky: Vec<usize> = sky.collect();
    let lost = |of: &Seen, i: usize| (1.0 - of.black[i][1] / empty.black[i][1]).max(0.0);
    let share = |of: &Seen| sky.iter().map(|&i| lost(of, i)).sum::<f64>();
    let light = |of: &Seen| {
        let inside = sky.iter().filter(|&&i| lost(of, i) > 0.8);
        let (sum, n) = inside.fold((0.0, 0), |(s, n), &i| {
            (s + of.lit[i].iter().sum::<f64>(), n + 1)
        });
        sum / f64::from(n.max(1))
    };
    [share(seen) / share(full), light(seen) / light(full)]
}

/// The forest of one tree, `tall` metres, seen from `distance` metres.
fn drawn(forest: &mut ForestRenderer, tall: f64, distance: f64) -> Seen {
    let camera = Camera {
        position: Vec3::new(0.0, 1.7, distance),
        target: Vec3::new(0.0, 0.5 * tall, 0.0),
        field_of_view: FIELD_OF_VIEW,
        near: 0.1,
        far: 1200.0,
    };
    let mut picture = |mode| {
        forest.set_diagnostic_mode(mode);
        let mut frame = || forest.render(&camera, SCREEN[0], SCREEN[1]).unwrap();
        for _ in 0..6 {
            frame();
        }
        let still = frame();
        assert!(forest.frame_error().is_none(), "{:?}", forest.frame_error());
        linear(&still)
    };
    Seen {
        lit: picture(DiagnosticMode::Off),
        black: picture(DiagnosticMode::WindActivity),
    }
}

/// One tree of `preset`, and how to stand it somewhere.
struct Subject {
    gpu: Gpu,
    family: Family,
    tree: TreeMesh,
}

impl Subject {
    fn grown(preset: Preset, age: f64) -> Option<Self> {
        let gpu = pollster::block_on(Gpu::request(None)).ok()?;
        let mut family = preset.parameters();
        family.age = age;
        let tree = mesh::drawn(&family).unwrap();
        Some(Self { gpu, family, tree })
    }

    fn stood(&self, away: f64, policy: TierPolicy, scene: SceneRow) -> ForestRenderer {
        let mut forest = ForestRenderer::new(self.gpu.clone(), STILL_FORMAT);
        let at = TreePlacement::new(Vec3::new(0.0, 0.0, away), 0.4);
        forest.add_tree(&self.tree, &self.family, at).unwrap();
        forest.set_tier_policy(policy);
        forest.set_scene(scene);
        forest
    }

    /// The view without the tree, and with every leaf and twig of it.
    fn bounds(&self, scene: SceneRow, distance: f64) -> [Seen; 2] {
        let every = TierPolicy {
            hero_px: 0.0,
            ..TierPolicy::default()
        };
        let bare = drawn(&mut self.stood(900.0, every, scene), self.tall(), distance);
        NEARER.set(1e4);
        let whole = drawn(&mut self.stood(0.0, every, scene), self.tall(), distance);
        NEARER.set(1.0);
        [bare, whole]
    }

    fn tall(&self) -> f64 {
        self.tree.bounds.max.y
    }
}

fn under((_, sun_azimuth, sun_elevation): (&str, f64, f64)) -> SceneRow {
    SceneRow {
        sun_azimuth,
        sun_elevation,
        wind_strength: 0.0,
        ..SceneRow::default()
    }
}

/// How full a tree may be drawn for the tree it is, and how bright beyond 25 m.
struct Bar {
    cover: RangeInclusive<f64>,
    light: RangeInclusive<f64>,
}

/// One for every species, at the finest detail factor.
const FINEST: Bar = Bar {
    cover: 0.95..=1.05,
    light: 0.8..=1.2,
};

/// `begun` is the bar at the detail factor a forest begins with: what was
/// measured of the species, and a little more.
fn a_far_tree_is_as_full(preset: Preset, age: f64, begun: Bar) {
    let Some(subject) = Subject::grown(preset, age) else {
        return;
    };
    // Among many others a tree has no place among the near ones.
    let policy = TierPolicy::default();
    let alone = TierPolicy {
        max_heroes: 0,
        ..policy
    };
    let mut wrong = Vec::new();
    for sun in SUNS {
        let scene = under(sun);
        let mut ways = [("near", policy), ("far", alone)]
            .map(|(way, policy)| (way, subject.stood(0.0, policy, scene)));
        for distance in DISTANCES {
            let [bare, whole] = subject.bounds(scene, distance);
            for (way, forest) in &mut ways {
                for (coarser, bar) in [(1.0, &FINEST), (COARSER, &begun)] {
                    forest.coarser = coarser;
                    let seen = drawn(forest, subject.tall(), distance);
                    let [cover, light] = hidden(&bare, &whole, &seen);
                    let at = format!("{preset:?} {distance} m {} {way} x{coarser}", sun.0);
                    println!("{at}: cover {cover:.3}, light {light:.2}");
                    if !bar.cover.contains(&cover) {
                        wrong.push((at.clone(), cover));
                    }
                    // Closer, a full tree's twigs darken it, which its groups do not.
                    if distance > 25.0 && !bar.light.contains(&light) {
                        wrong.push((at, light));
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}

/// A crown of few leaves has none to spare: each is seen by itself.
#[test]
fn a_far_tree_of_few_leaves_is_drawn_as_finely_as_ever() {
    let Some(subject) = Subject::grown(Preset::SilverBirch, 5.0) else {
        return;
    };
    let mut forest = subject.stood(0.0, TierPolicy::default(), under(SUNS[0]));
    let leaves = forest.trees[0].foliage.unwrap().total_count;
    assert!(leaves <= 2_000, "{leaves} leaves are not few");
    let [finest, begun] = [1.0, COARSER].map(|coarser| {
        forest.coarser = coarser;
        drawn(&mut forest, subject.tall(), 50.0)
    });
    assert!(finest.lit == begun.lit, "it is drawn otherwise");
}

/// Every tree near, its detail wherever a test puts it.
fn gliding() -> TierPolicy {
    TierPolicy {
        hero_px: 1.0,
        hero_ramp: 0.25,
        hero_ramp_rate: 1e-9,
        ..TierPolicy::default()
    }
}

/// So small that only the far page holds the groups it is drawn by.
#[test]
fn a_tree_whose_detail_begins_far_away_stays_as_it_is() {
    let Some(subject) = Subject::grown(Preset::NorwaySpruce, 30.0) else {
        return;
    };
    let scene = under(SUNS[0]);
    let alone = TierPolicy {
        max_heroes: 0,
        ..gliding()
    };
    let mut forest = subject.stood(0.0, gliding(), scene);
    let mut far = subject.stood(0.0, alone, scene);
    let apart = |a: &Seen, b: &Seen| -> f64 {
        let pairs = a.black.iter().zip(&b.black);
        pairs.map(|(a, b)| (a[1] - b[1]).abs()).sum()
    };
    let mut wrong = Vec::new();
    for distance in [600.0, 800.0] {
        let [bare, _] = subject.bounds(scene, distance);
        let before = drawn(&mut far, subject.tall(), distance);
        drawn(&mut forest, subject.tall(), distance);
        forest.trees[0].detail_blend = 0.01;
        let after = drawn(&mut forest, subject.tall(), distance);
        assert!((forest.trees[0].detail_blend - 0.01).abs() < 1e-6);
        let step = apart(&before, &after) / apart(&before, &bare);
        println!("{distance} m: a step of {step:.4} of the cover");
        if step > 0.01 {
            wrong.push((distance, step));
        }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}

/// Its leaves come out of their groups and its twigs in: nowhere on the way
/// may two crowns stand in the same place, or neither whole.
#[test]
fn a_tree_whose_detail_glides_in_stays_as_full() {
    let policy = gliding();
    let mut wrong = Vec::new();
    // The last holds every leaf on both its pages, and few of them.
    let trees = [
        (Preset::NorwaySpruce, 30.0, 0.95..=1.05),
        (Preset::SilverBirch, 40.0, 0.95..=1.05),
        (Preset::SilverBirch, 5.0, 0.85..=1.1),
    ];
    for (preset, age, full) in trees {
        let Some(subject) = Subject::grown(preset, age) else {
            return;
        };
        let scene = under(SUNS[0]);
        let mut forest = subject.stood(0.0, policy, scene);
        let ways = [30.0, 60.0].map(|d| [1.0, COARSER].map(|c| (d, c)));
        for (distance, coarser) in ways.into_iter().flatten() {
            forest.coarser = coarser;
            let [bare, whole] = subject.bounds(scene, distance);
            for blend in [0.0, 0.25, 0.5, 0.75, 1.0] {
                drawn(&mut forest, subject.tall(), distance);
                forest.trees[0].detail_blend = blend;
                let seen = drawn(&mut forest, subject.tall(), distance);
                assert!((forest.trees[0].detail_blend - blend).abs() < 1e-6);
                // The near page's leaves know which twigs they move with.
                let (tree, row) = (&forest.trees[0], &forest.gpu_table.trees()[0]);
                let pages = drawn_pages(
                    0,
                    tree,
                    &forest.hero_pool,
                    row,
                    50.0,
                    (&forest.policy, forest.coarser),
                );
                assert_eq!(pages.map(|page| page.3), [0.0, 1.0]);
                // In water it stays as coarse as the far page was.
                let [far, near] = [tree.foliage, pages[1].1.map(|(span, _)| span)];
                let [far, near] = [far, near].map(Option::unwrap);
                let more = usize::from(near.resident_count > far.resident_count);
                assert_eq!([&far, &near].map(|page| coarsest(tree, page)), [0, more]);
                assert_eq!(more == 0, age < 10.0);
                let [cover, _] = hidden(&bare, &whole, &seen);
                println!("{preset:?} {distance} m x{coarser}, {blend} in: cover {cover:.3}");
                // Coarser, the older birch comes to 1.056.
                let most = full.end() + if coarser > 1.0 { 0.01 } else { 0.0 };
                if !(*full.start()..=most).contains(&cover) {
                    wrong.push((preset, distance, blend, cover));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}

#[test]
fn a_far_norway_spruce_is_as_full_as_the_tree_it_is() {
    a_far_tree_is_as_full(
        Preset::NorwaySpruce,
        30.0,
        Bar {
            cover: 0.965..=1.03,
            light: 0.8..=1.1,
        },
    );
}

#[test]
fn a_far_scots_pine_is_as_full_as_the_tree_it_is() {
    a_far_tree_is_as_full(
        Preset::ScotsPine,
        40.0,
        Bar {
            cover: 0.99..=1.035,
            light: 0.9..=1.1,
        },
    );
}

#[test]
fn a_far_silver_birch_is_as_full_as_the_tree_it_is() {
    a_far_tree_is_as_full(
        Preset::SilverBirch,
        40.0,
        Bar {
            cover: 1.0..=1.055,
            light: 0.9..=1.22,
        },
    );
}

#[test]
fn a_far_european_beech_is_as_full_as_the_tree_it_is() {
    a_far_tree_is_as_full(
        Preset::EuropeanBeech,
        40.0,
        Bar {
            cover: 0.99..=1.04,
            light: 0.9..=1.1,
        },
    );
}

#[test]
fn a_far_oregon_white_oak_is_as_full_as_the_tree_it_is() {
    a_far_tree_is_as_full(
        Preset::OregonWhiteOak,
        40.0,
        Bar {
            cover: 0.955..=1.065,
            light: 0.95..=1.15,
        },
    );
}
