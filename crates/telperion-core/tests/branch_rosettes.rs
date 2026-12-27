//! A branching crown from the Rank 5 species audit, through the public wire.
#![cfg(feature = "geometry")]
use std::sync::OnceLock;
use telperion_core::{mesh, params, Family};

/// The leaves of one crown.
const CROWN: usize = 62 + 128;

/// The first seed whose tree has one crown on its stem and rosette tips on its
/// branches, for the tests that need such a tree. That trees do have them is
/// held over a fixed run in `living_branch_tips_bear_both_green_and_withered_blades`.
fn seed() -> u32 {
    static SEED: OnceLock<u32> = OnceLock::new();
    *SEED.get_or_init(|| {
        let leaves = |seed, share| {
            let tree = mesh::drawn(&branching_of(seed, share)).unwrap();
            tree.foliage_instances()
        };
        let fits = |&seed: &u32| leaves(seed, None) == CROWN && leaves(seed, Some(1.)) > CROWN;
        (1..).find(fits).unwrap()
    })
}

fn branching(share: Option<f64>) -> Family {
    branching_of(seed(), share)
}

fn branching_of(seed: u32, share: Option<f64>) -> Family {
    let mut f = params::by_identity("oregon-white-oak").unwrap();
    f.age = 19.;
    f.skeleton.seed = seed;
    // Its shoots bear a small crown: one of 20 leaf clusters or more bends the
    // young stem of some trees to the ground, and none stands on it then.
    f.traits.form.rosette_leaf_cap = 5.;
    f.traits.form.cauline_frac = 0.13;
    f.traits.form.opposite_branching = 0.85;
    f.traits.form.sympodial_abort = 0.65;
    f.traits.form.branch_readiness = 1.1;
    f.traits.form.primary_radius_m = 0.06;
    f.canopy.cauline = 0.;
    f.canopy.rosette_fronds = 62.;
    f.canopy.skirt_fronds = 128.;
    f.canopy.skirt_length = 1.;
    f.canopy.skirt_pitch = 165.;
    let mut json = params::metadata(&f);
    let canopy = json["canopy"].as_object_mut().unwrap();
    canopy.remove("branchRosette");
    if let Some(value) = share {
        canopy.insert("branchRosette".into(), value.into());
    }
    params::parse(&json).unwrap()
}

#[test]
fn living_branch_tips_bear_both_green_and_withered_blades() {
    let (mut single, mut tipped) = (0, 0);
    for seed in 1..=10 {
        let base = mesh::drawn(&branching_of(seed, None)).unwrap();
        let active = mesh::drawn(&branching_of(seed, Some(1.))).unwrap();
        assert_eq!(base.curve, active.curve);
        // A stem that forked low bears a crown on either end.
        let crowns = base.foliage_instances() / CROWN;
        assert_eq!(base.foliage_instances(), crowns * CROWN, "seed {seed}");
        assert!((1..=2).contains(&crowns), "seed {seed}: {crowns} crowns");
        let leaves = &active.foliage.instances.leaves;
        assert!(leaves.len() >= base.foliage_instances(), "seed {seed}");
        let dead = leaves.iter().filter(|l| l[2] >> 31 != 0).count();
        assert_eq!(dead * 62, (leaves.len() - dead) * 128, "seed {seed}");
        single += usize::from(crowns == 1);
        tipped += usize::from(leaves.len() > base.foliage_instances());
    }
    // Of seeds 1 to 60, 56 have one crown and 52 have tips on their branches.
    // Fewer than these are left by chance one time in a hundred.
    assert!(
        tipped >= 6,
        "only the main crown was drawn on {tipped} of 10"
    );
    assert!(single >= 4, "{single} of 10 have one crown");
}

#[test]
fn dormant_and_repeated_crowns_preserve_generated_bytes() {
    let base = mesh::drawn(&branching(None)).unwrap();
    let mut previous = base.foliage_instances();
    for x in [0., 1e-9, 0.25, 0.5, 0.75, 1.] {
        let f = branching(Some(x));
        let m = mesh::drawn(&f).unwrap();
        assert_eq!(base.curve, m.curve);
        assert!(previous <= m.foliage_instances());
        previous = m.foliage_instances();
        if x < 1e-8 {
            assert_eq!(base.foliage.instances, m.foliage.instances);
        }
        assert_eq!(
            m.foliage.instances,
            mesh::build(&f).unwrap().foliage.instances
        );
    }
    for x in [-0.01, 1.01] {
        assert_eq!(
            branching(Some(x)).validate().unwrap_err(),
            telperion_core::Error::InvalidInput("branch rosette")
        );
    }
}

#[test]
fn branch_frond_plan_and_compound_rachises_follow_placement() {
    use telperion_core::pipeline::{build, FieldRequest, Request};
    let mut f = branching(Some(1.));
    f.canopy.rosette_fronds = 5.;
    f.canopy.skirt_fronds = 2.;
    f.canopy.rosette_depth = 0.08;
    f.canopy.rachis_width = 0.003;
    f.canopy.rachis_length = 0.2;
    f.canopy.leaflet_count = 4.;
    f.canopy.limb_clumping = 0.;
    let out = build(
        &f,
        Request {
            field: Some(FieldRequest {
                n: 16,
                limb_order: Some(2),
            }),
            motion: true,
            ..Request::mesh()
        },
    )
    .unwrap()
    .outputs;
    let plan = out.plan.unwrap();
    let leaves = out.leaves.unwrap();
    assert!(plan.total > 28);
    assert_eq!(plan.total as usize, leaves.placed);
    assert_eq!(plan.descriptors.len(), leaves.placed);
    assert!(plan
        .descriptors
        .iter()
        .any(|d| d.system != plan.descriptors[0].system));
    for d in &plan.descriptors {
        assert!(d.endpoints.iter().all(|p| p.length().is_finite()));
        assert!(d.radii.iter().all(|&r| r.is_finite() && r > 0.));
    }
    assert!(out.motion.is_some());
    assert!(out.field.is_some());
}

#[test]
fn retained_bases_can_clothe_branch_tips_without_living_fronds() {
    let mut f = branching(Some(1.));
    f.canopy.rosette_fronds = 0.;
    f.canopy.leaf_base_length = 0.025;
    f.canopy.leaf_bases = 5.;
    for width in [0., 0.5] {
        f.canopy.leaf_base_width = width;
        f.canopy.branch_rosette = 0.;
        let bare = mesh::drawn(&f).unwrap();
        f.canopy.branch_rosette = 1.;
        let active = mesh::drawn(&f).unwrap();
        assert_eq!(active.foliage_instances(), 0);
        assert!(active.curve.runs.len() > bare.curve.runs.len());
        if width > 0. {
            assert!(active.curve.sections.len() > bare.curve.sections.len());
        }
        assert_eq!(active.curve, mesh::drawn(&f).unwrap().curve);
    }
}

#[test]
fn clothed_branch_arms_expand_once_and_stale_tips_are_rejected() {
    use telperion_core::pipeline::executor::{expand, grow};
    let mut f = branching(Some(1.));
    f.canopy.leaf_bases = 4.;
    f.canopy.leaf_base_length = 0.02;
    f.canopy.leaf_base_width = 0.65;
    let built = grow(&f).unwrap().expansion().unwrap();
    let tree = built.tree().clone();
    assert_eq!(expand(tree.clone(), &f).unwrap().tree().nodes, tree.nodes);
    let mut stale = tree;
    stale.nodes.truncate(1);
    assert!(expand(stale, &f).is_err());
}

#[test]
fn removing_all_crowns_does_not_recruit_cut_stumps() {
    let f = branching(Some(1.));
    let mut tree = mesh::GrowthSession::begin(f).unwrap();
    tree.grow_to(19.).unwrap();
    assert!(tree.drawn(19.).unwrap().foliage_instances() > 190);
    let cut = telperion_core::Solid::from_world([0.; 3], 0., &[([0., 0.4, 0.], [0., -1., 0.])]);
    assert!(tree.cut(&cut).unwrap().severed > 0);
    assert_eq!(tree.drawn(19.).unwrap().foliage_instances(), 0);
}
