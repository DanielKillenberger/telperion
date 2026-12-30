//! What the steps keep of a tree, measured from eight sides they were not
//! solved on: its height, its outline and the area it covers.
use super::*;
use crate::{
    foliage::{key, keyed, Element},
    over_seeds::{over_seeds, worst_of},
    pipeline::{self, foliage::margin::Cut, Request},
    presets::{Family, Preset},
    surface::CurvePoint,
};
use rayon::prelude::*;
use std::collections::HashSet;

/// Each row's first and last sample, seen from one side.
type Rows = [Option<(usize, usize)>];

struct Grown {
    curve: Curve,
    leaves: Option<(Element, crate::foliage::Instances)>,
    organ: Option<mesh::Foliage>,
    steps: Vec<Step>,
    ms: f64,
}

fn grown(family: &Family) -> Grown {
    let request = Request {
        steps: Some(StepsRequest::default()),
        ..Request::default()
    };
    let o = pipeline::build(family, request).unwrap().outputs;
    Grown {
        curve: o.curve.unwrap(),
        leaves: o.element.zip(o.leaves.map(|l| l.instances)),
        organ: o.organ,
        steps: o.steps,
        ms: o.stages.steps_ms,
    }
}

/// How far a step strays from the tree: its height and mean outline in
/// metres, and the share of the area it covers, on the worst side and on
/// average.
#[derive(Debug, Default)]
struct Strays {
    top: f64,
    outline: f64,
    /// The tree's own outline, from a hair to the side.
    chance: f64,
    least: f64,
    mean: f64,
    height: f64,
    /// How much of what is seen is wood, over that of the tree.
    wood: f64,
}

fn points(p: &[f32]) -> Vec<Vec3> {
    let point = |p: &[f32; 3]| Vec3::new(p[0].into(), p[1].into(), p[2].into());
    p.as_chunks::<3>().0.iter().map(point).collect()
}

/// A stick that stands for dead twigs has no young bark, as the tubes of dead
/// wood have none: of a tree all dead, no wood of any step does.
#[test]
fn dead_twigs_are_no_shoots_in_any_step() {
    let mut family = Preset::SilverBirch.parameters();
    family.age = 6.0;
    let mut curve = mesh::drawn(&family).unwrap().curve;
    let ages = BarkAges {
        shoot_radius: 0.1,
        ..BarkAges::default()
    };
    let mut young = |dead: bool| {
        curve.runs.iter_mut().for_each(|r| r.dead = dead);
        let tree = Tree::new(&curve, [None, None], ages).unwrap();
        let (step, _) = tree.step(0.5, &mut [1.0; 2], &mut 1.0);
        let shoot = |a: &&[u8; 2]| a[1] > 0;
        step.wood
            .bark_ages
            .as_chunks::<2>()
            .0
            .iter()
            .filter(shoot)
            .count()
    };
    assert!(young(false) > 0);
    assert_eq!(young(true), 0);
}

/// The tree as it is drawn: each leaf inside its outline alone.
fn drawn<'a>(curve: &'a Curve, mut crowns: [Option<Crown<'a>>; 2]) -> Tree<'a> {
    if let Some(leaves) = &mut crowns[0] {
        leaves.cut = Cut::of(leaves.element);
    }
    Tree::new(curve, crowns, BarkAges::default()).unwrap()
}

/// Covers what the leaves of a step do as they are drawn, cut or whole, then
/// its flowers.
fn foliage(tree: &Tree, step: &Step, cover: &mut Cover) {
    let f = &step.foliage;
    let (points, on) = (points(&f.positions), f.coords.as_chunks().0);
    let flower = |t: &[u32; 3]| t[0] as usize >= f.flowers;
    let first = f.indices.as_chunks::<3>().0.partition_point(|t| !flower(t));
    let (leaves, flowers) = f.indices.split_at(3 * first);
    let crown = tree.crowns[0].as_ref().filter(|c| cuts_steps(c.element));
    let cut = crown.and_then(|c| c.cut.as_ref());
    cover.triangles(&points, leaves, cut.map(|cut| (cut, on)));
    cover.triangles(&points, flowers, None);
}

/// Seen from eight sides, each off the ones the steps are solved on.
/// The highest point of the tree, on its wood or a leaf. A lone shoot is a tenth
/// of a sample thick, so no sample tells it.
fn top(g: &Grown) -> f64 {
    let flowers = g.organ.as_ref().map(|o| (&o.element, &o.instances));
    let leaves = g.leaves.as_ref().map(|(e, i)| (e, i));
    let placed = [leaves, flowers].into_iter().flatten().flat_map(|(e, i)| {
        (0..i.len()).flat_map(move |k| {
            let m = i.matrix(k);
            let drawn = e.indices.iter().map(|&v| e.positions[v as usize]);
            drawn.map(move |p| crate::foliage::transform_point(&m, p).y)
        })
    });
    placed.fold(highest(&g.curve), f64::max)
}

/// The highest point a step draws.
fn drawn_top(step: &Step) -> f64 {
    let (foliage, wood) = (&step.foliage, &step.wood);
    let of = [
        (&foliage.positions, &foliage.indices),
        (&wood.positions, &wood.indices),
    ];
    let of = of.into_iter();
    let ys = of.flat_map(|(p, drawn)| drawn.iter().map(|&i| f64::from(p[3 * i as usize + 1])));
    ys.fold(0.0, f64::max)
}

/// How far one side's outline lies from another's of the same tree, on average
/// over its rows, in samples.
fn apart(a: &Rows, b: &Rows) -> f64 {
    let both = a.iter().zip(b).filter_map(|(a, b)| a.zip(*b));
    let (sum, n) = both.fold((0, 0), |(sum, n), (a, b)| {
        (sum + a.0.abs_diff(b.0) + a.1.abs_diff(b.1), n + 2)
    });
    sum as f64 / f64::from(n)
}

/// How far the outline of the tree itself, in metres, lies from its own from a
/// hair to the side: where a row of samples first meets a lone hanging shoot is
/// chance, and no drawing of the tree can be held closer than it holds itself.
fn chance(tree: &Tree, curve: &Curve) -> f64 {
    let outlines = |turn: f64| {
        let mut full = tree.empty.turned(turn);
        wood::cover_whole(curve, &mut full);
        let crowns = tree.crowns.iter().flatten();
        crowns.for_each(|c| c.cover(std::slice::from_mut(&mut full)));
        full.outlines()
    };
    let turned = |turn: f64| {
        let (beside, own) = (outlines(turn + 0.01), outlines(turn));
        let sides = beside.iter().zip(&own);
        worst_of(sides.map(|(a, b)| apart(&a.1, &b.1)))
    };
    worst_of([0.0, 0.5].map(turned)) * tree.empty.spacing()
}

fn strays(g: &Grown) -> Vec<Strays> {
    let flowers = g.organ.as_ref().map(|o| (&o.element, &o.instances));
    let leaves = g.leaves.as_ref().map(|(e, i)| (e, i));
    let tree = drawn(&g.curve, crowns(leaves, flowers));
    let sides = [0.0, 0.5].map(|turn| {
        let mut full = tree.empty.turned(turn);
        let empty = full.clone();
        wood::cover_whole(&g.curve, &mut full);
        tree.crowns
            .iter()
            .flatten()
            .for_each(|c| c.cover(std::slice::from_mut(&mut full)));
        (empty, full.outlines(), full.bare() / full.area())
    });
    let spacing = tree.empty.spacing();
    let chance = chance(&tree, &g.curve);
    let tall = top(g);
    let stray = |step: &Step| {
        let mut out = Strays {
            top: (drawn_top(step) - tall).abs(),
            least: f64::MAX,
            chance,
            ..Strays::default()
        };
        for (empty, full, bare) in &sides {
            let mut cover = empty.clone();
            cover.wood(&points(&step.wood.positions), &step.wood.indices);
            foliage(&tree, step, &mut cover);
            out.wood += cover.bare() / cover.area() / bare / 2.0;
            for ((area, rows), (all, own)) in cover.outlines().iter().zip(full) {
                let last = own.iter().rposition(Option::is_some).unwrap();
                let height = last - own.iter().position(Option::is_some).unwrap();
                out.height = height as f64 * spacing;
                out.outline = out.outline.max(apart(rows, own) * spacing);
                out.least = out.least.min(area / all);
                out.mean += area / all / 8.0;
            }
        }
        out
    };
    g.steps.iter().map(stray).collect()
}

/// The share of what the tree covers from straight above that each step does.
fn from_above(g: &Grown) -> Vec<f64> {
    let crowns = crowns(
        g.leaves.as_ref().map(|(e, i)| (e, i)),
        g.organ.as_ref().map(|o| (&o.element, &o.instances)),
    );
    let tree = drawn(&g.curve, crowns);
    let empty = tree.empty.above(cover::CLOSE);
    let mut own = empty.clone();
    wood::cover_whole(&g.curve, &mut own);
    let crowns = tree.crowns.iter().flatten();
    crowns.for_each(|c| c.cover(std::slice::from_mut(&mut own)));
    let share = |step: &Step| {
        let mut cover = empty.clone();
        cover.triangles(&points(&step.wood.positions), &step.wood.indices, None);
        foliage(&tree, step, &mut cover);
        cover.area() / own.area()
    };
    g.steps.iter().map(share).collect()
}

fn highest(c: &Curve) -> f64 {
    c.points.iter().map(|p| p.centre.y).fold(0.0, f64::max)
}

fn aged(preset: Preset, age: Option<f64>, seed: u32) -> Family {
    let mut f = preset.parameters();
    f.age = age.unwrap_or(f.age);
    f.skeleton.seed += seed;
    f
}

/// The host's bar of 23 Dec 2026 for a step seen from as near as it is drawn,
/// its groups six pixels across: height, here held to one pixel, and outline
/// within two, or a small share of the tree, and the covered area kept. Returns
/// how far the worst reading of any step goes, 1 at its bar.
fn furthest(name: &str, g: &Grown) -> f64 {
    let start = pipeline::clock();
    let table = strays(g);
    let measured = pipeline::clock() - start;
    println!("{name}: made in {:.0} ms, measured in {measured:.0}", g.ms);
    let mut worst = 0.0f64;
    for (s, t) in g.steps.iter().zip(table) {
        let pixel = s.error / 6.0;
        let triangles = |i: &[u32]| i.len() / 3;
        println!(
            "  {:4.2} m, {:6} + {:6} triangles, top {:.1} %, outline {:.1} %, cover {:.3}, least {:.3}, wood {:.3}",
            s.error,
            triangles(&s.foliage.indices),
            triangles(&s.wood.indices),
            100.0 * t.top / t.height,
            100.0 * t.outline / t.height,
            t.mean,
            t.least,
            t.wood,
        );
        // A crown of lone hanging shoots strays from itself by more than the
        // bar when it is turned a hair, a young birch by up to 2.8 of it, and
        // reading the edge past the outermost 2 % of a row's samples instead
        // left 2.2 of that (28 Dec 2026). A firm crown keeps the bar.
        // Bare twigs are thinner than a sample, so where a row of samples
        // first meets one is chance: their outline is printed, not held.
        let bare = s.foliage.indices.is_empty();
        let bar = if bare {
            pixel
        } else {
            pixel.max(0.015 * t.height)
        };
        let outline = if bare { 0.0 } else { t.outline };
        // Of a tree 15 pixels tall some eighty triangles are not as even: a
        // spruce of 9 years covers 0.86 of itself from its worst side, a pine
        // of 40 shows 1.12 of its wood, and the 90 triangles of a bare birch of
        // 8 cover 1.06 of it.
        let (least, wood) = if s.far { (0.85, 0.15) } else { (0.9, 0.1) };
        let mean = if s.far && bare { 0.07 } else { 0.05 };
        // Bark is far darker than needles: more of it darkens the whole crown.
        worst = worst_of([
            worst,
            t.top / bar,
            outline / (2.0 * pixel).max(0.025 * t.height).max(1.5 * t.chance),
            (t.mean - 1.0).abs() / mean,
            (1.0 - t.least) / (1.0 - least),
            (t.wood - 1.0).abs() / wood,
        ]);
    }
    worst
}

/// `furthest` of the tree and of its twigs alone, without leaves and flowers.
fn furthest_bare_too(name: &str, family: &Family) -> f64 {
    let mut g = grown(family);
    assert!(!g.steps.is_empty());
    let clothed = furthest(name, &g);
    (g.leaves, g.organ) = (None, None);
    g.steps = build(
        &g.curve,
        None,
        None,
        BarkAges::default(),
        StepsRequest::default(),
    )
    .unwrap();
    clothed.max(furthest(&format!("{name}, bare"), &g))
}

/// The tree of `seed`, and `measure` of the first `count` of them, side by side.
fn each_seed(
    (preset, age): (Preset, Option<f64>),
    count: u32,
    measure: impl Fn(Family) -> f64 + Sync,
) -> impl Fn(u32) -> f64 {
    let of = |seed| {
        let mut f = aged(preset, age, 0);
        f.skeleton.seed = seed;
        measure(f)
    };
    let all: Vec<f64> = (1..=count).into_par_iter().map(of).collect();
    move |seed| all[seed as usize - 1]
}

/// 16 of 48 young birches keep every bar, the furthest from them at 1.31 of one,
/// by the outline alone: their shoots hang in curtains, 10 to 13 cm past it on a
/// tree of 4 m. Nine must, one in 100 by chance, and none may go past 2.6. Before
/// 28 Dec 2026 this asked one birch.
#[test]
fn every_step_of_a_young_birch_keeps_its_shape() {
    let birch = |f| furthest_bare_too("young birch", &f);
    let birch = each_seed((Preset::SilverBirch, Some(8.0)), 48, birch);
    over_seeds("a young birch's steps", 48, 1.0, birch).holds(9, 2.6);
}

/// Of twelve of a kind at least ten keep every bar. Seven must, a false red in
/// thousands.
fn twelve_keep_their_shape(name: &str, preset: Preset, age: Option<f64>) {
    let worst = each_seed((preset, age), 12, |f| furthest_bare_too(name, &f));
    over_seeds(name, 12, 1.0, worst).holds(7, 2.7);
}

#[test]
fn every_step_of_a_young_tree_keeps_its_height_outline_and_cover() {
    use Preset::*;
    twelve_keep_their_shape("sapling", NorwaySpruce, Some(9.0));
    twelve_keep_their_shape("young cherry", YoshinoCherry, Some(8.0));
    twelve_keep_their_shape("young oak", OregonWhiteOak, Some(12.0));
}

#[test]
fn every_step_of_a_spruce_keeps_its_height_outline_and_cover() {
    twelve_keep_their_shape("spruce", Preset::NorwaySpruce, None);
}

#[test]
fn every_step_of_a_pine_keeps_its_height_outline_and_cover() {
    twelve_keep_their_shape("pine", Preset::ScotsPine, None);
}

#[test]
fn every_step_of_a_birch_keeps_its_height_outline_and_cover() {
    twelve_keep_their_shape("birch", Preset::SilverBirch, None);
}

#[test]
fn every_step_of_a_willow_keeps_its_height_outline_and_cover() {
    twelve_keep_their_shape("willow", Preset::WeepingWillow, Some(40.0));
}

#[test]
fn every_step_of_an_oak_and_a_cherry_keeps_its_height_outline_and_cover() {
    use Preset::*;
    twelve_keep_their_shape("oak", OregonWhiteOak, None);
    // All eight of the grown cherries keep every bar, the furthest at 0.94 of it.
    let cherry = |f| furthest_bare_too("cherry", &f);
    let cherry = each_seed((YoshinoCherry, None), 8, cherry);
    over_seeds("a cherry's steps", 8, 1.0, cherry).holds(5, 2.0);
}

/// A leaf hides what is inside its outline alone, and many small ones close
/// more of each other's gaps than a few large ones do.
#[test]
fn the_steps_of_cut_leaves_cover_what_those_leaves_do() {
    use Preset::*;
    // The last oak's leaves spill 4 % past their outline: its steps are solved
    // by the outline and drawn whole, and cover 1 to 1.5 % too much for it.
    for (preset, lobes) in [
        (JapaneseMaple, None),
        (OregonWhiteOak, None),
        (WeepingWillow, None),
        (OregonWhiteOak, Some(0.35)),
    ] {
        // Few triangles are chance: the bar is for the mean of a fixed set.
        let trees = [0, 1, 2].map(|seed| {
            let mut family = aged(preset, Some(40.0), seed);
            family.element.lobe_depth = lobes.unwrap_or(family.element.lobe_depth);
            grown(&family)
        });
        let mut covers = Vec::new();
        for g in &trees {
            assert!(Cut::of(&g.leaves.as_ref().unwrap().0).is_some());
            for ((step, sides), above) in g.steps.iter().zip(strays(g)).zip(from_above(g)) {
                covers.push((step.error, [sides.mean, above]));
            }
        }
        covers.sort_by(|a, b| b.0.total_cmp(&a.0));
        for step in covers.chunk_by(|a, b| a.0 == b.0) {
            let mean = |k: usize| step.iter().map(|s| s.1[k]).sum::<f64>() / step.len() as f64;
            let [sides, above] = [0, 1].map(mean);
            let name = format!("{preset:?} {lobes:?}, {:.2} m", step[0].0);
            println!("{name}: {sides:.3} from the sides, {above:.3} from above");
            assert!((sides - 1.0).abs() < 0.03, "{name}: {sides} from the sides");
            // Only the far steps are fitted to what the sky sees of them: a
            // willow's others show it an eighth less, cut or whole.
            assert!((above - 1.0).abs() < 0.13, "{name}: {above} from above");
        }
    }
}

/// A leaf cut by degrees keeps its outline in the steps from where its mesh
/// spills past it by more than a pixel's one reading of it takes away.
#[test]
fn only_a_leaf_that_spills_past_its_outline_is_cut_in_the_steps() {
    let cuts = |preset: Preset, depth: Option<f64>| {
        let mut element = preset.parameters().element;
        element.lobe_depth = depth.unwrap_or(element.lobe_depth);
        cuts_steps(&crate::pipeline::executor::element(element).unwrap())
    };
    use Preset::*;
    for whole in [SilverBirch, EuropeanBeech, WeepingWillow, NorwaySpruce] {
        assert!(!cuts(whole, None), "{whole:?}");
    }
    for cut in [JapaneseMaple, OregonWhiteOak] {
        assert!(cuts(cut, None), "{cut:?}");
    }
    let turns = [0.0, 0.25, 0.35, 0.5, 0.8].map(|depth| cuts(OregonWhiteOak, Some(depth)));
    assert!(turns.is_sorted() && !turns[2] && turns[4], "{turns:?}");
}

/// The highest twig of a crown whose side twigs are the longer ones.
#[test]
fn a_longer_side_twig_does_not_take_the_leaders_place() {
    let mut curve = grown(&aged(Preset::OregonWhiteOak, Some(12.0), 0)).curve;
    let (mut run, point) = (curve.runs[0], curve.points[0]);
    (curve.runs, curve.points) = (Vec::new(), Vec::new());
    // A bare pole, a shoot of 0.1 m on its top and one of 0.16 m to its side.
    let top = Vec3::new(0.0, 4.0, 0.0);
    for (foot, to, radius) in [
        (Vec3::default(), top, 0.05),
        (top, top + Vec3::new(0.0, 0.1, 0.0), 0.002),
        (top, top + Vec3::new(0.16, 0.01, 0.0), 0.002),
    ] {
        (run.first, run.count) = (curve.points.len() as u32, 2);
        curve.runs.push(run);
        for centre in [foot, to] {
            curve.points.push(CurvePoint {
                centre,
                radius,
                ..point
            });
        }
    }
    let steps = build(
        &curve,
        None,
        None,
        BarkAges::default(),
        StepsRequest::default(),
    )
    .unwrap();
    for step in &steps {
        let rows = step.wood.positions.iter().skip(1).step_by(3);
        let top = rows.fold(0.0f64, |top, &y| top.max(y.into()));
        assert!(
            (top - highest(&curve)).abs() <= step.error / 12.0,
            "{} m: {top} of {}",
            step.error,
            highest(&curve)
        );
    }
}

#[test]
fn the_twigs_beside_the_limbs_leave_no_wood_out() {
    for preset in [Preset::NorwaySpruce, Preset::OregonWhiteOak] {
        let family = aged(preset, Some(10.0), 0);
        let request = Request {
            wood: true,
            steps: Some(StepsRequest::default()),
            ..Request::default()
        };
        let o = pipeline::build(&family, request).unwrap().outputs;
        let (curve, twigs) = (o.curve.unwrap(), o.twigs.unwrap());
        let at = |p: &[f32]| Vec3::new(p[0].into(), p[1].into(), p[2].into());
        let drawn: Vec<Vec3> = twigs.wood.positions.chunks_exact(3).map(at).collect();
        assert_eq!(drawn.len(), twigs.wood.sky_visibility.len());
        for run in &curve.runs {
            for p in curve.run_points(run).iter().step_by(7) {
                if p.radius < twigs.under && p.centre.y > 0.0 {
                    let near = drawn.iter().map(|d| d.distance(p.centre));
                    let away = near.fold(f64::INFINITY, f64::min);
                    // As far as the end of the twig that stands for it.
                    assert!(away < 6.0 * twigs.error, "{preset:?}: {away} m");
                }
            }
        }
    }
    let bare = Request {
        steps: Some(StepsRequest::default()),
        ..Request::default()
    };
    let family = aged(Preset::NorwaySpruce, Some(6.0), 0);
    let o = pipeline::build(&family, bare).unwrap().outputs;
    assert!(o.twigs.is_none());
}

/// Two opposite shoots leave their joint on the same first stretch, thicker
/// together than wood drawn as it is, which no smaller box parts.
#[test]
fn twigs_that_lie_in_one_place_are_gathered_too() {
    let recipe = include_str!("../../../tests/rosemary.json");
    let recipe = serde_json::from_str(recipe).unwrap();
    let mut family = crate::params::overlay(&Family::default(), &recipe).unwrap();
    for seed in [1, 2, 4] {
        family.skeleton.seed = seed;
        let request = Request {
            wood: true,
            steps: Some(StepsRequest::default()),
            ..Request::default()
        };
        let o = pipeline::build(&family, request).unwrap().outputs;
        let feet = o.curve.as_ref().unwrap().runs.iter().map(|r| {
            let points = o.curve.as_ref().unwrap().run_points(r);
            [points[0].centre, points[1].centre].map(|p| [p.x, p.y, p.z].map(f64::to_bits))
        });
        let mut feet: Vec<_> = feet.collect();
        let runs = feet.len();
        feet.sort_unstable();
        feet.dedup();
        assert!(feet.len() < runs, "seed {seed} has no such shoots");
        assert!(!o.twigs.unwrap().wood.indices.is_empty());
    }
}

#[test]
fn steps_alone_are_the_steps_asked_for_beside_the_whole_tree() {
    let mut beech = aged(Preset::EuropeanBeech, Some(8.0), 0);
    beech.canopy.apical_tuft = 1.0;
    for family in [beech, aged(Preset::YoshinoCherry, Some(12.0), 0)] {
        let whole = Request {
            wood: true,
            leaves: true,
            steps: Some(StepsRequest::default()),
            ..Request::default()
        };
        let whole = pipeline::build(&family, whole).unwrap().outputs.steps;
        assert!(grown(&family).steps == whole);
    }
}

/// The package asks for no tables, and the engines and the Studio do.
#[test]
fn a_curve_without_its_tables_makes_the_same_tree() {
    // Lobes and a trunk's buttresses widen the wood's box.
    let mut spruce = aged(Preset::NorwaySpruce, Some(12.0), 0);
    spruce.surface.cambial_fluting = 0.5;
    for family in [spruce, aged(Preset::OregonWhiteOak, Some(20.0), 0)] {
        let built = |wood, curve_tables| {
            let request = Request {
                wood,
                curve: true,
                curve_tables,
                motion: true,
                bark_ages: true,
                steps: Some(StepsRequest::default()),
                ..Request::default()
            };
            pipeline::build(&family, request).unwrap().outputs
        };
        for wood in [true, false] {
            let (with, without) = (built(wood, true), built(wood, false));
            let (full, bare) = (with.curve.unwrap(), without.curve.unwrap());
            assert!(!full.collars.is_empty() && !full.fillets.is_empty());
            assert!(bare.clusters.is_empty() && bare.fillets.is_empty());
            assert_eq!(full.bounds(), bare.bounds());
            assert!(full.points == bare.points && full.runs == bare.runs);
            assert!(with.steps == without.steps && with.twigs == without.twigs);
            assert!(with.motion == without.motion && with.motion_rig == without.motion_rig);
            assert_eq!(
                with.wood.map(|w| format!("{w:?}")),
                without.wood.map(|w| format!("{w:?}"))
            );
        }
    }
}

#[test]
fn a_step_is_whole_and_says_what_each_vertex_is() {
    let g = grown(&aged(Preset::YoshinoCherry, Some(12.0), 0));
    let organ = g.organ.as_ref().unwrap();
    for pair in g.steps.windows(2) {
        assert!((pair[0].error / pair[1].error - SQRT_2).abs() < 1e-12);
        assert!(pair[0].foliage.indices.len() < pair[1].foliage.indices.len());
    }
    for step in &g.steps {
        let (f, w) = (&step.foliage, &step.wood);
        let (n, m) = (f.sky_visibility.len(), w.sky_visibility.len());
        assert_eq!([f.positions.len(), f.normals.len()], [3 * n, 4 * n]);
        assert_eq!(f.coords.len(), 2 * n);
        assert_eq!([w.positions.len(), w.normals.len()], [3 * m, 4 * m]);
        assert_eq!(w.bark_ages.len(), 2 * m);
        assert!(f.indices.iter().all(|&i| (i as usize) < n));
        assert!(w.indices.iter().all(|&i| (i as usize) < m));
        assert_eq!(f.keys.len(), n);
        let numbers = &f.keys[f.flowers..];
        assert!(numbers
            .iter()
            .all(|&i| (i as usize) < organ.instances.len()));
    }
}

/// What stands for a leaf has that leaf's key, one alone and the largest of a
/// group, or a tree changes colour where its steps take over from its leaves.
#[test]
fn a_leaf_has_its_key_in_every_step() {
    let g = grown(&aged(Preset::SilverBirch, Some(1.0), 0));
    let (element, placed) = g.leaves.as_ref().unwrap();
    let crown = Crown::new(element, placed, 0).unwrap();
    for size in [1e-3, 0.1, 0.4] {
        let pieces = crown.pieces(size, 0.0);
        let mut out = StepFoliage::default();
        crown.write(&pieces, 1.0, &|lit| lit, &mut out);
        // Nearly every leaf is alone in a millimetre, and hardly one in 40 cm.
        assert_eq!(2 * pieces.len() > placed.len(), size == 1e-3);
        let of = pieces.groups.iter().map(|group| {
            let largest = crown.largest(&pieces.order[group.clone()]);
            key(placed.leaves[largest as usize])
        });
        // One key a piece, however many vertices it has.
        let mut of: Vec<u32> = of.collect();
        of.dedup();
        out.keys.dedup();
        assert_eq!(out.keys, of, "groups of {size} m");
    }
    let all: HashSet<u32> = placed.leaves.iter().map(|&leaf| key(leaf)).collect();
    assert!(all.len() < 512, "{} keys tell nothing", all.len());
    for step in &g.steps {
        assert!(!step.foliage.keys.is_empty());
        assert!(step.foliage.keys.iter().all(|k| all.contains(k)));
    }
}

/// Of leaves of one size the first of a group lends the piece its looks, not
/// the one whose key makes it a little larger; one truly larger does.
#[test]
fn a_key_makes_no_leaf_the_largest_of_its_group() {
    let g = grown(&aged(Preset::SilverBirch, Some(1.0), 0));
    let (element, placed) = g.leaves.as_ref().unwrap();
    let mut alike = placed.clone();
    let size = alike.leaves[0][2] & 0xffff_0000;
    for leaf in &mut alike.leaves {
        *leaf = keyed([leaf[0], leaf[1], leaf[2] & 0xffff | size], key(*leaf));
    }
    let all: Vec<u32> = (0..alike.leaves.len() as u32).collect();
    let crown = Crown::new(element, &alike, 0).unwrap();
    for group in all.chunks_exact(16) {
        assert_eq!(crown.largest(group), group[0]);
    }
    // Each larger than the one before by less than a key can add, all by more:
    // however they are gathered, what stands for them is not the smallest.
    for (leaf, more) in alike.leaves.iter_mut().zip([0, 16, 32]) {
        leaf[2] = leaf[2] & 0xffff | 0x3c00 + more << 16;
    }
    let crown = Crown::new(element, &alike, 0).unwrap();
    let [a, b, c] = [0, 1, 2].map(|i| crown.alone(i));
    let gathered = crown.larger(a, crown.larger(b, c)).leaf;
    assert_eq!([crown.largest(&[0, 1, 2]), gathered], [2, 1]);
}

/// A fruit's skin is the largest part of its flower, and has no size until the
/// petals fall, which have none after.
#[test]
fn a_piece_of_flowers_shows_what_has_grown_of_them() {
    for season_advance in [0.0, 0.55] {
        let mut family = aged(Preset::YoshinoCherry, Some(12.0), 0);
        family.bloom.fruit_set = 1.0;
        family.bloom.ovary_expansion = 3.0;
        family.bloom.season_advance = season_advance;
        let g = grown(&family);
        let f = &g.steps[0].foliage;
        let point = |v: u32| {
            f.positions[3 * v as usize..][..3]
                .iter()
                .map(|&x| f64::from(x))
        };
        let mut size = 0.0f64;
        let mut flowers = 0;
        for t in f.indices.as_chunks::<3>().0 {
            if (t[0] as usize) < f.flowers {
                continue;
            }
            let apart = |a, b| {
                point(a)
                    .zip(point(b))
                    .map(|(a, b)| (a - b).abs())
                    .fold(0.0, f64::max)
            };
            flowers += 1;
            size += apart(t[0], t[1]).max(apart(t[0], t[2]));
        }
        let mean = size / f64::from(flowers);
        assert!(mean > 0.05 * g.steps[0].error, "{season_advance}: {mean} m");
    }
}

/// A flat leader would vanish from the sides it is seen edge on.
#[test]
fn the_leader_is_round_however_many_twigs_there_are() {
    let g = grown(&aged(Preset::NorwaySpruce, None, 0));
    let ends = g.curve.points.iter().map(|p| p.centre);
    let tip = ends.reduce(|a, b| if b.y > a.y { b } else { a }).unwrap();
    let step = g.steps.last().unwrap();
    let points = step.wood.positions.as_chunks::<3>().0.iter();
    let points = points.map(|p| Vec3::new(p[0].into(), p[1].into(), p[2].into()));
    let round = points
        .filter(|p| p.distance(tip) < 0.1 * step.error)
        .count();
    assert!(round >= 3, "{round} corners at the tip");
}

/// The needles of a shoot lean along it, and on a hanging one half of them so
/// look up at the sun; blades that all look square to it would miss that.
#[test]
fn a_shoots_blades_lean_along_it_as_its_needles_do() {
    let g = grown(&aged(Preset::NorwaySpruce, Some(9.0), 2));
    let element = &g.leaves.as_ref().unwrap().0;
    let smooth = facing::normals(&element.positions, &element.indices);
    // Each needle's face by what it shows to the sides of the shoot.
    let (mut leans, mut all) = (0.0, 0.0);
    for t in element.indices.as_chunks::<3>().0 {
        let [a, b, c] = t.map(|i| element.positions[i as usize]);
        let face = (b - a).cross(c - a);
        let shown = (face - Vec3::Y * face.y).length();
        let n = t.iter().fold(Vec3::ZERO, |n, &i| n + smooth[i as usize]);
        let lean = n.normalized().y.abs();
        // One past 45 degrees shows itself to the ends, where no blade does.
        leans += shown * if lean < SQRT_2 / 2.0 { lean } else { 0.0 };
        all += shown;
    }
    for Step { foliage: f, .. } in &g.steps {
        let point = |v: u32| {
            let p = &f.positions.as_chunks::<3>().0[v as usize];
            Vec3::new(p[0].into(), p[1].into(), p[2].into())
        };
        let lean = |t: &[u32; 3]| {
            let sides = [[0, 1], [1, 2], [2, 0]].map(|[a, b]| point(t[a]) - point(t[b]));
            // A blade is far longer than wide: its longest side lies along it.
            let longer = |a: Vec3, b: Vec3| if b.length() > a.length() { b } else { a };
            let along = sides.into_iter().fold(Vec3::ZERO, longer).normalized();
            let n = f.normals.as_chunks::<4>().0[t[0] as usize].map(|n| f64::from(n) / 127.0);
            Vec3::new(n[0], n[1], n[2]).dot(along).abs()
        };
        let triangles = f.indices.as_chunks::<3>().0;
        let own = triangles.iter().map(lean).sum::<f64>() / triangles.len() as f64;
        assert!(
            (own * all / leans - 1.0).abs() < 0.25,
            "{own} of {}",
            leans / all
        );
    }
}

#[test]
fn a_rachis_is_no_flower() {
    let g = grown(&aged(Preset::Laurelin, Some(14.0), 0));
    let placed = &g.organ.as_ref().unwrap().instances.leaves;
    let rachis = |i: u32| placed[i as usize][2] & crate::pipeline::foliage::RACHIS != 0;
    assert!((0..placed.len() as u32).any(rachis));
    for Step { foliage: f, .. } in &g.steps {
        let flowers = &f.keys[f.flowers..];
        assert!(!flowers.is_empty() && !flowers.iter().any(|&i| rachis(i)));
    }
}

#[test]
fn a_finer_step_only_adds_to_the_coarser_ones() {
    let family = aged(Preset::OregonWhiteOak, Some(20.0), 0);
    let asked = |finest| {
        let request = Request {
            steps: Some(StepsRequest { finest }),
            ..Request::default()
        };
        pipeline::build(&family, request).map(|b| b.outputs.steps)
    };
    let (few, more) = (asked(0.4).unwrap(), asked(0.2).unwrap());
    assert!(few.len() < more.len() && more[..few.len()] == few[..]);
    assert!(asked(f64::NAN).is_err() && asked(-1.0).is_err());
}

/// The steps for a tree a few pixels tall come on top of those it had, and are
/// no finer than asked either.
#[test]
fn a_far_step_is_none_of_the_others() {
    let steps = |age, finest| {
        let request = Request {
            steps: Some(StepsRequest { finest }),
            ..Request::default()
        };
        let family = aged(Preset::NorwaySpruce, Some(age), 0);
        pipeline::build(&family, request).unwrap().outputs.steps
    };
    // One of a year or two is wider than it is tall, and has none.
    let sapling = steps(4.0, 0.2);
    assert!(sapling[0].far && !sapling.last().unwrap().far);
    let few = steps(12.0, 0.8);
    let (last, far) = few.split_last().unwrap();
    assert!(!last.far && !far.is_empty());
    assert!(far.iter().all(|s| s.far && s.error >= 0.8));
}

/// What the steps past an eighth of the tree are for: a map seen whole. The
/// two trees `far` was not fitted on keep their shape as well as the others,
/// but not the two hundred triangles: 260 and 190 (26 Dec 2026).
///
/// The willow lies at its bars, so one tree tells nothing and many are counted:
/// how many, how many may miss a bar, and how far. Before the trunk
/// lost its hidden rules 29 of 48 missed one, by up to 1.80. A false
/// red in 48.
#[test]
fn a_willow_a_few_pixels_tall_is_a_few_hundred_triangles() {
    a_few_pixels_tall(Preset::WeepingWillow, 40.0, 270, Some((12, 10, 3.6)));
}

/// Its trees carry a fifth more leaf since limbs hang by their load, and
/// the mean of twelve is 247 triangles, from 186. Three of them pass 260,
/// by up to 1.54; five may, a false red in 18.
#[test]
fn a_spruce_a_few_pixels_tall_is_a_few_hundred_triangles() {
    a_few_pixels_tall(Preset::NorwaySpruce, 30.0, 260, Some((12, 5, 3.1)));
}

/// 298 since its twigs carry less leaf each and are far more; it was 250.
#[test]
fn a_maple_a_few_pixels_tall_is_a_few_hundred_triangles() {
    a_few_pixels_tall(Preset::JapaneseMaple, 40.0, 330, None);
}

#[test]
fn a_birch_a_few_pixels_tall_is_a_few_hundred_triangles() {
    a_few_pixels_tall(Preset::SilverBirch, 40.0, 200, None);
}

/// Holds `preset` at `age` to `most` triangles and its shape, on one tree or
/// on the `counted` many: how many, how many may miss a bar, and how far.
fn a_few_pixels_tall(preset: Preset, age: f64, most: u32, counted: Option<(u32, u32, f64)>) {
    let name = format!("{preset:?} {age}");
    // What the few triangles of one tree show the sky is chance: the bar is
    // for the mean of a fixed set, and none is off by twice as much. A step
    // that one tree of the four alone has is held by the second.
    let trees = [0, 1, 2, 3].map(|seed| far_steps(&aged(preset, Some(age), seed)));
    let mut above = trees
        .iter()
        .flat_map(|g| g.steps.iter().map(|s| s.error).zip(from_above(g)))
        .collect::<Vec<_>>();
    above.sort_by(|a, b| b.0.total_cmp(&a.0));
    for step in above.chunk_by(|a, b| a.0 == b.0) {
        let mean = step.iter().map(|s| s.1).sum::<f64>() / step.len() as f64;
        println!("  from above {step:.3?}, mean {mean:.3}");
        let held = step.len() == 1 || (mean - 1.0).abs() < 0.12;
        assert!(held, "{name}: {mean} from above");
        let one = step.iter().all(|s| (s.1 - 1.0).abs() < 0.24);
        assert!(one, "{name}: {step:?} from above");
    }
    let far = |g: &Grown| {
        let (tall, triangles) = smallest(g);
        // At least 13 from its lowest leaf or root to its highest leaf; this
        // is the wood above the ground alone.
        assert!((12.5..24.0).contains(&tall), "{name}: {tall} pixels");
        furthest(&name, g).max(triangles as f64 / f64::from(most))
    };
    if let Some((count, may, worst)) = counted {
        // The trees seen from above are not grown a second time.
        let far = each_seed((preset, Some(age)), count, |f| {
            let first = preset.parameters().skeleton.seed;
            let had = f.skeleton.seed.checked_sub(first);
            match had.and_then(|i| trees.get(i as usize)) {
                Some(g) => far(g),
                None => far(&far_steps(&f)),
            }
        });
        over_seeds(&name, count, 1.0, far).holds((count - may) as usize, worst);
    } else {
        let worst = far(&trees[0]);
        assert!(worst <= 1.0, "{name}: a reading at {worst:.3} of its bar");
    }
}

/// The tree with the steps past an eighth of it alone.
fn far_steps(family: &Family) -> Grown {
    let mut g = grown(family);
    g.steps.retain(|s| s.far);
    g
}

/// How many pixels tall the tree is where its first step is drawn, and the
/// triangles of that step.
fn smallest(g: &Grown) -> (f64, usize) {
    let step = &g.steps[0];
    let triangles = step.foliage.indices.len() / 3 + step.wood.indices.len() / 3;
    (6.0 * highest(&g.curve) / step.error, triangles)
}

/// A dozen leaves show a whole birch 15 pixels tall, and each side of it needs
/// its share of them. Turned with only two level sides in mind, and each but
/// once, they left the side covered least at 0.928 on average.
#[test]
fn a_far_step_leaves_no_side_thin() {
    let least = |seed: u32| {
        let g = grown(&aged(Preset::SilverBirch, Some(8.0), seed));
        let far = g.steps.iter().zip(strays(&g));
        let mut far = far.filter(|(s, _)| (1.0..1.5).contains(&s.error));
        far.next().unwrap().1.least
    };
    let least: Vec<f64> = (0..96).into_par_iter().map(least).collect();
    let mean = least.iter().sum::<f64>() / least.len() as f64;
    println!(
        "least {mean:.3} on average, {:.3} at worst",
        least.iter().fold(1.0f64, |a, &b| a.min(b))
    );
    assert!(mean > 0.94, "{mean}");
}

/// A step that lost its outer fifth, or 5 % of its width or its height, goes
/// past a bar: how wide a crown of lone shoots reads is chance, and the bar that
/// allows for it still tells such a loss.
#[test]
fn a_step_that_lost_a_part_goes_past_a_bar() {
    let squeezed = |s: &mut Step, by: [f32; 3]| {
        for p in [&mut s.foliage.positions, &mut s.wood.positions] {
            let points = p.as_chunks_mut::<3>().0.iter_mut();
            points.for_each(|p| (0..3).for_each(|k| p[k] *= by[k]));
        }
    };
    let shorn = |s: &mut Step| {
        let out = |p: &[f32], i: u32| p[3 * i as usize].hypot(p[3 * i as usize + 2]);
        let far = s.foliage.indices.iter();
        let most = 0.8 * far.fold(0.0f32, |m, &i| m.max(out(&s.foliage.positions, i)));
        let kept = |p: &[f32], drawn: &[u32]| -> Vec<u32> {
            let whole = drawn.as_chunks::<3>().0.iter();
            let whole = whole.filter(|t| t.iter().all(|&i| out(p, i) < most));
            whole.flatten().copied().collect()
        };
        s.foliage.indices = kept(&s.foliage.positions, &s.foliage.indices);
        s.wood.indices = kept(&s.wood.positions, &s.wood.indices);
    };
    let harms: [(&str, &(dyn Fn(&mut Step) + Sync)); 3] = [
        ("narrower", &|s| squeezed(s, [0.95, 1.0, 0.95])),
        ("lower", &|s| squeezed(s, [1.0, 0.95, 1.0])),
        ("shorn", &shorn),
    ];
    for (name, harm) in harms {
        let past = each_seed((Preset::SilverBirch, Some(8.0)), 16, |f| {
            let mut g = grown(&f);
            g.steps.iter_mut().for_each(harm);
            1.0 / furthest(name, &g)
        });
        // A ragged crown's outline may stray by up to 6.9 % of its height, and 5 %
        // of its width can hide in that. Of 96 birches narrowed 2 stay inside,
        // the least at 0.977 of a bar, and the mean stands at 1.19; before leaves
        // were counted by their outline none did, the least at 1.019, the mean at
        // 1.19 (28 Dec 2026).
        let survey = over_seeds(name, 16, 1.0, past);
        survey.holds(14, 1.1);
        assert!(
            survey.mean < 1.0 / 1.1,
            "{name}: too near the bar on average"
        );
    }
}

mod sun;
