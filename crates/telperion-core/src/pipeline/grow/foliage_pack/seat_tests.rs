//! The packer's leaves beside the joints the near mesh draws.
use crate::math::Vec3;
use crate::mesh;
use crate::pipeline;
use crate::pipeline::surface::twig_joint::Shoot;
use crate::presets::{Family, Preset};
use crate::surface::{Curve, CurveRun};

/// The wood of `curve` nearest to `at`: how far off it is, its way along the
/// wood, and its run.
fn nearest(curve: &Curve, at: Vec3) -> (f64, f64, &CurveRun) {
    let spans = curve.runs.iter().filter(|r| !r.root).flat_map(|r| {
        let points = curve.run_points(r);
        points.windows(2).map(move |w| (r, w))
    });
    let on = spans.map(|(r, w)| {
        let way = w[1].centre - w[0].centre;
        let t = ((at - w[0].centre).dot(way) / way.length_squared().max(1e-18)).clamp(0., 1.);
        let off = w[0].centre.lerp(w[1].centre, t).distance(at);
        (off, w[0].along + (w[1].along - w[0].along) * t, r)
    });
    on.min_by(|a, b| a.0.total_cmp(&b.0)).unwrap()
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
        family.skeleton.twigs.twig.internode_length = 1e-3;
        let (even, grew) = laid(&family);
        assert!(curve.joints.high > 0. && even.joints.high == 0.);
        assert_eq!(places.len(), grew.len());
        let moved = |at: Vec3| grew.iter().all(|p| p.distance(at) > 1e-5);
        let set = 1 + curve.joints.paired.round() as usize;
        let together = |at: Vec3| places.iter().filter(|p| p.distance(at) < 1e-6).count();
        let (mut seated, mut asked) = (0, 0);
        for &leaf in places.iter().step_by((places.len() / 80).max(1)) {
            let (far, along, run) = nearest(&curve, leaf);
            let points = curve.run_points(run);
            let shoot = Shoot {
                foot: points[0].along,
                end: points.last().unwrap().along,
                whole: !run.cut,
            };
            let near = curve.joints.listed(shoot, along - 0.05, along + 0.05);
            let near = near.iter().filter(|j| !j.ring).map(|j| j.at);
            let off = |at: &f64| (at - along).abs();
            let joint = near.min_by(|a, b| off(a).total_cmp(&off(b)));
            let at = joint.unwrap_or_else(|| panic!("{preset:?}: no joint by a leaf"));
            // A shoot is drawn from a little way inside its bearer, which
            // stretches the wood up to its first own node by as much.
            let sunk = along < points[1].along;
            let most = 5e-4 + if sunk { points[0].radius } else { 0. };
            // Between two rings the wood is drawn bowed; `attachment_tests` hold
            // a leaf to its bark.
            let thick = points.iter().map(|p| p.radius).fold(0., f64::max);
            assert!(far < thick, "{preset:?}: {far} off its wood");
            asked += 1;
            if moved(leaf) {
                seated += 1;
                let (off, there) = (off(&at), together(leaf));
                assert!(off < most, "{preset:?}: {off} off its joint");
                assert!(there <= set + 2, "{preset:?}: {there} at a joint");
                continue;
            }
            if off(&at) < most {
                continue;
            }
            let b = points.partition_point(|p| p.along < at);
            let [a, b] = [&points[b.max(1) - 1], &points[b.max(1)]];
            let place = a
                .centre
                .lerp(b.centre, (at - a.along) / (b.along - a.along));
            let near = places.iter().filter(|p| p.distance(place) < thick + 1e-3);
            let there = near.map(|&p| together(p)).max().unwrap_or(0);
            assert!(there > 2, "{preset:?}: {there} at a joint by a loose leaf");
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
