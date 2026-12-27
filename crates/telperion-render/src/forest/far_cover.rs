//! A far tree hides as much of the sky as the tree it is: every tree is drawn
//! as the forest draws it, then with every leaf by itself in its finest mesh
//! and every twig, from the same place at the same size. It is about as
//! bright too.
use std::{cell::LazyCell, ops::RangeInclusive};

use super::curve_arena::twigs::OWN_ALONE;
use super::{
    foliage_select::{coarsest, drawn_pages, NEARER},
    renderer::COARSER,
    ForestRenderer, TierPolicy, TreePlacement,
};
use crate::select::NEARER as PETALS_NEARER;
use crate::{Camera, DiagnosticMode, Gpu, SceneRow, Still, FIELD_OF_VIEW, STILL_FORMAT};
use telperion_core::{
    math::Vec3,
    mesh::{self, TreeMesh},
    presets::Preset,
    Family,
};

mod blossom;
mod glide;
mod twigs;

const DISTANCES: [f64; 4] = [25.0, 50.0, 100.0, 200.0];
/// The sun behind the eye and ahead of it: azimuth and elevation in degrees.
const SUNS: [(&str, f64, f64); 2] = [("behind", 25.0, 35.0), ("ahead", 165.0, 14.0)];
/// The whole screen: which trees are drawn how hangs on their share of it.
const SCREEN: [u32; 2] = [1920, 1080];

/// The true picture's side in pixels, and how many of them a metre fills at
/// least: with fewer a twig is drawn wider than it is (`ribbon_width`).
const TRUE: [f64; 2] = [2400.0, 400.0];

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
    /// The black one of the very petals `lit` shows, if `black` shows finer.
    petals: Option<Picture>,
}

impl Seen {
    /// How much of the sky at pixel `i` what `lit` shows hides.
    fn lost(&self, empty: &Seen, i: usize) -> f64 {
        let black = self.petals.as_ref().unwrap_or(&self.black);
        (1.0 - black[i][1] / empty.black[i][1]).clamp(0.0, 1.0)
    }
}

/// The pixels of `empty` that show the sky.
fn sky(empty: &Seen) -> impl Iterator<Item = usize> + '_ {
    (0..empty.lit.len()).filter(|&i| empty.lit[i][2] > empty.lit[i][1])
}

/// How much of the sky `seen` hides, in pixels.
fn hides(empty: &Seen, seen: &Seen) -> f64 {
    let lost = |i: usize| (1.0 - seen.black[i][1] / empty.black[i][1]).max(0.0);
    sky(empty).map(lost).sum()
}

/// The same whatever the distance it is seen from.
fn spread(empty: &Seen, seen: &Seen, distance: f64) -> f64 {
    hides(empty, seen) * distance * distance
}

/// How much of the sky behind the tree `seen` hides for what `full` hides, and
/// how bright what hides it is.
fn hidden(empty: &Seen, full: &Seen, seen: &Seen) -> [f64; 2] {
    let light = |of: &Seen| {
        let inside = sky(empty).filter(|&i| of.lost(empty, i) > 0.8);
        let (sum, n) = inside.fold((0.0, 0), |(s, n), i| {
            (s + of.lit[i].iter().sum::<f64>(), n + 1)
        });
        sum / f64::from(n.max(1))
    };
    [
        hides(empty, seen) / hides(empty, full),
        light(seen) / light(full),
    ]
}

/// The mean colour of what hides the sky.
fn mean(empty: &Seen, of: &Seen) -> [f64; 3] {
    let (mut sum, mut hides) = ([0.0; 3], 0.0);
    for i in sky(empty) {
        let lost = of.lost(empty, i);
        hides += lost;
        for c in 0..3 {
            sum[c] += of.lit[i][c] - empty.lit[i][c] * (1.0 - lost);
        }
    }
    sum.map(|sum| sum / hides)
}

/// The same, for that of `full`.
fn colour(empty: &Seen, full: &Seen, seen: &Seen) -> [f64; 3] {
    let (seen, full) = (mean(empty, seen), mean(empty, full));
    [0, 1, 2].map(|c| seen[c] / full[c])
}

/// The brightest channel of a colour.
fn most_of(colour: [f64; 3]) -> f64 {
    colour.into_iter().fold(0.0, f64::max)
}

/// Whether a tree has more than either of two trees it is held `to`, or less.
fn astray(bar: &RangeInclusive<f64>, to: [f64; 2]) -> bool {
    to.iter().all(|v| v < bar.start()) || to.iter().all(|v| v > bar.end())
}

/// The forest of one tree, `tall` metres, seen from `distance` metres.
fn drawn(forest: &mut ForestRenderer, tall: f64, distance: f64) -> Seen {
    drawn_on(forest, tall, distance, (SCREEN, 1.0))
}

/// On part of a screen so many times as large.
fn drawn_on(
    forest: &mut ForestRenderer,
    tall: f64,
    distance: f64,
    (screen, larger): ([u32; 2], f64),
) -> Seen {
    let part = f64::from(screen[1]) / (larger * f64::from(SCREEN[1]));
    let camera = Camera {
        // Below a shrub's middle, which else hides ground and no sky.
        position: Vec3::new(0.0, f64::min(1.7, 0.4 * tall), distance),
        target: Vec3::new(0.0, 0.5 * tall, 0.0),
        field_of_view: 2.0
            * (part * (0.5 * FIELD_OF_VIEW).to_radians().tan())
                .atan()
                .to_degrees(),
        near: 0.1,
        far: 1200.0,
    };
    let mut picture = |mode, nearer| {
        forest.set_diagnostic_mode(mode);
        PETALS_NEARER.set(nearer);
        let mut frame = || forest.render(&camera, screen[0], screen[1]).unwrap();
        for _ in 0..6 {
            frame();
        }
        let still = frame();
        assert!(forest.frame_error().is_none(), "{:?}", forest.frame_error());
        linear(&still)
    };
    let (black, finest) = (DiagnosticMode::WindActivity, NEARER.get());
    // In their finest mesh, petals smaller than a pixel have no true colour.
    let seen = Seen {
        lit: picture(DiagnosticMode::Off, 1.0),
        petals: (finest > 1.0).then(|| picture(black, 1.0)),
        black: picture(black, finest),
    };
    PETALS_NEARER.set(1.0);
    seen
}

/// How many pixels long a metre is so far off.
fn metre(distance: f64) -> f64 {
    f64::from(SCREEN[1]) / (2.0 * distance * (0.5 * FIELD_OF_VIEW).to_radians().tan())
}

/// One tree of `preset`, and how to stand it somewhere.
struct Subject {
    gpu: Gpu,
    family: Family,
    tree: TreeMesh,
}

/// A part of the view of a tree, and the same drawn `larger`.
struct CloseUp {
    window: ([u32; 2], f64),
    larger: f64,
    seen: [Seen; 2],
}

impl CloseUp {
    /// How many pixels of the window the true tree hides, and in what colour.
    fn look(&self) -> (f64, [f64; 3]) {
        let [bare, whole] = &self.seen;
        let cover = hides(bare, whole) / self.larger.powi(2);
        (cover, mean(bare, whole))
    }
}

impl Subject {
    fn grown(preset: Preset, age: f64) -> Option<Self> {
        let mut family = preset.parameters();
        family.age = age;
        Self::of(family)
    }

    fn of(family: Family) -> Option<Self> {
        let gpu = pollster::block_on(Gpu::request(None)).ok()?;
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
        self.bounds_on(scene, distance, (SCREEN, 1.0))
    }

    fn bounds_on(&self, scene: SceneRow, distance: f64, screen: ([u32; 2], f64)) -> [Seen; 2] {
        let every = TierPolicy {
            hero_px: 0.0,
            ..TierPolicy::default()
        };
        let seen = |away: f64| {
            let mut forest = self.stood(away, every, scene);
            drawn_on(&mut forest, self.tall(), distance, screen)
        };
        let bare = seen(900.0);
        NEARER.set(1e4);
        OWN_ALONE.set(true);
        let whole = seen(0.0);
        OWN_ALONE.set(false);
        NEARER.set(1.0);
        [bare, whole]
    }

    /// How much sky it hides, as `spread` has it, on a picture so large that
    /// every petal and twig fills pixels of its own.
    fn truth(&self, scene: SceneRow) -> f64 {
        let [bare, whole] = self.bounds_on(scene, DISTANCES[0], ([3840, 3240], 4.0));
        spread(&bare, &whole, DISTANCES[0]) / 16.0
    }

    /// A window round its middle as seen from there, and on so much larger a
    /// picture of it that a twig is drawn no wider than it is
    /// (`ribbon_width`): without the tree and with it, as it truly looks.
    fn close_up(&self, scene: SceneRow, distance: f64) -> CloseUp {
        let size = self.tree.bounds.max - self.tree.bounds.min;
        let across = size.x.hypot(size.z).max(size.y);
        let window = (metre(distance) * (1.2 * across).min(TRUE[0] / TRUE[1])).round();
        let larger = TRUE[0] / window;
        let screen = ([TRUE[0] as u32; 2], larger);
        CloseUp {
            window: ([window as u32; 2], 1.0),
            larger,
            seen: self.bounds_on(scene, distance, screen),
        }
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
type Bar = [RangeInclusive<f64>; 2];

fn a_far_preset_is_as_full(preset: Preset, age: f64, begun: Bar) {
    a_far_tree_is_as_full(
        &format!("{preset:?}"),
        Subject::grown(preset, age),
        &DISTANCES,
        begun,
    );
}

/// `begun` is the bar at the detail factor a forest begins with: what was
/// measured of the species, and a little more.
fn a_far_tree_is_as_full(name: &str, subject: Option<Subject>, distances: &[f64], begun: Bar) {
    let Some(subject) = subject else {
        return;
    };
    let blossoms = subject.tree.organ.is_some();
    // Among many others a tree has no place among the near ones.
    let policy = TierPolicy::default();
    let alone = TierPolicy {
        max_heroes: 0,
        ..policy
    };
    let mut wrong = Vec::new();
    // A full tree too stops drawing its twigs once they are thin, which the
    // groups go on standing for: they cover up to 7 % more of a tree in blossom
    // than it does. It is less than of the tree on a picture four times larger.
    let most = if blossoms { 1.08 } else { 1.05 };
    let finest = [0.95..=most, 0.8..=1.2];
    let truth = blossoms.then(|| subject.truth(under(SUNS[0])));
    for sun in SUNS {
        let scene = under(sun);
        let mut ways = [("near", policy), ("far", alone)]
            .map(|(way, policy)| (way, subject.stood(0.0, policy, scene)));
        for &distance in distances {
            let [bare, whole] = subject.bounds(scene, distance);
            // Near by a full tree's twigs are drawn wider than they are, and
            // from 50 m on it drops them, which leaves it up to a half brighter
            // than it truly is. So a tree unlike it may be like its close-up, or
            // lie between the two.
            let true_one = LazyCell::new(|| {
                let close = subject.close_up(scene, distance);
                let [bare, _] = subject.bounds_on(scene, distance, close.window);
                (close.window, bare, close.look())
            });
            let truly = |forest: &mut ForestRenderer| {
                let (window, bare, (cover, colour)) = &*true_one;
                let seen = drawn_on(forest, subject.tall(), distance, *window);
                let look = mean(bare, &seen);
                let hue = [0, 1, 2].map(|c| look[c] / colour[c]);
                let light = most_of(look) / most_of(*colour);
                (hides(bare, &seen) / cover, light, hue)
            };
            for (way, forest) in &mut ways {
                for (coarser, [full, bright]) in [(1.0, &finest), (COARSER, &begun)] {
                    forest.coarser = coarser;
                    let seen = drawn(forest, subject.tall(), distance);
                    let [cover, light] = hidden(&bare, &whole, &seen);
                    let at = format!("{name} {distance} m {} {way} x{coarser}", sun.0);
                    let hue = colour(&bare, &whole, &seen);
                    println!("{at}: cover {cover:.3}, light {light:.2}, colour {hue:.2?}");
                    let own = 0.9..=1.2;
                    let far = distance > 25.0;
                    let alike = full.contains(&cover)
                        && (!far || bright.contains(&light))
                        && (!far || !blossoms || hue.iter().all(|c| own.contains(c)));
                    if !alike {
                        let (true_cover, true_light, true_hue) = truly(forest);
                        println!(
                            "{at}: truly {true_cover:.3}, light {true_light:.2}, colour {true_hue:.2?}"
                        );
                        let mut held = |bar: &RangeInclusive<f64>, to: [f64; 2]| {
                            if astray(bar, to) {
                                wrong.push((at.clone(), to));
                            }
                        };
                        held(full, [cover, true_cover]);
                        // Closer, a full tree's twigs darken it, which its groups do not.
                        if far {
                            held(bright, [light, true_light]);
                        }
                        if far && blossoms {
                            (0..3).for_each(|c| held(&own, [hue[c], true_hue[c]]));
                        }
                    }
                    // At 25 m the full tree itself covers 1.08 to 1.15 of that one:
                    // its twigs are drawn a pixel wide, and wider than they are.
                    if let Some(truth) = truth.filter(|_| distance > 25.0) {
                        let cover = spread(&bare, &seen, distance) / truth;
                        println!("{at}: {cover:.3} of the larger picture");
                        if !(0.93..=1.02).contains(&cover) {
                            wrong.push((at.clone(), [cover; 2]));
                        }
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

#[test]
fn a_far_norway_spruce_is_as_full_as_the_tree_it_is() {
    a_far_preset_is_as_full(Preset::NorwaySpruce, 30.0, [0.965..=1.03, 0.8..=1.1]);
}

#[test]
fn a_far_scots_pine_is_as_full_as_the_tree_it_is() {
    a_far_preset_is_as_full(Preset::ScotsPine, 40.0, [0.99..=1.035, 0.9..=1.1]);
}

#[test]
fn a_far_silver_birch_is_as_full_as_the_tree_it_is() {
    a_far_preset_is_as_full(Preset::SilverBirch, 40.0, [0.985..=1.055, 0.9..=1.22]);
}

#[test]
fn a_far_european_beech_is_as_full_as_the_tree_it_is() {
    a_far_preset_is_as_full(Preset::EuropeanBeech, 40.0, [0.99..=1.04, 0.9..=1.1]);
}

#[test]
fn a_far_oregon_white_oak_is_as_full_as_the_tree_it_is() {
    a_far_preset_is_as_full(Preset::OregonWhiteOak, 40.0, [0.955..=1.065, 0.95..=1.15]);
}
