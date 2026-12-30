//! The packer's leaves beside the joints the near mesh draws.
use crate::math::Vec3;
use crate::mesh;
use crate::pipeline::surface::twig_joint::Shoot;
use crate::presets::Preset;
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

#[test]
fn a_leaf_stands_where_its_shoot_has_a_joint() {
    for preset in [
        Preset::SilverBirch,
        Preset::EuropeanBeech,
        Preset::OregonWhiteOak,
        Preset::JapaneseMaple,
        Preset::WeepingWillow,
    ] {
        let mut family = preset.parameters();
        family.age = 12.;
        let tree = mesh::drawn(&family).unwrap();
        let (curve, leaves) = (&tree.curve, &tree.foliage.instances);
        let step = (leaves.len() / 80).max(1);
        for leaf in leaves.leaves.iter().step_by(step) {
            let (far, along, run) = nearest(curve, leaves.reference.position(*leaf));
            let points = curve.run_points(run);
            let shoot = Shoot {
                foot: points[0].along,
                end: points.last().unwrap().along,
                whole: !run.cut,
            };
            let near = curve.joints.between(shoot, along - 0.05, along + 0.05);
            let near = near.filter(|j| !j.ring).map(|j| (j.at - along).abs());
            let off = near.fold(1., f64::min);
            // A shoot is drawn from a little way inside its bearer, which
            // stretches the wood up to its first own node by as much.
            let sunk = along < points[1].along;
            let most = 5e-4 + if sunk { points[0].radius } else { 0. };
            // Between two rings the wood is drawn bowed; `attachment_tests` hold
            // a leaf to its bark.
            let thick = points.iter().map(|p| p.radius).fold(0., f64::max);
            assert!(
                far < thick && off < most,
                "{preset:?}: {far} {off} of {most}"
            );
        }
    }
}
