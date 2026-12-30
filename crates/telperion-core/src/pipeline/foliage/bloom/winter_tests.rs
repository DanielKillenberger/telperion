//! What stands on a tree on 31 December stands there the day after: a year is
//! grown when its buds open.
use crate::{
    family::Family,
    math::Vec3,
    mesh::{GrowthSession, RestingSession, TreeMesh},
    pipeline::{build, Request},
    presets::Preset,
    tree::{NodeKind, Tree},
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
#[test]
fn fruit_hangs_in_spring_where_it_hung_in_autumn() {
    for (preset, years, lateral) in [
        (Preset::NorwaySpruce, 12., 0.15),
        (Preset::NorwaySpruce, 24., 0.),
        (Preset::ScotsPine, 24., 0.15),
        (Preset::YoshinoCherry, 24., 0.15),
        (Preset::SilverBirch, 24., 0.15),
    ] {
        let at = |age, phase| {
            let mut f = fruiting(preset, age, phase);
            (f.bloom.opens, f.bloom.lateral_flowering) = (0.45, lateral);
            f
        };
        let (eve, _) = grown(&at(years, EVE));
        for phase in [0.24, 0.44] {
            let (spring, _) = grown(&at(years + 1., phase));
            let (had, has) = (tips(&eve), tips(&spring));
            let known = has.iter().filter_map(|(k, at)| Some((*at, *had.get(k)?)));
            let mut off: Vec<f64> = known.map(|(a, b)| (a - b).length()).collect();
            off.sort_by(f64::total_cmp);
            let (kept, half, all) = (off.len(), off[off.len() / 2], off[off.len() - 1]);
            println!(
                "{preset:?} {years} at {phase}: {kept} of {} tips, moved {half:.3} m, at most {all:.3}",
                had.len()
            );
            assert!(kept * 100 > had.len() * 92 && (has.len() - kept) * 60 < kept);
            assert!(half < 0.04);
            let (had, has) = (wood(&eve), wood(&spring));
            assert!(has.len() * 100 >= had.len() * 92);
            assert!(has.difference(&had).count() * 100 <= had.len());
        }
        // This year's flowers open on this year's shoots, as they did.
        let (summer, _) = grown(&at(years + 1., 0.46));
        let new = tips(&summer);
        assert!(new.keys().filter(|k| !tips(&eve).contains_key(k)).count() * 2 > new.len());
    }
}

/// The day after its buds open a tree stands as high as the day before, though
/// what its limbs' twigs grow by is another: their light, their leaf and their
/// wood, and whether they end. A limb may bend a little under what grows on it,
/// so 2 of 100 trees may stand lower by more than 0.3 %, and none by 2 %.
#[test]
fn a_young_tree_keeps_its_height_when_its_buds_open() {
    let lost = |preset: Preset, age: f64, seed: u32| {
        let mut f = preset.parameters();
        (f.age, f.skeleton.seed) = (age, seed);
        let opens = age - 1.
            + (crate::pipeline::grow::opening(&f.bloom) - f.bloom.phase(0.)).rem_euclid(1.);
        let mut session = GrowthSession::begin(f).unwrap();
        let mut top = |at: f64| {
            let years = session.grow_to(at).unwrap();
            (years, session.drawn(at).unwrap().bounds.max.y)
        };
        let [winter, spring] = [opens - 0.01, opens + 0.001].map(&mut top);
        assert_eq!(winter.0 + 1, spring.0);
        1. - spring.1 / winter.1
    };
    let mut all = Vec::new();
    for preset in [
        Preset::OregonWhiteOak,
        Preset::SilverBirch,
        Preset::NorwaySpruce,
        Preset::EuropeanBeech,
    ] {
        for age in [1., 2., 4.] {
            all.extend((0..48).map(|seed| (lost(preset, age, seed), preset, age, seed)));
        }
    }
    let trees = all.len();
    all.retain(|tree| tree.0 > 0.003);
    println!("{} of {trees}: {all:?}", all.len());
    assert!(all.len() * 100 <= trees * 2);
    assert!(all.iter().all(|tree| tree.0 < 0.02));
}

struct Run {
    long: f64,
    wide: f64,
    flowers: bool,
    /// Whether it stands on a limb, and not on another twig.
    primary: bool,
}

/// Every run of twig wood by the key it begins with.
fn runs(tree: &Tree) -> BTreeMap<u64, Run> {
    let blooms: BTreeSet<u32> = tree.blooms.iter().map(|b| b.node).collect();
    let (mut first, mut runs) = (BTreeMap::new(), BTreeMap::new());
    let twigs = (0..)
        .zip(&tree.nodes)
        .filter(|(_, n)| n.kind == NodeKind::Twig);
    for (i, node) in twigs {
        let foot = &tree.nodes[node.parent.unwrap() as usize];
        let key = *first
            .entry(node.branch)
            .or_insert(node.identity.birth_order());
        let run = runs.entry(key).or_insert(Run {
            long: 0.,
            wide: node.start_radius,
            flowers: false,
            primary: foot.kind != NodeKind::Twig,
        });
        run.long += (node.position - foot.position).length();
        run.flowers |= blooms.contains(&i);
    }
    runs
}

/// The buds open and the light, the crown's width, the way of its limbs and
/// their age are others: a twig that still bears its fruit is the same twig, as
/// long and as thick as it was in autumn, and so is every fork off it.
#[test]
fn a_twig_with_fruit_is_as_long_in_spring_as_in_autumn() {
    for (preset, years, lateral, ages) in [
        (Preset::NorwaySpruce, 12., 0.15, 0.),
        (Preset::NorwaySpruce, 24., 0., 0.),
        (Preset::SilverBirch, 12., 0.15, 0.),
        (Preset::SilverBirch, 12., 0.15, 0.02),
        (Preset::YoshinoCherry, 24., 0.15, 0.),
        (Preset::EuropeanBeech, 12., 0., 0.),
    ] {
        let at = |age, phase| {
            let mut f = fruiting(preset, age, phase);
            (f.bloom.opens, f.bloom.lateral_flowering) = (0.45, lateral);
            f.traits.form.pa_aging_rate += ages;
            runs(&grown(&f).0)
        };
        let had = at(years, EVE);
        for phase in [0.24, 0.44] {
            let has = at(years + 1., phase);
            // Along its shoots a tree may flower on any limb, else at its ends.
            let bears = |run: &Run| lateral > 0. || run.flowers;
            let before = had.values().filter(|run| bears(run)).count();
            let both = had.iter().filter(|(_, run)| bears(run));
            let both = both.filter_map(|(key, a)| Some((a, has.get(key)?)));
            let (mut kept, mut long, mut wide) = (0, [0_f64; 2], 0_f64);
            for (a, b) in both {
                kept += 1;
                let long = &mut long[usize::from(!a.primary)];
                *long = long.max((b.long / a.long - 1.).abs());
                wide = wide.max((b.wide / a.wide - 1.).abs());
            }
            println!("{preset:?} {years} at {phase}: {kept} of {before}, longer by {long:.7?}, wider by {wide:.7}");
            assert!(kept > 50 && kept * 100 > before * 85);
            assert!(long[0].max(long[1]).max(wide) < 1e-6);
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

/// A forest grows its trees year by year and draws each on its birthday: they
/// are the trees grown at once, and remember a summer only where that day is in
/// spring.
#[test]
fn a_stepped_tree_remembers_what_its_birthday_needs() {
    for (phase, spring) in [(0.5, false), (0.3, true)] {
        let mut f = Preset::SilverBirch.parameters();
        (f.age, f.bloom.display_phase, f.bloom.season_advance) = (9., phase, 0.);
        let mut stepped = GrowthSession::begin(f.clone()).unwrap();
        for year in 1..=9 {
            stepped.step_to(f64::from(year)).unwrap();
        }
        let mut once = GrowthSession::begin(f.clone()).unwrap();
        once.grow_to(9.).unwrap();
        let [a, b] = [&stepped, &once].map(|tree| tree.drawn(9.).unwrap());
        assert_eq!(a.curve, b.curve);
        assert_eq!(a.curve, grown(&f).1.curve);
        // The day its new shoots are half out.
        let half = 9. - (phase - 0.3) - 0.01;
        assert!(once.drawn(half).is_ok());
        assert_eq!(stepped.drawn(half).is_ok(), spring);
    }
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
