//! One saw leaves one plane, whichever limbs it goes through.
use super::Saw;
use crate::math::Vec3;
use crate::mesh::{GrowthSession, TreeMesh};
use crate::presets::Preset;
use crate::Solid;

fn grown(preset: Preset, age: f64) -> GrowthSession {
    let mut family = preset.parameters();
    (family.age, family.skeleton.seed) = (age, 7);
    let mut session = GrowthSession::begin(family).unwrap();
    session.grow_to(age).unwrap();
    session
}

/// The tree sawn level at `height`.
fn sawn_at(mut session: GrowthSession, height: f64) -> TreeMesh {
    let saw = Solid::from_world([0.0; 3], 0.0, &[([0.0, height, 0.0], [0.0, -1.0, 0.0])]);
    session.cut(&saw).unwrap();
    session.drawn(session.family().age).unwrap()
}

/// A tree of `age` sawn level at `height`.
fn sawn(preset: Preset, age: f64, height: f64) -> TreeMesh {
    sawn_at(grown(preset, age), height)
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
    for (preset, age) in [
        (Preset::JapaneseMaple, 48.0),
        (Preset::OregonWhiteOak, 60.0),
        (Preset::YoshinoCherry, 40.0),
    ] {
        // Its lowest fork, wherever this tree has one.
        let whole = grown(preset, age);
        let forks = (4..40).find_map(|k| {
            let tree = sawn_at(whole.clone(), 0.2 * f64::from(k));
            let limbs = fork(&tree);
            (limbs.len() > 1).then_some((tree, limbs))
        });
        let (tree, limbs) = forks.unwrap_or_else(|| panic!("{preset:?}: no fork below 8 m"));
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

/// A second cut on the same wood in the same year is another cut.
#[test]
fn wood_cut_twice_in_a_year_shows_two_different_cuts() {
    let mut family = Preset::SilverBirch.parameters();
    (family.age, family.skeleton.seed) = (20.0, 7);
    let mut session = GrowthSession::begin(family).unwrap();
    session.grow_to(20.0).unwrap();
    let mut cut = |height: f64| {
        let saw = Solid::from_world([0.0; 3], 0.0, &[([0.0, height, 0.0], [0.0, -1.0, 0.0])]);
        session.cut(&saw).unwrap();
        let tree = session.drawn(20.0).unwrap();
        let saw = tree.curve.saws.iter().find(|s| s.years > 0).unwrap();
        let face = tree.curve.faces.iter().find(|f| f.at == saw.run).unwrap();
        (saw.seed, face.wood)
    };
    let (high, low) = (cut(0.9), cut(0.85));
    assert_ne!(high.0, low.0, "the tool left the same marks twice");
    assert_eq!(high.1, low.1, "the wood changed with the cut");
}

/// A tool that shapes no surface is refused before anything is cut.
#[test]
fn a_tool_with_senseless_numbers_cuts_nothing() {
    use crate::tree::CutTool;
    let mut family = Preset::SilverBirch.parameters();
    family.age = 6.0;
    let mut session = GrowthSession::begin(family).unwrap();
    session.grow_to(6.0).unwrap();
    let before = session.drawn(6.0).unwrap();
    let saw = Solid::from_world([0.0; 3], 0.0, &[([0.0, 0.5, 0.0], [0.0, -1.0, 0.0])]);
    for wrong in [
        CutTool {
            chip: f64::NAN,
            ..CutTool::AXE
        },
        CutTool {
            splinter: -1.0,
            ..CutTool::BREAK
        },
        CutTool {
            roof: f64::INFINITY,
            ..CutTool::AXE
        },
        CutTool {
            stroke: 0.001,
            ..CutTool::NONE
        },
    ] {
        assert!(session.cut_with(&saw, &wrong).is_err(), "{wrong:?}");
    }
    let after = session.drawn(6.0).unwrap();
    assert_eq!(before.curve.points.len(), after.curve.points.len());
    assert!(session.cut_with(&saw, &CutTool::NONE).is_ok());
}

/// A reader of the wood's lines alone, or of the clusters of thick limbs alone,
/// gets the same saws and the same box as one that takes every table.
#[test]
fn a_cut_tree_needs_no_tables() {
    use crate::pipeline::{self, Detail, Request};
    let mut family = Preset::SilverBirch.parameters();
    (family.age, family.skeleton.seed) = (20.0, 7);
    let mut session = GrowthSession::begin(family).unwrap();
    session.grow_to(20.0).unwrap();
    // Aslant, so a face reaches past the last ring of its limb.
    let saw = Solid::from_world([0.0; 3], 0.0, &[([0.0, 4.0, 0.0], [0.5, -0.8, 0.0])]);
    session.cut(&saw).unwrap();
    let season = session.season_pose(20.0).unwrap();
    let curve = |curve_tables, clustered| {
        let (family, mut tree) = session.tree_at_season(season, Detail::FULL, None).unwrap();
        let request = Request {
            curve: true,
            curve_tables,
            clustered,
            ..Request::default()
        };
        let built = pipeline::from_tree(&family, &mut tree, request, 0.0).unwrap();
        built.curve.unwrap()
    };
    let (full, bare, thick) = (curve(true, 0.0), curve(false, 0.0), curve(true, 0.03));
    let ended = full.saws.iter().filter(|saw| saw.years > 0);
    assert!(ended.clone().count() > 1 && bare.clusters.is_empty());
    assert!(
        ended.clone().any(|saw| saw.radius < 0.03),
        "no thin limb was sawn"
    );
    assert!(full.saws == bare.saws && full.saws == thick.saws);
    assert_eq!(full.bounds(), bare.bounds());
    assert_eq!(full.bounds(), thick.bounds());
    // A limb without a cluster leaves the clusters of the others alone.
    for cluster in &thick.clusters {
        assert!(full.clusters.contains(cluster), "{cluster:?}");
    }
}

#[path = "stump_tests.rs"]
mod stump;
