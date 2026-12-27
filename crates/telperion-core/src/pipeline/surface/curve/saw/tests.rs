//! One saw leaves one plane, whichever limbs it goes through.
use super::Saw;
use crate::math::Vec3;
use crate::mesh::{GrowthSession, TreeMesh};
use crate::presets::Preset;
use crate::Solid;

/// A tree of `age` sawn level at `height`.
fn sawn(preset: Preset, age: f64, height: f64) -> TreeMesh {
    let mut family = preset.parameters();
    (family.age, family.skeleton.seed) = (age, 7);
    let mut session = GrowthSession::begin(family).unwrap();
    session.grow_to(age).unwrap();
    let saw = Solid::from_world([0.0; 3], 0.0, &[([0.0, height, 0.0], [0.0, -1.0, 0.0])]);
    session.cut(&saw).unwrap();
    session.drawn(age).unwrap()
}

/// The saws whose faces overlap the thickest one's.
fn fork(tree: &TreeMesh) -> Vec<Saw> {
    let ended = || tree.curve.saws.iter().filter(|saw| saw.years > 0);
    let stem = ended().max_by(|a, b| a.radius.total_cmp(&b.radius));
    let stem = *stem.expect("the stem was sawn");
    ended()
        .filter(|saw| saw.centre.distance(stem.centre) < saw.radius + stem.radius)
        .copied()
        .collect()
}

#[test]
fn limbs_sawn_at_a_fork_end_on_one_plane_with_their_own_years() {
    let mut differ = false;
    for (preset, age, height) in [
        (Preset::JapaneseMaple, 48.0, 1.0),
        (Preset::OregonWhiteOak, 60.0, 3.2),
        (Preset::YoshinoCherry, 40.0, 1.6),
    ] {
        let tree = sawn(preset, age, height);
        let limbs = fork(&tree);
        assert!(limbs.len() > 1, "{preset:?}: no fork at {height} m");
        let plane = limbs[0].plane;
        assert!(plane.normal.dot(Vec3::new(0.0, 1.0, 0.0)) > 0.999);
        for saw in &limbs {
            assert_eq!(saw.plane, plane, "{preset:?}");
            let off = plane.normal.dot(saw.centre) - plane.offset;
            assert!(off.abs() < 1e-9, "{preset:?}: {off} m off the plane");
            let own = tree.curve.faces.iter().find(|face| face.at == saw.run);
            let own = own.expect("a sawn limb has a face");
            assert_eq!(saw.years as usize, own.rings.len());
            assert!((1..=age as usize).contains(&own.sawn), "{preset:?}");
        }
        let first = limbs[0].years;
        differ |= limbs.iter().any(|saw| saw.years != first);
    }
    assert!(differ, "every limb was given one count");
}

#[test]
fn a_tree_never_cut_has_no_saw() {
    let mut family = Preset::JapaneseMaple.parameters();
    family.age = 24.0;
    let mut session = GrowthSession::begin(family).unwrap();
    session.grow_to(24.0).unwrap();
    assert!(session.drawn(24.0).unwrap().curve.saws.is_empty());
}

/// A cut is uneven by its own number: the same every time it is made, and
/// another on the next limb. Limbs cut through at once share one surface.
#[test]
fn every_cut_is_its_own_and_stays_it() {
    let marks = |tree: &TreeMesh| -> Vec<_> {
        let ended = tree.curve.saws.iter().filter(|saw| saw.years > 0);
        ended.map(|saw| (saw.plane, saw.seed, saw.tool)).collect()
    };
    let tree = sawn(Preset::JapaneseMaple, 48.0, 1.0);
    let (first, again) = (marks(&tree), marks(&sawn(Preset::JapaneseMaple, 48.0, 1.0)));
    assert_eq!(first, again);
    assert!(fork(&tree).windows(2).all(|w| w[0].seed == w[1].seed));
    let other = marks(&sawn(Preset::JapaneseMaple, 48.0, 0.6));
    assert!(other.iter().all(|cut| cut.1 != first[0].1));
}
