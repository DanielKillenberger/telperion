use super::*;
use crate::{
    pipeline::{build, FieldRequest, Request},
    presets::Preset,
};

#[test]
fn enabled_age_values_even_zero_own_flowering() {
    let mut f = Preset::YoshinoCherry.parameters();
    f.age = 12.;
    f.supernatural.enabled = false;
    let tips = |f: &crate::Family| build(f, Request::default()).unwrap().skeleton.tree.blooms;
    assert!(tips(&f).is_empty());
    f.bloom.flowering = 1.;
    let natural = tips(&f);
    assert!(!natural.is_empty());
    f.supernatural.enabled = true;
    for k in 0..15 {
        f.supernatural.flowering.set(k, 0.);
    }
    assert!(tips(&f).is_empty());
    f.supernatural.flowering.set(2, 0.5);
    let legacy = tips(&f);
    f.bloom.flowering = 0.;
    assert!(!legacy.is_empty());
    assert_eq!(legacy, tips(&f));
}

#[test]
fn axils_share_real_leaf_seats_and_survive_prefix_and_field_requests() {
    let mut f = Preset::YoshinoCherry.parameters();
    f.age = 12.;
    f.supernatural.enabled = false;
    // Sample both organs at full expansion so every axil has a visible blade.
    f.bloom.display_phase = 0.5;
    f.bloom.opens = 0.47;
    f.canopy.opposite_leaves = 1.;
    f.bloom.flowering = 1.;
    f.bloom.lateral_flowering = 0.;
    f.bloom.axillary_share = 1.;
    f.bloom.florets = 1.;
    f.bloom.pedicel = 0.;
    f.bloom.rachis = 0.;
    f.bloom.spread = 0.;
    let mut request = Request {
        leaves: true,
        field: Some(FieldRequest {
            n: 16,
            limb_order: None,
        }),
        ..Default::default()
    };
    let output = build(&f, request).unwrap().outputs;
    let organs = output.organ.unwrap().instances;
    let leaves = output.leaves.unwrap().instances;
    let tolerance = leaves.reference.step().length() + organs.reference.step().length();
    assert!(organs.len() > 10);
    let mut paired = 0;
    for i in 0..organs.len() {
        assert!(
            (0..leaves.len()).any(|j| leaves.position(j).distance(organs.position(i)) < tolerance)
        );
        if i > 0 && organs.position(i) == organs.position(i - 1) {
            let heading = |j| {
                let m = organs.matrix(j);
                Vec3::new(m[4].into(), m[5].into(), m[6].into()).normalized()
            };
            if heading(i).dot(heading(i - 1)) < 0.85 {
                paired += 1;
            }
        }
    }
    assert!(paired > 0);
    request.detail.foliage_prefix = 0.17;
    let thin = build(&f, request).unwrap().outputs;
    assert_eq!(thin.organ.unwrap().instances.leaves, organs.leaves);
    request.leaves = false;
    let only = build(&f, request).unwrap().outputs;
    assert!(only.leaves.is_none() && only.organ.is_none());
    let counts =
        |g: crate::pipeline::field::Grid| g.cells.iter().map(|c| c.flowers).collect::<Vec<_>>();
    assert_eq!(counts(only.field.unwrap()), counts(output.field.unwrap()));
    request.leaves = true;
    f.canopy.opposite_leaves = 0.;
    let alternate = build(&f, request).unwrap().outputs.organ.unwrap().instances;
    assert!(!alternate.is_empty() && alternate.leaves != organs.leaves);
    request.season = Some(f.bloom.opens + 0.5);
    assert!(build(&f, request)
        .unwrap()
        .outputs
        .organ
        .unwrap()
        .instances
        .is_empty());
}

#[test]
fn paired_buds_grow_in_place_and_clear_the_ground() {
    use crate::tree::{Node, NodeIdentity};
    let mut tip = Node::root();
    tip.identity = NodeIdentity::lineage(1);
    tip.position = Vec3::Y;
    tip.parent = Some(0);
    tip.branch = 1;
    let tree = Tree {
        nodes: vec![Node::root(), tip],
        blooms: vec![Bloom { node: 1, share: 1. }],
        ..Tree::default()
    };
    let mut buds = Vec::new();
    let seat = Vec3::Y * 0.005;
    axil(&tree, &mut buds, 1, 43, seat, -Vec3::Y, Vec3::X, (1., 1.)).unwrap();
    assert_eq!(buds.len(), 2);
    assert!(buds[0].bud.outward.x * buds[1].bud.outward.x < 0.);
    let mut p = BloomParams {
        spread: 0.,
        scatter: 0.,
        stagger: 0.,
        ..Default::default()
    };
    for k in 0..=10 {
        p.axillary_share = k as f64 / 10.;
        let raw = matrices(&tree, &p, None, None, &buds).unwrap().0;
        let terminals = usize::from(k < 10);
        assert_eq!(raw.len(), terminals + 2 * usize::from(k > 0));
        for (m, _) in &raw[terminals..] {
            let length = Vec3::new(m[4].into(), m[5].into(), m[6].into()).length();
            assert!((length - p.axillary_share).abs() < 1e-6);
        }
    }
    let (rested, data) = matrices(&tree, &p, None, Some(1e-5), &buds).unwrap();
    let e = element(&p).unwrap();
    assert_eq!(rested.len(), 2);
    for ((m, _), state) in rested.iter().zip(data) {
        assert!(state[3] > 0 && state[3] < 255);
        for l in &e.levels {
            // A coarser level stands off the finest by less than it says.
            for i in &e.level_indices[l.indices.start as usize..l.indices.end as usize] {
                let v = e.positions[*i as usize];
                assert!(super::super::transform_point(m, v).y >= -l.deviation);
            }
        }
    }
}

#[test]
fn natural_and_legacy_shares_blend_continuously_in_both_directions() {
    let mut a = Preset::YoshinoCherry.parameters();
    a.supernatural.enabled = false;
    a.bloom.flowering = 0.8;
    let mut b = a.clone();
    b.supernatural.enabled = true;
    b.supernatural.flowering = crate::supernatural::SupernaturalFlowering::NONE;
    b.supernatural.flowering.set(2, 0.);
    let at = |from: &crate::Family, to: &crate::Family, t| {
        crate::blend::families(from, to, t)
            .unwrap()
            .supernatural
            .flowering
            .get(2)
            .unwrap()
    };
    assert!((at(&a, &b, 0.01) - 0.792).abs() < 1e-12);
    assert!((at(&b, &a, 0.99) - 0.792).abs() < 1e-12);
    a.supernatural.enabled = true;
    a.supernatural.flowering = crate::supernatural::SupernaturalFlowering::NONE;
    assert_eq!(at(&a, &b, 0.5), 0.4);
    a.supernatural.flowering.set(4, 0.5);
    assert_eq!(at(&a, &b, 0.5), 0.);
}

#[test]
fn axillary_buds_keep_their_own_season_after_leaf_fall() {
    use crate::pipeline::{outputs, Inputs};
    let mut f = Preset::YoshinoCherry.parameters();
    f.age = 12.;
    f.supernatural.enabled = false;
    f.bloom.flowering = 1.;
    f.bloom.axillary_share = 1.;
    let mut tree = build(&f, Request::default()).unwrap().skeleton.tree;
    let inputs = Inputs::grown(&f, &tree);
    let req = Request {
        leaves: true,
        ..Default::default()
    };
    let leafy = outputs(&tree, &inputs, req).unwrap();
    assert!(!leafy.leaves.unwrap().instances.is_empty());
    tree.carried.as_mut().unwrap().season_leaf_keep = 0.;
    let bare = outputs(&tree, &inputs, req).unwrap();
    assert!(bare.leaves.unwrap().instances.is_empty());
    let flowers = bare.organ.unwrap().instances;
    assert!(!flowers.is_empty());
    assert_eq!(flowers, leafy.organ.unwrap().instances);
}

#[test]
fn field_only_on_a_handed_tree_without_carried_leaves_stays_field_only() {
    use crate::pipeline::{outputs, Inputs};
    let mut f = Preset::YoshinoCherry.parameters();
    f.age = 12.;
    f.supernatural.enabled = false;
    f.bloom.flowering = 1.;
    f.bloom.axillary_share = 1.;
    let mut tree = build(&f, Request::default()).unwrap().skeleton.tree;
    assert!(!tree.blooms.is_empty());
    tree.carried = None;
    let request = Request {
        field: Some(FieldRequest {
            n: 16,
            limb_order: None,
        }),
        ..Default::default()
    };
    let result = outputs(&tree, &Inputs::grown(&f, &tree), request).unwrap();
    assert!(result.field.is_some());
    assert!(result.leaves.is_none() && result.organ.is_none());
}

/// A forward leaf on a vertical shoot. Test the corolla surfaces, not just
/// the pedicel endpoints, across the shoot's floret rolls and size jitter.
#[test]
fn axillary_corollas_clear_their_blade_and_sibling() {
    use crate::{
        pipeline::foliage::transform_point,
        tree::{Node, NodeIdentity},
    };
    let mut tip = Node::root();
    tip.identity = NodeIdentity::lineage(1);
    tip.position = Vec3::Y;
    tip.parent = Some(0);
    tip.branch = 1;
    let tree = Tree {
        nodes: vec![Node::root(), tip],
        blooms: vec![Bloom { node: 1, share: 1. }],
        ..Tree::default()
    };
    let seat = Vec3::Y * 0.9;
    let leaf = Vec3::new(0.85, 0.52, 0.).normalized();
    let normal = Vec3::new(-leaf.y, leaf.x, 0.);
    for florets in [2., 1.] {
        let p = BloomParams {
            axillary_share: 1.,
            florets,
            rachis: 0.003,
            pedicel: 0.018,
            spread: 16.,
            petal_length: 0.024,
            petal_width: 0.013,
            open: 63.,
            scatter: 0.12,
            corolla_fusion: 0.49,
            bilateral_symmetry: florets - 1.,
            lower_lip_scale: 0.72 * (florets - 1.),
            stamens: 2.,
            stamen_length: 0.029,
            ..Default::default()
        };
        let e = element(&p).unwrap();
        let mut gap = f64::INFINITY;
        let mut split = f64::INFINITY;
        for key in 0..24 {
            let mut buds = Vec::new();
            let mirror = |v: Vec3| Vec3::new(-v.x, v.y, v.z);
            axil(&tree, &mut buds, 1, key, seat, normal, leaf, (1., 0.)).unwrap();
            axil(
                &tree,
                &mut buds,
                1,
                !key,
                seat,
                mirror(normal),
                mirror(leaf),
                (1., 0.),
            )
            .unwrap();
            let (m, _) = matrices(&tree, &p, None, None, &buds).unwrap();
            let stride = florets as usize + 1;
            assert_eq!(m.len(), 2 * stride);
            let base = |i: usize| transform_point(&m[i].0, Vec3::ZERO);
            let mut flowers = Vec::new();
            for (i, (matrix, rachis)) in m.iter().enumerate() {
                if *rachis {
                    assert_eq!(i % stride, stride - 1);
                    assert!(base(i).distance(seat) < 1e-6);
                    continue;
                }
                let site = &buds[i / stride];
                let axis = (transform_point(matrix, Vec3::Y) - base(i)).normalized();
                let origin = base(i) - axis * p.pedicel;
                let t = ((i % stride) as f64 + 0.5) / florets;
                assert!(origin.distance(seat + site.bud.outward * (p.rachis * t)) < 1e-6);
                let vertices = e
                    .positions
                    .iter()
                    .map(|&v| transform_point(matrix, v) - seat)
                    .collect::<Vec<_>>();
                for v in &vertices {
                    gap = gap.min(v.dot(site.adaxial));
                }
                flowers.push((base(i), vertices));
            }
            assert_eq!(flowers.len(), 2 * florets as usize);
            // A separating plane for each pair proves no triangle crosses
            // another, including flowers from opposite sides of one node.
            for (i, (a, left)) in flowers.iter().enumerate() {
                for (b, right) in &flowers[..i] {
                    let across = (*a - *b).normalized();
                    let lo = left
                        .iter()
                        .map(|v| v.dot(across))
                        .fold(f64::INFINITY, f64::min);
                    let hi = right
                        .iter()
                        .map(|v| v.dot(across))
                        .fold(f64::NEG_INFINITY, f64::max);
                    split = split.min(lo - hi);
                }
            }
        }
        eprintln!("{florets} florets, blade {gap} m, sibling {split} m");
        assert!(
            gap > 0. && split > 0.,
            "{florets} florets, blade {gap} m, sibling {split} m"
        );
    }
}

#[test]
fn rosemary_axils_follow_basal_retention_at_every_detail() {
    let mut f = crate::params::overlay(
        &Preset::EuropeanBeech.parameters(),
        &serde_json::from_str(include_str!("../../../../tests/rosemary.json")).unwrap(),
    )
    .unwrap();
    f.skeleton.seed = 1;
    // Collapse each flower to its insertion point to compare packed seats.
    f.bloom.florets = 1.;
    f.bloom.rachis = 0.;
    f.bloom.pedicel = 0.;
    f.bloom.spread = 0.;
    f.bloom.flowering = 1.;
    let mut req = Request {
        leaves: true,
        schedule: crate::pipeline::Schedule::Serial,
        ..Default::default()
    };
    let mut previous = usize::MAX;
    for zone in [0., 0.6, 1.] {
        f.canopy.basal_shedding = zone;
        req.detail.foliage_prefix = 1.;
        let built = crate::foliage::recorded(|| build(&f, req));
        let outputs = built.unwrap().outputs;
        let flowers = outputs.organ.unwrap().instances;
        let leaves = outputs.leaves.unwrap().instances;
        assert!(
            flowers.len() > 0 && flowers.len() < previous,
            "{zone} {}",
            flowers.len()
        );
        previous = flowers.len();
        let tol = leaves.reference.step().length() + flowers.reference.step().length();
        let mut seats: Vec<_> = (0..leaves.len()).map(|i| leaves.laid(i)).collect();
        seats.sort_by(|a, b| a.y.total_cmp(&b.y));
        for i in 0..flowers.len() {
            let p = flowers.position(i);
            let first = seats.partition_point(|s| s.y < p.y - tol);
            assert!(seats[first..]
                .iter()
                .take_while(|s| s.y <= p.y + tol)
                .any(|s| s.distance(p) < tol));
        }
        req.detail.foliage_prefix = 0.17;
        let thin = build(&f, req).unwrap().outputs.organ.unwrap().instances;
        assert!(
            thin.leaves == flowers.leaves,
            "bud positions changed at zone {zone}"
        );
    }
}

#[test]
fn rosemary_field_only_matches_drawn_flower_cells() {
    let mut f = crate::params::overlay(
        &Preset::EuropeanBeech.parameters(),
        &serde_json::from_str(include_str!("../../../../tests/rosemary.json")).unwrap(),
    )
    .unwrap();
    f.skeleton.seed = 1;
    let cells = |leaves| {
        let req = Request {
            leaves,
            field: Some(FieldRequest {
                n: 32,
                limb_order: None,
            }),
            ..Default::default()
        };
        build(&f, req)
            .unwrap()
            .outputs
            .field
            .unwrap()
            .cells
            .into_iter()
            .map(|c| c.flowers)
            .collect::<Vec<_>>()
    };
    let drawn = cells(true);
    assert!(drawn.iter().any(|&count| count > 0.));
    let different = cells(false)
        .iter()
        .zip(drawn)
        .filter(|(a, b)| **a != *b)
        .count();
    assert_eq!(different, 0);
}
