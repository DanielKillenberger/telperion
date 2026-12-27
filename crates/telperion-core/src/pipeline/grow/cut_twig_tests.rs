//! What a cut leaves of the fine twigs, on the tree as it is drawn.
use super::Solid;
use crate::math::Vec3;
use crate::mesh::{Foliage, GrowthSession, TreeMesh};
use crate::over_seeds::{over_seeds, worst_of};
use crate::pipeline::surface::{Curve, CurvePoint, CurveRun};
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
pub(super) fn depth(region: &Solid, p: Vec3) -> f64 {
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

/// Whether `p` of the run `own` lies wholly inside the wood of another run.
fn buried(curve: &Curve, own: usize, p: &CurvePoint) -> bool {
    let others = curve.runs.iter().enumerate().filter(|(i, _)| *i != own);
    others
        .flat_map(|(_, r)| points(curve, r).windows(2))
        .any(|w| {
            let way = w[1].centre - w[0].centre;
            let along = (p.centre - w[0].centre).dot(way) / way.dot(way).max(1e-12);
            let along = along.clamp(0., 1.);
            let radius = w[0].radius + along * (w[1].radius - w[0].radius);
            p.centre.distance(w[0].centre.lerp(w[1].centre, along)) + p.radius < radius
        })
}

/// The deepest drawn wood that shows past its own radius, and the deepest foot
/// of a leaf, a flower or a fruit, inside `region`. A flower is placed at its
/// base, up to `stalk` from the foot of its stalk on the wood.
fn overshoot(tree: &TreeMesh, region: &Solid, stalk: f64) -> (f64, f64) {
    let runs = tree.curve.runs.iter().enumerate();
    let wood = runs.flat_map(|(i, run)| points(&tree.curve, run).iter().map(move |p| (i, p)));
    let wood = wood.map(|(i, p)| (i, p, depth(region, p.centre) - p.radius));
    let wood = wood.filter(|(i, p, deep)| *deep <= STEP || !buried(&tree.curve, *i, p));
    let wood = wood.map(|(.., deep)| deep);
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

fn points<'a>(curve: &'a Curve, run: &CurveRun) -> &'a [CurvePoint] {
    &curve.points[run.first as usize..][..run.count as usize]
}

/// The limbs and twigs that end in a cut face, each with the wood on it.
fn faced(curve: &Curve) -> impl Iterator<Item = (&CurveRun, Vec<&[CurvePoint]>)> {
    let mut borne = vec![Vec::new(); curve.runs.len()];
    for run in &curve.runs {
        if let Some(on) = borne.get_mut(run.parent as usize) {
            on.push(points(curve, run));
        }
    }
    let runs = curve.runs.iter().zip(borne);
    runs.filter(|(run, _)| run.cut)
}

/// Whether `p` stands within the wood of the limb drawn through `limb`.
fn hidden(limb: &[CurvePoint], p: Vec3) -> bool {
    limb.windows(2).any(|w| {
        let (from, line) = (w[0].centre, w[1].centre - w[0].centre);
        let t = ((p - from).dot(line) / line.dot(line).max(1e-18)).clamp(0., 1.);
        let radius = w[0].radius + (w[1].radius - w[0].radius) * t;
        p.distance(from + line * t) < radius
    })
}

/// The deepest anything drawn lies inside any of the six cuts of `tree`, and
/// the deepest wood on a limb with a cut face does that the limb does not hide: a
/// limb that runs level with the cut has the feet of its twigs in its own wood.
fn deepest(tree: Specimen) -> (f64, f64) {
    let bloom = tree.0.parameters().bloom;
    let stalk = bloom.rachis + bloom.pedicel;
    let whole = grown(tree, 0.).drawn_growth(tree.1).unwrap();
    let deep = regions(&whole).into_iter().map(|(name, region)| {
        let mut session = grown(tree, 0.);
        session.cut(&region).unwrap();
        let left = session.drawn_growth(tree.1).unwrap();
        let (wood, foot) = overshoot(&left, &region, stalk);
        let seen = faced(&left.curve).flat_map(|(limb, on)| {
            let limb = points(&left.curve, limb);
            let on = on.into_iter().flatten();
            on.filter(move |p| !hidden(limb, p.centre))
        });
        let side = worst_of(seen.map(|p| depth(&region, p.centre) - p.radius));
        println!("{tree:?} {name}: wood {wood:.4} m, feet {foot:.4} m, at a face {side:.4} m");
        (wood.max(foot), side)
    });
    deep.fold((f64::MIN, f64::MIN), |a, b| (a.0.max(b.0), a.1.max(b.1)))
}

/// A leaf's place is stored to a step of the crown's box.
const STEP: f64 = 1e-3;

#[test]
fn a_cut_leaves_nothing_drawn_inside_it() {
    for tree in &TREES[..2] {
        assert!(deepest(*tree).0 <= STEP);
    }
    let mut side = Vec::new();
    // On an uncut limb that all but touches the cut, a side twig may be footed
    // past it, hidden in that limb's own wood.
    let spruce = |seed| {
        let (all, at_face) = deepest((Preset::NorwaySpruce, 30., seed));
        side.push(at_face);
        all
    };
    over_seeds("a cut spruce", 16, STEP, spruce).holds(16, STEP);
    assert!(
        worst_of(side) <= STEP,
        "a side twig is footed past the face"
    );
}

/// The share of a cut tree's faces with wood of a side twig or limb more than
/// half the face's radius in front of them, within their outline.
fn grown_over(tree: Specimen) -> f64 {
    let whole = grown(tree, 0.).drawn_growth(tree.1).unwrap();
    let (mut faces, mut over) = (0, 0);
    for (_, region) in regions(&whole) {
        let mut session = grown(tree, 0.);
        session.cut(&region).unwrap();
        let curve = session.drawn_growth(tree.1).unwrap().curve;
        for (run, on) in faced(&curve) {
            let [.., below, end] = points(&curve, run) else {
                unreachable!("a run has two points")
            };
            let out = (end.centre - below.centre).normalized();
            // The wood between two rings, to its side nearest the way out.
            let crosses = |w: &[CurvePoint]| {
                let along = (w[1].centre - w[0].centre).normalized().dot(out);
                let side = w[0].radius.min(w[1].radius) * (1. - along * along).max(0.).sqrt();
                (0..=20).any(|k| {
                    let p = w[0].centre.lerp(w[1].centre, f64::from(k) / 20.) - end.centre;
                    let ahead = p.dot(out);
                    let aside = (p - out * ahead).length();
                    aside < end.radius && ahead + side > 0.5 * end.radius
                })
            };
            faces += 1;
            over += usize::from(on.iter().any(|on| on.windows(2).any(crosses)));
        }
    }
    println!("{tree:?}: {over} of {faces} faces grown over");
    over as f64 / faces as f64
}

#[test]
fn no_twig_stands_on_a_cut_face() {
    // What is left are side limbs of the tree's own that leave just below the
    // cut, and forks a millimetre or two below the end of a cut twig.
    let oak = |seed| grown_over((Preset::OregonWhiteOak, 40., seed));
    over_seeds("an oak's cut faces", 8, 0.02, oak).holds(8, 0.02);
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
