//! An inflorescence seated low rests on the ground as one (fn-301 R2,
//! host ruling D); one seated high keeps every bit.
use super::super::*;
use crate::pipeline::foliage::transform_point;
use crate::tree::{Node, NodeIdentity};

/// What "on the ground" admits after a float32 store (`ground_reach`).
const BELOW: f64 = 1e-4;

/// The vertices of a floret's pedicel as the renderer rebuilds them
/// (`stalk.wgsl`'s `pedicel_vertex`): from its seat a pedicel back along
/// the floret's axis to its base, a tube the pedicel's half width round.
fn pedicel(m: &[f32; 16], p: &BloomParams) -> Vec<Vec3> {
    let column = |c: usize| {
        Vec3::new(m[c * 4].into(), m[c * 4 + 1].into(), m[c * 4 + 2].into()).normalized()
    };
    let base = Vec3::new(m[12].into(), m[13].into(), m[14].into());
    let mut out = Vec::new();
    for along in [0.0, 1.0] {
        for side in 0..3 {
            let turn = std::f64::consts::TAU * f64::from(side) / 3.0;
            let round = column(0) * turn.cos() + column(2) * turn.sin();
            let at = base - column(1) * (p.pedicel * (1.0 - along));
            out.push(at + round * (0.5 * p.pedicel_width));
        }
    }
    out
}

/// A hanging raceme on a shoot tip seated `height` up.
fn seated(height: f64) -> (Tree, BloomParams) {
    let mut tip = Node::root();
    tip.position = Vec3::new(0.3, height, 0.0);
    tip.parent = Some(0);
    tip.identity = NodeIdentity::lineage(child(7, 1));
    let tree = Tree {
        nodes: vec![Node::root(), tip],
        blooms: vec![Bloom {
            node: 1,
            share: 1.0,
        }],
        ..Tree::default()
    };
    let p = BloomParams {
        florets: 6.0,
        rachis: 0.2,
        droop: 1.0,
        spread: 70.0,
        ..BloomParams::default()
    };
    (tree, p)
}

fn within() -> Reference {
    Reference::spanning(Vec3::new(-2.0, -2.0, -2.0), Vec3::new(2.0, 4.0, 2.0))
}

#[test]
fn a_raceme_seated_low_rests_its_florets_and_pedicels_as_one() {
    let (tree, p) = seated(0.12);
    let e = element(&p).unwrap();
    let drawn = matrices(&tree, &p, None, None, &[]).unwrap().0;
    let rested = matrices(&tree, &p, None, Some(within().step().y), &[])
        .unwrap()
        .0;
    let low = |m: &[f32; 16]| {
        (e.positions.iter())
            .map(|v| transform_point(m, *v).y)
            .fold(f64::INFINITY, f64::min)
    };
    let florets = |all: &[Matrix]| {
        all.iter()
            .filter(|(_, r)| !r)
            .map(|(m, _)| *m)
            .collect::<Vec<_>>()
    };
    assert!(
        florets(&drawn).iter().any(|m| low(m) < 0.0),
        "the raceme reaches the ground"
    );
    for m in florets(&rested) {
        assert!(low(&m) >= -BELOW, "a floret stands {} below", low(&m));
        for v in pedicel(&m, &p) {
            assert!(v.y >= -BELOW, "a pedicel stands {} below", v.y);
        }
    }
    // One turn about the seat: each floret keeps its distance from it and
    // its size, and every pair keeps its distance.
    let seat = tree.nodes[1].position;
    let at = |m: &[f32; 16]| Vec3::new(m[12].into(), m[13].into(), m[14].into());
    let (a, b) = (florets(&drawn), florets(&rested));
    for i in 0..a.len() {
        assert!((at(&a[i]).distance(seat) - at(&b[i]).distance(seat)).abs() < 1e-6);
        for j in 0..a.len() {
            assert!((at(&a[i]).distance(at(&a[j])) - at(&b[i]).distance(at(&b[j]))).abs() < 1e-6);
        }
    }
    // The rachis the renderer rebuilds is not turned.
    assert_eq!(drawn.last(), rested.last());
    assert!(drawn.last().unwrap().1);
}

#[test]
fn a_raceme_seated_clear_of_the_ground_keeps_every_bit() {
    let (tree, p) = seated(3.0);
    let drawn = matrices(&tree, &p, None, None, &[]).unwrap().0;
    let rested = matrices(&tree, &p, None, Some(within().step().y), &[])
        .unwrap()
        .0;
    let bits = |m: &[Matrix]| {
        m.iter()
            .map(|(m, r)| (m.map(f32::to_bits), *r))
            .collect::<Vec<_>>()
    };
    assert_eq!(bits(&drawn), bits(&rested));
}

/// A floret on a long, thick pedicel held just off the ground, its
/// centreline clear and its tube, which no element vertex stands for,
/// below: the tube rests on the ground with it.
#[test]
fn a_thick_pedicel_rests_with_its_floret() {
    let (mut tree, mut p) = seated(10e-3);
    tree.nodes[0].position = Vec3::new(0.3, -1.0, 0.0);
    p = BloomParams {
        florets: 1.0,
        rachis: 1e-4,
        droop: 0.0,
        spread: 94.5,
        pedicel: 0.1,
        petal_length: 1e-4,
        petal_width: 1e-4,
        stamens: 0.0,
        pedicel_width: 0.01,
        ..p
    };
    let drawn = matrices(&tree, &p, None, None, &[]).unwrap().0;
    let rested = matrices(&tree, &p, None, Some(within().step().y), &[])
        .unwrap()
        .0;
    let at = |m: &[f32; 16]| Vec3::new(m[12].into(), m[13].into(), m[14].into());
    let (floret, _) = drawn[0];
    assert!(at(&floret).y > 0.0, "the pedicel's centreline is clear");
    assert!(
        pedicel(&floret, &p).iter().any(|v| v.y < -BELOW),
        "the tube reaches below"
    );
    for v in pedicel(&rested[0].0, &p) {
        assert!(v.y >= -BELOW, "a pedicel stands {} below", v.y);
    }
}

#[test]
fn fruit_keeps_its_pedicels_on_a_low_hanging_rachis() {
    let (mut tree, mut p) = seated(0.16);
    tree.nodes[1].radius = 0.008;
    p.rachis = 0.68;
    p.pedicel = 0.1;
    p.ovary_expansion = 7.6;
    p.fruit_set = 1.;
    p.season_advance = 0.55;
    let inst = place_in(&tree, &p, None, within(), &[]).unwrap();
    let element = element(&p).unwrap();
    let rachis = inst.len() - 1;
    let m = inst.matrix(rachis);
    let heading = Vec3::new(m[4].into(), m[5].into(), m[6].into()).normalized();
    let seat = inst.position(rachis);
    let axis = Axis::laid(seat, heading, &p);
    let share = f64::from(inst.development[rachis][3]) / 255.;
    assert!(share > 0. && share < 1.);
    for i in 0..rachis {
        let m = inst.matrix(i);
        let dir = Vec3::new(m[4].into(), m[5].into(), m[6].into()).normalized();
        let foot = inst.position(i) - dir * (p.pedicel * share);
        let (at, _) = axis.at((i as f64 + 0.5) / p.florets);
        assert!(foot.distance(seat.lerp(at, share)) < 0.002);
        for v in element.indices.iter().map(|v| *v as usize) {
            assert!(inst.organ_vertex(&element, i, v).y >= -BELOW);
        }
    }
}

#[test]
fn fruit_that_never_sets_does_not_lift_a_low_flower() {
    let (mut tree, mut p) = seated(0.12);
    tree.nodes[1].radius = 0.008;
    p.ovary_expansion = 12.;
    p.stagger = 0.;
    let plain = place_in(&tree, &p, None, within(), &[]).unwrap();
    p.fruit_set = 0.0001;
    let active = place_in(&tree, &p, None, within(), &[]).unwrap();
    assert_eq!(plain.leaves, active.leaves);
    p.fruit_set = 1.;
    let start = p.opens + 0.75 * p.lasts;
    let mut last = place_in(&tree, &p, Some(start), within(), &[]).unwrap();
    for i in 1..=250 {
        let next = place_in(
            &tree,
            &p,
            Some(start + f64::from(i) * 0.00005),
            within(),
            &[],
        )
        .unwrap();
        for k in 0..next.len() {
            assert!(next.position(k).distance(last.position(k)) < 0.004);
        }
        last = next;
    }
    assert!(last.development[0][1] > 0);
    p.stagger = 0.5;
    for phase in [0.074, 0.081, 0.087] {
        let mut prior = None;
        for n in 0..=100 {
            p.fruit_set = f64::from(n) / 100.;
            let e = element(&p).unwrap();
            let draws = place_in(&tree, &p, Some(p.opens + phase), within(), &[]).unwrap();
            let tips = draws.len().saturating_sub(1);
            for i in 0..tips {
                for v in e.indices.iter().map(|v| *v as usize) {
                    assert!(draws.organ_vertex(&e, i, v).y >= -BELOW);
                }
            }
            if let Some((count, point)) = prior {
                if count == tips && tips > 0 {
                    assert!(draws.position(0).distance(point) < 0.01);
                }
            }
            if tips > 0 {
                prior = Some((tips, draws.position(0)));
            }
        }
    }
    for petal_widest in [0.25, 0.7, 0.95] {
        for petal_notch in [0., 0.05, 0.5] {
            for ovary_expansion in [0.01, 4., 12.] {
                element(&BloomParams {
                    petal_widest,
                    petal_notch,
                    ovary_expansion,
                    ..p
                })
                .unwrap();
            }
        }
    }
}

#[test]
fn fruit_appears_gradually_even_where_a_flower_cannot_clear_the_ground() {
    for height in [0., 0.005] {
        let (mut tree, mut p) = seated(height);
        tree.nodes[1].radius = 0.008;
        p.stagger = 0.;
        p.fruit_set = 1.;
        let start = p.opens + 0.75 * p.lasts;
        let mut last = place_in(&tree, &p, Some(start), within(), &[]).unwrap();
        assert!(!last.is_empty());
        for i in 1..=250 {
            let now = start + f64::from(i) * 0.00005;
            let next = place_in(&tree, &p, Some(now), within(), &[]).unwrap();
            assert_eq!(next.len(), last.len(), "height={height} step={i}");
            for k in 0..next.len() {
                assert!(next.position(k).distance(last.position(k)) < 0.004);
            }
            last = next;
        }
        assert!(last.development[0][1] > 0);
    }
}

/// A renderer that keeps the flowers asks where each is on every day, and one
/// cluster without room must not cost the tree its other places.
#[test]
fn a_kept_cluster_at_the_soil_has_a_place_on_every_day() {
    let (tree, mut p) = seated(0.);
    (p.fruit_set, p.ovary_expansion, p.stagger) = (1., 1., 0.);
    let kept = Clusters::of(&tree, &p, Some(0.001), &[]).unwrap();
    let now = p.opens + 0.5 * p.lasts;
    let years = kept.lay(now, Pose::Flower).unwrap().years;
    assert!(!years.is_empty());
    let kept = kept.tell(now, years);
    for day in 0..73 {
        let places = kept.places(f64::from(day) / 73.).unwrap();
        assert_eq!(places.len(), kept.years.len(), "{day}");
    }
}

#[test]
fn fruit_at_soil_has_no_clearance_even_when_the_axis_points_up() {
    let seat = Vec3::ZERO;
    let span = ground::Span::of(seat, &[seat, Vec3::Y]);
    assert_eq!(ground::rest(seat, &span, &mut [], 0.001, 0.), 0.);
}
