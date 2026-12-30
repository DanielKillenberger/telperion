//! The tree a session hands out is the one its meshes are built from.
use super::*;
use crate::{presets::Preset, Occluder, Solid};

/// A tree of ten years beside a wall, all its wood above a third of its
/// height taken off, that may grow on to twelve.
fn pruned(preset: Preset) -> GrowthSession {
    let mut family = preset.parameters();
    family.age = 12.0;
    let mut session = GrowthSession::begin(family).unwrap();
    session.set_occluders(vec![Occluder {
        solid: Solid::cuboid([0.0; 3], 0.0, [2.0, 4.0, 0.0], [0.25, 4.0, 10.0], 0.0),
        attenuation: f64::INFINITY,
    }]);
    session.grow_to(10.0).unwrap();
    let nodes = session.tree(10.0).unwrap().nodes;
    let height = nodes.iter().map(|n| n.position.y).fold(0.0, f64::max);
    let above = [([0.0, height / 3.0, 0.0], [0.0, -1.0, 0.0])];
    let cut = session.cut(&Solid::from_world([0.0; 3], 0.0, &above));
    assert!(cut.unwrap().severed > 0, "{preset:?}: the cut met no wood");
    session
}

/// Wood, leaves and flowers built from `tree(at)` as it was handed out are
/// those of `drawn(at)`, to the bit.
fn agrees(session: &GrowthSession, at: f64, what: &str) {
    let season = session.standing_at(at).unwrap();
    let (family, bare) = session
        .tree_at_season(season, pipeline::Detail::FULL, None)
        .unwrap();
    let inputs = pipeline::Inputs::grown(&family, &bare);
    let tree = session.tree(at).unwrap();
    let built = pipeline::outputs(&tree, &inputs, drawn_at(&family, at)).unwrap();
    let text = |m: TreeMesh| format!("{:?}", (m.curve, m.foliage, m.organ, m.thorns));
    let same = text(assembled(built).unwrap()) == text(session.drawn(at).unwrap());
    assert!(same, "{what} at {at}: not the tree that is drawn");
}

#[test]
fn a_sessions_tree_is_the_one_its_meshes_are_built_from() {
    for preset in [
        Preset::OregonWhiteOak,
        Preset::NorwaySpruce,
        Preset::YoshinoCherry,
    ] {
        let mut session = pruned(preset);
        let what = format!("{preset:?}");
        agrees(&session, 10.0, &what);
        agrees(&session, 10.3, &what);
        session.grow_to(12.0).unwrap();
        agrees(&session, 12.0, &what);
        assert!(session.tree(10.0).is_err(), "{what}: a year long past");
    }
    // Its frond bases and rachises are hung on it after it is grown.
    let mut palm = GrowthSession::begin(Preset::DatePalm.parameters()).unwrap();
    palm.grow_to(10.0).unwrap();
    agrees(&palm, 10.0, "DatePalm");
}
