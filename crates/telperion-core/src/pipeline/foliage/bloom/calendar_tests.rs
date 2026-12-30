//! Which year it is: a tree played through its years, one built at a whole age
//! and what hangs on either count the same springs and the same flowers.
use super::winter_tests::{fruiting, grown, organs, shape, tips};
use crate::{
    family::Family,
    foliage::BloomParams,
    mesh::GrowthSession,
    pipeline::{
        grow::{self, SeasonPose},
        Detail,
    },
    presets::Preset,
    tree::Tree,
};
use std::collections::BTreeMap;

/// The tree of `session` at `at`, grown on to it.
fn stands(session: &mut GrowthSession, at: f64) -> Tree {
    session.grow_to(at).unwrap();
    let season = session.season_pose(at).unwrap();
    session.placed(at, season, Detail::FULL, 0.).unwrap().0
}

/// The year of its life a tree is in at the age `at`: the whole age of one
/// built for that date.
fn calendar_year(at: f64, p: &BloomParams) -> f64 {
    at.floor() + f64::from(u8::from(p.phase(at) < p.phase(0.)))
}

/// How old each cone on a limb's end is, by its key.
fn cones(tree: &Tree) -> BTreeMap<u64, f64> {
    let stays = tree.wood_blooms.iter();
    let of = stays.filter_map(|b| Some((b.key, b.stay?.age)));
    of.collect()
}

fn birthday(display: f64, advance: f64) -> Family {
    let mut f = fruiting(Preset::NorwaySpruce, 12., display);
    f.bloom.season_advance = advance;
    f
}

/// A birthday in winter: its last year plays to its end, the tree built then.
#[test]
fn a_year_plays_to_a_birthday_in_winter() {
    for (display, advance) in [(0.5, 0.5), (0., 0.), (0.1, 0.), (0.5, 0.)] {
        let f = birthday(display, advance);
        let mut session = GrowthSession::begin(f.clone()).unwrap();
        for month in 1..=12 {
            let at = 11. + f64::from(month) / 12.;
            session.grow_to(at).unwrap();
            let drawn = session.drawn(at);
            assert!(drawn.is_ok(), "{display} {advance}: refused at {at}");
        }
        let (last, once) = (session.drawn(12.).unwrap(), grown(&f).1);
        assert!(shape(&last) == shape(&once) && organs(&last) == organs(&once));
        assert_eq!(session.age(), 12);
    }
}

/// An age past every horizon is refused by name, up to the last year a count
/// can hold and beyond it.
#[test]
fn an_age_no_tree_reaches_is_refused() {
    let mut session = GrowthSession::begin(birthday(0.5, 0.)).unwrap();
    for at in [12.75, 4294967295.75, 1e300, f64::INFINITY, f64::NAN] {
        let refused = [session.grow_to(at).err(), session.drawn(at).err()];
        for error in refused {
            let named = matches!(error, Some(crate::Error::InvalidValue { field: "age", .. }));
            assert!(named, "{at}: {error:?}");
        }
        assert_eq!(session.committed(), 0);
    }
}

/// A birthday while the shoots lengthen: they go on from there.
#[test]
fn shoots_go_on_lengthening_over_a_birthday() {
    let mut session = GrowthSession::begin(birthday(0.3, 0.)).unwrap();
    let long = [9.999, 10., 10.001].map(|at| {
        session.grow_to(at).unwrap();
        session.season_pose(at).unwrap().shoot_elong
    });
    assert!((0.35..0.5).contains(&long[1]), "{long:?}");
    assert!((long[0] - long[2]).abs() < 0.03, "{long:?}");
}

/// A cone's age is the time since its flower, whichever way the tree is asked
/// for, and no bud burst adds a year to it.
#[test]
fn a_cone_counts_its_years_from_its_flower() {
    let lasting = |age, display| {
        let mut f = fruiting(Preset::NorwaySpruce, age, display);
        (f.bloom.opens, f.bloom.persistence) = (0.45, 3.);
        f
    };
    let mut session = GrowthSession::begin(lasting(12., 0.5)).unwrap();
    let mut last: Option<BTreeMap<u64, f64>> = None;
    for at in [10.7, 10.72, 10.74, 10.75, 10.94, 10.96, 11., 11.2] {
        let played = cones(&stands(&mut session, at));
        assert!(played.len() > 100);
        let year = (at + 0.5_f64).floor();
        let built = cones(&grown(&lasting(year, at + 0.5 - year)).0);
        assert_eq!(played.len(), built.len(), "{at}");
        for (key, age) in &played {
            assert!(
                (age - built[key]).abs() < 1e-9,
                "{at}: {age} {}",
                built[key]
            );
            // A tip bears its next once the last is gone: that one is new.
            let was = last.as_ref().and_then(|last| last.get(key));
            let grew = was.map_or(0., |was| age - was);
            assert!(grew < 0.25, "{at}: one of {age} was {was:?}");
        }
        last = Some(played);
    }
}

/// Fruit that falls just after the buds open hangs on until then.
#[test]
fn fruit_outlasts_the_very_first_days_of_spring() {
    let at = |age, display| {
        let mut f = fruiting(Preset::NorwaySpruce, age, display);
        let b = &mut f.bloom;
        (b.opens, b.fruit_ripening, b.fruit_hang) = (0.239, 0.95, 0.05);
        f
    };
    let (eve, spring) = (grown(&at(12., 0.999)).0, grown(&at(13., 0.232)).0);
    let (had, has) = (tips(&eve), tips(&spring));
    let kept = has.keys().filter(|key| had.contains_key(key)).count();
    assert!(kept * 100 > had.len() * 92, "{kept} of {}", had.len());
}

/// Every calendar these rows can set, over three years in small steps: springs
/// come one at a time, wood and flowers age as time goes, shoots lengthen
/// without a jump, and a tree built at that date has as many springs.
#[test]
fn time_only_goes_on() {
    let step = 1. / 128.;
    let base = birthday(0., 0.).bloom;
    let mut seen = 0;
    for display_phase in [0., 0.125, 0.23, 0.25, 0.3, 0.42, 0.5, 0.75, 0.95, 1.] {
        for season_advance in [0., 0.2, 0.5, 0.77, 1.] {
            for budburst in [0.12, 0.2, 0.26, 0.38] {
                for opens in [0., 0.1, 0.239, 0.45, 0.8, 1.] {
                    let p = BloomParams {
                        display_phase,
                        season_advance,
                        budburst,
                        opens,
                        ..base
                    };
                    let what = format!("{display_phase} {season_advance} {budburst} {opens}");
                    let state = |at: f64| {
                        let (now, springs) = (p.phase(at), grow::springs(at, &p));
                        let pose = SeasonPose::annual(at, &p, 1., true);
                        let since = (now - p.opens).rem_euclid(1.);
                        let flower = grow::flowered(springs, &p, now) as f64 + since;
                        (springs, pose, f64::from(springs) + pose.passed, flower)
                    };
                    let mut last = state(4.);
                    for k in 1..=384 {
                        let at = 4. + f64::from(k) * step;
                        let next = state(at);
                        let (springs, pose, wood, flower) = next;
                        let grew = springs.checked_sub(last.0);
                        assert!(grew.is_some_and(|n| n < 2), "{what}: {at}");
                        assert!((wood - last.2 - step).abs() < 1e-9, "{what}: {at}");
                        assert!((flower - last.3 - step).abs() < 1e-9, "{what}: {at}");
                        assert!((0. ..=2.).contains(&pose.passed), "{what}: {at}");
                        let longer = pose.shoot_elong - last.1.shoot_elong;
                        let burst = grew == Some(1);
                        assert!(burst || longer.abs() < 0.07, "{what}: {at} {longer}");
                        assert_eq!(burst, longer < 0., "{what}: {at}");
                        let built = BloomParams {
                            display_phase: p.phase(at),
                            season_advance: 0.,
                            ..p
                        };
                        let year = calendar_year(at, &p);
                        assert_eq!(grow::springs(year, &built), springs, "{what}: {at}");
                        last = next;
                        seen += 1;
                    }
                }
            }
        }
    }
    assert_eq!(seen, 10 * 5 * 4 * 6 * 384);
}

/// A young tree played through two years at many calendars: no date is
/// refused, and each shows the tree built for that date alone.
#[test]
fn a_tree_played_to_a_date_is_the_tree_built_for_it() {
    let mut bore = 0;
    for (display, advance) in [
        (0., 0.),
        (0.2, 0.),
        (0.3, 0.),
        (0.5, 0.5),
        (0.4, 0.35),
        (1., 0.9),
    ] {
        for (budburst, opens) in [(0.12, 0.45), (0.26, 0.2), (0.26, 0.45), (0.38, 0.8)] {
            let made = |age: f64, display: f64, advance: f64| {
                let mut f = fruiting(Preset::NorwaySpruce, age, display);
                f.bloom.season_advance = advance;
                (f.bloom.budburst, f.bloom.opens) = (budburst, opens);
                f.bloom.persistence = 2.5;
                f
            };
            let mut session = GrowthSession::begin(made(7., display, advance)).unwrap();
            let bloom = session.family().bloom;
            for k in 1..=11 {
                let at = 5. + f64::from(k) / 5.5;
                let what = format!("{display} {advance} {budburst} {opens}: {at}");
                session.grow_to(at).unwrap();
                let played = session
                    .drawn(at)
                    .unwrap_or_else(|e| panic!("{what}: {e:?}"));
                let now = bloom.phase(at);
                let year = calendar_year(at, &bloom);
                let (_, built) = grown(&made(year, now, 0.));
                assert!(shape(&played) == shape(&built), "{what}: the wood");
                assert!(organs(&played) == organs(&built), "{what}: the fruit");
                bore += u32::from(organs(&played) > 0);
                let leaves = |m: &crate::mesh::TreeMesh| m.foliage.instances.len();
                assert_eq!(leaves(&played), leaves(&built), "{what}");
            }
        }
    }
    assert!(bore > 100, "{bore}");
}
