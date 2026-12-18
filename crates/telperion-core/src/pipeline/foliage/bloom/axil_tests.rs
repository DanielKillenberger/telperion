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
    f.canopy.opposite_leaves = 1.;
    f.bloom.flowering = 1.;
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
    axil(&tree, &mut buds, 1, 43, seat, -Vec3::Y, Vec3::X, 1.).unwrap();
    assert_eq!(buds.len(), 2);
    assert!(buds[0].outward.x * buds[1].outward.x < 0.);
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
        for v in &e.positions {
            assert!(super::super::transform_point(m, *v).y >= 0.);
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
