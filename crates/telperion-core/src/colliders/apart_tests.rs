use super::super::fit;
use super::*;
use crate::surface::{CurvePoint, CurveRun};

/// A bough of 17 rings of 2 cm, 2 m long and bent by 12 cm, `aside` of the first.
fn bough(aside: impl Fn(f64) -> f64) -> Vec<CurvePoint> {
    let along = (0..=16).map(|i| f64::from(i) / 8.0);
    let ring = |s: f64| ring(0.12 * s * (2.0 - s) + aside(s), s, 0.02);
    along.map(ring).collect()
}

fn ring(x: f64, along: f64, radius: f64) -> CurvePoint {
    CurvePoint {
        centre: Vec3::new(x, along, 0.0),
        radius,
        along,
        normal: Vec3::new(0.0, 0.0, 1.0),
        binormal: Vec3::new(1.0, 0.0, 0.0),
        sky_visibility: 1.0,
    }
}

/// Boughs side by side, each a body of its own, with a capsule on each.
fn bodies(boughs: &[Vec<CurvePoint>]) -> (Curve, Vec<Capsule>) {
    let mut curve = Curve::default();
    for rings in boughs {
        curve.runs.push(CurveRun {
            first: curve.points.len() as u32,
            count: rings.len() as u32,
            trunk: true,
            aerial: false,
            cut: false,
            dead: false,
            fibre: false,
            root: false,
            parent: u32::MAX,
            section: None,
            largest_radius: rings[0].radius,
        });
        curve.points.extend(rings);
    }
    let loose = Fit {
        segment_error: 0.2,
        min_radius: 0.0,
        ..Fit::default()
    };
    let capsules = fit(&curve, loose).unwrap();
    assert_eq!(capsules.len(), boughs.len(), "one covers each bend");
    (curve, capsules)
}

/// Rings of 4 cm, 10 cm apart, at these places aside in metres.
fn up(x: [f64; 5]) -> Vec<CurvePoint> {
    let along = (0..5).map(|i| 0.1 * f64::from(i));
    let rings = x.into_iter().zip(along);
    rings.map(|(x, along)| ring(x, along, 0.04)).collect()
}

/// Rings of 4 cm at these places aside and up, in metres.
fn through(places: &[[f64; 2]]) -> Vec<CurvePoint> {
    let mut along = 0.0;
    let mut last = places[0];
    let each = places.iter().map(|&[x, y]| {
        along += (x - last[0]).hypot(y - last[1]);
        last = [x, y];
        CurvePoint {
            centre: Vec3::new(x, y, 0.0),
            ..ring(x, along, 0.04)
        }
    });
    each.collect()
}

/// Whether one of `pieces` holds the ring `p`.
fn holds(pieces: &[Capsule], p: &CurvePoint) -> bool {
    let within = |c: &Capsule| off_segment(p.centre, c.a, c.b) + p.radius <= c.radius + 1e-12;
    pieces.iter().any(within)
}

const BENT: [f64; 5] = [0.0, 0.0, 0.018, 0.0, 0.0];

/// How far any two of the pieces two capsules have by now reach into each other.
fn deepest(all: &[Capsule], parts: &BTreeMap<usize, Vec<Capsule>>, pair: [usize; 2]) -> f64 {
    let [xs, ys] = pair.map(|i| parts.get(&i).map_or(&all[i..=i], Vec::as_slice));
    let each = xs.iter().flat_map(|x| ys.iter().map(move |y| reach(x, y)));
    each.fold(f64::NEG_INFINITY, f64::max)
}

#[test]
fn boughs_of_two_bodies_that_pass_close_by_do_not_meet() {
    // Two centimetres of air between the first two; the third is by itself.
    let (curve, all) = bodies(&[bough(|_| 0.0), bough(|_| 0.06), bough(|_| 1.0)]);
    assert!(deepest(&all, &BTreeMap::new(), [0, 1]) > 0.05);
    let parts = apart(&curve, &all, &[0, 1, 1]);
    assert!(deepest(&all, &parts, [0, 1]) <= CLOSE);
    assert_eq!(parts.keys().copied().collect::<Vec<_>>(), [0, 1]);
    // They cover all of the wood still, each from where the last one ends.
    for (i, pieces) in &parts {
        assert!(pieces.windows(2).all(|two| two[0].b == two[1].a));
        for p in curve.run_points(&curve.runs[*i]) {
            assert!(holds(pieces, p), "bare at {} m", p.along);
        }
    }
    // Within one body they may meet.
    assert!(apart(&curve, &all, &[0, 0, 0]).is_empty());
}

/// In two, a capsule can stand out where the whole one did not, towards a third
/// bough, and in the next round towards a fourth.
#[test]
fn a_piece_is_asked_against_every_body_again() {
    let (curve, all) = bodies(&[up(BENT), up([-0.09; 5]), up([0.1; 5])]);
    let whole = BTreeMap::new();
    assert!(deepest(&all, &whole, [0, 1]) > CLOSE && deepest(&all, &whole, [0, 2]) < 0.0);
    let parts = apart(&curve, &all, &[0, 1, 2]);
    for pair in [[0, 1], [0, 2]] {
        assert!(deepest(&all, &parts, pair) <= CLOSE, "{pair:?}");
    }

    let far = BENT.map(|x| x + 0.318);
    let near = BENT.map(|x| x + 0.2);
    let (curve, all) = bodies(&[up(far), up(near), up([0.11; 5]), up([0.418; 5])]);
    let parts = apart(&curve, &all, &[0, 1, 2, 3]);
    for pair in [[0, 1], [1, 2], [0, 3]] {
        assert!(deepest(&all, &parts, pair) <= CLOSE, "{pair:?}");
    }
}

/// Two that cannot be clear of each other reach no deeper for a third's sake,
/// as an engine keeps their places too.
#[test]
fn a_crossing_gets_no_deeper() {
    let (curve, mut all) = bodies(&[up(BENT), up([-0.09; 5]), up([0.09; 5])]);
    for c in &mut all {
        let kept = |p: Vec3| Vec3::new(p.x as f32 as f64, p.y as f32 as f64, p.z as f32 as f64);
        (c.a, c.b, c.radius) = (kept(c.a), kept(c.b), c.radius as f32 as f64);
    }
    let had = deepest(&all, &BTreeMap::new(), [0, 2]);
    let parts = apart(&curve, &all, &[0, 1, 2]);
    assert!(had > CLOSE && deepest(&all, &parts, [0, 1]) <= CLOSE);
    assert!(deepest(&all, &parts, [0, 2]) <= had + ROUNDED);
}

/// The end at a cut lies as far within the wood as its capsule is wide: the
/// piece that keeps this end keeps the width.
#[test]
fn a_piece_reaches_the_cut_as_the_whole_did() {
    let (curve, mut all) = bodies(&[up(BENT), up([-0.09; 5])]);
    // The cut is at 38 cm, and the other bough passes 28 cm below it.
    (all[0].b.y, all[1].b.y) = (0.38 - all[0].radius, 0.1);
    let parts = apart(&curve, &all, &[0, 1]);
    assert!(deepest(&all, &parts, [0, 1]) <= CLOSE);
    let [first, .., last] = &parts[&0][..] else {
        panic!("not halved")
    };
    assert_eq!((last.b, last.radius), (all[0].b, all[0].radius));
    assert!(first.radius < 0.85 * all[0].radius);
}

/// The piece at a cut lies within the whole one, so it leaves no wood bare past
/// a second bend and comes no closer to a third bough.
#[test]
fn a_piece_at_a_cut_lies_within_the_whole() {
    let twice = [
        [0.0, 0.0],
        [0.0, 0.1],
        [0.011, 0.2],
        [-0.011, 0.3],
        [0.0, 0.5],
    ];
    let beside = through(&[[-0.084, 0.0], [-0.084, 0.1]]);
    let (curve, mut all) = bodies(&[through(&twice), beside]);
    all[0].b.y = 0.461;
    let parts = apart(&curve, &all, &[0, 1]);
    for p in &curve.run_points(&curve.runs[0])[..4] {
        assert!(holds(&parts[&0], p), "bare at {} m", p.along);
    }

    let once = through(&[[0.0, 0.0], [0.011, 0.1], [0.0, 0.3]]);
    let beside = through(&[[-0.084, 0.0], [-0.084, 0.05]]);
    let third = through(&[[0.093, 0.1], [0.093, 0.15]]);
    let (curve, mut all) = bodies(&[once, beside, third]);
    all[0].b.y = 0.261;
    let parts = apart(&curve, &all, &[0, 1, 2]);
    assert!(deepest(&all, &parts, [0, 1]) <= CLOSE);
    assert!(deepest(&all, &parts, [0, 2]) < 0.0);
}

/// A bough that comes back through a place it was at is halved by its rings, so
/// the halving ends.
#[test]
fn a_bough_that_comes_back_on_itself_is_halved_to_its_rings() {
    let places = [
        [0.0, 0.0],
        [0.0, 0.008],
        [0.0, 0.0],
        [0.018, 0.1],
        [0.0, 0.2],
    ];
    let (curve, all) = bodies(&[through(&places), up([-0.09; 5])]);
    let parts = apart(&curve, &all, &[0, 1]);
    assert!(parts.get(&0).is_none_or(|pieces| pieces.len() <= 4));
}

#[test]
fn boughs_grown_through_each_other_keep_their_capsules() {
    let across = bough(|along| 0.1 * (along - 1.0));
    let (curve, all) = bodies(&[bough(|_| 0.0), across]);
    assert!(deepest(&all, &BTreeMap::new(), [0, 1]) > CLOSE);
    assert!(apart(&curve, &all, &[0, 1]).is_empty());
}
