//! A branching crown from the Rank 5 species audit, through the public wire.
#![cfg(feature = "geometry")]
use telperion_core::{mesh, params, Family};

fn branching(share: Option<f64>) -> Family {
    let mut f = params::by_identity("oregon-white-oak").unwrap();
    f.age = 19.;
    f.skeleton.seed = 1;
    f.traits.form.rosette_leaf_cap = 100.;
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
    let base = mesh::drawn(&branching(None)).unwrap();
    let active = mesh::drawn(&branching(Some(1.))).unwrap();
    assert_eq!(base.curve, active.curve);
    assert_eq!(base.foliage_instances(), 190);
    let leaves = &active.foliage.instances.leaves;
    assert!(leaves.len() > 190, "only the main crown was drawn");
    let dead = leaves.iter().filter(|l| l[2] >> 31 != 0).count();
    assert_eq!(dead * 62, (leaves.len() - dead) * 128);
}
