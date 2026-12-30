//! The shape of one prickle, and where it stands on the bark that is drawn.
use super::*;
use crate::{pipeline::Detail, presets::Preset};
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
        f.traits.form.prickle_density = 90.;
        let mut session = crate::mesh::GrowthSession::begin(f.clone()).unwrap();
        session.grow_to(age).unwrap();
        for cut in [false, true] {
            if cut {
                let face = ([0., 1., 0.], [-0.6, -0.8, 0.]);
                let slant = crate::Solid::from_world([0.; 3], 0., &[face]);
                session.cut(&slant).unwrap();
            }
            let (mesh, _) = session.mesh_with_detail(age, Detail::FULL, None).unwrap();
            all_stand_on_the_wood(&f, &mesh, preset);
        }
    }
}

fn all_stand_on_the_wood(f: &crate::Family, mesh: &crate::mesh::TreeMesh, preset: Preset) {
    let wood = mesh.wood.as_ref().unwrap();
    let thorns = mesh.thorns.as_ref().unwrap();
    let instances = &thorns.foliage.instances;
    assert!(instances.len() > 40, "{preset:?}: {}", instances.len());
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
        // The skirt reaches 0.35 of its length under the bark.
        let length = f.traits.form.prickle_length * instances.reference.scale(instances.leaves[k]);
        assert!(gap < 0.3 * length, "{preset:?}: {gap} m off its bark");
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

/// The low cone's edge stays in the wood, on a thin limb as on a stout one, and
/// on a leafy shoot whose prickles are longer than it is thick.
#[test]
fn no_foot_is_wider_than_its_wood() {
    use crate::pipeline::{input::Inputs, skeleton, GrowInput};
    let trees = [
        (Preset::EuropeanBeech, 14., 0.),
        (Preset::OregonWhiteOak, 20., 0.),
        (Preset::EuropeanBeech, 8., 1.),
    ];
    let seeds = (1..=4).flat_map(|seed| trees.map(|tree| (seed, tree)));
    for (seed, (preset, age, early)) in seeds {
        let mut f = preset.parameters();
        (f.age, f.skeleton.seed) = (age, seed);
        let form = &mut f.traits.form;
        (form.prickle_density, form.prickle_length) = (300., 0.08);
        form.prickle_early = early;
        let tree = skeleton(GrowInput::of(&f).unwrap()).unwrap().tree;
        let surface = Inputs::grown(&f, &tree).surface;
        let thorns = thorns(&tree, &surface, None, 0.).unwrap().unwrap();
        let mut nodes = tree.prickles.each.iter().map(|p| p.node);
        let bark = AttachmentSurface::under(&tree, &surface, &mut nodes).unwrap();
        let (own, shape) = (&thorns.foliage.instances, &thorns.foliage.element);
        let rim: Vec<Vec3> = shape
            .positions
            .iter()
            .copied()
            .filter(|p| p.y < 0.)
            .collect();
        let widths: Vec<f32> = thorns.widths().collect();
        let (mut asked, mut bare, mut thin, mut furthest) = (0, 0, 0, 0_f64);
        for (k, p) in tree.prickles.each.iter().enumerate() {
            let node = p.node as usize;
            let end = &tree.nodes[node];
            let start = tree.nodes[end.parent.unwrap() as usize].position;
            let axis = end.position - start;
            let m = own.reference.unpack(own.leaves[k]);
            let column = |c: usize| Vec3::new(m[c].into(), m[c + 1].into(), m[c + 2].into());
            // As every renderer draws it, narrowed across its limb.
            let wide = f64::from(widths[k]);
            let place = |v: &Vec3| {
                column(0) * (v.x * wide) + column(4) * v.y + column(8) * v.z + column(12)
            };
            for at in rim.iter().map(place) {
                let share = (at - start).dot(axis) / axis.length_squared();
                if !(0.0..=1.).contains(&share) {
                    continue;
                }
                let middle = start + axis * share;
                let radius = end.start_radius + (end.radius - end.start_radius) * share;
                let out = (at - middle).normalized();
                let Some(on) = bark.point(node, middle, out, radius) else {
                    continue;
                };
                asked += 1;
                thin += usize::from(radius < 0.006);
                let past = at.distance(middle) - on.distance(middle);
                bare += usize::from(past > 0.);
                furthest = furthest.max(past / (f64::from(p.size) * 0.08));
            }
        }
        let longest = tree.prickles.each.iter().zip(&thorns.radii).map(|(p, r)| {
            // In radii of its wood.
            f64::from(p.size) * 0.08 / f64::from(*r)
        });
        let longest = longest.fold(0., f64::max);
        assert!(longest <= 3.001, "{longest} radii long");
        assert!(early == 0. || longest > 2.9, "{longest} radii long");
        assert!(thin > 200, "{thin} of {asked} on thin wood");
        // Its foot is straight, so where a limb bends or its flute turns one in
        // thousands comes out by a hair.
        let shows = format!("{preset:?} {seed}: {bare} of {asked} edges, by {furthest} lengths");
        assert!(bare * 2000 < asked && furthest < 0.06, "{shows}");
    }
}
