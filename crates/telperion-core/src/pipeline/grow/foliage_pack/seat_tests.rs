//! The packer's leaves beside the joints the near mesh draws.
use super::{about, hand, onward};
use crate::math::Vec3;
use crate::mesh;
use crate::pipeline;
use crate::pipeline::surface::twig_joint::Shoot;
use crate::pipeline::surface::{middle, CurvePoint};
use crate::presets::{Family, Preset};
use crate::surface::{Curve, CurveRun};

/// How finely the bow of the wood between two rings is followed.
const STEPS: usize = 512;
/// How far off the wood a leaf may stand, in metres.
const ON: f64 = 5e-4;

/// Every shoot of `curve` that `at` lies on, bowed between its rings as it is
/// drawn, with its way along it: at a fork that is more than one.
fn under(curve: &Curve, at: Vec3) -> Vec<(f64, &CurveRun)> {
    let on = |r: &CurveRun| {
        let spans = curve.run_points(r).windows(2);
        // The bow leaves the chord by a quarter of its length at most.
        let near = spans.filter(|w| {
            let way = w[1].centre - w[0].centre;
            let t = ((at - w[0].centre).dot(way) / way.length_squared().max(1e-18)).clamp(0., 1.);
            (w[0].centre + way * t).distance(at) <= way.length() / 4. + ON
        });
        let steps = near.flat_map(|w| (0..STEPS).map(move |k| (w, k)));
        let places = steps.map(|(w, k)| {
            let [a, b] = [k, k + 1].map(|k| middle(&w[0], &w[1], k as f64 / STEPS as f64));
            let way = b - a;
            let t = ((at - a).dot(way) / way.length_squared().max(1e-18)).clamp(0., 1.);
            let along = w[0].along + (w[1].along - w[0].along) * (k as f64 + t) / STEPS as f64;
            ((a + way * t).distance(at), along)
        });
        let (off, along) = places.min_by(|a, b| a.0.total_cmp(&b.0))?;
        (off < ON).then_some(along)
    };
    let runs = curve.runs.iter().filter(|r| !r.root);
    runs.filter_map(|r| Some((on(r)?, r))).collect()
}

/// Where the wood that bears each limb's leaves begins, on a tree of `family`.
fn begins(family: &Family) -> Vec<Vec3> {
    let input = pipeline::GrowInput::of(family).unwrap();
    let mut tree = pipeline::skeleton(input).unwrap().tree;
    let inputs = pipeline::Inputs::grown(family, &tree);
    pipeline::clothe(&mut tree, &inputs, pipeline::Request::drawn()).unwrap();
    let limbs = &tree.carried.as_ref().unwrap().bearers;
    // A run's nodes are numbered from its foot, and the first that bears a
    // limb's leaves ends the first length of its own wood there.
    let own = limbs.iter().flat_map(|b| {
        let mut first = std::collections::BTreeMap::new();
        for span in &b.spans {
            let run = tree.nodes[span.node as usize].branch;
            let node = first.entry(run).or_insert(span.node);
            *node = span.node.min(*node);
        }
        first.into_values()
    });
    let foot = |n: u32| tree.nodes[n as usize].parent.unwrap() as usize;
    own.map(|n| tree.nodes[foot(n)].position).collect()
}

/// The wood of a tree and where each of its leaves was laid. Its stored place
/// lies some tenths of a millimetre off, by its key.
fn laid(family: &Family) -> (Curve, Vec<Vec3>) {
    let request = pipeline::Request {
        laid: true,
        ..pipeline::Request::drawn()
    };
    let built = pipeline::build(family, request).unwrap().outputs;
    let laid = built.leaves.unwrap().laid.unwrap().into_iter();
    let place = |p: [f32; 3]| {
        let [x, y, z] = p.map(f64::from);
        Vec3::new(x, y, z)
    };
    (built.curve.unwrap(), laid.map(place).collect())
}

/// Each leaf stands at a joint, or where it grew if the joint next to it has
/// the leaves it takes; no joint has more. The same tree without joints says
/// where its leaves grew.
#[test]
fn a_leaf_stands_where_its_shoot_has_a_joint_with_room() {
    for preset in [
        Preset::SilverBirch,
        Preset::EuropeanBeech,
        Preset::OregonWhiteOak,
        Preset::JapaneseMaple,
        Preset::WeepingWillow,
    ] {
        let mut family = preset.parameters();
        family.age = 12.;
        let (curve, places) = laid(&family);
        let foots = begins(&family);
        family.skeleton.twigs.twig.internode_length = 1e-3;
        let (even, grew) = laid(&family);
        assert!(curve.joints.high > 0. && even.joints.high == 0.);
        assert_eq!(places.len(), grew.len());
        let moved = |at: Vec3| grew.iter().all(|p| p.distance(at) > 1e-5);
        let set = 1 + curve.joints.paired.round() as usize;
        let together = |at: Vec3| places.iter().filter(|p| p.distance(at) < 1e-6).count();
        let (mut seated, mut asked) = (0, 0);
        for &leaf in places.iter().step_by((places.len() / 1000).max(1)) {
            let shoots = under(&curve, leaf);
            assert!(!shoots.is_empty(), "{preset:?}: a leaf off its wood");
            asked += 1;
            let there = together(leaf);
            assert!(
                there <= set + 2 || !moved(leaf),
                "{preset:?}: {there} at a joint"
            );
            seated += usize::from(moved(leaf));
            let stands = shoots.iter().any(|&(along, run)| {
                let points = curve.run_points(run);
                let shoot = Shoot {
                    foot: points[0].along,
                    end: points.last().unwrap().along,
                    whole: !run.cut,
                };
                let joints = curve.joints.listed(shoot, shoot.foot, shoot.end);
                let joints: Vec<_> = joints.iter().filter(|j| !j.ring).map(|j| j.at).collect();
                // A shoot is drawn from a little way inside its bearer, which
                // stretches the wood up to its first own node by as much.
                let sunk = along < points[1].along;
                let most = 5e-4 + if sunk { points[0].radius } else { 0. };
                if joints.iter().any(|at| (at - along).abs() < most) {
                    return true;
                }
                if moved(leaf) {
                    return false;
                }
                let thick = points.iter().map(|p| p.radius).fold(0., f64::max);
                let full = |at: f64| {
                    let b = points.partition_point(|p| p.along < at);
                    let b = b.clamp(1, points.len() - 1);
                    let [a, b] = [&points[b - 1], &points[b]];
                    let place = middle(a, b, (at - a.along) / (b.along - a.along));
                    let near = places.iter().filter(|p| p.distance(place) < thick + 1e-3);
                    near.map(|&p| together(p)).max().unwrap_or(0) > 2
                };
                // It takes no joint below the ring where its limb's own wood
                // begins, but the next one up; a shoot without one has it where
                // it grew.
                let past = joints.partition_point(|&at| at < along);
                let (below, above) = (joints[..past].last(), joints.get(past));
                let own = |p: &CurvePoint| foots.iter().any(|f| f.distance(p.centre) < 1e-6);
                let ringed = |low: f64| {
                    let mut on = points.iter().filter(|p| low < p.along && p.along <= along);
                    on.any(own)
                };
                let off = |at: Option<&f64>| at.map_or(f64::MAX, |at| (at - along).abs());
                let least = off(below).min(off(above)) + 2. * most;
                let next = [below, above].into_iter().flatten();
                let mut next = next.filter(|&&at| (at - along).abs() <= least);
                let begins = off(below) <= least && below.is_some_and(|&low| ringed(low));
                next.any(|&at| full(at))
                    || begins && above.is_none_or(|&at| full(at))
                    || joints.is_empty()
            });
            assert!(stands, "{preset:?}: a loose leaf by a joint with room");
        }
        println!("{preset:?}: {seated} of {asked} at joints");
        assert!(3 * seated > asked);
    }
}

/// Joints say where a leaf stands on its shoot. Which leaves a bough sheds at
/// its foot, how large they grow towards its tip and how thick the wood is that
/// bears them stay as they were: where each leaf is alone, and in a birch's shoot.
#[test]
fn joints_change_no_leaf_s_size_and_no_wood() {
    for preset in [Preset::Telperion, Preset::SilverBirch] {
        let mut family = preset.parameters();
        family.age = 12.;
        family.canopy.basal_shedding = 0.4;
        family.canopy.apical_tuft = 0.7;
        let tree = mesh::drawn(&family).unwrap();
        family.skeleton.twigs.twig.internode_length = 1e-3;
        let even = mesh::drawn(&family).unwrap();
        assert!(tree.curve.joints.high > 0. && even.curve.joints.high == 0.);
        // The leaves are kept in the order of their places.
        let [leaves, same] = [&tree, &even].map(|t| {
            let all = &t.foliage.instances;
            let sizes = all.leaves.iter().map(|&l| all.reference.scale(l));
            let mut sizes: Vec<_> = sizes.collect();
            sizes.sort_by(f64::total_cmp);
            sizes
        });
        assert_eq!(leaves.len(), same.len());
        for (a, b) in leaves.iter().zip(&same) {
            assert!((a / b - 1.).abs() < 0.004, "{preset:?}: {a} for {b}");
        }
        let [wood, bare] = [&tree, &even].map(|t| t.curve.points.iter().map(|p| p.radius));
        assert!(wood.eq(bare), "{preset:?}: other wood");
    }
}

/// Where a limb has more shoots than its twigs have room for, their leaves
/// spread along the wood: no place has more than a joint takes. The willow had
/// 93 at one place and the birch 23.
#[test]
fn no_leaves_pile_up_on_a_crowded_twig() {
    for preset in [Preset::WeepingWillow, Preset::SilverBirch] {
        let mut family = preset.parameters();
        family.age = 12.;
        let (curve, places) = laid(&family);
        let most = 1 + curve.joints.paired.round() as usize + 2;
        let mut at: Vec<_> = places.iter().map(|p| [p.x, p.y, p.z]).collect();
        at.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let pile = at.chunk_by(|a, b| a == b).map(<[_]>::len).max().unwrap();
        assert!(pile <= most, "{preset:?}: {pile} leaves at one place");
    }
}

/// The way leaf `i` of a shoot faces across the wood at a joint that has
/// `before` leaves, where a species' leaves stand `spiral` apart.
fn faces(spiral: f64, i: u32, before: u32) -> Vec3 {
    // As `spray/broad.rs` sets a leaf's side: across the shoot, from X to Z.
    let (sin, cos) = (f64::from(i) * spiral).sin_cos();
    about(
        Vec3::new(cos, 0., sin),
        Vec3::Y,
        onward(before, hand(spiral)),
    )
}

/// The leaves of a shoot that follow each other at a joint go on round it,
/// whichever way round a species' leaves go. Turned against their own spiral
/// they lay on each other.
#[test]
fn leaves_at_a_joint_go_on_round_it() {
    use super::super::TURN;
    for spiral in [TURN, std::f64::consts::PI, std::f64::consts::TAU - TURN] {
        for i in 0..5 {
            let near = faces(spiral, i, 0).dot(faces(spiral, i + 1, 1));
            assert!(near < 0.7, "{spiral:.2}: leaf {i} and the next: {near}");
        }
    }
}

/// From a spiral of 140 degrees to one of 220 no leaf at a joint jumps, and
/// none comes to lie on the one before it.
#[test]
fn the_turn_at_a_joint_passes_smoothly_from_one_way_to_the_other() {
    const STEP: f64 = 0.01;
    let spiral = |step: u32| (140. + STEP * f64::from(step)).to_radians();
    for step in 0..8000 {
        for (i, before) in (0..5).flat_map(|i| (0..3).map(move |b| (i, b))) {
            let [from, to] = [step, step + 1].map(|s| faces(spiral(s), i, before));
            let moved = from.dot(to).clamp(-1., 1.).acos().to_degrees();
            // Its own spiral moves it by `i` steps, and the joint by under five
            // for each leaf before it: 137.5 degrees over 30.
            let most = STEP * (f64::from(i) + 4.6 * f64::from(before)) + 1e-4;
            assert!(moved <= most, "{step}: leaf {i} after {before}: {moved}");
        }
        let near = faces(spiral(step), 0, 0).dot(faces(spiral(step), 1, 1));
        assert!(near < 0.7, "{step}: {near}");
    }
}

/// On a grown birch the leaves of one joint point apart, on one whose leaves go
/// round the other way as well. Its joints stand far apart, so that a shoot has
/// several leaves at one. Some four in a hundred pairs point alike; turned
/// against their spiral it was forty.
#[test]
fn a_birch_of_either_hand_spreads_the_leaves_of_a_joint() {
    use super::super::TURN;
    for spiral in [TURN, std::f64::consts::TAU - TURN] {
        let mut family = Preset::SilverBirch.parameters();
        family.age = 12.;
        family.traits.form.phyllotaxis_rad = spiral;
        family.skeleton.twigs.twig.internode_length = 0.1;
        let request = pipeline::Request {
            laid: true,
            ..pipeline::Request::drawn()
        };
        let leaves = pipeline::build(&family, request).unwrap().outputs.leaves;
        let leaves = leaves.unwrap();
        let all = &leaves.instances;
        let ways = all.leaves.iter().map(|&leaf| {
            let m = all.reference.unpack(leaf).map(f64::from);
            [4, 8].map(|c| Vec3::new(m[c], m[c + 1], m[c + 2]).normalized())
        });
        let mut set: Vec<_> = leaves.laid.as_ref().unwrap().iter().zip(ways).collect();
        set.sort_by(|a, b| a.0.partial_cmp(b.0).unwrap());
        let (mut pairs, mut alike) = (0, 0);
        for joint in set.chunk_by(|a, b| a.0 == b.0) {
            for (i, (_, [a, up])) in joint.iter().enumerate() {
                for (_, [b, down]) in &joint[..i] {
                    pairs += 1;
                    alike += usize::from(a.dot(*b) > 0.966 && up.dot(*down) > 0.966);
                }
            }
        }
        assert!(pairs > 1000, "spiral {spiral:.2}: only {pairs} pairs meet");
        assert!(
            alike * 10 < pairs,
            "spiral {spiral:.2}: {alike} of {pairs} pairs alike"
        );
    }
}
