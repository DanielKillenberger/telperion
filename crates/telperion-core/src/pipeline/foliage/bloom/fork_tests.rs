//! A cluster whose stalks fork: what bears what, read back from the florets
//! a renderer is given.
use super::umbel_tests::{staged, umbels};
use super::*;

fn rowan(florets: f64, stalk_branching: f64) -> BloomParams {
    BloomParams {
        florets,
        stalk_branching,
        pedicel: 0.05,
        pedicel_width: 0.001,
        spread: 65.,
        spread_variation: 1.,
        petal_length: 0.004,
        petal_width: 0.003,
        lasts: 1.,
        stagger: 0.,
        ..BloomParams::default()
    }
}

/// Where a floret's drawn stalk begins and ends.
fn ends(p: &BloomParams, (m, share): &(Matrix, f64)) -> (Vec3, Vec3) {
    let v = |k: usize| Vec3::new(m.0[k].into(), m.0[k + 1].into(), m.0[k + 2].into());
    let tip = v(12);
    (tip - v(4).normalized() * (p.pedicel * share), tip)
}

struct Read {
    flowers: usize,
    on_axis: usize,
    joints: usize,
    /// The farthest any stalk's foot stands from what bears it.
    gap: f64,
    /// The least any smaller stalk's way agrees with its way from the seat.
    outwards: f64,
}

/// Every cluster of one row, its stalks matched to what bears them. The axis
/// here is a point, the seat every rachis stands at.
fn read(p: &BloomParams) -> Read {
    let mut all = Read {
        flowers: 0,
        on_axis: 0,
        joints: 0,
        gap: 0.,
        outwards: 1.,
    };
    for cluster in umbels(p) {
        let rachis = cluster.iter().find(|(m, _)| m.1);
        let florets: Vec<_> = cluster.iter().filter(|(m, _)| !m.1).collect();
        let lines: Vec<_> = florets.iter().map(|f| ends(p, f)).collect();
        all.flowers += lines.len();
        let seat = rachis.map_or(lines[0].0, |r| ends(p, &(r.0, 0.)).1);
        for (i, (foot, tip)) in lines.iter().enumerate() {
            let from_seat = (*foot - seat).length();
            if from_seat < 2e-4 {
                all.on_axis += 1;
                all.gap = all.gap.max(from_seat);
                continue;
            }
            all.joints += 1;
            let off = lines.iter().enumerate().filter(|(k, _)| *k != i);
            let off = off.map(|(_, (a, b))| {
                let line = *b - *a;
                let t = (*foot - *a).dot(line) / line.length_squared();
                (*a + line * t.clamp(0., 1.) - *foot).length()
            });
            all.gap = all.gap.max(off.fold(f64::INFINITY, f64::min));
            let way = or(*tip - *foot, Vec3::Y);
            all.outwards = all.outwards.min(way.dot(or(*tip - seat, Vec3::Y)));
        }
    }
    all
}

#[test]
fn stalks_fork_by_degree_and_every_joint_holds() {
    let mut before = 0;
    for branching in [0., 0.1, 0.25, 0.5, 0.75, 1.] {
        let p = rowan(60., branching);
        let r = read(&p);
        eprintln!(
            "{branching}: {} flowers, {} on the axis, {} joints, {:.3} mm off, {:.1} degrees out",
            r.flowers,
            r.on_axis,
            r.joints,
            r.gap * 1e3,
            r.outwards.acos().to_degrees()
        );
        assert_eq!(r.flowers, 60 * 60, "no flower comes or goes");
        assert!(r.gap < 0.25 * p.pedicel_width, "a stalk's foot is off");
        if branching == 0. {
            assert_eq!(r.joints, 0);
        } else {
            assert!(r.joints > before, "{} joints after {before}", r.joints);
            assert!(r.outwards > 0.6, "a stalk runs across the cluster");
        }
        before = r.joints;
    }
    assert!(before > 45 * 60, "{before} joints on sixty clusters at 1");
}

/// One cluster's stalks set out at random from an axis that is a point, and
/// joined: here the bearer of each is known, and nothing is rounded.
fn joined(p: &BloomParams, cluster: u64) -> Vec<fork::Stalk> {
    let axis = Axis::laid(Vec3::ZERO, Vec3::Y, p);
    let mut stalks: Vec<_> = (0..p.florets as u64)
        .map(|i| {
            let draw = |k: u64| unit(child(child(cluster, i), k), FLORET_VIGOUR);
            let lean = (p.spread * draw(0)).to_radians();
            let turn = std::f64::consts::TAU * draw(1);
            let level = Vec3::new(turn.cos(), 0., turn.sin());
            fork::Stalk {
                t: 1.,
                base: axis.at(1.).0,
                toward: Vec3::Y * lean.cos() + level * lean.sin(),
                long: p.pedicel * (1. - p.pedicel_variation * draw(2)),
                lever: 1.,
                vigour: draw(3),
                load: 0.,
                on: None,
            }
        })
        .collect();
    fork::join(&mut stalks, p, &axis);
    stalks
}

#[test]
fn a_forked_stalk_is_shorter_than_the_rest_of_its_bearer() {
    for spread in [30., 65., 90.] {
        for pedicel_variation in [0., 0.2, 0.3, 0.6, 1.] {
            for florets in [60., 250.] {
                let p = BloomParams {
                    spread,
                    pedicel_variation,
                    ..rowan(florets, 1.)
                };
                let mut forks = 0;
                for s in (0..60).map(|c| joined(&p, c)).collect::<Vec<_>>() {
                    for (k, along, long) in
                        s.iter().filter_map(|s| s.on.map(|o| (o.0, o.1, s.long)))
                    {
                        forks += 1;
                        let rest = s[k].long - along;
                        assert!(
                            long < rest + 1e-12,
                            "{long} m on {rest} m at {spread}, {pedicel_variation}"
                        );
                    }
                }
                assert!(forks > 60, "{forks} forks at {spread}, {pedicel_variation}");
            }
        }
    }
}

/// Each flower's way to the nearest other, over all clusters, on average.
fn nearest(ends: &[(Vec3, Vec3)]) -> f64 {
    let way = |c: &[(Vec3, Vec3)], i: usize| {
        let others = (0..c.len()).filter(|k| *k != i);
        let ways = others.map(|k| (c[k].1 - c[i].1).length());
        ways.fold(f64::INFINITY, f64::min)
    };
    let clusters = ends.chunks(60);
    let sum: f64 = clusters.flat_map(|c| (0..60).map(move |i| way(c, i))).sum();
    sum / ends.len() as f64
}

#[test]
fn groups_draw_together_and_nothing_jumps() {
    for (spread, pedicel_variation) in [(65., 0.), (65., 0.3), (30., 1.), (90., 0.6), (90., 1.)] {
        let at = |branching: f64| -> Vec<(Vec3, Vec3)> {
            let p = BloomParams {
                spread,
                pedicel_variation,
                ..rowan(60., branching)
            };
            let florets = umbels(&p).into_iter().flatten().filter(|(m, _)| !m.1);
            florets.map(|f| ends(&p, &f)).collect()
        };
        let bare = at(0.);
        let mut last = bare.clone();
        let (mut joint, mut flower) = (0.0_f64, 0.0_f64);
        for k in 1..=100 {
            let now = at(f64::from(k) / 100.);
            for ((foot, tip), (old, before)) in now.iter().zip(&last) {
                joint = joint.max((*foot - *old).length());
                flower = flower.max((*tip - *before).length());
            }
            last = now;
        }
        eprintln!("{spread}, {pedicel_variation}: joint {joint} m, flower {flower} m");
        // A joint crosses the whole stalk, 50 mm, in a tenth of the row.
        assert!(joint < 0.006, "a joint jumped {joint} m");
        assert!(flower < 0.003, "a flower jumped {flower} m");
        let (bare, forked) = (nearest(&bare), nearest(&last));
        assert!(forked < 0.8 * bare, "{forked} m apart, {bare} before");
    }
}

#[test]
fn a_cluster_forks_from_an_axis_of_length_too() {
    let p = BloomParams {
        rachis: 0.06,
        droop: 0.4,
        ..rowan(60., 0.8)
    };
    let axis = |m: &Matrix| {
        let v = |k: usize| Vec3::new(m.0[k].into(), m.0[k + 1].into(), m.0[k + 2].into());
        Axis::laid(v(12), v(4).normalized(), &p)
    };
    let mut borne = 0;
    for cluster in umbels(&p) {
        let axis = axis(&cluster.last().unwrap().0);
        let florets: Vec<_> = cluster.iter().filter(|(m, _)| !m.1).collect();
        let lines: Vec<_> = florets.iter().map(|f| ends(&p, f)).collect();
        let near = |foot: Vec3, a: Vec3, b: Vec3| {
            let t = (foot - a).dot(b - a) / (b - a).length_squared();
            (a + (b - a) * t.clamp(0., 1.) - foot).length()
        };
        for (i, (foot, _)) in lines.iter().enumerate() {
            let on_axis = (axis.points.windows(2))
                .map(|s| near(*foot, s[0], s[1]))
                .fold(f64::INFINITY, f64::min);
            let others = lines.iter().enumerate().filter(|(k, _)| *k != i);
            let on_stalk = others
                .map(|(_, (a, b))| near(*foot, *a, *b))
                .fold(f64::INFINITY, f64::min);
            borne += usize::from(on_axis > 1e-3);
            assert!(on_axis.min(on_stalk) < 0.25 * p.pedicel_width);
        }
    }
    assert!(borne > 30 * 60, "{borne}");
}

#[test]
fn a_bearer_keeps_its_stalk_before_its_own_flower_opens() {
    let p = BloomParams {
        lasts: 0.1,
        opens: 0.45,
        stagger: 1.,
        display_phase: 0.47,
        ..rowan(60., 0.9)
    };
    let r = read(&p);
    assert!(r.flowers < 60 * 60 && r.joints > 0, "{}", r.flowers);
    assert!(r.gap < 0.25 * p.pedicel_width, "{} m", r.gap);
    // It is placed at the size of the largest flower it bears, so that a
    // renderer draws it in no less detail, and its own flower stays shut.
    let mut shut = 0;
    for cluster in staged(&p) {
        let florets: Vec<_> = cluster.iter().filter(|(m, _)| !m.1).collect();
        let seat = cluster.last().unwrap().0;
        let seat = ends(&p, &(seat, 0.)).1;
        let line = |f: &(Matrix, [u8; 4])| ends(&p, &(f.0, f64::from(f.1[3]) / 255.));
        let size = |f: &(Matrix, [u8; 4])| {
            Vec3::new(f.0 .0[4].into(), f.0 .0[5].into(), f.0 .0[6].into()).length()
        };
        for (i, f) in florets.iter().enumerate() {
            shut += usize::from(f.1[0] == 0);
            let foot = line(f).0;
            if (foot - seat).length() < 2e-4 {
                continue;
            }
            let off = |k: usize| {
                let (a, b) = line(florets[k]);
                let t = (foot - a).dot(b - a) / (b - a).length_squared();
                (a + (b - a) * t.clamp(0., 1.) - foot).length()
            };
            // A sibling may leave at the very same joint.
            let mut touching = (0..florets.len()).filter(|k| *k != i && off(*k) < 1e-6);
            assert!(touching.any(|k| size(florets[k]) > 0.999 * size(f)));
        }
    }
    assert!(
        shut > 60,
        "{shut} stalks bear others before their own flower"
    );
}

#[test]
fn stalks_too_short_to_draw_yet_fork_too() {
    // Emerged by one step of 255, where the shorter stalks round to nothing.
    let p = BloomParams {
        axillary_share: 1. - 1. / 255.,
        pedicel_variation: 0.9,
        opens: 0.,
        display_phase: 0.5,
        ..rowan(60., 1.)
    };
    let mut shoot = crate::tree::Node::root();
    shoot.position = Vec3::new(0., 3., 0.);
    let tree = Tree {
        nodes: vec![shoot],
        blooms: vec![Bloom { node: 0, share: 1. }],
        ..Tree::default()
    };
    let (stalks, state) = matrices(&tree, &p, None, None, &[]).unwrap();
    assert!(state.iter().any(|s| s[3] == 0));
    assert!(stalks.iter().flat_map(|m| m.0).all(f32::is_finite));
}

#[test]
fn a_cluster_holds_any_number_and_each_floret_finds_its_rachis() {
    for florets in [64., 65., 128., 250.] {
        for p in [
            rowan(florets, 0.8),
            BloomParams {
                rachis: 0.05,
                ..rowan(florets, 0.)
            },
        ] {
            for cluster in umbels(&p).into_iter().take(3) {
                let marks: Vec<bool> = cluster.iter().map(|(m, _)| m.1).collect();
                let drawn = marks.iter().filter(|r| !**r).count();
                assert_eq!(drawn, florets as usize);
                assert!(marks.last().unwrap() & marks.split(|r| *r).all(|run| run.len() <= RUN));
                let rachis: Vec<_> = cluster.iter().filter(|(m, _)| m.1).collect();
                assert!(rachis.iter().all(|r| **r == *rachis[0]));
                assert_eq!(rachis.len(), (florets as usize).div_ceil(RUN));
            }
        }
    }
}

#[test]
fn a_fruiting_cluster_hangs_from_its_forks() {
    let p = BloomParams {
        fruit_set: 1.,
        ovary_expansion: 4.,
        lasts: 0.06,
        opens: 0.2,
        display_phase: 0.65,
        ..rowan(60., 0.8)
    };
    let mut worst = 0.0_f64;
    for cluster in staged(&p) {
        let florets: Vec<_> = cluster.iter().filter(|(m, _)| !m.1).collect();
        let ends =
            |p: &BloomParams, f: &(Matrix, [u8; 4])| ends(p, &(f.0, f64::from(f.1[3]) / 255.));
        let seat = ends(&p, cluster.last().unwrap()).1;
        assert!(florets.len() > 40);
        // Each bearer is drawn bent under its own fruit (`organ.wgsl`).
        let curve = |f: &(Matrix, [u8; 4])| -> Vec<Vec3> {
            let (foot, tip) = ends(&p, f);
            let way = (tip - foot).normalized();
            let up = Vec3::Y - way * way.y;
            let up = up * (1. / up.length_squared().max(1e-4).sqrt());
            let size = Vec3::new(f.0 .0[4].into(), f.0 .0[5].into(), f.0 .0[6].into()).length();
            let size = size * f64::from(f.1[1]) / 255.;
            let load = fruit::load(p.petal_length * p.ovary_expansion * size, p.axial_expansion);
            let bend = 0.58 * (tip - foot).length() * fruit::flex(load * p.pedicel);
            (0..=400)
                .map(|k| f64::from(k) / 400.)
                .map(|t| foot + (tip - foot) * t + up * (bend * t * (1. - t)))
                .collect()
        };
        let curves: Vec<_> = florets.iter().map(|f| curve(f)).collect();
        for (i, f) in florets.iter().enumerate() {
            let foot = ends(&p, f).0;
            let others = curves.iter().enumerate().filter(|(k, _)| *k != i);
            let off = others
                .flat_map(|(_, c)| c.iter().map(|at| (*at - foot).length()))
                .fold((foot - seat).length(), f64::min);
            worst = worst.max(off);
        }
    }
    assert!(worst < 0.5 * p.pedicel_width, "{worst} m off");
}
