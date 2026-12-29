//! The executor interface and request subsets against the one build, over a
//! small table of families: a young engine beech with leaves free of the
//! wood and seated on it, a palm in flower, and an optional growth override
//! (a scaffold row the engine never reads) stated and left unset.
use super::*;
use crate::{
    pipeline::{build, FieldRequest, Outputs, Request},
    presets::Preset,
};

fn cases() -> Vec<(&'static str, Family)> {
    let mut base = Preset::EuropeanBeech.parameters();
    base.age = 15.0;
    let mut free = base.clone();
    free.canopy.surface_contact = 0.0;
    let mut seated = base;
    seated.canopy.surface_contact = 1.0;
    // Its clusters are seated in the fronds' axils as the tree is clothed.
    let mut palm = crate::presets::by_identity("date-palm").unwrap();
    (palm.age, palm.bloom.flowering, palm.bloom.axillary_share) = (15., 1., 1.);
    vec![("free", free), ("seated", seated), ("palm", palm)]
}

/// A field at 24 cells a side, at the family's limb order.
const FIELD: Option<FieldRequest> = Some(FieldRequest {
    n: 24,
    limb_order: None,
});

/// The expansion of a grown tree, and of the same tree handed back, is the
/// build's own: its tree, its wood and its mesh.
#[test]
fn the_executor_expands_what_the_pipeline_builds() {
    for (name, f) in cases() {
        let built = build(&f, Request::mesh()).unwrap();
        let x = grow(&f).unwrap().expansion().unwrap();
        assert_eq!(x.tree(), &built.skeleton.tree, "{name}: tree");
        let wood = built.outputs.wood.unwrap();
        assert_eq!(x.wood().unwrap(), wood, "{name}: wood");
        let leaves = built.outputs.leaves.unwrap().instances;
        let mesh = x.mesh().unwrap();
        assert_eq!(mesh.wood, Some(wood), "{name}: mesh wood");
        assert_eq!(mesh.foliage.instances, leaves, "{name}: mesh leaves");
        let flowers = built.outputs.organ.map(|o| o.instances);
        assert_eq!(mesh.organ.map(|o| o.instances), flowers, "{name}: flowers");
        assert_eq!(name == "palm", flowers.is_some(), "{name}: flowers");
        assert_eq!(
            x.element(),
            &built.outputs.element.unwrap(),
            "{name}: element"
        );
        let handed = expand(x.tree().clone(), &f).unwrap().mesh().unwrap();
        assert_eq!(handed.foliage.instances, leaves, "{name}: handed tree");
        assert_eq!(x.reference(), leaves.reference, "{name}: leaf box");
    }
}

/// Each output asked for alone is the output the whole request builds.
#[test]
fn a_request_subset_builds_what_the_whole_request_builds() {
    let whole = Request {
        wood: true,
        leaves: true,
        field: FIELD,
        structure: true,
        ..Request::default()
    };
    for (name, f) in cases() {
        let all = build(&f, whole).unwrap().outputs;
        let alone = |r: Request| build(&f, r).unwrap().outputs;
        let wood = alone(Request {
            wood: true,
            ..Request::default()
        });
        assert_eq!(wood.wood, all.wood, "{name}: wood");
        let leaves = alone(Request {
            leaves: true,
            ..Request::default()
        });
        let instances = |o: &Outputs| o.leaves.as_ref().map(|l| l.instances.clone());
        assert_eq!(instances(&leaves), instances(&all), "{name}: leaves");
        let field = alone(Request {
            field: FIELD,
            ..Request::default()
        });
        assert_eq!(field.field, all.field, "{name}: field");
        let structure = alone(Request {
            structure: true,
            ..Request::default()
        });
        let records = |o: &Outputs| {
            o.structure
                .as_ref()
                .map(|s| (s.nodes.clone(), s.topology.clone(), s.roots.clone()))
        };
        assert_eq!(records(&structure), records(&all), "{name}: structure");
    }
}

/// A solved tree handed to the expansion without its leaf bases comes out
/// clothed in them, as the build clothes its own (fn-204 R2): the date
/// palm's skeleton with its bases stripped, handed in, is the build's tree.
#[test]
fn a_handed_tree_is_clothed_in_its_leaf_bases() {
    let f = Preset::from_id("date-palm").unwrap().parameters();
    assert!(f.canopy.leaf_bases > 0.0 && f.canopy.leaf_base_length > 0.0);
    let built = build(&f, Request::mesh()).unwrap();
    let clothed = &built.skeleton.tree;
    assert_eq!(clothed.stem_apices().len(), 1, "one stem");
    // The bases and any frond axes are appended last, as one tail, and
    // every lattice cell the tree draws is a base's.
    let mut bare = clothed.clone();
    let bases = f.canopy.leaf_bases as usize;
    assert_eq!(clothed.sections.len(), bases, "a cell a base");
    let tail = clothed.clothing.expect("the build clothes the palm");
    assert!(clothed.nodes.len() - tail >= 2 * bases, "two nodes a base");
    bare.nodes.truncate(tail);
    bare.sections.clear();
    bare.clothing = None;
    let x = expand(bare, &f).unwrap();
    let nodes = x.tree().nodes.len();
    assert_eq!(nodes, clothed.nodes.len(), "the handed tree is clothed");
    assert!(x.tree() == clothed, "clothed as the build clothes it");
    let leaves = built.outputs.leaves.unwrap().instances;
    assert_eq!(x.mesh().unwrap().foliage.instances, leaves, "leaves");
}

/// A tree that already carries its leaf bases, handed back to the
/// expansion, is not clothed a second time (fn-204, Codex P2): the date
/// palm's own skeleton expands to itself.
#[test]
fn a_clothed_tree_is_not_clothed_again() {
    let f = Preset::from_id("date-palm").unwrap().parameters();
    let built = build(&f, Request::mesh()).unwrap();
    let clothed = &built.skeleton.tree;
    let x = expand(clothed.clone(), &f).unwrap();
    let nodes = x.tree().nodes.len();
    assert_eq!(nodes, clothed.nodes.len(), "no second set of bases");
    assert!(x.tree() == clothed, "the tree as it was handed in");
}

#[test]
fn evergreen_expansion_validates_before_taper_and_preserves_handed_tips() {
    let mut f = Preset::EuropeanBeech.parameters();
    f.age = 8.;
    f.canopy.apical_tuft = 1.;
    let x = grow(&f).unwrap().expansion().unwrap();
    assert!(x.tree().leafy_ends.iter().any(|tip| *tip));
    let handed = expand(x.tree().clone(), &f).unwrap();
    assert!(handed.tree() == x.tree());
    for value in [1.05, 1.5, -0.1, f64::NAN] {
        f.canopy.apical_tuft = value;
        assert!(matches!(
            build(
                &f,
                Request {
                    structure: true,
                    ..Default::default()
                }
            ),
            Err(Error::InvalidInput("apical tuft"))
        ));
    }
}

#[test]
fn evergreen_bent_tip_keeps_its_emerging_leaves_on_the_bearing_chord() {
    let mut f = Preset::EuropeanBeech.parameters();
    f.age = 8.;
    let before = grow(&f).unwrap().expansion().unwrap();
    f.canopy.apical_tuft = 1.;
    let x = grow(&f).unwrap().expansion().unwrap();
    let tree = x.tree();
    let mut bearing = vec![false; tree.nodes.len()];
    for i in tree.bearing_edges() {
        bearing[i] = true;
    }
    // At this age beech has long bare bends. Shorten just the distal
    // chord on the same solved tree to exercise a sheltered bend too.
    let mut short = grow(&f).unwrap();
    let mut exposed = Vec::new();
    for (i, node) in tree.nodes.iter().enumerate() {
        if !tree.leafy_ends[i] || bearing[i] {
            continue;
        }
        let parent = node.parent.unwrap() as usize;
        let joint = &tree.nodes[parent];
        let base = &tree.nodes[joint.parent.unwrap() as usize];
        assert!(bearing[parent] && tree.leafy_ends[parent]);
        assert_eq!(joint.branch, node.branch);
        assert_eq!(joint.radius, before.tree().nodes[parent].radius);
        let solved = before.tree().nodes[i].radius;
        if node.position.distance(joint.position) > 0.2 * joint.position.distance(base.position) {
            assert_eq!(node.radius, solved, "uncovered bend on {i}");
            exposed.push(i);
            short.tree.nodes[i].position = joint.position.lerp(node.position, 0.01);
        }
    }
    assert!(!exposed.is_empty());
    let shortened = short.expansion().unwrap();
    assert!(exposed
        .iter()
        .any(|&i| { shortened.tree().nodes[i].radius < 0.081 * before.tree().nodes[i].radius }));
}

#[test]
fn evergreen_wood_ignores_display_prefix_and_field_only_skips_coverage() {
    let mut f = Preset::EuropeanBeech.parameters();
    f.age = 8.;
    f.canopy.apical_tuft = 1.;
    let mut req = Request::drawn();
    let full = build(&f, req).unwrap();
    req.detail.foliage_prefix = 0.25;
    let thin = build(&f, req).unwrap();
    assert_eq!(full.outputs.curve, thin.outputs.curve);
    assert!(full.outputs.leaves.unwrap().placed > thin.outputs.leaves.unwrap().placed);
    let field = build(
        &f,
        Request {
            field: FIELD,
            ..Default::default()
        },
    )
    .unwrap();
    assert!(field.outputs.field.is_some() && field.outputs.element.is_none());
    assert!(field.skeleton.tree.leafy_ends.is_empty());
}

/// A tree handed in from outside may name a node it has not.
#[test]
fn a_handed_tree_rejects_an_invalid_wood_bloom_node() {
    let mut f = Preset::YoshinoCherry.parameters();
    f.age = 12.0;
    let mut tree = grow(&f).unwrap().expansion().unwrap().tree().clone();
    let nodes = tree.nodes.len() as u32;
    let bud = tree.wood_blooms.first_mut().expect("a bud on old wood");
    bud.bloom.node = nodes;
    let refused = expand(tree, &f).err();
    assert!(matches!(refused, Some(crate::Error::InvalidInput(_))));
}
