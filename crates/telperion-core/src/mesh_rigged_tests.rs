//! `rigged` is `build` with the motion hierarchy beside it, and every wood
//! piece names the curve run it draws, which a skin binds the wood by.
use super::{build, rigged};
use crate::presets::Preset;

#[test]
fn a_rigged_mesh_is_the_built_mesh_with_its_limbs() {
    let mut family = Preset::OregonWhiteOak.parameters();
    family.age = 15.0;
    let built = build(&family).unwrap();
    let (mesh, rig) = rigged(&family).unwrap();
    assert_eq!(mesh.wood, built.wood, "the same wood");
    assert_eq!(mesh.curve, built.curve, "the same curve");
    assert_eq!(mesh.foliage.instances, built.foliage.instances);
    assert_eq!(rig.limbs.len(), mesh.curve.runs.len());
    assert_eq!(rig.foliage_limbs.len(), mesh.foliage.instances.len());
    let wood = mesh.wood.as_ref().unwrap();
    let mut drawn = vec![false; mesh.curve.runs.len()];
    for piece in &wood.run_table {
        let run = &mesh.curve.runs[piece.run as usize];
        assert_eq!(piece.span.largest_radius, run.largest_radius);
        drawn[piece.run as usize] = true;
    }
    assert!(drawn.iter().all(|&d| d), "every run is drawn by a piece");
}

#[test]
fn growth_transition_tracks_survivors_without_changing_summer() {
    use crate::mesh::{Detail, GrowthSession};
    use std::collections::HashSet;
    let mut family = Preset::JapaneseMaple.parameters();
    family.age = 14.;
    let mut session = GrowthSession::begin(family).unwrap();
    let mut previous = HashSet::new();
    for year in 8..=14 {
        let at = f64::from(year);
        session.grow_to(at).unwrap();
        let (mesh, _, _, growth) = session.mesh_with_growth(at, Detail::FULL, None).unwrap();
        let (mature, _, _) = session
            .mesh_with_detail_full_phenology(at, Detail::FULL, None)
            .unwrap();
        assert_eq!(mesh.wood, mature.wood);
        assert_eq!(mesh.foliage.instances, mature.foliage.instances);
        let leaves = &mesh.foliage.instances;
        let keys: HashSet<_> = growth.leaf_keys.iter().copied().collect();
        assert_eq!(keys.len(), leaves.len());
        if year > 8 {
            assert!(keys.intersection(&previous).count() > 0);
        }
        for (i, &leaf) in leaves.leaves.iter().enumerate() {
            assert!((0.0..=1.0).contains(&growth.leaf_emergence_order[i]));
            let m = leaves.reference.unpack(leaf);
            if growth.leaf_is_new_flush[i] == 0 {
                assert_eq!(growth.leaf_bud_origins[i], m[12..15]);
            } else {
                assert!(!previous.contains(&growth.leaf_keys[i]));
            }
        }
        previous = keys;
    }
}
