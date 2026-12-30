use super::super::{fit, fit_apart, off_segment, Capsule, Fit};
use super::*;
use crate::surface::{Curve, CurvePoint, CurveRun};

const BEND: Fit = Fit {
    min_radius: 0.01,
    max_order: 1,
    segment_error: 0.2,
};

/// A boughs' 17 rings of 2 cm, 2 m long and bent by 12 cm, `aside` of the first.
fn bough(aside: impl Fn(f64) -> f64) -> Vec<CurvePoint> {
    let ring = |i: i32| {
        let along = f64::from(i) / 8.0;
        CurvePoint {
            centre: Vec3::new(0.12 * along * (2.0 - along) + aside(along), along, 0.0),
            radius: 0.02,
            along,
            normal: Vec3::new(0.0, 0.0, 1.0),
            binormal: Vec3::new(1.0, 0.0, 0.0),
            sky_visibility: 1.0,
        }
    };
    (0..=16).map(ring).collect()
}

/// Boughs of one trunk, or each of the one before it.
fn tree(boughs: &[Vec<CurvePoint>], in_a_row: bool) -> Curve {
    let trunk = bough(|_| 9.0);
    let limbs: Vec<_> = [&trunk].into_iter().chain(boughs).collect();
    let run = |(i, rings): (usize, &&Vec<CurvePoint>)| CurveRun {
        first: 17 * i as u32,
        count: rings.len() as u32,
        trunk: i == 0,
        aerial: false,
        cut: false,
        dead: false,
        fibre: false,
        root: false,
        parent: match i {
            0 => u32::MAX,
            _ if in_a_row => i as u32 - 1,
            _ => 0,
        },
        section: None,
        largest_radius: 0.02,
    };
    Curve {
        runs: limbs.iter().enumerate().map(run).collect(),
        points: limbs.into_iter().flatten().copied().collect(),
        ..Curve::default()
    }
}

/// How far the capsules of the runs 1 and 2 reach into each other.
fn deepest(capsules: &[Capsule]) -> f64 {
    let of = |run| capsules.iter().filter(move |c| c.run == run);
    let reach = |x: &Capsule, y: &Capsule| x.radius + y.radius - between([x.a, x.b], [y.a, y.b]);
    let all = of(1).flat_map(|x| of(2).map(move |y| reach(x, y)));
    all.fold(f64::NEG_INFINITY, f64::max)
}

#[test]
fn boughs_that_pass_close_by_get_capsules_that_do_not_meet() {
    // Two centimetres of air between the first two; the third is by itself.
    let curve = tree(&[bough(|_| 0.0), bough(|_| 0.06), bough(|_| 1.0)], false);
    let plain = fit(&curve, BEND).unwrap();
    assert_eq!(plain.len(), 4, "one capsule covers each bend");
    assert!(deepest(&plain) > 0.05);
    let apart = fit_apart(&curve, BEND).unwrap();
    assert!(deepest(&apart) <= CLOSE, "{}", deepest(&apart));
    let count = |run| apart.iter().filter(|c| c.run == run).count();
    assert!(count(1) > 1 && count(2) > 1);
    assert_eq!([count(0), count(3)], [1, 1], "nothing is near these");
    // They cover all of the wood still, each from where the last one ends.
    for (i, c) in apart.iter().enumerate() {
        let rings = curve.run_points(&curve.runs[c.run as usize]);
        let at = |end: Vec3| rings.iter().position(|p| p.centre == end).unwrap();
        for p in &rings[at(c.a)..=at(c.b)] {
            assert!(off_segment(p.centre, c.a, c.b) + p.radius <= c.radius + 1e-12);
        }
        let last = i.checked_sub(1).map(|i| &apart[i]);
        let follows = last.is_some_and(|last| last.run == c.run && last.b == c.a);
        assert!(at(c.a) == 0 || follows);
        let ends = apart.get(i + 1).is_none_or(|next| next.run != c.run);
        assert!(!ends || at(c.b) == rings.len() - 1);
    }
}

#[test]
fn boughs_grown_through_each_other_keep_their_capsules() {
    let through = tree(&[bough(|_| 0.0), bough(|along| 0.1 * (along - 1.0))], false);
    let plain = fit(&through, BEND).unwrap();
    assert!(deepest(&plain) > 0.04);
    assert_eq!(fit_apart(&through, BEND).unwrap(), plain);
}

#[test]
fn a_bough_and_its_bearer_keep_their_capsules() {
    let mut fit_all = BEND;
    fit_all.max_order = u32::MAX;
    let borne = tree(&[bough(|_| 0.0), bough(|_| 0.06)], true);
    let plain = fit(&borne, fit_all).unwrap();
    assert!(deepest(&plain) > 0.05);
    assert_eq!(fit_apart(&borne, fit_all).unwrap(), plain);
}
