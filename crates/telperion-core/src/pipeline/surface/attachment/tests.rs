//! The rings read in place from the ring step against the rings a sweep
//! computes.
use super::*;
use crate::presets::{by_identity, Preset, CATALOGUE, IN_WORK};

/// Every node's ring neighbourhood holds the same points, and a seat
/// projected from its axis lands on the same point, on every shipped and
/// in-work family seated on its rings: fork sockets, caps, the flare and the
/// palm's leaf bases, under the parallel ring step and the serial one; and
/// the drawn rings make the wood a plain build does.
#[test]
fn contacts_read_from_the_wood_are_the_swept_ones() {
    let _turn = crate::one_tree::turn();
    for &(_, id, _, _) in CATALOGUE.iter().chain(IN_WORK) {
        let mut family =
            by_identity(id).unwrap_or_else(|_| Preset::from_id(id).unwrap().parameters());
        family.canopy.surface_contact = 1.0;
        let x = crate::pipeline::executor::grow(&family)
            .unwrap()
            .expansion()
            .unwrap();
        let tree = x.tree();
        let (height, params) = (
            crate::pipeline::grown_envelope(tree).height,
            &family.surface,
        );
        let swept = AttachmentSurface::new(tree, height, params).unwrap();
        let plain = build(tree, height, params).unwrap();
        for drawn in [true, false] {
            let sweep = Sweep {
                drawn,
                edges: true,
                distances: false,
            };
            // Drawn rings as the parallel step sweeps them, bare ones in turn.
            let limit = if drawn { CHUNK_VERTICES } else { usize::MAX };
            let rings = super::rings::rings_mode(
                tree,
                height,
                params,
                SurfaceExtra::default(),
                sweep,
                None,
                drawn,
                limit,
            );
            let rings = rings.unwrap();
            let read = AttachmentSurface::on_wood(&rings).unwrap();
            for (node, n) in tree.nodes.iter().enumerate().skip(1) {
                let parent = tree.nodes[n.parent.unwrap() as usize].position;
                let origin = (parent + n.position) * 0.5;
                let side = (n.position - parent).cross(Vec3::new(0.3, 0.1, 0.9));
                if side.length_squared() <= 0.0 {
                    continue;
                }
                let radial = side * (1.0 / side.length_squared().sqrt());
                let seat = |s: &AttachmentSurface| s.point(node, origin, radial, n.radius);
                assert_eq!(seat(&read), seat(&swept), "{id} {node}");
            }
            drop(read);
            if drawn {
                let faces = faces(&rings, tree, height, params).unwrap();
                assert_eq!(rings.into_mesh(faces), plain, "{id}: wood");
            }
        }
    }
}

/// fn-301 surface clearance: on the birch at 40, seed 1, whose wood rests
/// on the ground, a seat projected straight down from wood near the ground
/// lands on the drawn bark, at or above the ground, read from the wood or
/// swept alike. A stem's foot is left below it.
#[test]
fn a_seat_on_resting_wood_stands_on_the_drawn_bark() {
    let _turn = crate::one_tree::turn();
    let mut family = by_identity("silver-birch").unwrap();
    family.skeleton.seed = 1;
    family.canopy.surface_contact = 1.0;
    let grown = crate::pipeline::executor::grow(&family).unwrap();
    let x = grown.expansion().unwrap();
    let mut tree = x.tree().clone();
    // Append a low resting non-stem branch so ground-clearance seating is exercised.
    let base_idx = tree.nodes.len() as u32;
    for (p, at) in [
        (1u32, Vec3::new(0.8, 0.005, 0.0)),
        (base_idx, Vec3::new(1.5, 0.005, 0.0)),
    ] {
        let mut n = crate::tree::Node::root();
        n.position = at;
        n.parent = Some(p);
        n.radius = 0.03;
        n.start_radius = 0.03;
        n.base_radius = 0.03;
        n.branch = base_idx;
        n.kind = crate::tree::NodeKind::Branch;
        tree.nodes.push(n);
        tree.frames.push([1.0, 0.0, 0.0, 0.0, 1.0, 0.0]);
        tree.keys.push(base_idx.wrapping_add(p));
        tree.grown.push(0.7);
    }
    let tree = &tree;
    let (height, params) = (
        crate::pipeline::grown_envelope(tree).height,
        &family.surface,
    );
    let swept = AttachmentSurface::new(tree, height, params).unwrap();
    let sweep = Sweep {
        drawn: true,
        edges: true,
        distances: false,
    };
    let rings = super::rings::rings_mode(
        tree,
        height,
        params,
        SurfaceExtra::default(),
        sweep,
        None,
        true,
        CHUNK_VERTICES,
    );
    let rings = rings.unwrap();
    let read = AttachmentSurface::on_wood(&rings).unwrap();
    let (down, mut seated) = (Vec3::new(0.0, -1.0, 0.0), 0);
    for (node, n) in tree.nodes.iter().enumerate().skip(1) {
        let parent = tree.nodes[n.parent.unwrap() as usize].position;
        let (origin, axis) = ((parent + n.position) * 0.5, n.position - parent);
        let radial = down - axis * (down.dot(axis) / axis.length_squared().max(1e-300));
        if n.stem || origin.y > 2.0 * n.radius || radial.length_squared() <= 1e-12 {
            continue;
        }
        let radial = radial.normalized();
        let seat = |s: &AttachmentSurface| s.point(node, origin, radial, n.radius);
        let at = seat(&read);
        assert_eq!(at, seat(&swept), "{node}");
        if let Some(p) = at {
            // The seat is the ray's point on a facet: rounding, no more.
            assert!(p.y >= -1e-12, "{node}: a seat {} m below the ground", p.y);
            seated += 1;
        }
    }
    assert!(seated > 0, "no seat on wood at the ground");
}
