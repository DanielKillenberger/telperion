//! The plan against hand-built trees: counts, systems, reach, refusals.
use super::*;
use crate::{foliage::recorded, tree::Node};

/// How long a blade's axis is, as it was placed.
fn scale(m: &[f32; 16]) -> f64 {
    Vec3::new(m[4].into(), m[5].into(), m[6].into()).length()
}

/// A trunk with two limbs, each carrying one twig run of two segments.
fn two_limbs() -> Tree {
    let node = |parent: u32, x: f64, y: f64, r: f64, kind: NodeKind| Node {
        parent: Some(parent),
        position: Vec3::new(x, y, 0.0),
        radius: r,
        start_radius: r,
        kind,
        ..Node::root()
    };
    let mut root = Node::root();
    root.radius = 0.2;
    root.start_radius = 0.2;
    let nodes = vec![
        root,
        node(0, 0.0, 1.0, 0.2, NodeKind::Structural),
        node(1, -1.0, 2.0, 0.1, NodeKind::Structural),
        node(1, 1.0, 2.0, 0.1, NodeKind::Structural),
        node(2, -1.5, 2.5, 0.01, NodeKind::Twig),
        node(4, -2.0, 3.0, 0.005, NodeKind::Twig),
        node(3, 1.5, 2.5, 0.01, NodeKind::Twig),
        node(6, 2.0, 3.0, 0.005, NodeKind::Twig),
    ];
    Tree {
        crossover: 4,
        nodes,
        ..Tree::default()
    }
}

#[test]
fn descriptors_carry_counts_systems_and_reach() {
    let tree = two_limbs();
    let twig = Some(TwigPlacement {
        internode_length: 0.5,
        stations_per_internode: 2,
        ..TwigPlacement::default()
    });
    let element = crate::pipeline::foliage::build_element(Default::default()).unwrap();
    let p = CanopyParams {
        size: 2.0,
        size_variation: 0.5,
        ..Default::default()
    };
    let at = |order| {
        plan(
            &tree,
            Envelope::default(),
            p,
            twig,
            &SurfaceParams::default(),
            &element,
            order,
            1,
        )
        .unwrap()
        .unwrap()
    };
    let plan = at(None);
    // Two runs of two segments, each segment about 0.71 m: three
    // internodes of two stations, the first two internodes on the first
    // segment and the third on the second. The first limb carries the
    // stem's system on; the second opens its own.
    assert_eq!(plan.descriptors.len(), 4);
    assert_eq!(plan.total, 12);
    let counts: Vec<u32> = plan.descriptors.iter().map(|d| d.count).collect();
    assert_eq!(counts, [4, 2, 4, 2]);
    let systems = |plan: &Plan| {
        plan.descriptors
            .iter()
            .map(|d| d.system)
            .collect::<Vec<_>>()
    };
    assert_eq!(systems(&plan), [1, 1, 3, 3]);
    // No order is the family's order; order zero keeps the second limb on
    // the stem's system, order one and up opens its own.
    assert_eq!(plan, at(Some(p.clump_system_order)));
    assert_eq!(systems(&at(Some(0))), [1, 1, 1, 1]);
    assert_eq!(systems(&at(Some(1))), [1, 1, 3, 3]);
    let extent = element
        .positions
        .iter()
        .map(|v| v.length())
        .fold(0.0, f64::max);
    assert_eq!(plan.blade, extent * 3.0);
    assert_eq!(plan.seat, 1.0);
    assert_eq!(plan.reach(&plan.descriptors[0]), 0.01 + plan.blade);
    let seated = seating(
        &SurfaceParams::default(),
        CanopyParams {
            surface_contact: 0.5,
            ..p
        },
    );
    assert!(seated > 1.0);
}

#[test]
fn unsupported_families_have_no_plan_and_bad_rows_are_refused() {
    let tree = two_limbs();
    let element = crate::pipeline::foliage::build_element(Default::default()).unwrap();
    let twig = Some(TwigPlacement::default());
    let none = |p: CanopyParams, twig| {
        plan(
            &tree,
            Envelope::default(),
            p,
            twig,
            &SurfaceParams::default(),
            &element,
            None,
            1,
        )
    };
    assert!(none(CanopyParams::default(), None).unwrap().is_none());
    let clumped = CanopyParams {
        limb_clumping: 0.25,
        ..Default::default()
    };
    assert!(none(clumped, twig).unwrap().is_none());
    let bad = CanopyParams {
        scatter: 91.0,
        ..Default::default()
    };
    assert!(none(bad, twig).is_err());
    let budget = CanopyParams {
        max_instances: 1,
        ..Default::default()
    };
    assert!(none(budget, twig).is_err());
    let bare = CanopyParams {
        size: 0.0,
        ..Default::default()
    };
    assert!(none(bare, twig).unwrap().unwrap().descriptors.is_empty());
}

/// A rosette is planned frond by frond, living then dead, each frond's
/// leaflets counted along its chords; a family whose placements are leaflets
/// along a rachis is planned by runs, each station counted once per leaflet
/// and the reach grown by the rachis.
#[test]
fn a_rosette_is_planned_by_fronds_and_leaflets_multiply_the_counts() {
    let mut tree = two_limbs();
    tree.nodes[1].stem = true;
    let element = crate::pipeline::foliage::build_element(Default::default()).unwrap();
    let twig = Some(TwigPlacement {
        internode_length: 0.5,
        stations_per_internode: 2,
        ..TwigPlacement::default()
    });
    let at = |p: CanopyParams| {
        plan(
            &tree,
            Envelope::default(),
            p,
            twig,
            &SurfaceParams::default(),
            &element,
            None,
            1,
        )
        .unwrap()
    };
    let crown = CanopyParams {
        rosette_fronds: 12.0,
        cauline: 0.0,
        skirt_fronds: 4.0,
        skirt_length: 0.5,
        leaflet_count: 7.0,
        rachis_length: 0.3,
        rachis_arch: -0.5,
        ..Default::default()
    };
    assert!(supports(crown, twig));
    assert!(bearing_runs(&tree, crown).is_empty());
    let fronds = at(crown).unwrap();
    // One oriented box a leaflet, seven to each of the sixteen fronds.
    assert_eq!(fronds.descriptors.len(), 16 * 7);
    assert_eq!(fronds.total, 16 * 7);
    assert!(fronds.descriptors.iter().all(|d| d.count == 1));
    assert!(fronds.descriptors.iter().all(|d| d.side != Vec3::ZERO));
    assert_eq!((fronds.blade, fronds.rachis, fronds.seat), (0.0, 0.0, 1.0));
    // A dead frond is drawn at its share of a living one's size, so its
    // leaflets' boxes are narrower on the whole.
    let width = |range: std::ops::Range<usize>| {
        let n = range.len() as f64;
        range
            .map(|i| fronds.descriptors[i].side.length())
            .sum::<f64>()
            / n
    };
    assert!(width(12 * 7..16 * 7) < width(0..12 * 7));
    let single = CanopyParams {
        leaflet_count: 1.0,
        ..crown
    };
    let blades = at(single).unwrap();
    assert_eq!(blades.descriptors.len(), 16);
    assert_eq!(blades.total, 16);
    assert!(blades.descriptors.iter().all(|d| d.side != Vec3::ZERO));
    let budget = CanopyParams {
        max_instances: 16 * 7 - 1,
        ..crown
    };
    let refused = plan(
        &tree,
        Envelope::default(),
        budget,
        twig,
        &SurfaceParams::default(),
        &element,
        None,
        1,
    );
    assert!(refused.is_err());
    let single = at(CanopyParams::default()).unwrap();
    let pinnate = CanopyParams {
        leaflet_count: 7.0,
        rachis_length: 0.3,
        rachis_arch: -0.5,
        ..Default::default()
    };
    let compound = at(pinnate).unwrap();
    assert_eq!(compound.total, single.total * 7);
    assert_eq!(compound.descriptors.len(), single.descriptors.len());
    for (c, s) in compound.descriptors.iter().zip(&single.descriptors) {
        assert_eq!(c.count, s.count * 7);
        assert_eq!(c.endpoints, s.endpoints);
    }
    assert_eq!(single.rachis, 0.0);
    assert_eq!(compound.rachis, 0.3 * 1.5);
    let d = &compound.descriptors[0];
    assert!((compound.reach(d) - single.reach(d) - 0.3 * 1.5).abs() < 1e-12);
    // A count without a rachis, or a rachis without a count, is one blade.
    let bare = CanopyParams {
        leaflet_count: 7.0,
        ..Default::default()
    };
    assert_eq!(at(bare).unwrap(), single);
    let budget = CanopyParams {
        max_instances: single.total as usize,
        ..pinnate
    };
    assert!(runs(&tree, Envelope::default(), budget, twig).is_err());
}

#[cfg(feature = "geometry")]
#[test]
fn axillary_flush_keeps_primary_seats_and_distal_owners() {
    use crate::pipeline::foliage::{build_element, leaf_count, place_on_tracked, Reference};
    let tree = two_limbs();
    let twig = Some(TwigPlacement {
        internode_length: 0.5,
        stations_per_internode: 2,
        ..TwigPlacement::default()
    });
    let env = Envelope::default();
    let element = build_element(Default::default()).unwrap();
    let reference = Reference::spanning(Vec3::new(-3., 0., -1.), Vec3::new(3., 4., 1.));
    let place = |p| {
        let place = || place_on_tracked(&tree, env, 19, p, twig, None, reference, &element, true);
        recorded(place)
    };
    for opposite_leaves in [0., 0.5, 1.] {
        let p = CanopyParams {
            opposite_leaves,
            ..Default::default()
        };
        let (primary, owners) = place(p).unwrap();
        assert_eq!(primary.len(), 12);
        for axillary_flush in [0.01, 0.5, 1.] {
            let p = CanopyParams {
                axillary_flush,
                ..p
            };
            let (all, motion) = place(p).unwrap();
            assert_eq!(all.len(), 48);
            assert_eq!(motion.len(), all.len());
            assert_eq!(leaf_count(&tree, env, p, twig).unwrap(), all.len());
            let planned = plan(
                &tree,
                env,
                p,
                twig,
                &SurfaceParams::default(),
                &element,
                None,
                19,
            )
            .unwrap()
            .unwrap();
            assert_eq!(planned.total as usize, all.len());
            assert_eq!(
                planned.descriptors.iter().map(|d| d.count).sum::<u32>(),
                planned.total
            );
            for (i, blades) in all.leaves.chunks_exact(4).enumerate() {
                assert_eq!(primary.leaves[i], blades[0]);
                assert_eq!(motion[4 * i..4 * i + 4], [owners[i]; 4]);
                for j in 1..4 {
                    let [first, blade] = [0, j].map(|j| &all.unquantised[4 * i + j]);
                    assert_eq!(primary.unquantised[i][12..], blade[12..]);
                    let ratio = scale(blade) / scale(first);
                    assert!((ratio - axillary_flush * [0., 0.75, 0.62, 0.48][j]).abs() < 0.001);
                    assert_ne!(blades[j][0], blades[j - 1][0]);
                }
            }
            assert_eq!(all.leaves, place(p).unwrap().0.leaves);
            let short = CanopyParams {
                max_instances: 47,
                ..p
            };
            assert!(place(short).is_err());
            assert!(runs(&tree, env, short, twig).is_err());
        }
    }
}

#[cfg(feature = "geometry")]
#[test]
fn axillary_flush_rests_even_downward_blades_at_ground_level() {
    use crate::pipeline::foliage::{build_element, place_on_tracked, transform_point, Reference};
    let mut tree = two_limbs();
    for node in &mut tree.nodes[2..] {
        node.position.y = 0.015;
        node.start_radius = 0.003;
        node.radius = 0.003;
    }
    let p = CanopyParams {
        axillary_flush: 1.,
        opposite_leaves: 1.,
        upward: -1.,
        size: 2.,
        ..Default::default()
    };
    let element = build_element(Default::default()).unwrap();
    let (all, _) = place_on_tracked(
        &tree,
        Envelope::default(),
        42,
        p,
        Some(TwigPlacement::default()),
        None,
        Reference::spanning(Vec3::new(-3., 0., -1.), Vec3::new(3., 1., 1.)),
        &element,
        false,
    )
    .unwrap();
    assert!(all.len() >= 4);
    let mut lowest = f64::INFINITY;
    for i in (0..all.len()).filter(|i| i % 4 != 0) {
        let m = all.matrix(i);
        for v in &element.positions {
            lowest = lowest.min(transform_point(&m, *v).y);
        }
    }
    assert!((-1e-4..0.01).contains(&lowest), "{lowest}");
}

#[cfg(feature = "geometry")]
#[test]
fn axillary_flush_has_its_own_frame_and_size_on_a_tapered_compound_leaf() {
    use crate::pipeline::foliage::{place, Reference};
    let tree = two_limbs();
    let twig = Some(TwigPlacement {
        internode_length: 0.5,
        stations_per_internode: 2,
        ..TwigPlacement::default()
    });
    let reference = Reference::spanning(Vec3::new(-3., 0., -1.), Vec3::new(3., 4., 1.));
    let p = CanopyParams {
        axillary_flush: 1.,
        leaflet_count: 7.,
        rachis_length: 0.2,
        leaflet_taper: 0.9,
        size: 1.,
        size_variation: 0.,
        forward_lean: 1.,
        ..Default::default()
    };
    let all = recorded(|| place(&tree, Envelope::default(), 19, p, twig, reference)).unwrap();
    assert_eq!(all.len(), 120);
    for k in (7..all.len()).step_by(10) {
        assert!((scale(&all.unquantised[k]) - 0.75).abs() < 0.001);
        // The outer blades open to either side of the axil.
        let axis = |i| {
            let m = all.matrix(i);
            Vec3::new(m[4].into(), m[5].into(), m[6].into()).normalized()
        };
        assert!(axis(k).dot(axis(k + 1)) < 0.5);
        assert!(axis(k).dot(axis(k + 2)) < 0.85);
    }
}

#[cfg(feature = "geometry")]
#[test]
fn evergreen_stations_agree_without_annual_retention() {
    use crate::pipeline::foliage::{leaf_count, place, shoot, Reference};
    let env = Envelope {
        height: 4.,
        ..Default::default()
    };
    let twig = Some(TwigPlacement {
        internode_length: 0.01,
        stations_per_internode: 2,
        ..TwigPlacement::default()
    });
    let reference = Reference::spanning(Vec3::new(-5., -5., -5.), Vec3::new(5., 5., 5.));
    let mut previous = usize::MAX;
    for share in [0., 0.5, 0.75, 1.] {
        let mut tree = two_limbs();
        let p = CanopyParams {
            apical_tuft: share,
            axillary_flush: 0.85,
            basal_shedding: share,
            opposite_leaves: 1.,
            surface_contact: 0.,
            ..Default::default()
        };
        let mut input =
            crate::pipeline::Inputs::of(&crate::presets::Preset::EuropeanBeech.parameters(), env)
                .plan;
        input.canopy = p;
        input.twig = Ok(twig.unwrap());
        shoot::taper(&mut tree, &input).unwrap();
        assert_eq!(tree.nodes[4].radius, 0.01);
        assert_eq!(tree.nodes[5].radius, 0.005 * (1. - 0.92 * share));
        let planned = runs(&tree, env, p, twig).unwrap().unwrap();
        let total: usize = planned.iter().map(|r| r.leaves as usize).sum();
        let placed = place(&tree, env, 7, p, twig, reference).unwrap();
        assert_eq!(total, placed.len());
        assert_eq!(total, leaf_count(&tree, env, p, twig).unwrap());
        assert!(total > 0 && total <= previous);
        if share > 0.5 {
            assert!(total < previous);
        }
        previous = total;
    }
}
