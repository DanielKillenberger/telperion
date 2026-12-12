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
