//! A cut leaves a limb as wide as it was.
use super::*;
use crate::presets;
use crate::surface::Curve;
use std::collections::BTreeMap;

const TREES: [(&str, f64); 3] = [
    ("silver-birch", 20.0),
    ("scots-pine", 30.0),
    ("oregon-white-oak", 30.0),
];

fn standing(id: &str, age: f64) -> StandingTree {
    let mut family = presets::by_identity(id).unwrap();
    family.age = age;
    StandingTree::grow(family).unwrap()
}

/// All that lies above `y`.
fn above(y: f64) -> Solid {
    Solid::from_world([0.0; 3], 0.0, &[([0.0, y, 0.0], [0.0, -1.0, 0.0])])
}

fn drawn(session: &GrowthSession, age: f64) -> Curve {
    let detail = pipeline::Detail::FULL;
    session.mesh_with_detail(age, detail, None).unwrap().0.curve
}

/// The radius each sawn limb ends with, by the wood the saw went through. A
/// twig's face names the limb that bears it: the widest is the limb's.
fn widths(curve: &Curve) -> BTreeMap<u32, f64> {
    let mut out = BTreeMap::<u32, f64>::new();
    for saw in curve.saws.iter().filter(|saw| saw.years > 0) {
        let face = curve.faces.iter().find(|face| face.at == saw.run);
        let widest = out.entry(face.unwrap().wood).or_default();
        *widest = widest.max(saw.radius);
    }
    out
}

#[test]
fn a_cut_where_one_was_changes_nothing() {
    for (id, age) in TREES {
        let mut session = standing(id, age).session;
        let tool = CutTool::CHAINSAW;
        session.cut_with(&above(4.0), &tool).unwrap();
        let once = drawn(&session, age);
        let again = session.cut_with(&above(4.0), &tool).unwrap();
        let twice = drawn(&session, age);
        assert_eq!(again.removed_segments, 0, "{id}");
        assert!(widths(&once).len() > 1, "{id}");
        assert_eq!(widths(&once), widths(&twice), "{id}");
    }
}

#[test]
fn a_cut_limb_grows_on_from_the_width_it_had() {
    for (id, age) in TREES {
        let mut family = presets::by_identity(id).unwrap();
        family.age = age + 3.0;
        let mut session = GrowthSession::begin(family).unwrap();
        session.grow_to(age).unwrap();
        session.cut_with(&above(4.0), &CutTool::CHAINSAW).unwrap();
        let mut before = widths(&drawn(&session, age));
        for year in 1..=3 {
            let age = age + f64::from(year);
            session.grow_to(age).unwrap();
            let after = widths(&drawn(&session, age));
            for (wood, was) in &before {
                // A stub without a leaf dies in a few years, face and all.
                let Some(is) = after.get(wood) else { continue };
                let off = is / was - 1.0;
                assert!((-1e-4..0.1).contains(&off), "{id}, year {year}: {was} m, {is} m");
            }
            before = after;
        }
    }
}
