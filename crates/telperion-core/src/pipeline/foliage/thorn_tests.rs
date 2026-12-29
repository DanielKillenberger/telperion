//! The shape of one prickle, and where it stands on the bark that is drawn.
use super::*;
use crate::presets::Preset;
use std::collections::HashMap;

fn corners(e: &Element, triangle: &[u32]) -> [Vec3; 3] {
    [0, 1, 2].map(|k| e.positions[triangle[k] as usize])
}

/// Every level is closed but for the rim under the bark, and faces outward.
#[test]
fn a_prickle_is_closed_and_faces_out() {
    for hook in [0., 0.5, 1.] {
        let e = element(0.02, hook).unwrap();
        assert_eq!(e.levels.len(), LEVELS.len());
        for level in &e.levels {
            let range = level.indices.start as usize..level.indices.end as usize;
            let triangles = &e.level_indices[range];
            let mut edges: HashMap<(u32, u32), i32> = HashMap::new();
            for t in triangles.chunks_exact(3) {
                for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                    let way = if a < b { 1 } else { -1 };
                    *edges.entry((a.min(b), a.max(b))).or_default() += way;
                }
                let [a, b, c] = corners(&e, t);
                let out = (b - a).cross(c - a);
                assert!(out.length() > 0., "a triangle of no size");
                // The middle of the line where its corners' rings are.
                let ring = |&i: &u32| match e.positions[i as usize].y < 0. {
                    true => line(hook, RINGS[0].0).0,
                    false => line(hook, e.coords[2 * i as usize].into()).0,
                };
                let axis = t.iter().map(ring).fold(Vec3::ZERO, |sum, at| sum + at);
                let middle = a + b + c - axis * 0.02;
                assert!(out.dot(middle) > 0., "hook {hook}");
            }
            for (&(a, b), &sum) in &edges {
                let rim = [a, b].iter().all(|&i| e.positions[i as usize].y < 0.);
                assert!(sum == 0 || rim, "an open edge above the bark");
            }
        }
    }
}

/// The point leans over by degree as the hook rises.
#[test]
fn a_hook_bends_the_point_by_degree() {
    let points = (0..=20).map(|k| line(f64::from(k) * 0.05, 1.).0);
    let points: Vec<Vec3> = points.collect();
    assert!((points[0] - Vec3::Y).length() < 1e-9);
    for pair in points.windows(2) {
        assert!((pair[1] - pair[0]).length() < 0.06);
        assert!(pair[1].y < pair[0].y);
    }
    assert!(points[20].z > 0.6);
}

/// Each prickle's foot meets the bark's own surface, on a round trunk and a
/// fluted one alike, and the low cone's edge is hidden in it.
#[test]
fn no_prickle_floats_and_none_drowns() {
    for (preset, age) in [
        (Preset::EuropeanBeech, 15.),
        (Preset::OregonWhiteOak, 30.),
        (Preset::Telperion, 20.),
    ] {
        let mut f = preset.parameters();
        f.age = age;
        f.traits.form.prickle_density = 60.;
        let mesh = crate::mesh::build(&f).unwrap();
        let wood = mesh.wood.as_ref().unwrap();
        let thorns = mesh.thorns.as_ref().unwrap();
        let instances = &thorns.foliage.instances;
        assert!(instances.len() > 50, "{preset:?}: {}", instances.len());
        assert_eq!(thorns.runs.len(), instances.len());
        let mut triangles = Vec::new();
        for chunk in &wood.chunks {
            let vertex = |&i: &u16| {
                let p = &chunk.positions[3 * usize::from(i)..][..3];
                Vec3::new(p[0].into(), p[1].into(), p[2].into())
            };
            let corners: Vec<Vec3> = chunk.indices.iter().map(vertex).collect();
            triangles.extend(corners.chunks_exact(3).map(|t| [t[0], t[1], t[2]]));
        }
        for k in (0..instances.len()).step_by(instances.len() / 40) {
            let at = instances.position(k);
            let gaps = triangles
                .iter()
                .map(|&[a, b, c]| from_triangle(at, a, b, c));
            let gap = gaps.fold(f64::MAX, f64::min);
            // The skirt reaches 0.4 of its length under the bark.
            let length =
                f.traits.form.prickle_length * instances.reference.scale(instances.leaves[k]);
            assert!(gap < 0.4 * length, "{preset:?}: {gap} m off its bark");
        }
    }
}

/// How far `p` is from a triangle.
fn from_triangle(p: Vec3, a: Vec3, b: Vec3, c: Vec3) -> f64 {
    let across = (b - a).cross(c - a);
    let size = across.length();
    let sides = [(a, b), (b, c), (c, a)];
    let inside = |&(u, v): &(Vec3, Vec3)| (v - u).cross(p - u).dot(across) >= 0.;
    if size > 0. && sides.iter().all(inside) {
        return (p - a).dot(across).abs() / size;
    }
    let edge = |(u, v): (Vec3, Vec3)| {
        let along = v - u;
        let share = (p - u).dot(along) / along.dot(along).max(1e-30);
        p.distance(u + along * share.clamp(0., 1.))
    };
    sides.map(edge).into_iter().fold(f64::MAX, f64::min)
}

/// What draws flowers is never handed a prickle, and a tree without any
/// carries none.
#[test]
fn a_prickle_is_no_flower() {
    let mut f = Preset::EuropeanBeech.parameters();
    f.age = 12.;
    let bare = crate::mesh::drawn(&f).unwrap();
    f.traits.form.prickle_density = 200.;
    let prickly = crate::mesh::drawn(&f).unwrap();
    let flowers = |m: &crate::mesh::TreeMesh| m.organ.as_ref().map(|o| o.instances.len());
    assert!(bare.thorns.is_none() && prickly.thorns.is_some());
    assert_eq!(flowers(&bare), flowers(&prickly));
}
