use super::{
    arena::FLAG_STOOL,
    engine::{grow_closed_loop, GrowthSession},
    traits::ModelConstants,
};
use crate::{
    pipeline::{build_on_ground, Request},
    presets::{Family, Preset},
};

fn rosemary() -> Family {
    let mut f = Preset::EuropeanBeech.parameters();
    f.skeleton.seed = 7;
    f.age = 8.;
    let t = &mut f.traits.form;
    t.height_scale = 2.;
    t.shoot_max_m = 0.24;
    t.basitony = 1.;
    t.basal_stool_spread = 1.;
    t.secondary_growth = 0.08;
    t.wander_rad_per_m = 3.;
    t.apical_control = 0.26;
    t.branch_readiness = 3.2;
    t.crown_clear_frac = 0.;
    t.primary_radius_m = 0.0025;
    t.fine_shoot_len_m = 0.042;
    t.fine_shoot_leaf_m2 = 0.012;
    t.opposite_branching = 1.;
    f
}

#[test]
fn short_hydraulic_scale() {
    let mut f = rosemary();
    f.traits.form.height_scale = 0.25;
    f.validate().unwrap();
}

#[test]
fn short_establishment() {
    let f = rosemary();
    let tree = grow_closed_loop(&f.traits.to_traits(), &ModelConstants::default(), 7, 1);
    let stems: Vec<_> = tree
        .arena
        .segs
        .iter()
        .filter(|s| s.birth_year == 0 || s.flags & FLAG_STOOL != 0)
        .map(|s| s.tip[2])
        .collect();
    assert!(
        stems.len() >= 2 && stems.iter().all(|&z| z <= 0.05),
        "{stems:?}"
    );
}
