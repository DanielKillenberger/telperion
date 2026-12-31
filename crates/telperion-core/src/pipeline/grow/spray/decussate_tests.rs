use super::*;
use crate::presets::Preset;

fn needles(opp: f64) -> Vec<[Vec3; 3]> {
    frond(opp, 0., 0.)
}

fn frond(opp: f64, appress: f64, flatten: f64) -> Vec<[Vec3; 3]> {
    splayed(opp, appress, flatten, 0.)
}

fn splayed(opp: f64, appress: f64, flatten: f64, splay: f64) -> Vec<[Vec3; 3]> {
    // One face, local axes and base all directly observable in the output.
    let blade = Element {
        positions: vec![Vec3::ZERO, Vec3::X * 0.003, Vec3::Y * 0.024],
        indices: vec![0, 1, 2],
        ..Default::default()
    };
    let mut traits = Preset::EuropeanBeech.parameters().traits.to_traits();
    traits.twig_reach_m = 0.65;
    let (spray, _) = build_composite_spray(
        blade,
        SHOOTLET_TARGET_AREA,
        &traits,
        &ElementParams {
            length: 0.024,
            width: 0.003,
            scale_appress: appress,
            ..Default::default()
        },
        &CanopyParams {
            spray_flatten: flatten,
            opposite_leaves: opp,
            leaf_splay: splay,
            // Needles lean along the shoot, and neither up nor outward.
            forward_lean: 0.9,
            upward: 0.,
            outward: 0.,
            ..Default::default()
        },
        None,
    )
    .unwrap();
    spray
        .indices
        .chunks_exact(3)
        .map(|t| [t[0], t[1], t[2]].map(|i| spray.positions[i as usize]))
        .collect()
}

#[test]
fn needle_pairs_turn_at_shared_nodes_with_upper_faces_toward_tip() {
    let paired = needles(1.);
    let alt = needles(0.);
    assert!(
        paired.len() < alt.len() && paired.len() % 2 == 0,
        "paired {} spiral {}",
        paired.len(),
        alt.len()
    );
    // Composite axils are seated at the origin across local X.
    assert_eq!(paired[0][0], Vec3::ZERO);
    assert!(paired[0][2].x > 0. && paired[0][2].z.abs() < 1e-10);
    let mut last: Option<(f64, Vec3)> = None;
    let mut sides = [0; 4];
    for pair in paired.chunks_exact(2) {
        let mut radial = Vec::new();
        for &[p, x, y] in pair {
            let axis = (y - p).normalized();
            assert!((0.55..0.85).contains(&axis.y));
            assert!((x - p).cross(axis).normalized().y > 0.5);
            let r = Vec3::new(axis.x, 0., axis.z).normalized();
            for (n, d) in [Vec3::X, -Vec3::X, Vec3::Z, -Vec3::Z]
                .into_iter()
                .enumerate()
            {
                sides[n] += usize::from(d.dot(r) > 0.95);
            }
            radial.push(r);
        }
        let height = pair[0][0].y;
        assert!((height - pair[1][0].y).abs() < 1e-10);
        assert!(radial[0].dot(radial[1]) < -0.999);
        if let Some((h, r)) = last {
            assert!(
                (0.008..=0.010).contains(&(height - h)),
                "gap {}",
                height - h
            );
            assert!(r.dot(radial[0]).abs() < 0.15);
        }
        last = Some((height, radial[0]));
    }
    assert!(sides.iter().all(|&n| n > 0));
    assert_eq!(sides[0], sides[1]);
    assert_eq!(sides[2], sides[3]);
}

#[test]
fn needle_pairing_blends_without_reseeding() {
    check_blend(0., 0.);
}

#[test]
fn appressed_needles_blend_without_a_tip_flip() {
    check_blend(1., 0.);
}

#[test]
fn paired_fan_keeps_its_slots_as_blades_dwindle() {
    check_blend(1., 1.);
}

/// While the shoot only begins to fork, its old leaves stand among the new.
#[test]
fn a_shoot_that_begins_to_fork_blends_without_a_jump() {
    check_blend(0.05, 0.);
    check_blend(0.15, 1.);
}

/// The old pairs as they dwindle, the new ones as they grow, and the lowest.
#[test]
fn a_pair_shares_its_foot_while_the_shoot_forks() {
    for appress in [0.05, 0.125, 0.2, 0.3] {
        let leaves = frond(1., appress, 0.);
        for (i, [foot, ..]) in leaves.iter().enumerate() {
            let mut others = leaves.iter().enumerate().filter(|(k, _)| *k != i);
            let paired = others.any(|(_, [other, ..])| foot.distance(*other) < 1e-6);
            assert!(paired, "leaf {i} stands alone at {appress}");
        }
    }
}

fn check_blend(appress: f64, flatten: f64) {
    let [alt, mid, opp] = [0., 0.5, 1.].map(needles);
    assert!(alt.len() > mid.len() && mid.len() > opp.len());
    // Check every change of count as well as the middle of the blend.
    let steps = alt.len() - opp.len();
    for t in (0..=steps).map(|i| i as f64 / steps as f64).chain([0.5]) {
        let a = frond((t - 1e-7).max(0.), appress, flatten);
        let b = frond((t + 1e-7).min(1.), appress, flatten);
        // A leaf too small to see may come or go. Every other has its like on
        // the other side.
        let near = |p: &[Vec3; 3], q: &[Vec3; 3]| (0..3).all(|i| p[i].distance(q[i]) < 1e-5);
        for (from, to) in [(&a, &b), (&b, &a)] {
            for leaf in from.iter().filter(|[p, _, y]| p.distance(*y) > 1e-5) {
                assert!(to.iter().any(|l| near(leaf, l)), "{leaf:?} jumps at {t}");
            }
        }
    }
}

#[test]
fn a_flushing_shrub_groups_its_fascicles() {
    let mut f = crate::params::overlay(
        &Preset::EuropeanBeech.parameters(),
        &serde_json::from_str(include_str!("../../../../tests/rosemary.json")).unwrap(),
    )
    .unwrap();
    f.skeleton.seed = 1;
    let m = crate::mesh::drawn(&f).unwrap();
    let base = crate::pipeline::foliage::build_element(f.element).unwrap();
    let raw = fascicle(base, 0.85, 1).unwrap();
    // As grown: a simpler shape brings corners of its own.
    let own = crate::pipeline::executor::own_element(&f);
    assert!(own.positions.len() > raw.positions.len());
    assert!(m.foliage.instances.len() > 0);
}

#[test]
fn paired_sprays_tile_a_long_span_and_short_terminal() {
    use super::super::foliage_pack::{
        place_carried_sprays, CarriedBearer, CarriedCrown, CarriedSpan, SprayAxis,
    };
    use crate::{
        pipeline::foliage::{build_element, Reference},
        tree::{Node, Tree},
    };
    let f = crate::params::overlay(
        &Preset::EuropeanBeech.parameters(),
        &serde_json::from_str(include_str!("../../../../tests/rosemary.json")).unwrap(),
    )
    .unwrap();
    let mut traits = f.traits.to_traits();
    // Twigs with room for a whole shoot.
    traits.shoot_max_m *= 1.4;
    let (spray, shoot) = build_composite_spray(
        build_element(f.element).unwrap(),
        SHOOTLET_TARGET_AREA,
        &traits,
        &f.element,
        &CanopyParams {
            opposite_leaves: 1.,
            ..Default::default()
        },
        None,
    )
    .unwrap();
    let axis = shoot.length;
    let len = axis * 4.;
    let tip = len + 0.72 * axis;
    let tree = Tree {
        nodes: vec![
            Node::root(),
            Node {
                parent: Some(0),
                position: Vec3::Y * len,
                ..Node::root()
            },
            Node {
                parent: Some(1),
                position: Vec3::Y * tip,
                ..Node::root()
            },
        ],
        ..Default::default()
    };
    let support = SprayAxis::new(shoot, 12., 1., &f.element, &traits);
    assert_eq!(support.share, 1.);
    let area = 12. * element_optical_area(&spray);
    let crown = CarriedCrown {
        traits,
        scale: 1.,
        senescence: 0.,
        season_leaf_keep: 1.,
        season_leaf_scale: 1.,
        total_leaf: area,
        bearers: vec![CarriedBearer {
            whole: None,
            seg_key: 123,
            node_idx: 0,
            pa: 0.5,
            eff_leaf: area,
            light: 0.5,
            sd: [1., 0., 0.],
            spans: vec![
                CarriedSpan {
                    pair_retention: 1.,
                    node: 1,
                    weight: 1.,
                },
                CarriedSpan {
                    pair_retention: 1.,
                    node: 2,
                    weight: 1.,
                },
            ],
        }],
    };
    let rf = Reference::spanning(-Vec3::Y, Vec3::Y);
    let mut owners = Vec::new();
    let place = || {
        place_carried_sprays(
            &tree,
            &crown,
            &spray,
            support,
            (
                &CanopyParams {
                    spray_flatten: 0.,
                    opposite_leaves: 1.,
                    scatter: 0.,
                    size_variation: 0.15,
                    max_instances: 64,
                    ..Default::default()
                },
                1.,
            ),
            rf,
            1.,
            Some(&mut owners),
            None,
            None,
            None,
            None,
        )
    };
    let sites = crate::foliage::recorded(place).unwrap();
    let seat = |i: usize| {
        let m = &sites.unquantised[i];
        (f64::from(m[13]), f64::from(m[5]))
    };
    // Twelve shoots' leaf, two of them on a tip that holds a shorter one.
    assert_eq!(owners, [[1; 11].as_slice(), &[2; 2]].concat());
    for i in 0..11 {
        let (at, long) = seat(i);
        let room = len - axis * long;
        assert!((at - room * i as f64 / 10.).abs() < 0.0001);
    }
    let mut covered = 0_f64;
    for i in 0..sites.len() {
        let (p, long) = seat(i);
        assert!(
            p - covered < axis * 0.4,
            "bare gap {} mm",
            1000. * (p - covered)
        );
        covered = covered.max(p + axis * long);
    }
    assert!(
        (tip - covered).abs() < 0.0001,
        "last peg {covered}, tip {tip}"
    );
}

#[test]
fn fractional_needles_below_float_resolution_leave_valid_sprays() {
    let f = crate::params::overlay(
        &Preset::EuropeanBeech.parameters(),
        &serde_json::from_str(include_str!("../../../../tests/rosemary.json")).unwrap(),
    )
    .unwrap();
    let blade = crate::pipeline::foliage::build_element(f.element).unwrap();
    for (sa, sf) in [(0., 0.), (1., 1.)] {
        let build = |opp| {
            let (spray, _) = build_composite_spray(
                blade.clone(),
                SHOOTLET_TARGET_AREA,
                &f.traits.to_traits(),
                &ElementParams {
                    scale_appress: sa,
                    ..f.element
                },
                &CanopyParams {
                    spray_flatten: sf,
                    opposite_leaves: opp,
                    ..Default::default()
                },
                None,
            )
            .unwrap();
            spray.validate().unwrap();
            spray
        };
        build(0.7);
        let exact = build(1.);
        let almost = build(1. - 1e-15);
        assert_eq!(almost.indices.len(), exact.indices.len());
    }
}

#[test]
fn tiling_share_starts_at_the_needle_boundary_and_tracks_opposite_leaves() {
    use super::super::foliage_pack::SprayAxis;
    let needle = Preset::NorwaySpruce.parameters().element;
    let traits = Preset::NorwaySpruce.parameters().traits.to_traits();
    let tile =
        |run, ratio, opp| SprayAxis::new(Shoot::mesh(run), ratio, opp, &needle, &traits).tile_share;
    let share = |ratio, opposite| tile(0.023, ratio, opposite);
    for ratio in [0., 5., 7.5, 9.75, 12., 65.] {
        assert_eq!(share(ratio, 0.).to_bits(), 0_f64.to_bits());
        assert_eq!(tile(0., ratio, 1.), 0.);
    }
    for i in 0..=100 {
        let opp = i as f64 / 100.;
        assert_eq!(share(7.5, opp), 0.);
        assert_eq!(share(5., opp), 0.);
        assert_eq!(share(9.75, opp), 0.5 * opp);
        assert_eq!(share(12., opp), opp);
        assert_eq!(share(65., opp), opp);
        let ratio = 7.5 + 4.5 * opp;
        assert!((share(ratio, 1.) - opp).abs() < 1e-12);
        assert!(share(ratio + 1e-7, opp) - share(ratio - 1e-7, opp) < 1e-7);
    }
}

#[test]
fn rosemary_highest_shoot_coverage() {
    use crate::pipeline::{clothe, drawn, skeleton, stage, GrowInput, Inputs, Request};
    let mut f = crate::params::overlay(
        &Preset::EuropeanBeech.parameters(),
        &serde_json::from_str(include_str!("../../../../tests/rosemary.json")).unwrap(),
    )
    .unwrap();
    f.skeleton.seed = 1;
    let mut tree = skeleton(GrowInput::of(&f).unwrap()).unwrap().tree;
    let inputs = Inputs::grown(&f, &tree);
    let request = Request::drawn();
    clothe(&mut tree, &inputs, request).unwrap();
    let plan = stage::prepare(&tree, &inputs.plan, request, true).unwrap();
    let carried = tree.carried.as_ref().unwrap();
    let mut coverage = vec![0.; tree.nodes.len()];
    drawn::carried_sprays(
        &tree,
        carried,
        &inputs.plan,
        &plan,
        1.,
        None,
        Some(&mut coverage),
        None,
        None,
        None,
    )
    .unwrap();
    assert_eq!(plan.axis.tile_share, 1.);
    let cutoff = 0.4 * plan.axis.shoot.length;
    let mut bare = 0.;
    let mut total = 0.;
    let mut short = 0.;
    for sp in carried.bearers.iter().flat_map(|b| &b.spans) {
        let [a, b] = sp.endpoints(&tree);
        if tree.nodes[sp.node as usize].kind == crate::tree::NodeKind::Twig || b.y < 0.35 {
            continue;
        }
        let length = a.distance(b);
        total += length;
        if length <= cutoff {
            short += length;
        }
        if coverage[sp.node as usize] == 0. {
            bare += length;
        }
    }
    eprintln!("cutoff {cutoff}, direct length {total}, short {short}, bare {bare}");
    assert!(total > 0. && short / total < 0.02 && bare / total < 0.05);

    let top = (0..tree.nodes.len())
        .max_by(|&a, &b| {
            tree.nodes[a]
                .position
                .y
                .total_cmp(&tree.nodes[b].position.y)
        })
        .unwrap();
    assert!(
        (coverage[top] - 1.).abs() < 1e-5,
        "highest shoot coverage {}",
        coverage[top]
    );
}

#[test]
fn splay_opens_mature_needles_but_cups_the_tip() {
    for opp in [0., 1.] {
        let angles = [0., 0.5, 1.].map(|splay| {
            let blades = splayed(opp, 0., 0., splay);
            let angle = |[p, _, tip]: [Vec3; 3]| (tip - p).normalized().y.acos().to_degrees();
            if splay == 1. {
                assert!((25.0..35.).contains(&angle(*blades.last().unwrap())));
                for [p, x, y] in &blades {
                    assert!((*x - *p).cross(*y - *p).y > 0.);
                }
            }
            angle(blades[0])
        });
        assert!(angles[0] < angles[1] && angles[1] < angles[2]);
        assert!((75.0..85.).contains(&angles[2]));
    }
}

#[test]
fn linear_rolled_round_and_appressed_blades_keep_the_frond_boundary() {
    let flat = ElementParams {
        length: 0.026,
        width: 0.0066,
        ..Default::default()
    };
    assert!(!flat.uses_frond(120.));
    let rolled = ElementParams {
        margin_roll: -0.74,
        ..flat
    };
    for blade in [
        rolled,
        ElementParams {
            length: 4. * flat.width,
            ..flat
        },
        ElementParams {
            section_roundness: 1.,
            ..flat
        },
        ElementParams {
            scale_appress: 0.85,
            ..flat
        },
    ] {
        assert!(!blade.uses_frond(7.5));
        assert!(blade.uses_frond(7.51));
    }
    assert!(!ElementParams {
        card: true,
        scale_appress: 1.,
        ..rolled
    }
    .uses_frond(120.));
}
