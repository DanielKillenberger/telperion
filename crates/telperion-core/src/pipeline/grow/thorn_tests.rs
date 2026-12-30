//! What hardening does to a shoot, by degree and through a year.
use super::super::twigs::bend;
use super::*;
use crate::over_seeds::over_seeds;
use crate::{
    mesh::GrowthSession,
    pipeline::{skeleton, GrowInput},
    presets::{Family, Preset},
    tree::Node,
};
use std::collections::HashSet;

fn shrub(hardening: f64) -> Family {
    let mut f = Preset::EuropeanBeech.parameters();
    f.age = 8.;
    let t = &mut f.traits.form;
    t.height_scale = 4.;
    t.shoot_max_m = 0.3;
    t.shoot_hardening = hardening;
    f
}

fn grown(f: &Family) -> Tree {
    skeleton(GrowInput::of(f).unwrap()).unwrap().tree
}

/// The shoots of a tree, its points, their bare wood and all the wood of
/// its twigs, in metres.
struct Twigs {
    shoots: usize,
    points: usize,
    bare: f64,
    wood: f64,
}

fn twigs(tree: &Tree) -> Twigs {
    let mut out = Twigs {
        shoots: 0,
        points: 0,
        bare: 0.,
        wood: 0.,
    };
    let carried = tree.carried.as_ref().unwrap();
    let spans = carried.bearers.iter().flat_map(|b| &b.spans);
    let leafy: HashSet<u32> = spans.map(|s| s.node).collect();
    let side = |n: &&Node| n.shoot.bud_fate == BudFate::Lateral;
    let forked: HashSet<u32> = tree
        .nodes
        .iter()
        .filter(side)
        .filter_map(|n| n.parent)
        .collect();
    for (i, n) in tree.nodes.iter().enumerate() {
        if n.kind != NodeKind::Twig {
            continue;
        }
        out.shoots += usize::from(n.shoot.bud_fate == BudFate::Lateral);
        out.wood += tree.grown[i];
        // No living tip is this thin.
        if n.radius < 0.000_29 {
            let i = i as u32;
            assert!(!forked.contains(&i), "a shoot leaves the thorn {i}");
            assert!(!leafy.contains(&i), "the thorn {i} bears leaf");
            out.points += 1;
            out.bare += tree.grown[i as usize];
        }
    }
    out
}

#[test]
fn at_nought_a_thorn_s_length_changes_nothing() {
    let mut f = shrub(0.);
    let plain = grown(&f);
    f.traits.form.thorn_length = 0.2;
    let other = grown(&f);
    assert!(plain.nodes == other.nodes);
    assert_eq!(twigs(&plain).points, 0);
}

#[test]
fn a_short_shoot_hardens_before_a_long_one() {
    let mut t = shrub(0.4).traits.to_traits();
    t.thorn_length = 0.02;
    let hard = [0.02, 0.05, 0.1, 0.5].map(|len| t.hardens(len));
    assert!(hard.windows(2).all(|w| w[0] >= w[1]), "{hard:?}");
    assert!(hard[0] > 0. && hard[3] == 0., "{hard:?}");
    for len in [0.01, 0.1, 1., 3.] {
        t.shoot_hardening = 1.;
        assert_eq!(t.hardens(len), 1.);
        assert!(t.stopped(len) < len.min(STOPS_AT * t.thorn_length));
        t.shoot_hardening = 0.;
        assert_eq!(t.stopped(len), len);
    }
}

#[test]
fn shoots_harden_by_degree_and_none_is_added() {
    let whole = twigs(&grown(&shrub(0.)));
    let mut pointed = 0.;
    for tenth in 1..=10 {
        let row = f64::from(tenth) / 10.;
        let now = twigs(&grown(&shrub(row)));
        let share = now.points as f64 / now.shoots as f64;
        assert!(share >= pointed, "{row}: {share} pointed after {pointed}");
        assert!(now.shoots <= whole.shoots, "{row}: more shoots");
        assert!(now.wood <= whole.wood * 1.01, "{row}: more wood");
        pointed = share;
        // Next to it on the row stands almost the same plant.
        let near = twigs(&grown(&shrub(row - 1e-4)));
        for (a, b) in [(now.bare, near.bare), (now.wood, near.wood)] {
            assert!((a - b).abs() < 0.005 * whole.wood, "{row}: {a} after {b}");
        }
    }
    assert!(pointed > 0.9, "{pointed} pointed at the most");
}

/// The end of a limb is a shoot too: no stout one is left as if sawn, and
/// the wood it ends in is no run of its own.
#[test]
fn a_limb_ends_in_a_point_at_every_thickness() {
    let blunt = |family: &Family| {
        let tree = grown(family);
        let limbs = tree.nodes.iter().filter(|n| n.kind != NodeKind::Twig);
        let on: HashSet<u32> = limbs.filter_map(|n| n.parent).collect();
        let ends = tree.nodes.iter().enumerate();
        let ends = ends.filter(|(i, n)| n.kind != NodeKind::Twig && !on.contains(&(*i as u32)));
        (ends.filter(|(_, n)| n.radius > 0.000_29).count(), tree)
    };
    let left = |seed| {
        let of = |row| {
            let mut family = shrub(row);
            family.skeleton.seed = seed;
            blunt(&family).0
        };
        assert!(of(0.) > 0);
        of(1.) as f64
    };
    assert_eq!(left(shrub(1.).skeleton.seed), 0., "limbs end blunt");
    over_seeds("a thorny shrub's blunt limbs", 24, 0., left).holds(24, 0.);
    let runs = |f: &Family| {
        let mut session = GrowthSession::begin(f.clone()).unwrap();
        session.grow_to(8.).unwrap();
        session.drawn_growth(8.).unwrap().curve.runs.len()
    };
    let (plain, thorny) = (runs(&shrub(0.)), runs(&shrub(1.)));
    assert!(thorny <= plain, "{thorny} runs after {plain}");
    let tree = blunt(&shrub(1.)).1;
    let thinnest = tree.nodes.iter().map(|n| n.radius).fold(1., f64::min);
    assert_eq!(thinnest, POINT);
    let half = sharpened(0.004, 0.5);
    assert!(half < 0.004 / 7., "{half} half way");
}

/// A leading shoot that grows on takes its point along: played through a
/// year it neither blinks blunt nor draws back.
#[test]
fn a_living_point_moves_on_with_its_shoot() {
    let mut session = GrowthSession::begin(shrub(1.)).unwrap();
    session.grow_to(7.).unwrap();
    let tip = |session: &GrowthSession, at: f64| {
        let curve = session.drawn_growth(at).unwrap().curve;
        let trunk = curve.runs[0];
        *curve.points[..(trunk.first + trunk.count) as usize]
            .last()
            .unwrap()
    };
    let mut before = tip(&session, 7.);
    session.grow_to(8.).unwrap();
    for tenth in 0..=10 {
        let now = tip(&session, 7.001 + 0.0999 * f64::from(tenth));
        assert!(now.radius < 0.000_1, "{tenth}: {} m thick", now.radius);
        assert!(now.centre.y >= before.centre.y, "{tenth}: draws back");
        before = now;
    }
}

/// Nor does it draw back where the year's growth is shorter than the thorn.
#[test]
fn a_point_is_never_drawn_back_by_a_short_year() {
    for row in [0.3, 0.62, 0.9, 1.] {
        let traits = shrub(row).traits.to_traits();
        for last in [0.004, 0.02, 0.1, 0.6] {
            let from = LimbThorn::default().grown_on(&traits, last, 1.);
            for length in [0.001, 0.005, 0.02, 0.1, 0.6] {
                let mut before = from.length(&traits);
                for step in 1..=100 {
                    let grown = f64::from(step) / 100.;
                    let thorn = from.grown_on(&traits, length, grown);
                    let tip = grown * length + thorn.length(&traits);
                    assert!(tip >= before, "{row}, {last} m, {length} m: {tip}");
                    before = tip;
                }
            }
        }
    }
}

/// Below the detail floor a shoot is drawn as far as it is leafy, so no leaf
/// stands where its thorn would.
#[test]
fn a_chord_ends_where_its_thorn_begins() {
    let f = shrub(1.);
    let mut input = GrowInput::of(&f).unwrap();
    input.min_wood_radius = 0.02;
    let tree = skeleton(input).unwrap().tree;
    let spans = tree.carried.as_ref().unwrap().bearers.iter();
    let chords: Vec<_> = spans
        .flat_map(|b| &b.spans)
        .filter(|s| tree.nodes[s.node as usize].kind == NodeKind::Twig)
        .collect();
    assert!(!chords.is_empty());
    for span in chords {
        let [a, b] = span.endpoints(&tree);
        let most = (STOPS_AT - 1.) * f.traits.form.thorn_length;
        assert!(a.distance(b) < most, "{} m", a.distance(b));
    }
}

type End = (V3, f64, V3);

/// The radius and the place of the wood `at` metres on through `ends`.
fn along(from: (V3, f64), ends: &[End], mut at: f64) -> (V3, f64) {
    let mut before = from;
    for &(to, radius, _) in ends {
        let step = norm(sub(to, before.0));
        if at <= step {
            let share = at / step;
            let place = add(before.0, scale(sub(to, before.0), share));
            return (place, before.1 + (radius - before.1) * share);
        }
        at -= step;
        before = (to, radius);
    }
    before
}

/// The end dries back by degree, and its tip stays where it is: whether
/// the shoot ends straight or its bud bends it, from no thorn to one longer
/// than the shoot.
#[test]
fn a_shoot_dries_back_by_degree_and_keeps_its_shape() {
    let up = [0., 0., 1.];
    let from = ([0.; 3], 0.001);
    let straight = vec![([0., 0., 0.05], 0.0006, up)];
    let bent = vec![
        ([0., 0., 0.04], 0.0007, up),
        ([0.004, 0., 0.049], 0.0006, [0.6, 0., 0.8]),
    ];
    for whole in [straight, bent] {
        let mut before = (whole.clone(), 1.);
        for step in 1..=6000 {
            let hard = f64::from(step) / 6000.;
            let thorn = Thorn {
                length: hard * 0.06,
                point: sharpened(0.0006, hard),
                soft: soft(hard),
            };
            let mut ends = whole.clone();
            let Dried { bare, leafy } = dry_back(thorn, from.0, from, &mut ends);
            assert_eq!(ends.last().unwrap().0, whole.last().unwrap().0);
            assert!(bare <= 0.051 && ends.len() <= 2);
            // The leaves go by the metre that is not bare.
            let length = whole
                .iter()
                .fold((from.0, 0.), |(at, sum), e| (e.0, sum + norm(sub(e.0, at))));
            let left = 1. - bare / length.1;
            assert!((leafy - left).abs() < 0.003);
            assert!((leafy - before.1).abs() < 0.005, "{hard}: {leafy} leafy");
            for share in 0..=20 {
                let at = f64::from(share) * 0.0025;
                let (a, b) = (along(from, &ends, at), along(from, &before.0, at));
                let moved = norm(sub(a.0, b.0));
                assert!(moved < 1e-4, "{hard}: moves {moved} m at {at} m");
                let thinner = (a.1 - b.1).abs();
                assert!(thinner < 2e-5, "{hard}: {thinner} m thinner at {at} m");
            }
            before = (ends, leafy);
        }
        assert_eq!(before.1, 0.);
    }
}

/// So does a shoot of several internodes: the bend below its thorn tightens
/// as the leafy wood it turns into gets short.
#[test]
fn the_bend_below_a_thorn_goes_by_degree() {
    let joint = |at: V3, dir: V3, radius| Joint {
        at,
        radius,
        dir,
        bears: 1.,
        along: 1.,
        forks: 0,
        pair_amp: 0.,
        out: [0.; 3],
        bud: [0.; 3],
        thorn: None,
        key: 0,
    };
    let (up, on) = ([0., 0., 1.], [0.28, 0., 0.96]);
    let mut chain = [
        joint([0.; 3], up, 0.001),
        joint([0., 0., 0.03], up, 0.0008),
        joint(add([0., 0., 0.03], scale(on, 0.03)), on, 0.0006),
    ];
    let mut before: Option<(Vec<End>, f64)> = None;
    for step in 0..=6000 {
        let hard = f64::from(step) / 6000.;
        let thorn = Thorn {
            length: hard * 0.04,
            point: sharpened(0.0006, hard),
            soft: soft(hard),
        };
        chain[2].thorn = (step > 0).then_some(thorn);
        let (mut nodes, mut ends) = (Vec::new(), vec![(chain[2].at, 0.0006, on)]);
        bend(&chain, 1, 0.3, 1., &mut nodes);
        let &(at, radius, _) = nodes.last().unwrap();
        let mut leafy = 1.;
        if step > 0 {
            leafy = dry_back(thorn, chain[1].at, (at, radius), &mut ends).leafy;
        }
        nodes.append(&mut ends);
        if let Some((was, leaves)) = before {
            assert!(
                (leafy - leaves).abs() < 0.01,
                "{hard}: {leafy} after {leaves}"
            );
            for share in 0..=20 {
                let at = f64::from(share) * 0.0029;
                let foot = (chain[0].at, chain[0].radius);
                let (a, b) = (along(foot, &nodes, at), along(foot, &was, at));
                let moved = norm(sub(a.0, b.0));
                assert!(moved < 1e-4, "{hard}: moves {moved} m at {at} m");
                let thinner = (a.1 - b.1).abs();
                assert!(thinner < 2e-5, "{hard}: {thinner} m thinner at {at} m");
            }
        }
        before = Some((nodes, leafy));
    }
    assert_eq!(before.unwrap().1, 0.);
}

/// Below the detail floor a shoot bears as much as above it.
#[test]
fn a_chord_is_as_bare_as_the_shoot_it_stands_for() {
    let mut traits = shrub(1.).traits.to_traits();
    traits.thorn_length = 0.02;
    for (hard, length) in [(0.3, 0.05), (1., 0.05), (1., 0.01)] {
        let thorn = Thorn {
            length: hard * 0.02,
            point: POINT,
            soft: 0.,
        };
        let mut ends = vec![([0., 0., length], 0.001, [0., 0., 1.])];
        let walked = dry_back(thorn, [0.; 3], ([0.; 3], 0.002), &mut ends).leafy;
        assert!((walked - leafy(&traits, hard, length)).abs() < 1e-12);
    }
}
