//! What bark bears by degree, and what becomes of one prickle over the years.
use crate::{
    mesh::GrowthSession,
    pipeline::{grow::SeasonPose, skeleton, Detail, GrowInput},
    presets::{Family, Preset},
    tree::{NodeKind, Tree},
    Solid,
};
use std::collections::HashMap;

fn bark(density: f64, age: f64, seed: u32) -> Family {
    let mut f = Preset::EuropeanBeech.parameters();
    f.age = age;
    f.skeleton.seed = seed;
    f.traits.form.prickle_density = density;
    f
}

fn grown(f: &Family) -> Tree {
    skeleton(GrowInput::of(f).unwrap()).unwrap().tree
}

/// Each prickle by its turn, which is its own, with where it stands and its size.
fn stand(tree: &Tree) -> HashMap<u32, (crate::math::Vec3, f64)> {
    let each = tree.prickles.each.iter();
    let of = |p: &super::Prickle| (p.seat(tree).unwrap().seat, f64::from(p.size));
    let all: HashMap<_, _> = each.map(|p| (p.turn.to_bits(), of(p))).collect();
    // A turn two share is one in a hundred thousand or so.
    assert!(all.len() * 1000 >= tree.prickles.each.len() * 999);
    all
}

#[test]
fn at_nought_bark_bears_none_and_prickles_move_no_wood() {
    let bare = grown(&bark(0., 12., 1));
    let mut unread = bark(0., 12., 1);
    let form = &mut unread.traits.form;
    (form.prickle_length, form.prickle_hook, form.prickle_life) = (0.1, 1., 2.);
    let prickly = grown(&bark(300., 12., 1));
    assert!(bare.prickles.is_empty() && !prickly.prickles.is_empty());
    for other in [grown(&unread), prickly] {
        assert_eq!(bare.nodes, other.nodes);
    }
}

/// Young bark holds what the row says, and slow old bark far less.
#[test]
fn a_trunk_is_dense_when_young_and_nearly_bare_when_old() {
    let on_trunk = |age: f64, life: f64| {
        let mut f = bark(300., age, 3);
        f.traits.form.prickle_life = life;
        let tree = grown(&f);
        let trunk = tree.nodes[1].branch;
        let low = |n: usize| tree.nodes[n].branch == trunk && tree.nodes[n].position.y < 2.;
        let area: f64 = (1..tree.nodes.len())
            .filter(|&n| low(n))
            .map(|n| std::f64::consts::TAU * tree.nodes[n].radius * tree.grown[n])
            .sum();
        let each = tree.prickles.each.iter();
        let large = each.filter(|p| low(p.node as usize)).count();
        large as f64 / area
    };
    let (always, young, old) = (on_trunk(12., 40.), on_trunk(12., 15.), on_trunk(70., 15.));
    assert!(
        (240.0..330.).contains(&always),
        "{always} on a square metre"
    );
    assert!(young > 0.6 * always, "{young} of {always} at 12 years");
    assert!(old < 0.3 * young, "{old} at 70 years, {young} at 12");
}

/// Through the years each prickle keeps its place on the bark, and none
/// comes or goes at a size anyone sees.
#[test]
fn a_prickle_never_slides_and_never_blinks() {
    let mut f = bark(300., 16., 5);
    f.traits.form.prickle_life = 12.;
    let mut session = GrowthSession::begin(f).unwrap();
    let mut before: Option<HashMap<u32, (crate::math::Vec3, f64)>> = None;
    let (mut came, mut went) = (0, 0);
    for step in 0..60 {
        let at = 10. + 0.1 * f64::from(step);
        session.grow_to(at).unwrap();
        let season = SeasonPose::growth_unfold(at, session.committed());
        let (_, tree) = session.tree_at_season(season, Detail::FULL, None).unwrap();
        // A limb the tree sheds takes its own with it, and another may become
        // the leader, so the lowest metre of the trunk is asked.
        let mut trunk = tree.clone();
        let on = |p: &super::Prickle| {
            let node = &tree.nodes[p.node as usize];
            node.branch == tree.nodes[1].branch && node.position.y < 1.
        };
        trunk.prickles.each.retain(on);
        let now = stand(&trunk);
        if let Some(was) = &before {
            for (turn, &(here, size)) in &now {
                let Some(&(there, had)) = was.get(turn) else {
                    came += 1;
                    assert!(size < 0.35, "one came at {size} in year {at}");
                    continue;
                };
                assert!(
                    (size - had).abs() < 0.35,
                    "{had} became {size} in year {at}"
                );
                // The trunk widens under it and sways a little: no more.
                assert!(there.distance(here) < 0.02, "year {at}: {there:?} {here:?}");
            }
            for (turn, &(_, had)) in was {
                if !now.contains_key(turn) {
                    went += 1;
                    assert!(had < 0.35, "one of {had} went in year {at}");
                }
            }
        }
        before = Some(now);
    }
    assert!(came > 10 && went > 10, "{came} came, {went} went");
}

/// More of them stand among those that stood there already.
#[test]
fn density_adds_by_degree() {
    let mut last: Option<HashMap<_, _>> = None;
    for density in [100., 120., 140., 160.] {
        let mut f = bark(density, 12., 2);
        f.traits.form.prickle_life = 40.;
        let now = stand(&grown(&f));
        if let Some(was) = last {
            let kept = was.keys().filter(|turn| now.contains_key(turn)).count();
            assert!(
                kept as f64 > 0.97 * was.len() as f64,
                "{kept} of {}",
                was.len()
            );
            let more = now.len() as f64 / was.len() as f64;
            assert!((1.05..1.3).contains(&more), "{more} at {density}");
        }
        last = Some(now);
    }
}

#[test]
fn seeds_place_their_own() {
    let [a, b, again] = [1, 2, 1].map(|seed| stand(&grown(&bark(200., 10., seed))));
    assert_eq!(a, again);
    assert!(a.keys().filter(|turn| b.contains_key(turn)).count() * 100 < a.len());
}

/// Where each prickle has its station, as the shoot that bears it and the metres
/// from that shoot's foot, and how long each shoot is.
fn stations(tree: &Tree, owners: &[(u32, f64)]) -> (Vec<(u32, f64)>, HashMap<u32, f64>) {
    // A cut numbers the shoots anew, and names one by its first node's key.
    let (mut names, mut long) = (HashMap::new(), HashMap::new());
    let along: Vec<(u32, f64)> = (owners.iter().zip(&tree.keys))
        .zip(&tree.grown)
        .map(|(((shoot, _), key), own)| {
            let name = *names.entry(*shoot).or_insert(*key);
            let long = long.entry(name).or_insert(0.);
            *long += own;
            (name, *long - own)
        })
        .collect();
    let station = |p: &super::Prickle| {
        let (name, start) = along[p.node as usize];
        (name, start + f64::from(p.along))
    };
    (tree.prickles.each.iter().map(station).collect(), long)
}

/// A saw shortens the shoots it meets and takes the bark above it. A prickle
/// stays if its shoot still reaches its station and its foot is under the saw,
/// and goes if either is not so.
#[test]
fn a_saw_takes_the_bark_and_what_stands_on_it() {
    let mut session = GrowthSession::begin(bark(300., 12., 4)).unwrap();
    session.grow_to(12.).unwrap();
    let grown = |session: &GrowthSession| {
        let mut owners = Vec::new();
        let season = SeasonPose::growth_unfold(12., 12);
        let (_, tree) = session
            .tree_at_season(season, Detail::FULL, Some(&mut owners))
            .unwrap();
        let drawn = session.drawn_growth(12.).unwrap().thorns.unwrap();
        let own = drawn.foliage.instances;
        let places: Vec<_> = (0..own.len()).map(|k| own.position(k)).collect();
        (stations(&tree, &owners), places)
    };
    let ((stood, _), whole) = grown(&session);
    assert_eq!(stood.len(), whole.len());
    // All above a plane through the trunk.
    let up = [0.5, 0.75_f64.sqrt(), 0.];
    let slant = Solid::from_world([0.; 3], 0., &[([0., 1.5, 0.], up.map(|c| -c))]);
    session.cut(&slant).unwrap();
    let ((_, long), left) = grown(&session);
    let (mut stay, mut off, mut short) = (0, 0, 0);
    for ((shoot, station), at) in stood.iter().zip(&whole) {
        let above = up[0] * at.x + up[1] * (at.y - 1.5);
        // A shoot's nodes count on from its own key, so its first is near by.
        let same = |name: &u32| name.abs_diff(*shoot) < 32;
        let long = long.iter().find(|(name, _)| same(name)).map(|l| *l.1);
        let reached = long.is_some_and(|long| *station <= long);
        let stays = left.iter().any(|q| q.distance(*at) < 1e-3);
        assert_eq!(
            stays,
            reached && above <= 0.,
            "{station} m up a shoot of {:?} m, {above} m above the saw",
            long
        );
        stay += usize::from(stays);
        off += usize::from(above > 0.);
        short += usize::from(above <= 0. && !reached);
    }
    assert_eq!(stay, left.len());
    assert!(stay > 100 && off > 100 && short > 0, "{stay} {off} {short}");
}

/// Its time is the year's own, whichever way the years are played: over no
/// birthday, no midwinter and no bud burst does one lose a year or come back.
/// The new bark of a year is there once its buds open, with all it bore since
/// the birthday.
#[test]
fn a_prickle_ages_with_the_calendar_in_both_ways_to_play_the_years() {
    let mut f = bark(2000., 13., 5);
    f.traits.form.prickle_life = 3.;
    (f.bloom.display_phase, f.bloom.season_advance) = (0.5, 0.);
    // The year is grown when its buds open, or at its birthday to unfold.
    let grown = |at: f64| crate::pipeline::grow::springs(at, &f.bloom);
    let days = (0..1000).map(|day| 10. + 0.001 * f64::from(day));
    let burst = days.map(|at| (at, grown(at) < grown(at + 0.001)));
    let burst = burst
        .filter(|(_, bursts)| *bursts)
        .map(|(at, _)| at + 0.0005);
    let burst: Vec<_> = burst.collect();
    assert_eq!(burst.len(), 1, "{burst:?}");
    let mut sessions = [(); 2].map(|()| GrowthSession::begin(f.clone()).unwrap());
    let low = |mut tree: Tree| {
        let trunk = tree.nodes[1].branch;
        let mut each = std::mem::take(&mut tree.prickles.each);
        each.retain(|p| {
            let node = &tree.nodes[p.node as usize];
            node.branch == trunk && node.position.y < 1.
        });
        tree.prickles.each = each;
        stand(&tree)
    };
    for at in [9.5, 10., 10.5, burst[0], 11., 11.5, burst[0] + 1., 12.] {
        let mut sides = [Vec::new(), Vec::new()];
        for off in [-0.001, 0., 0.001] {
            let at = at + off;
            let [year, growth] = &mut sessions;
            year.grow_to(at).unwrap();
            let years = growth.unfold_to(at).unwrap();
            let unfolds = SeasonPose::growth_unfold(at, years);
            let seasons = [(&*year, year.season_pose(at).unwrap()), (growth, unfolds)];
            for (side, (session, season)) in sides.iter_mut().zip(seasons) {
                let (_, tree) = session.tree_at_season(season, Detail::FULL, None).unwrap();
                side.push(low(tree));
            }
        }
        for (way, side) in sides.iter().enumerate() {
            for pair in side.windows(2) {
                // The trunk under them thickens at a birthday, by a tenth here: a
                // year of age would be a third of a size.
                assert!(pair[0].len() > 50, "{} in {at}", pair[0].len());
                for (a, b) in [(&pair[0], &pair[1]), (&pair[1], &pair[0])] {
                    for (turn, &(_, size)) in a {
                        let other = b.get(turn).map(|o| o.1);
                        if other.is_none() && way == 0 && at.fract() == burst[0].fract() {
                            assert!(size < 0.75 / 3., "one of {size} in {at}");
                            continue;
                        }
                        let other = other.unwrap_or_default();
                        assert!(
                            (size - other).abs() < 0.09,
                            "way {way}, year {at}: {size} and {other}"
                        );
                    }
                }
            }
        }
    }
}

/// A life of nothing bears nothing, whatever the density, and one past the
/// machine's memory is refused by name before any is placed.
#[test]
fn no_density_is_worked_through_for_nothing() {
    let mut f = bark(1e15, 12., 1);
    f.traits.form.prickle_life = 0.;
    assert!(grown(&f).prickles.is_empty());
    // A life too short for the clock to tell, among more than an integer holds.
    f.traits.form.prickle_density = 1e25;
    f.traits.form.prickle_life = 1e-20;
    assert!(grown(&f).prickles.is_empty());
    // Nor on a shoot, which is a season old.
    f.traits.form.prickle_early = 1.;
    assert!(grown(&f).prickles.is_empty());
    f.traits.form.prickle_early = 0.;
    // A moment's worth would fit, but the place in the count does not.
    f.traits.form.prickle_density = 1e19;
    f.traits.form.prickle_life = 3e-15;
    let refused = skeleton(GrowInput::of(&f).unwrap()).map(|_| ());
    let named = matches!(
        refused,
        Err(crate::Error::Memory {
            store: "prickles",
            needed: u64::MAX
        })
    );
    assert!(named, "{refused:?}");
    f.traits.form.prickle_density = 1e15;
    f.traits.form.prickle_life = 10.;
    let refused = skeleton(GrowInput::of(&f).unwrap())
        .map(|_| ())
        .unwrap_err();
    let named =
        matches!(refused, crate::Error::Memory { store: "prickles", needed } if needed > 1 << 50);
    assert!(named, "{refused:?}");
}

/// A ring without width brings no prickle, and no count is so high that a float
/// skips from one to the next but one.
#[test]
fn a_ring_brings_whole_prickles_or_is_refused() {
    let of = |before, room, from, to| super::places(before, room, from, to).map(|r| r.count());
    assert_eq!(of(10.2, 10.2, 0., 1.).unwrap(), 0);
    assert_eq!(of(10.2, 13.1, 0., 1.).unwrap(), 3);
    let halves = [(0., 0.5), (0.5, 1.)].map(|(a, b)| of(10.2, 13.1, a, b).unwrap());
    assert_eq!(halves.iter().sum::<usize>(), 3);
    let (high, past) = (super::COUNTS, 6.3e16);
    assert_eq!(of(high, high, 0., 1.).unwrap(), 0);
    for (before, room) in [
        (past, past),
        (0., past),
        (0., f64::INFINITY),
        (f64::INFINITY, f64::INFINITY),
    ] {
        let refused = of(before, room, 0., 1.);
        assert!(matches!(
            refused,
            Err(crate::Error::Memory {
                store: "prickles",
                ..
            })
        ));
    }
}

/// Whatever the density and however short the life, the places of a ring are
/// whole numbers, each born within the ring's year, or are refused by name. No
/// place is visited here, so a range may be as long as it likes.
#[test]
fn no_absurd_row_makes_a_place_that_is_none() {
    let (mut held, mut refused) = (0, 0);
    for density in [1e15, 1e18, 1e20, 1e25, 1e30, 1e308] {
        for share in [1e-20, 3e-15, 1e-10, 1e-5, 1.] {
            // The bark of a tenth of a metre of twig, and of trunk.
            for bark in [1e-3, 0.3] {
                let (before, room) = (0.5, 0.5 + density * bark);
                let Ok(places) = super::places(before, room, 1. - share, 1.) else {
                    refused += 1;
                    continue;
                };
                let (first, last) = (*places.start(), *places.end());
                assert!(last as f64 <= super::COUNTS.min(room));
                if first <= last {
                    let born = [first, last].map(|k| (k as f64 - before) / (room - before));
                    assert!(born.iter().all(|b| (0. ..=1.).contains(b)), "{born:?}");
                }
                held += 1;
            }
        }
    }
    assert!(held > 0 && refused > 0, "{held} held, {refused} refused");
}

/// On whole trees the same: each of these bears at most some hundred thousand
/// candidates, or asks for more than any machine has addresses for.
#[test]
fn an_absurd_row_is_refused_or_drawn() {
    let bounded = [
        (1e15, 1e-20),
        (1e15, 3e-15),
        (1e15, 1e-11),
        (1e18, 1e-20),
        (1e18, 3e-15),
        (1e25, 1e-20),
    ];
    let boundless = [(1e30, 3e-15), (1e30, 1.)];
    for (density, life) in bounded.into_iter().chain(boundless) {
        let mut f = bark(density, 12., 1);
        f.traits.form.prickle_life = life;
        match skeleton(GrowInput::of(&f).unwrap()) {
            Ok(grown) => {
                let sound = |p: &super::Prickle| p.size > 0. && p.size.is_finite();
                assert!(grown.tree.prickles.each.iter().all(sound));
                assert!(density < 1e30, "{density} {life}");
            }
            Err(crate::Error::Memory { store, .. }) => assert_eq!(store, "prickles"),
            Err(other) => panic!("{density} {life}: {other:?}"),
        }
    }
}

/// On a fluted trunk too a slanted saw leaves just those whose own bark stays.
#[test]
fn a_slanted_saw_through_flutes_takes_what_its_bark_bore() {
    for (preset, age) in [(Preset::OregonWhiteOak, 30.), (Preset::Telperion, 20.)] {
        let mut f = preset.parameters();
        f.age = age;
        f.traits.form.prickle_density = 1500.;
        let places = |session: &GrowthSession| {
            let thorns = session.drawn_growth(age).unwrap().thorns.unwrap();
            let own = thorns.foliage.instances;
            (0..own.len()).map(|k| own.position(k)).collect::<Vec<_>>()
        };
        let mut session = GrowthSession::begin(f).unwrap();
        session.grow_to(age).unwrap();
        let whole = places(&session);
        let up = [0.6, 0.8, 0.];
        let over = |p: &crate::math::Vec3| up[0] * p.x + up[1] * (p.y - 0.6);
        let slant = Solid::from_world([0.; 3], 0., &[([0., 0.6, 0.], up.map(|c| -c))]);
        session.cut(&slant).unwrap();
        let left = places(&session);
        let worst = left.iter().map(over).fold(f64::MIN, f64::max);
        assert!(
            worst < 0.001,
            "{preset:?}: one stands {worst} m past the face"
        );
        // A writhing trunk is laid anew when it is cut, its bark with it.
        if preset == Preset::Telperion {
            continue;
        }
        // Above the face's middle its high side was the bark of shoots now gone.
        let low = whole.iter().filter(|p| p.y < 0.58 && p.x.hypot(p.z) < 0.5);
        let near = low.filter(|p| (-0.3..-0.001).contains(&over(p)));
        let near: Vec<_> = near.collect();
        let kept = |p: &&&crate::math::Vec3| left.iter().any(|q| q.distance(***p) < 0.004);
        let stay = near.iter().filter(kept).count();
        assert!(near.len() > 40, "{preset:?}: {}", near.len());
        assert_eq!(stay, near.len(), "{preset:?}");
    }
}

/// A rose's cane: a bush of leafy shoots, its prickles `early` its shoots' own.
fn cane(density: f64, early: f64, seed: u32) -> Tree {
    let mut f = bark(density, 6., seed);
    (f.traits.form.prickle_early, f.traits.form.prickle_length) = (early, 0.008);
    grown(&f)
}

/// How many of a tree's prickles stand on its leafy shoots, and on how many
/// square metres of their skin.
fn on_leafy(tree: &Tree) -> (usize, f64) {
    let leafy = |n: usize| n >= tree.crossover && tree.nodes[n].kind == NodeKind::Twig;
    let skin = (1..tree.nodes.len()).filter(|&n| leafy(n)).map(|n| {
        let node = &tree.nodes[n];
        std::f64::consts::PI * (node.start_radius + node.radius) * tree.grown[n]
    });
    let each = tree.prickles.each.iter();
    let count = each.filter(|p| leafy(p.node as usize)).count();
    (count, skin.sum())
}

/// A shoot's skin bears what the row says of it, by degree, and a tree whose
/// prickles are all cork bears none there.
#[test]
fn a_leafy_shoot_bears_the_prickles_of_its_skin() {
    let of = |early: f64| {
        let trees = [1, 2, 3].map(|seed| on_leafy(&cane(1500., early, seed)));
        let (count, skin) = trees.iter().fold((0, 0.), |(a, b), t| (a + t.0, b + t.1));
        count as f64 / skin
    };
    let [none, half, all] = [0., 0.5, 1.].map(of);
    println!("{half} and {all} on a square metre");
    assert_eq!(none, 0.);
    // Its foot, in the wood it leaves, and wood too thin bear none.
    assert!((900.0..1600.).contains(&all), "{all} on a square metre");
    assert!((0.4..0.6).contains(&(half / all)), "{half} of {all}");
}

/// The more of them are the shoot's own, the fewer the later rings bring: a
/// trunk's old bark keeps none of a skin that is long gone.
#[test]
fn later_bark_brings_none_where_all_come_with_the_shoot() {
    let on_trunk = |early: f64| {
        let mut f = bark(300., 30., 3);
        f.traits.form.prickle_early = early;
        let tree = grown(&f);
        let low = |p: &&super::Prickle| {
            let node = &tree.nodes[p.node as usize];
            node.branch == tree.nodes[1].branch && node.position.y < 1.
        };
        tree.prickles.each.iter().filter(low).count()
    };
    let [cork, half, skin] = [0., 0.5, 1.].map(on_trunk);
    assert!(cork > half && half > 0, "{cork}, {half}");
    assert_eq!(skin, 0);
}

/// Those of a shoot's skin move no wood and stand the same in every build.
#[test]
fn a_canes_prickles_repeat_and_move_no_wood() {
    let [bare, a, again, b] = [(0., 1), (1500., 1), (1500., 1), (1500., 2)]
        .map(|(density, seed)| cane(density, 1., seed));
    assert_eq!(bare.nodes, a.nodes);
    assert_eq!(a.prickles, again.prickles);
    let (a, b) = (stand(&a), stand(&b));
    assert!(a.keys().filter(|turn| b.contains_key(turn)).count() * 100 < a.len());
}
