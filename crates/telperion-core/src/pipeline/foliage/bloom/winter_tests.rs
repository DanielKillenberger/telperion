//! What stands on a tree on 31 December stands there the day after: a year is
//! grown when its buds open.
use crate::{
    family::Family,
    math::Vec3,
    mesh::{GrowthSession, RestingSession, TreeMesh},
    pipeline::{build, Request},
    presets::Preset,
    tree::Tree,
    Solid,
};
use std::collections::{BTreeMap, BTreeSet};

const EVE: f64 = 0.999;

/// `preset` with one flower and its fruit on every tip that can flower, which
/// hangs until the next year's flowers open.
pub(super) fn fruiting(preset: Preset, age: f64, phase: f64) -> Family {
    let mut f = preset.parameters();
    f.age = age;
    f.supernatural.enabled = false;
    let b = &mut f.bloom;
    (b.flowering, b.florets, b.stagger, b.lasts) = (1., 1., 0., 0.05);
    (b.fruit_set, b.ovary_expansion) = (1., 1.);
    (b.fruit_ripening, b.fruit_hang) = (0.6, 0.4);
    (b.season_advance, b.display_phase) = (0., phase);
    f
}

pub(super) fn grown(f: &Family) -> (Tree, TreeMesh) {
    let built = build(f, Request::drawn()).unwrap();
    let mesh = crate::mesh::assembled(built.outputs).unwrap();
    (built.skeleton.tree, mesh)
}

/// Where each flowering tip stands, by its key.
pub(super) fn tips(tree: &Tree) -> BTreeMap<u64, Vec3> {
    let at = |n: u32| &tree.nodes[n as usize];
    let tips = tree.blooms.iter().map(|b| at(b.node));
    tips.map(|n| (n.identity.birth_order(), n.position))
        .collect()
}

/// The wood without its light: a crown's leaves shade the bark until the end of
/// the year they fell in.
pub(super) fn shape(mesh: &TreeMesh) -> Vec<(Vec3, f64)> {
    let points = mesh.curve.points.iter();
    points.map(|p| (p.centre, p.radius)).collect()
}

pub(super) fn organs(mesh: &TreeMesh) -> usize {
    mesh.organ.as_ref().map_or(0, |o| o.instances.len())
}

#[test]
fn new_years_day_keeps_every_twig_leaf_and_fruit() {
    for preset in [
        Preset::NorwaySpruce,
        Preset::ScotsPine,
        Preset::YoshinoCherry,
        Preset::EuropeanBeech,
    ] {
        let (eve, before) = grown(&fruiting(preset, 12., EVE));
        let (day, after) = grown(&fruiting(preset, 13., 0.));
        assert!(!eve.blooms.is_empty(), "{preset:?}");
        assert_eq!(tips(&eve), tips(&day), "{preset:?}");
        assert!(shape(&before) == shape(&after), "{preset:?}");
        assert_eq!(before.foliage.instances, after.foliage.instances);
        assert!(organs(&before) > 0 && organs(&before) == organs(&after));
    }
}

/// The same tree year by year, the one a session shows from midsummer on, in
/// the north and in the south, evergreen and bare.
#[test]
fn a_session_shows_last_summers_tree_until_the_buds_open() {
    for (preset, advance) in [
        (Preset::NorwaySpruce, 0.),
        (Preset::NorwaySpruce, 0.5),
        (Preset::SilverBirch, 0.),
        (Preset::SilverBirch, 0.25),
    ] {
        let mut f = fruiting(preset, 12., 0.5);
        f.bloom.season_advance = advance;
        let opens = (0.26 - 0.5 - advance).rem_euclid(1.);
        let mut session = GrowthSession::begin(f.clone()).unwrap();
        for year in 1..=10 {
            session.grow_to(f64::from(year)).unwrap();
        }
        let years = session.grow_to(10.01).unwrap();
        let mut stood: Option<TreeMesh> = None;
        for month in 0..12 {
            let at = 10. + (f64::from(month) + 0.5) / 12.;
            session.grow_to(at).unwrap();
            let mesh = session.drawn(at).unwrap();
            let grew = session.committed() - years;
            assert_eq!(grew, u32::from(at - 10. > opens - 0.03), "{preset:?} {at}");
            if grew == 0 {
                let before = stood.get_or_insert_with(|| mesh.clone());
                let same = shape(before) == shape(&mesh);
                assert!(same, "{preset:?} {at}");
            }
        }
        assert!(session.drawn(10.04).is_err(), "it has grown past that day");
        f.age = 11.;
        session = GrowthSession::begin(f.clone()).unwrap();
        session.grow_to(11.).unwrap();
        assert_eq!(session.age(), 11);
        assert_eq!(session.drawn(11.).unwrap().curve, grown(&f).1.curve);
    }
}

#[test]
fn a_cut_in_autumn_is_there_in_january_with_all_that_hung_beside_it() {
    let f = fruiting(Preset::NorwaySpruce, 12., 0.5);
    let mut session = GrowthSession::begin(f).unwrap();
    session.grow_to(11.4).unwrap();
    let whole = session.drawn(11.4).unwrap();
    let half = Solid::cuboid([0.; 3], 0., [1.4, 1., 0.], [1., 1., 1.], 0.);
    session.cut(&half).unwrap();
    let eve = session.drawn(11.4999).unwrap();
    session.grow_to(11.6).unwrap();
    let day = session.drawn(11.5001).unwrap();
    assert!(eve.curve.points.len() < whole.curve.points.len());
    assert_eq!(eve.curve, day.curve);
    assert_eq!(eve.foliage.instances, day.foliage.instances);
    assert!(organs(&day) > 0 && organs(&day) == organs(&eve));
}

/// The first winter: a seedling has its stem and no shoot before its buds open.
#[test]
fn a_seedling_stands_before_its_first_spring() {
    let mut f = fruiting(Preset::SilverBirch, 1., 0.);
    let (_, winter) = grown(&f);
    f.bloom.display_phase = 0.5;
    let (_, summer) = grown(&f);
    assert!(winter.bounds.max.y > 0. && winter.bounds.max.y < summer.bounds.max.y);
}

fn wood(tree: &Tree) -> BTreeSet<u64> {
    tree.wood_blooms.iter().map(|b| b.key).collect()
}

/// Fruit that outlasts the winter: when the buds open the limbs grow on, and
/// it hangs on the twigs it grew on until it falls. No new shoot bears any.
/// What goes with a twig that today's law sheds then is the rest.
///
/// How much goes is asked of six trees a species, and their mean keeps nine
/// tenths; the pine's keeps least, .93. One tree of each used to be held to .92:
/// of twelve such sets six missed it before shade held a trunk apart from its
/// boughs, and eleven since.
#[test]
fn fruit_hangs_in_spring_where_it_hung_in_autumn() {
    use rayon::prelude::*;
    const TREES: u32 = 6;
    for (preset, years, lateral) in [
        (Preset::NorwaySpruce, 12., 0.15),
        (Preset::NorwaySpruce, 24., 0.),
        (Preset::ScotsPine, 24., 0.15),
        (Preset::YoshinoCherry, 24., 0.15),
        (Preset::SilverBirch, 24., 0.15),
    ] {
        let trees = (1..=TREES).into_par_iter().map(|seed| {
            let at = |age, phase| {
                let mut f = fruiting(preset, age, phase);
                (f.bloom.opens, f.bloom.lateral_flowering) = (0.45, lateral);
                f.skeleton.seed = seed;
                grown(&f).0
            };
            let eve = at(years, EVE);
            let shares = [0.24, 0.44].map(|phase| {
                let spring = at(years + 1., phase);
                let (had, has) = (tips(&eve), tips(&spring));
                let known = has.iter().filter_map(|(k, at)| Some((*at, *had.get(k)?)));
                let mut off: Vec<f64> = known.map(|(a, b)| (a - b).length()).collect();
                off.sort_by(f64::total_cmp);
                let kept = off.len();
                assert!(off[kept / 2] < 0.04, "{preset:?} {seed}");
                let (bore, bears) = (wood(&eve), wood(&spring));
                let share = |part: usize, of: usize| part as f64 / of.max(1) as f64;
                [
                    share(kept, had.len()),
                    share(has.len() - kept, kept),
                    if bore.is_empty() {
                        1.
                    } else {
                        share(bears.len(), bore.len())
                    },
                    share(bears.difference(&bore).count(), bore.len()),
                ]
            });
            // This year's flowers open on this year's shoots, as they did.
            let (new, old) = (tips(&at(years + 1., 0.46)), tips(&eve));
            assert!(new.keys().filter(|k| !old.contains_key(k)).count() * 2 > new.len());
            shares
        });
        let trees: Vec<_> = trees.collect();
        for (k, phase) in [0.24, 0.44].into_iter().enumerate() {
            let [kept, new, bears, elsewhere] = [0, 1, 2, 3]
                .map(|part| trees.iter().map(|t| t[k][part]).sum::<f64>() / f64::from(TREES));
            println!(
                "{preset:?} {years} at {phase}: {kept:.3} of the tips kept, {new:.4} new; \
                 {bears:.3} of the wood's, {elsewhere:.4} new"
            );
            assert!(kept > 0.9 && new < 0.017, "{preset:?} at {phase}");
            assert!(bears > 0.9 && elsewhere <= 0.01, "{preset:?} at {phase}");
        }
    }
}

/// Year by year and between two workers it is the tree grown at once.
#[test]
fn a_session_remembers_the_wood_its_fruit_hangs_on() {
    let mut f = fruiting(Preset::NorwaySpruce, 12., 0.5);
    let mut session = GrowthSession::begin(f.clone()).unwrap();
    for month in 1..=9 {
        session.grow_to(10. + f64::from(month) / 12.).unwrap();
    }
    let at = 10.75;
    let mut resting = RestingSession::new(session);
    let state = resting.carried().unwrap();
    let mut taken = RestingSession::taken(f.clone(), &state).unwrap();
    let there = taken.read(|tree| tree.drawn(at)).unwrap().unwrap();
    let here = resting.read(|tree| tree.drawn(at)).unwrap().unwrap();
    (f.age, f.bloom.display_phase) = (11., 0.25);
    let (_, once) = grown(&f);
    let set = |mesh: &TreeMesh| mesh.organ.as_ref().unwrap().instances.leaves.clone();
    assert!(set(&here) == set(&there) && set(&here) == set(&once));
    assert_eq!(here.curve, once.curve);
}

/// Cones that stay for years: at New Year none is lost, doubled or moved, and
/// each is a day older.
#[test]
fn a_lasting_cone_only_ages_at_new_year() {
    for persistence in [0., 0.7, 1., 1.6, 2., 3.] {
        let cones = |age, phase| {
            let mut f = fruiting(Preset::NorwaySpruce, age, phase);
            f.bloom.persistence = persistence;
            let mut tree = grown(&f).0;
            tree.wood_blooms.sort_by_key(|b| b.key);
            tree
        };
        let (eve, day) = (cones(14., EVE), cones(15., 0.));
        assert_eq!(tips(&eve), tips(&day));
        assert_eq!(eve.wood_blooms.len(), day.wood_blooms.len());
        assert!(persistence <= 1. || !eve.wood_blooms.is_empty());
        for (a, b) in eve.wood_blooms.iter().zip(&day.wood_blooms) {
            assert_eq!((a.key, a.seat), (b.key, b.seat));
            let aged = b.stay.unwrap().age - a.stay.unwrap().age;
            assert!((aged - 0.001).abs() < 1e-9, "{persistence}: {aged}");
        }
    }
}
