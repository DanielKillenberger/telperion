//! Trees whose crown is twigs as much as leaves. Far off a tree gathers both
//! into fewer, each kind in its own colour: were its leaves to stand for its
//! twigs, a crown of bark would turn into one of leaf.
use super::*;
use telperion_core::params;

/// A tree this many times its height away is a far one, and still so tall on
/// screen that its colour is plain to see.
const HEIGHTS: [f64; 2] = [4.0, 12.0];
/// The true picture's side in pixels, and how many of them a metre fills at
/// least: with fewer a twig is drawn wider than it is (`ribbon_width`).
const TRUE: [f64; 2] = [2400.0, 400.0];

/// The tree of `recipe` seen from afar covers what it truly covers, in the
/// colour it truly has, or what the full tree does from the same camera: that
/// one's twigs are drawn wider than they are, and a tree about to become a near
/// one shall not change. Of a large tree a window round its middle is compared.
fn is_the_tree_it_is(name: &str, recipe: &str) {
    let family = params::parse(&serde_json::from_str(recipe).unwrap()).unwrap();
    is_the_tree(name, family, SUNS[0]);
}

fn is_the_tree(name: &str, family: Family, sun: (&str, f64, f64)) {
    let Some(subject) = Subject::of(family) else {
        return;
    };
    let size = subject.tree.bounds.max - subject.tree.bounds.min;
    let across = size.x.hypot(size.z).max(size.y);
    let alone = TierPolicy {
        max_heroes: 0,
        ..TierPolicy::default()
    };
    let scene = under(sun);
    let mut forest = subject.stood(0.0, alone, scene);
    let mut wrong = Vec::new();
    for heights in HEIGHTS {
        let distance = heights * subject.tall();
        let metre =
            f64::from(SCREEN[1]) / (2.0 * distance * (0.5 * FIELD_OF_VIEW).to_radians().tan());
        let window = (metre * (1.2 * across).min(TRUE[0] / TRUE[1])).round();
        let larger = TRUE[0] / window;
        let [close, afar] = [(TRUE[0], larger), (window, 1.0)].map(|(n, by)| ([n as u32; 2], by));
        let [bare, whole] = subject.bounds_on(scene, distance, close);
        let [empty, full] = subject.bounds_on(scene, distance, afar);
        // The cover and the colour, over the truth's cover and brightest colour.
        let truth = (
            hides(&bare, &whole) / larger.powi(2),
            mean(&bare, &whole).into_iter().fold(0.0, f64::max),
        );
        let look = |empty: &Seen, seen: &Seen, larger: f64| {
            let [r, g, b] = mean(empty, seen).map(|c| c / truth.1);
            [hides(empty, seen) / larger.powi(2) / truth.0, r, g, b]
        };
        let [meant, near] = [look(&bare, &whole, larger), look(&empty, &full, 1.0)];
        for coarser in [1.0, COARSER] {
            forest.coarser = coarser;
            let seen = drawn_on(&mut forest, subject.tall(), distance, afar);
            let seen = look(&empty, &seen, 1.0);
            let off = [0, 1, 2, 3].map(|i| {
                let most = meant[i].max(near[i]);
                (seen[i] - most).max(0.0) + (seen[i] - meant[i].min(near[i])).min(0.0)
            });
            println!(
                "{name} {distance:.0} m x{coarser}: {seen:.2?} for {meant:.2?} and {near:.2?}"
            );
            if off[0].abs() > 0.1 || off[1..].iter().any(|c| c.abs() > 0.2) {
                wrong.push((distance, coarser, off));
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
    let sargent = params::parse(&serde_json::from_str(recipe!("sargent-cherry")).unwrap()).unwrap();
    for sun in SUNS {
        let yoshino = Preset::YoshinoCherry.parameters();
        is_the_tree(&format!("sargent {}", sun.0), sargent.clone(), sun);
        is_the_tree(&format!("yoshino {}", sun.0), yoshino, sun);
    }
}

/// Its twigs give way to wider ones as one walks away from it, and no step of
/// the walk shows.
#[test]
fn a_walk_away_from_a_hawthorn_shows_no_step() {
    let family = params::parse(&serde_json::from_str(recipe!("hawthorn")).unwrap()).unwrap();
    let Some(subject) = Subject::of(family) else {
        return;
    };
    let alone = TierPolicy {
        max_heroes: 0,
        ..TierPolicy::default()
    };
    let screen = ([800; 2], 1.0);
    let [mut none, mut forest] =
        [900.0, 0.0].map(|away| subject.stood(away, alone, under(SUNS[0])));
    // Four times as far at the end: every width of twig hands over twice.
    let walk = (0..=35).map(|step| {
        let distance = 3.0 * subject.tall() * 1.04_f64.powi(step);
        let [empty, seen] =
            [&mut none, &mut forest].map(|f| drawn_on(f, subject.tall(), distance, screen));
        (
            distance,
            spread(&empty, &seen, distance),
            mean(&empty, &seen)[1],
        )
    });
    let walk: Vec<_> = walk.collect();
    for pair in walk.windows(2) {
        let [(_, cover, green), (distance, next, greener)] = [pair[0], pair[1]];
        let [cover, green] = [next / cover, greener / green];
        println!("hawthorn {distance:.1} m: cover {cover:.3}, green {green:.3}");
        let step = 0.96..=1.04;
        assert!(step.contains(&cover) && step.contains(&green));
    }
}
