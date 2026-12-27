//! The same family and seed give the same tree, whatever order the threads
//! that grow and draw it finish in.
use telperion_core::{
    mesh::{self, TreeMesh},
    presets::{Preset, CATALOGUE},
};

#[test]
fn every_preset_builds_the_same_tree_twice() {
    for (_, id, ..) in CATALOGUE {
        let mut family = Preset::from_id(id).expect(id).parameters();
        family.age = 20.;
        let [a, b]: [TreeMesh; 2] = std::array::from_fn(|_| mesh::build(&family).expect(id));
        assert!(a.wood.is_some() && a.foliage_instances() > 0, "{id}");
        // `assert!`: a failed `assert_eq!` would print both trees whole.
        assert!(a.curve == b.curve, "{id}: another curve");
        assert!(a.wood == b.wood, "{id}: another wood");
        assert_eq!((a.bounds, a.motion), (b.bounds, b.motion), "{id}");
        assert_eq!(a.organ.is_some(), b.organ.is_some(), "{id}");
        let foliages = |m: TreeMesh| [Some(m.foliage), m.organ].into_iter().flatten();
        for (a, b) in foliages(a).zip(foliages(b)) {
            assert!(a.instances == b.instances, "{id}: other leaves or flowers");
            assert!(
                a.element.positions == b.element.positions,
                "{id}: another blade"
            );
            assert!(
                a.element.indices == b.element.indices,
                "{id}: another blade"
            );
        }
    }
}
