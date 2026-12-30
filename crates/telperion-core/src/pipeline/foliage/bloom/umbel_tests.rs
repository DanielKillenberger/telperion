//! One cluster's stalks: varied by degree from the seed, their flowers clear
//! of one another.
use super::*;
use crate::tree::{Node, NodeIdentity, WoodBloom};

/// Sixty sessile umbels on the side of a level shoot, one a node.
pub(super) fn umbels(p: &BloomParams) -> Vec<Vec<(Matrix, f64)>> {
    let share = |(m, s): (Matrix, [u8; 6])| (m, f64::from(s[3]) / 255.);
    let clusters = staged(p).into_iter();
    clusters
        .map(|c| c.into_iter().map(share).collect())
        .collect()
}

/// The same clusters with each floret's stage of growth.
pub(super) fn staged(p: &BloomParams) -> Vec<Vec<(Matrix, [u8; 6])>> {
    let mut shoot = Node::root();
    shoot.position = Vec3::new(1., 3., 0.);
    shoot.parent = Some(0);
    shoot.identity = NodeIdentity::lineage(child(7, 1));
    let mut root = Node::root();
    root.position = Vec3::new(0., 3., 0.);
    let mut tree = Tree {
        nodes: vec![root, shoot],
        ..Tree::default()
    };
    (0..60u32)
        .map(|k| {
            let turn = f64::from(k) * 0.7;
            let outward = Vec3::new(0., turn.cos(), turn.sin());
            tree.wood_blooms = vec![WoodBloom {
                bloom: Bloom { node: 1, share: 1. },
                key: child(11, k.into()),
                origin: Vec3::new(0.5, 3., 0.),
                seat: Vec3::new(0.5, 3., 0.) + outward * 0.002,
                outward,
                radius: 0.002,
                heading: outward,
                opening: None,
                stay: None,
            }];
            let (m, state) = matrices(&tree, p, None, None, &[]).unwrap();
            m.into_iter().zip(state).collect()
        })
        .collect()
}

fn cherry() -> BloomParams {
    crate::presets::by_identity("yoshino-cherry").unwrap().bloom
}

fn axis(m: &Matrix) -> Vec3 {
    Vec3::new(m.0[4].into(), m.0[5].into(), m.0[6].into()).normalized()
}

fn base(m: &Matrix) -> Vec3 {
    Vec3::new(m.0[12].into(), m.0[13].into(), m.0[14].into())
}

/// The pairs of flowers in one cluster whose open rims meet, of all pairs.
fn meeting(p: &BloomParams) -> f64 {
    let (rise, radius) = umbel::rim(p);
    let (mut met, mut pairs) = (0., 0.);
    for cluster in umbels(p) {
        for (i, (a, _)) in cluster.iter().enumerate() {
            for (b, _) in &cluster[i + 1..] {
                let apart = (base(a) + axis(a) * rise).distance(base(b) + axis(b) * rise);
                let half = (0.5 * (1. + axis(a).dot(axis(b)))).max(0.).sqrt();
                pairs += 1.;
                met += f64::from(u8::from(apart < 1.9 * radius * half));
            }
        }
    }
    met / pairs
}

/// Without variation the flowers of an umbel stand in one ring and cut
/// through each other; with it they lean apart until each has its room.
#[test]
fn a_varied_umbel_gives_each_flower_room() {
    let p = cherry();
    let wheel = BloomParams {
        spread_variation: 0.,
        ..p
    };
    assert!(meeting(&wheel) > 0.05, "{}", meeting(&wheel));
    assert!(meeting(&p) < 0.01, "{}", meeting(&p));
}

/// The stalks of one cluster leave at angles of their own and none hangs
/// from its seat at a length outside the species'.
#[test]
fn stalks_take_their_own_angle_and_length() {
    let p = cherry();
    let seat_of = |m: &Matrix, share: f64| base(m) - axis(m) * (p.pedicel * share);
    let mut lengths = Vec::new();
    for cluster in umbels(&p) {
        let seat = seat_of(&cluster[0].0, cluster[0].1);
        let centre = cluster.iter().fold(Vec3::ZERO, |v, (m, _)| v + axis(m));
        let centre = centre.normalized();
        let angles = cluster.iter().map(|(m, _)| axis(m).dot(centre).acos());
        let (lo, hi) = angles.fold((9., 0.), |(l, h), a| (a.min(l), a.max(h)));
        assert!(f64::to_degrees(hi - lo) > 4., "a wheel: {lo} to {hi}");
        for (m, share) in cluster {
            assert!(seat_of(&m, share).distance(seat) < 1e-6, "one seat");
            lengths.push(share);
        }
    }
    lengths.sort_by(f64::total_cmp);
    let shortest = 1. - p.pedicel_variation;
    assert!(lengths[0] >= shortest - 0.002 && lengths[0] < shortest + 0.02);
    assert!(lengths[lengths.len() - 1] > 0.98);
}

/// Both rows act by degree: a step along either moves no flower far, and at
/// zero every stalk leaves at the spread, whole.
#[test]
fn a_walk_across_the_variation_has_no_pop() {
    let at = |v: f64| {
        umbels(&BloomParams {
            spread_variation: v,
            pedicel_variation: 0.2 * v,
            ..cherry()
        })
    };
    let mut last = at(0.);
    for step in 1..=50 {
        let now = at(f64::from(step) / 50.);
        for ((a, _), (b, _)) in last.iter().flatten().zip(now.iter().flatten()) {
            assert!(base(a).distance(base(b)) < 0.006, "a flower jumped");
        }
        last = now;
    }
    let (upright, _) = (&at(0.)[0], ());
    assert!(upright.iter().all(|(_, share)| *share == 1.));
}

/// A floret just begun moves none of the open ones, not even one it stands
/// in: a second flower starts on the first where the spread is zero, and
/// petals bent back past a short stalk stand their rim behind its seat.
#[test]
fn a_floret_grows_in_without_moving_the_others() {
    let p = cherry();
    let rows = [
        (1., 0., 90., p.pedicel),
        (1., 0., 120., 0.001),
        (3., p.spread, 90., p.pedicel),
        (5., p.spread, 90., p.pedicel),
    ];
    for (whole, spread, open, pedicel) in rows {
        let at = |florets: f64| {
            umbels(&BloomParams {
                florets,
                spread,
                open,
                pedicel,
                spread_variation: 1.,
                ..p
            })
        };
        for (a, b) in at(whole).iter().zip(at(whole + 1e-4)) {
            for ((a, _), (b, _)) in a.iter().zip(&b) {
                let turned = axis(a).distance(axis(b));
                assert!(turned < 0.004, "{whole}, {open}: a flower turned {turned}");
            }
        }
    }
}

/// A list of every pair of fruits that share one point would outgrow memory.
#[test]
fn crowded_fruits_are_not_listed() {
    let fruit = |_| {
        std::array::from_fn(|k| umbel::Fruit {
            at: Vec3::ZERO,
            rim: 0.02,
            radius: 0.001 * (k + 1) as f64,
        })
    };
    let fruits: Vec<_> = (0..200).map(fruit).collect();
    let mut ways = vec![Vec3::Y; fruits.len()];
    let middles = vec![[Vec3::ZERO; umbel::SIZES]; fruits.len()];
    assert!(umbel::neighbours(&fruits, &middles).is_none());
    umbel::swell(&mut ways, &fruits);
    assert!(ways.iter().any(|way| *way != Vec3::Y));
}
