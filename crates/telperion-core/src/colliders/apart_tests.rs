use super::super::fit;
use super::*;
use crate::surface::CurveRun;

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

/// How far any two of the pieces two capsules have by now reach into each other.
fn deepest(all: &[Capsule], parts: &BTreeMap<usize, Vec<Capsule>>, pair: [usize; 2]) -> f64 {
    let [xs, ys] = pair.map(|i| parts.get(&i).map_or(&all[i..=i], Vec::as_slice));
    let reach = |x: &Capsule, y: &Capsule| x.radius + y.radius - between([x.a, x.b], [y.a, y.b]);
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
        let rings = curve.run_points(&curve.runs[*i]);
        let at = |end: Vec3| rings.iter().position(|p| p.centre == end).unwrap();
        assert!(pieces.windows(2).all(|two| two[0].b == two[1].a));
        assert_eq!(at(pieces[0].a), 0);
        assert_eq!(at(pieces[pieces.len() - 1].b), rings.len() - 1);
        for c in pieces {
            for p in &rings[at(c.a)..=at(c.b)] {
                assert!(off_segment(p.centre, c.a, c.b) + p.radius <= c.radius + 1e-12);
            }
        }
    }
    // Within one body they may meet.
    assert!(apart(&curve, &all, &[0, 0, 0]).is_empty());
}

/// In two, a capsule can stand out where the whole one did not, towards a third
/// bough.
#[test]
fn a_piece_is_asked_against_every_body_again() {
    let up = |x: [f64; 5]| -> Vec<CurvePoint> {
        let along = (0..5).map(|i| 0.1 * f64::from(i));
        x.into_iter()
            .zip(along)
            .map(|(x, s)| ring(x, s, 0.04))
            .collect()
    };
    let bent = up([0.0, 0.0, 0.018, 0.0, 0.0]);
    let (curve, all) = bodies(&[bent, up([-0.09; 5]), up([0.1; 5])]);
    let whole = BTreeMap::new();
    assert!(deepest(&all, &whole, [0, 1]) > CLOSE && deepest(&all, &whole, [0, 2]) < 0.0);
    let parts = apart(&curve, &all, &[0, 1, 2]);
    for pair in [[0, 1], [0, 2]] {
        assert!(deepest(&all, &parts, pair) <= CLOSE, "{pair:?}");
    }
}

#[test]
fn boughs_grown_through_each_other_keep_their_capsules() {
    let through = bough(|along| 0.1 * (along - 1.0));
    let (curve, all) = bodies(&[bough(|_| 0.0), through]);
    assert!(deepest(&all, &BTreeMap::new(), [0, 1]) > CLOSE);
    assert!(apart(&curve, &all, &[0, 1]).is_empty());
}
