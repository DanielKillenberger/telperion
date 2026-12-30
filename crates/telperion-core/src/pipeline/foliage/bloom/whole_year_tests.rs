//! A renderer that keeps a tree's flowers the whole year reads each one's age
//! in a table and lays it between two days' places. Both against the core's
//! own tree of the day.
use super::{years, *};
use crate::{
    pipeline::{self, grow},
    presets::{by_identity, Preset},
    tree::LimbEnd,
    Family,
};
use std::collections::{BTreeMap, BTreeSet};

const DAY: f64 = 1. / 365.;

fn fruiting() -> BloomParams {
    BloomParams {
        flowering: 1.,
        florets: 1.,
        petal_length: 0.01,
        fruit_set: 1.,
        ovary_expansion: 1.,
        opens: 0.3,
        lasts: 0.05,
        stagger: 0.4,
        fruit_ripening: 0.6,
        fruit_hang: 0.4,
        ..Default::default()
    }
}

fn scaly(persistence: f64) -> BloomParams {
    BloomParams {
        petalody: 1.,
        stamens: 30.,
        stamen_length: 0.02,
        stamen_width: 0.015,
        persistence,
        ..fruiting()
    }
}

fn parts(s: Stage) -> [f64; 5] {
    [s.petals, s.fruit, s.ripe, s.held, s.open]
}

#[test]
fn the_table_reads_as_the_rule_at_every_hour() {
    let within = |ripening: f64, hang: f64, lasts: f64| BloomParams {
        fruit_ripening: ripening,
        fruit_hang: hang,
        lasts,
        ..fruiting()
    };
    for (p, falls) in [
        (within(0.2, 0.08, 0.05), None),
        (within(0.35, 0.45, 0.06), None),
        (within(0.45, 0.04, 0.04), None),
        (within(0.8, 0.2, 1.), None),
        // Its fruit is gone before its petals.
        (within(0.05, 0.04, 1.), None),
        (scaly(0.5), None),
        (scaly(1.), Some(1.)),
        (scaly(2.6), Some(2.)),
        (scaly(2.6), Some(2.6)),
        (scaly(12.), Some(12.)),
    ] {
        let table = p.stages(falls);
        let end = table.stretches.last().map(|s| s.at + s.long).unwrap();
        for hour in 0..((end + 0.05) / DAY * 24.) as usize {
            let age = (hour as f64 + 0.37) * DAY / 24.;
            // One of the next year's flowers is another flower.
            if falls.is_none() && age >= 1. {
                break;
            }
            let (want, got) = (p.stage(age, falls), table.read(age));
            // What is gone falls to the hour, and its colour is not seen.
            assert!(want.fruit < 1e-6 || got.fruit > 0., "{falls:?} {age}");
            assert!(want.fruit > 0. || got.fruit < 1e-9, "{falls:?} {age}");
            if want.fruit.max(want.petals) < 1e-3 {
                assert!(got.fruit.max(got.petals) < 4e-3);
                continue;
            }
            for (a, b) in parts(want).into_iter().zip(parts(got)) {
                assert!((a - b).abs() < 0.003, "{falls:?} {age}: {want:?} {got:?}");
            }
        }
    }
}

/// The plugin keeps one table for each age at which a tree's cones fall.
#[test]
fn the_cones_of_a_tree_fall_at_two_ages_at_most() {
    for tenth in 1..=300 {
        let p = scaly(f64::from(tenth) * 0.1);
        let mut falls = BTreeSet::new();
        for key in 0..100 {
            for last in [0, 1, 3, 9, 40] {
                let end = LimbEnd {
                    node: 0,
                    born: 0,
                    last,
                    key: child(key, 1),
                    share: 1.,
                };
                for stay in (0..60).filter_map(|year| years::stay(&p, &end, year, 0.01)) {
                    falls.insert(stay.falls.to_bits());
                    falls.extend(stay.before.map(|b| b[1].to_bits()));
                }
            }
        }
        assert!(falls.len() <= 2, "{tenth}: {}", falls.len());
    }
}

fn cherry(age: f64, set: impl Fn(&mut BloomParams)) -> Family {
    let mut f = Preset::YoshinoCherry.parameters();
    f.age = age;
    let b = &mut f.bloom;
    (b.fruit_set, b.ovary_expansion) = (0.8, 0.5);
    (b.fruit_ripening, b.fruit_hang) = (0.2, 0.08);
    set(b);
    f
}

fn hanging(b: &mut BloomParams) {
    (b.rachis, b.peduncle, b.florets) = (0.15, 0.2, 16.);
    (b.pedicel, b.spread) = (0.01, 70.);
}

fn forked(b: &mut BloomParams) {
    (b.florets, b.pedicel, b.stalk_branching) = (20., 0.04, 0.85);
    (b.pedicel_variation, b.rachis) = (0.4, 0.);
}

fn pine() -> Family {
    let mut f = by_identity("scots-pine").unwrap();
    f.age = 9.;
    let own = f.bloom;
    f.bloom = BloomParams {
        flowering: 1.,
        persistence: 2.6,
        display_phase: own.display_phase,
        budburst: own.budburst,
        ..scaly(2.6)
    };
    f
}

/// The flowers of a whole year of `f`, and the tree they stand on.
fn whole(f: &Family) -> (Tree, Clusters) {
    let p = &f.applied().bloom;
    let request = pipeline::Request {
        season: Some(p.opens + 0.5 * p.lasts),
        age: Some(f.age),
        full_bloom_phenology: true,
        ..pipeline::Request::drawn()
    };
    let built = pipeline::build(f, request).unwrap();
    (built.skeleton.tree, built.outputs.clusters.unwrap())
}

fn at(p: OrganPlace) -> [Vec3; 2] {
    [p.foot, p.axis].map(|v| Vec3::new(v[0].into(), v[1].into(), v[2].into()))
}

#[test]
fn every_day_of_the_kept_flowers_is_the_cores_own_tree_of_that_day() {
    for (name, f) in [
        ("cherry", cherry(7., |_| ())),
        ("hanging", cherry(7., hanging)),
        ("forked", cherry(7., forked)),
        ("pine", pine()),
    ] {
        let p = f.applied().bloom;
        let (tree, clusters) = whole(&f);
        let mut shown = 0;
        for day in (3..365).step_by(19) {
            let now = f64::from(day) * DAY;
            // The age of the year in which this tree stands on that day.
            let year = f.age.floor() - 1.;
            let age = (0..2).map(|k| year + f64::from(k) + (now - p.phase(0.)).rem_euclid(1.));
            let springs = tree.year.unwrap().age as u32;
            let Some(age) = age.into_iter().find(|a| grow::springs(*a, &p) == springs) else {
                continue;
            };
            let seats: BTreeMap<_, _> = tree.wood_blooms.iter().map(|b| (b.key, b.seat)).collect();
            let mut tree = tree.clone();
            years::place(&mut tree, &p, (Some(now), Some(age)), false).unwrap();
            // They keep the bark they were seated on.
            for bud in &mut tree.wood_blooms {
                bud.seat = seats[&bud.key];
            }
            let day = Clusters::of(&tree, &p, None, &[]).unwrap();
            let day = day.lay(now, Pose::Season).unwrap();
            let mut want = day.matrices.iter().zip(&day.data);
            let places = clusters.places(now).unwrap();
            let whole = clusters.lay(now, Pose::Date).unwrap().matrices;
            let stood = stood(&p, &clusters, (&places, &places), 0.);
            let organs = clusters.years.iter().zip(&places).zip(&stood);
            for (((organ, place), stands), (m, rachis)) in organs.zip(&whole) {
                let Some(opening) = organ.opening.filter(|_| !rachis) else {
                    continue;
                };
                let offset = opening * (p.lasts - p.life());
                let (age, falls) = match organ.stay {
                    Some(stay) => {
                        let aged = clusters.aged(now);
                        let stay = Stay {
                            age: stay.age + aged,
                            ..stay
                        }
                        .of(offset);
                        (stay.age - offset, Some(stay.falls))
                    }
                    None => ((now - p.opens - offset).rem_euclid(1.), None),
                };
                let stage = p.stages(falls).read(age);
                let vigour = f64::from(Vec3::new(m[4].into(), m[5].into(), m[6].into()).length());
                let size = vigour * stage.petals.max(stage.fruit * organ.sets);
                // The table's own error may carry a speck over the least size.
                if (size - LEAST).abs() < 0.004 {
                    continue;
                }
                if size < LEAST {
                    continue;
                }
                let ([_, axis], stands) = (at(*place), *stands);
                let way = |m: &[f32; 16], i: usize| {
                    Vec3::new(m[i].into(), m[i + 1].into(), m[i + 2].into())
                };
                let ((m, _), _) = want
                    .find(|((w, r), _)| {
                        let near = way(w, 12).distance(stands) < 1e-3;
                        !r && near && way(w, 4).normalized().distance(axis) < 1e-3
                    })
                    .unwrap_or_else(|| panic!("{name} {now}: none at {stands:?}"));
                // A forking stalk is drawn as large as the largest it bears.
                let off = (way(m, 4).length() - size).abs();
                assert!(off < 0.004 || p.forks(), "{name} {now}: {size}");
                shown += 1;
            }
        }
        assert!(shown > 300, "{name}: {shown}");
    }
}

/// Two placements are this far apart, and what hangs between them lies `t` of
/// the way: the shader's own rule (`TelperionFruit.ush`).
const STEP: f64 = 3. * DAY;

fn between(a: OrganPlace, b: OrganPlace, t: f64) -> [Vec3; 2] {
    let ([from, was], [to, is]) = (at(a), at(b));
    [from.lerp(to, t), was.lerp(is, t).normalized()]
}

/// Where every flower stands `t` of the way from one day's places to another's:
/// its foot on the axis as that is drawn then.
fn stood(
    p: &BloomParams,
    c: &Clusters,
    (a, b): (&[OrganPlace], &[OrganPlace]),
    t: f64,
) -> Vec<Vec3> {
    let mut drawn: Option<(Vec3, Axis, f64)> = None;
    let mut out: Vec<_> = (0..a.len())
        .rev()
        .map(|i| {
            let [mut foot, way] = between(a[i], b[i], t);
            let share = f64::from(a[i].share) + f64::from(b[i].share - a[i].share) * t;
            if c.years[i].opening.is_none() {
                drawn = Some((foot, Axis::laid(foot, way, p), share));
                return foot;
            }
            if let Some((seat, axis, share)) = &drawn {
                foot = foot + seat.lerp(axis.at(c.years[i].along).0, *share);
            }
            foot + way * (p.pedicel * share)
        })
        .collect();
    out.reverse();
    out
}

/// Between two days' places nothing hangs beside its axis, nothing goes
/// astray, and nothing jumps.
#[test]
fn fruit_laid_between_two_days_hangs_where_the_core_hangs_it() {
    for (name, f, share) in [
        ("hanging", cherry(7., hanging), 0.02),
        ("cherry", cherry(7., |_| ()), 0.01),
    ] {
        let p = f.applied().bloom;
        let (_, clusters) = whole(&f);
        let (mut off, mut most, mut seen, mut astray) = (0.0_f64, 0.0_f64, 0, 0);
        let places = |k: f64| clusters.places(p.opens + k * STEP).unwrap();
        let mut last = places(0.);
        for k in 0..121 {
            let (next, middle) = (places(f64::from(k) + 1.), places(f64::from(k) + 0.5));
            let laid = stood(&p, &clusters, (&last, &next), 0.5);
            let own = stood(&p, &clusters, (&middle, &middle), 0.);
            let from = stood(&p, &clusters, (&last, &last), 0.);
            for (i, organ) in clusters.years.iter().enumerate() {
                let Some(opening) = organ.opening else {
                    continue;
                };
                if p.axis() > 0. {
                    off = off.max(at(last[i])[0].length());
                }
                most = most.max(from[i].distance(laid[i]) / 1.5);
                let age = (f64::from(k) + 0.5) * STEP - opening * (p.lasts - p.life());
                let fruit = p.stage(age.rem_euclid(1.), None).fruit * organ.sets;
                if fruit > 0.5 {
                    let wide = 2. * p.petal_length * p.ovary_expansion * fruit;
                    seen += 1;
                    astray += usize::from(laid[i].distance(own[i]) > wide / 3.);
                }
            }
            last = next;
        }
        println!(
            "{name}: feet {:.3} mm off the axis, {:.1} mm a day at most, {astray} of {seen} astray",
            off * 1e3,
            most * 1e3
        );
        assert!(off < 0.5 * p.pedicel_width, "{name}: {off}");
        assert!(
            astray as f64 <= share * seen as f64 && seen > 200,
            "{name}: {astray} of {seen}"
        );
    }
}
