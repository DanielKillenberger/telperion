//! Trees whose crown is twigs as much as leaves. Far off a tree gathers both
//! into fewer, each kind in its own colour: were its leaves to stand for its
//! twigs, a crown of bark would turn into one of leaf.
use super::*;
use crate::over_seeds::{over_seeds, worst_of};
use telperion_core::params::saved;

/// A tree this many times its height away is a far one, and still so tall on
/// screen that its colour is plain to see.
const HEIGHTS: [f64; 2] = [4.0, 12.0];
/// The tree of `recipe` seen from afar covers what it truly covers, in the
/// colour it truly has, or what the full tree does from the same camera: that
/// one's twigs are drawn wider than they are, and a tree about to become a near
/// one shall not change. Of a large tree a window round its middle is compared.
fn is_the_tree_it_is(name: &str, recipe: &str) {
    let family = saved::read(recipe.as_bytes()).unwrap();
    is_the_tree(name, family, &SUNS[..1]);
}

fn is_the_tree(name: &str, family: Family, suns: &[Sun]) {
    let Some(subject) = Subject::of(family) else {
        return;
    };
    let alone = TierPolicy {
        max_heroes: 0,
        ..TierPolicy::default()
    };
    let scenes: Vec<_> = suns.iter().map(|&sun| under(sun)).collect();
    let mut forest = subject.stood(0.0, alone, scenes[0]);
    let mut wrong = Vec::new();
    for heights in HEIGHTS {
        let distance = heights * subject.tall();
        let window = (subject.window(distance), 1.0);
        let views = subject.views(&scenes, distance, window);
        let held = scenes.iter().zip(views).map(|(&scene, [empty, full])| {
            let close = subject.close_up(scene, distance);
            let [empty, full] = [empty, full].map(|view| view.middle(close.side));
            let full = Shown::of(&empty, &full);
            (close, empty, full)
        });
        let held: Vec<_> = held.collect();
        for coarser in [1.0, COARSER] {
            forest.coarser = coarser;
            let seen = drawn_under(&mut forest, &subject, distance, &scenes);
            for ((sun, (close, empty, full)), seen) in suns.iter().zip(&held).zip(seen) {
                // The cover and the colour, over the truth's cover and brightest
                // colour.
                let truth = &close.shown;
                let brightest = truth.colour.into_iter().fold(0.0, f64::max);
                let look = |shown: &Shown| {
                    let [r, g, b] = shown.colour.map(|c| c / brightest);
                    [shown.hides / truth.hides, r, g, b]
                };
                let [meant, near] = [truth, full].map(look);
                let seen = look(&Shown::of(empty, &seen.middle(close.side)));
                let off = [0, 1, 2, 3].map(|i| {
                    let most = meant[i].max(near[i]);
                    (seen[i] - most).max(0.0) + (seen[i] - meant[i].min(near[i])).min(0.0)
                });
                let at = format!("{distance:.0} m {} x{coarser}", sun.0);
                println!("{name} {at}: {seen:.2?} for {meant:.2?} and {near:.2?}");
                if off[0].abs() > 0.1 || off[1..].iter().any(|c| c.abs() > 0.2) {
                    wrong.push((at, off));
                }
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "{name} is off in cover, red, green, blue: {wrong:.2?}"
    );
}

macro_rules! recipe {
    ($file:literal) => {
        include_str!(concat!($file, ".family.json"))
    };
}

#[test]
fn a_far_lantern_of_few_leaves_is_the_tree_it_is() {
    is_the_tree_it_is("lantern", recipe!("lantern"));
}

#[test]
fn a_far_sagebrush_is_the_tree_it_is() {
    is_the_tree_it_is("sagebrush", recipe!("big-sagebrush"));
}

#[test]
fn a_far_witch_hazel_is_the_tree_it_is() {
    is_the_tree_it_is("witch hazel", recipe!("witch-hazel"));
}

#[test]
fn a_far_hawthorn_is_the_tree_it_is() {
    is_the_tree_it_is("hawthorn", recipe!("hawthorn"));
}

#[test]
fn a_far_umbrella_thorn_is_the_tree_it_is() {
    is_the_tree_it_is("umbrella thorn", recipe!("umbrella-thorn"));
}

#[test]
fn a_far_italian_cypress_is_the_tree_it_is() {
    is_the_tree_it_is("cypress", recipe!("italian-cypress"));
}

/// From 50 m on a full cherry in blossom has dropped its twigs, and is a tenth
/// to a fifth brighter than it truly is: only the true picture tells.
#[test]
fn a_far_cherry_in_blossom_shows_its_twigs() {
    let sargent = saved::read(recipe!("sargent-cherry").as_bytes()).unwrap();
    is_the_tree("sargent", sargent, &SUNS);
    is_the_tree("yoshino", Preset::YoshinoCherry.parameters(), &SUNS);
}

/// Its twigs give way to wider ones as one walks away from it, and no step of
/// the walk shows.
#[test]
fn a_walk_away_from_a_hawthorn_shows_no_step() {
    let family = saved::read(recipe!("hawthorn").as_bytes()).unwrap();
    let Some(subject) = Subject::of(family) else {
        return;
    };
    // Four times as far at the end: every width of twig hands over twice.
    let from = 3.0 * subject.tall();
    let steps = walk_away(subject, Against::Ground, from, 35);
    for pair in steps.windows(2) {
        let [[_, cover, green], [distance, next, greener]] = [pair[0], pair[1]];
        let [cover, green] = [next / cover, greener / green];
        println!("hawthorn {distance:.1} m: cover {cover:.3}, green {green:.3}");
        let step = 0.96..=1.04;
        assert!(step.contains(&cover) && step.contains(&green));
    }
}

/// What its twigs alone hide stays while the finest hand over to the next. A
/// quarter of them are alone in their box and so the same in both, which hid a
/// sixth too little half way (1.22 times as much after as at first). The walk
/// begins where no twig is drawn wider than it is (`ribbon_weight`).
///
/// One birch strays by chance, so 24 are asked and their mean is held. Trees
/// hand over at other steps, which the mean evens out, so each is held by its
/// own furthest step too. Of forty, 19 kept the bar with twigs that hung loose
/// and 18 with joined ones, with the same mean over the walk (28 Dec 2026): as
/// large a share has to as of eight before, nine of 24. The worst may be off by
/// 2.6, where those forty went to 1.8. With lone twigs drawn twice in
/// one place nearly all leave it and the mean does not.
#[test]
fn a_walk_away_from_a_bare_birch_keeps_what_its_twigs_hide() {
    if super::lent::gpu().is_none() {
        return;
    }
    const BIRCHES: u32 = 24;
    let mut covers = [0.0; 16];
    let survey = over_seeds("bare birches", BIRCHES, 1.0, |seed| {
        let mut family = Preset::SilverBirch.parameters();
        (family.age, family.skeleton.seed) = (15.0, seed);
        let mut subject = Subject::of(family).unwrap();
        subject.tree.foliage.instances = Default::default();
        let steps = walk_away(subject, Against::Limbs, metre(1.0) / 24.0, 15);
        let own: Vec<f64> = steps.iter().map(|s| s[1] / steps[0][1]).collect();
        println!("bare birch {seed}, twigs alone: {own:.2?}");
        for (mean, own) in covers.iter_mut().zip(&own) {
            *mean += own / f64::from(BIRCHES);
        }
        worst_of(own.iter().map(|c| ((c - 1.0) / 0.1).max((1.0 - c) / 0.07)))
    });
    println!("bare birches, twigs alone: {covers:.2?}");
    assert!(covers.iter().all(|c| (0.93..=1.1).contains(c)));
    survey.holds(9, 2.6);
}

enum Against {
    Ground,
    Limbs,
}

/// The distance, cover and green of the tree against bare ground or its own
/// limbs, at `from` and in so many `steps` of 4 % away.
fn walk_away(mut subject: Subject, against: Against, from: f64, steps: i32) -> Vec<[f64; 3]> {
    let alone = TierPolicy {
        max_heroes: 0,
        ..TierPolicy::default()
    };
    let screen = ([800; 2], 1.0);
    let scene = under(SUNS[0]);
    let tall = subject.tall();
    let mut seen = subject.stood(0.0, alone, scene);
    let mut empty = match against {
        Against::Ground => subject.stood(900.0, alone, scene),
        Against::Limbs => {
            // The first forest already owns its copy of the whole tree.
            let runs = subject.tree.curve.runs.iter_mut();
            let thin = runs.filter(|r| r.largest_radius < 0.014);
            thin.for_each(|run| run.count = 1);
            subject.stood(0.0, alone, scene)
        }
    };
    let step = |step| {
        let distance = from * 1.04_f64.powi(step);
        let [empty, seen] =
            [&mut empty, &mut seen].map(|forest| drawn_on(forest, tall, distance, screen));
        let shown = Shown::of(&empty, &seen);
        [distance, shown.spread(distance), shown.colour[1]]
    };
    (0..=steps).map(step).collect()
}
