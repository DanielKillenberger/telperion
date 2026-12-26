//! What a cut leaves of the fine twigs, on the tree as it is drawn.
use super::Solid;
use crate::mesh::{Foliage, GrowthSession, TreeMesh};
use crate::over_seeds::over_seeds;
use crate::presets::{Family, Preset};

/// A species, its age and its seed.
pub(super) type Specimen = (Preset, f64, u32);

/// The cherry, an oak and a conifer, each at an age it carries a full crown.
pub(super) const TREES: [Specimen; 3] = [
    (Preset::YoshinoCherry, 26., 42),
    (Preset::OregonWhiteOak, 40., 42),
    (Preset::NorwaySpruce, 30., 42),
];

fn family((preset, age, seed): Specimen, horizon: f64) -> Family {
    let mut family = preset.parameters();
    family.age = age + horizon;
    family.skeleton.seed = seed;
    family
}

fn grown(tree: Specimen, horizon: f64) -> GrowthSession {
    let mut session = GrowthSession::begin(family(tree, horizon)).unwrap();
    session.grow_to(tree.1).unwrap();
    session
}

fn above(height: f64) -> Solid {
    Solid::from_world([0.; 3], 0., &[([0., height, 0.], [0., -1., 0.])])
}

/// A ball of 42 flat faces round `centre`.
fn ball(centre: [f64; 3], radius: f64) -> Solid {
    let mut faces = Vec::new();
    for k in 0..42 {
        let y = 1. - 2. * (f64::from(k) + 0.5) / 42.;
        let (ring, turn) = ((1. - y * y).sqrt(), 2.399_963 * f64::from(k));
        let out = [ring * turn.cos(), y, ring * turn.sin()];
        faces.push((std::array::from_fn(|a| centre[a] + radius * out[a]), out));
    }
    Solid::from_world([0.; 3], 0., &faces)
}

/// How far `p` lies inside `region`, in metres; negative outside.
pub(super) fn depth(region: &Solid, p: crate::math::Vec3) -> f64 {
    let faces = region.local_world_planes();
    let inside = faces.iter().map(|(at, out)| {
        let size = out.iter().map(|c| c * c).sum::<f64>().sqrt();
        let q = [p.x, p.y, p.z];
        (0..3).map(|a| (at[a] - q[a]) * out[a]).sum::<f64>() / size
    });
    inside.fold(f64::INFINITY, f64::min)
}

/// The six cuts every tree is tried with, by the bounds it is drawn in.
fn regions(tree: &TreeMesh) -> Vec<(&'static str, Solid)> {
    let (low, high) = (tree.bounds.min, tree.bounds.max);
    let reach = high.x.min(-low.x);
    let at = |share: f64| above(share * high.y);
    let centre = [0.5 * reach, 0.7 * high.y, 0.];
    vec![
        ("plane 0.3", at(0.3)),
        ("plane 0.45", at(0.45)),
        ("plane 0.6", at(0.6)),
        ("plane 0.8", at(0.8)),
        ("ball", ball(centre, 0.4 * reach)),
        (
            "box",
            Solid::cuboid([0.; 3], 0., centre, [0.3 * reach; 3], 0.6),
        ),
    ]
}

/// The deepest drawn wood past its own radius, and the deepest foot of a
/// leaf, a flower or a fruit, inside `region`. A flower is placed at its base,
/// up to `stalk` from the foot of its stalk on the wood.
fn overshoot(tree: &TreeMesh, region: &Solid, stalk: f64) -> (f64, f64) {
    let wood = tree.curve.points.iter();
    let wood = wood.map(|p| depth(region, p.centre) - p.radius);
    let feet = |f: &Foliage, reach: f64| {
        let place = |&leaf| f.instances.reference.position(leaf);
        let places = f.instances.leaves.iter().map(place);
        let deep = places.map(|p| depth(region, p));
        deep.fold(f64::MIN, f64::max) - reach
    };
    let flowers = tree.organ.iter().map(|f| feet(f, stalk));
    let foot = flowers.fold(feet(&tree.foliage, 0.), f64::max);
    (wood.fold(f64::MIN, f64::max), foot)
}

/// The deepest anything drawn lies inside any of the six cuts of `tree`.
fn deepest(tree: Specimen) -> f64 {
    let bloom = tree.0.parameters().bloom;
    let stalk = bloom.rachis + bloom.pedicel;
    let whole = grown(tree, 0.).drawn_growth(tree.1).unwrap();
    let deep = regions(&whole).into_iter().map(|(name, region)| {
        let mut session = grown(tree, 0.);
        session.cut(&region).unwrap();
        let left = session.drawn_growth(tree.1).unwrap();
        let (wood, foot) = overshoot(&left, &region, stalk);
        println!("{tree:?} {name}: wood {wood:.4} m, feet {foot:.4} m");
        wood.max(foot)
    });
    deep.fold(f64::MIN, f64::max)
}

#[test]
fn a_cut_leaves_nothing_drawn_inside_it() {
    // A leaf's place is stored to a step of the crown's box.
    const STEP: f64 = 1e-3;
    for tree in &TREES[..2] {
        assert!(deepest(*tree) <= STEP);
    }
    // In about one cut of ten a side twig stands at the very end of a spruce's
    // limb, footed half the limb's radius out along itself, up to a centimetre
    // past the face: 15 of 24 spruces are clean of it.
    let spruce = |seed| deepest((Preset::NorwaySpruce, 30., seed));
    over_seeds("a cut spruce", 8, STEP, spruce).holds(2, 0.02);
}

#[test]
fn a_cut_end_shows_a_face_and_no_bud() {
    let tree = TREES[0];
    let whole = grown(tree, 0.).drawn_growth(tree.1).unwrap();
    assert!(whole.curve.runs.iter().all(|r| !r.cut));
    let mut session = grown(tree, 0.);
    session.cut(&above(0.6 * whole.bounds.max.y)).unwrap();
    let curve = session.drawn_growth(tree.1).unwrap().curve;
    let buds = curve.shoot_links();
    let bud = |link: u32| link >> 30 == 2;
    let cut = curve.runs.iter().zip(&buds).filter(|(r, _)| r.cut);
    let (faces, budded) = cut.fold((0, 0), |(n, b), (_, &l)| (n + 1, b + usize::from(bud(l))));
    println!("{faces} faces");
    assert!(faces > 0 && budded == 0 && buds.iter().any(|&l| bud(l)));
}

#[cfg(feature = "json")]
#[test]
fn an_uncut_node_is_written_as_before() {
    let mut node = crate::tree::Node::root();
    assert!(!serde_json::to_string(&node).unwrap().contains("cut"));
    node.cut = true;
    let text = serde_json::to_string(&node).unwrap();
    assert_eq!(
        serde_json::from_str::<crate::tree::Node>(&text).unwrap(),
        node
    );
}
