//! The packer's leaves beside the rings the near mesh draws.
use crate::math::Vec3;
use crate::mesh;
use crate::presets::Preset;
use crate::pipeline::surface::twig_joint;

/// The place on `mesh`'s twigs nearest to `at`: how far off it is, its way
/// along the wood, its radius there and the wood's direction.
fn nearest(curve: &crate::surface::Curve, at: Vec3) -> (f64, f64, f64, Vec3) {
    let spans = curve.runs.iter().filter(|r| !r.root).flat_map(|r| {
        let points = &curve.points[r.first as usize..][..r.count as usize];
        points.windows(2)
    });
    let on = spans.map(|w| {
        let way = w[1].centre - w[0].centre;
        let t = ((at - w[0].centre).dot(way) / way.length_squared().max(1e-18)).clamp(0., 1.);
        (
            w[0].centre.lerp(w[1].centre, t).distance(at),
            w[0].along + (w[1].along - w[0].along) * t,
            w[0].radius + (w[1].radius - w[0].radius) * t,
            way.normalized(),
        )
    });
    on.min_by(|a, b| a.0.total_cmp(&b.0)).unwrap()
}

#[test]
fn a_leaf_stands_where_its_shoot_has_a_ring() {
    for (preset, age) in [
        (Preset::SilverBirch, 6.),
        (Preset::SilverBirch, 25.),
        (Preset::EuropeanBeech, 25.),
        (Preset::WeepingWillow, 25.),
        (Preset::OregonWhiteOak, 25.),
        (Preset::JapaneseMaple, 25.),
    ] {
        let mut family = preset.parameters();
        family.age = age;
        let tree = mesh::drawn(&family).unwrap();
        let apart = tree.curve.joints;
        let leaves = &tree.foliage.instances;
        let step = (leaves.len() / 60).max(1);
        let mut at_joint = std::collections::HashMap::<[i64; 3], Vec<Vec3>>::new();
        for i in 0..leaves.len() {
            let m = leaves.matrix(i);
            let foot = leaves.reference.position(leaves.leaves[i]);
            let cell = [foot.x, foot.y, foot.z].map(|v| (v * 2000.).round() as i64);
            let way = Vec3::new(m[4] as f64, m[5] as f64, m[6] as f64).normalized();
            at_joint.entry(cell).or_default().push(way);
        }
        let mut held = [0; 6];
        let mut counts: Vec<usize> = at_joint.values().map(Vec::len).collect();
        counts.sort();
        println!("{preset:?} {age} counts at a joint, tenths {:?}", (0..=10).map(|t| counts[(counts.len() - 1) * t / 10]).collect::<Vec<_>>());
        let mut close = vec![];
        for ways in at_joint.values() {
            held[ways.len().min(5)] += 1;
            for i in 1..ways.len() {
                let near = |j: usize| ways[i].dot(ways[j]).clamp(-1., 1.).acos().to_degrees();
                close.push((0..i).map(near).fold(180., f64::min));
            }
        }
        close.sort_by(f64::total_cmp);
        let under = |d: f64| close.iter().filter(|c| **c < d).count() as f64 / close.len().max(1) as f64;
        println!("{preset:?} leaves at a joint {held:?}; nearest other under 15° {:.2} 30° {:.2} 60° {:.2}", under(15.), under(30.), under(60.));
        let (mut off, mut high, mut wide) = (vec![], vec![], vec![]);
        for leaf in leaves.leaves.iter().step_by(step) {
            let at = leaves.reference.position(*leaf);
            let (far, along, radius, _) = nearest(&tree.curve, at);
            let from = along - twig_joint::nearest(along, apart);
            off.push(from.abs());
            wide.push(far);
            high.push(twig_joint::ring(radius, from)[0] / radius);
        }
        for v in [&mut off, &mut high, &mut wide] {
            v.sort_by(f64::total_cmp);
        }
        let q = |v: &[f64]| [0.1, 0.5, 0.9, 1.0].map(|p| v[((v.len() - 1) as f64 * p) as usize]);
        println!(
            "{preset:?} apart {apart:.4} leaves {} off {:.5?} high {:.3?} wide {:.5?}",
            leaves.len(),
            q(&off),
            q(&high),
            q(&wide)
        );
    }
}
