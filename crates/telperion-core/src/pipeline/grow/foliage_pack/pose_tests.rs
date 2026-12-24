//! The canopy's pose rows on a grown tree: they turn its leaves by degree and
//! leave every petiole where it was.
use super::*;
use crate::{
    pipeline::{clothe, drawn, skeleton, stage, GrowInput, Inputs, Request},
    presets::Preset,
    tree::Tree,
    Family,
};

fn grown(f: &Family) -> Tree {
    skeleton(GrowInput::of(f).unwrap()).unwrap().tree
}

/// The leaves `f` draws on `tree`, with the twig each one sits on.
fn leaves(f: &Family, tree: &Tree) -> (Tree, stage::Prepared, Instances, Vec<u32>) {
    let mut tree = tree.clone();
    let inputs = Inputs::grown(f, &tree);
    clothe(&mut tree, &inputs, Request::drawn()).unwrap();
    let plan = stage::prepare(&tree, &inputs.plan, Request::drawn(), true).unwrap();
    let mut owners = vec![];
    let carried = tree.carried.as_ref().unwrap();
    let on = Some(&mut owners);
    let placed = drawn::carried_sprays(
        &tree,
        carried,
        &inputs.plan,
        &plan,
        1.,
        on,
        None,
        None,
        None,
    )
    .unwrap();
    (tree, plan, placed, owners)
}

/// How far the mean leaf points up, away from the trunk and along its twig,
/// as shares of its length.
fn pose(f: &Family, tree: &Tree) -> [f64; 3] {
    let (tree, plan, placed, owners) = leaves(f, tree);
    let element = plan.element.as_ref().unwrap();
    let vertices = element
        .indices
        .iter()
        .map(|&i| element.positions[i as usize]);
    let middle = vertices.fold(Vec3::ZERO, |a, b| a + b) / element.indices.len() as f64;
    let mut sum = [0.; 3];
    for (m, &node) in placed.matrices().zip(&owners) {
        let at = Vec3::new(m[12].into(), m[13].into(), m[14].into());
        let leaf = (crate::foliage::transform_point(&m, middle) - at).normalized();
        let tip = &tree.nodes[node as usize];
        let foot = tree.nodes[tip.parent.unwrap() as usize].position;
        let out = Vec3::new(at.x, 0., at.z).normalized();
        let twig = (tip.position - foot).normalized();
        for (s, toward) in sum.iter_mut().zip([Vec3::Y, out, twig]) {
            *s += leaf.dot(toward);
        }
    }
    sum.map(|s| s / owners.len() as f64)
}

#[test]
fn a_grown_birch_turns_its_leaves_by_each_pose_row() {
    let mut f = Preset::SilverBirch.parameters();
    f.skeleton.seed = 1;
    let tree = grown(&f);
    type Set = fn(&mut Family, f64);
    let rows: [(&str, usize, f64, Set); 4] = [
        ("upward", 0, 1., |f, v| f.canopy.upward = v),
        ("outward", 1, 1., |f, v| f.canopy.outward = v),
        ("forwardLean", 2, 1., |f, v| f.canopy.forward_lean = v),
        ("leanRise", 2, 1., |f, v| f.canopy.lean_rise = v),
    ];
    let mut still = vec![];
    for (name, toward, end, set) in rows {
        let reads = [-1., -0.5, 0., 0.5, 1.].map(|share| {
            let mut f = f.clone();
            set(&mut f, share * end);
            pose(&f, &tree)[toward]
        });
        eprintln!("{name}: {reads:.3?}");
        let whole = reads[4] - reads[0];
        let steady = reads.windows(2).all(|w| w[1] - w[0] > 0.08 * whole);
        if whole < 0.15 || !steady {
            still.push(name);
        }
    }
    assert!(
        still.is_empty(),
        "these rows do not turn the leaves: {still:?}"
    );
}

#[test]
fn the_pose_rows_leave_every_petiole_on_its_twig() {
    let mut f = Preset::SilverBirch.parameters();
    f.skeleton.seed = 1;
    let tree = grown(&f);
    let seats = |upward: f64, outward: f64| {
        let mut f = f.clone();
        (f.canopy.upward, f.canopy.outward) = (upward, outward);
        let (tree, _, placed, owners) = leaves(&f, &tree);
        let step = placed.reference.step().length();
        let mut off = 0_f64;
        for (&leaf, &node) in placed.leaves.iter().zip(&owners) {
            let tip = &tree.nodes[node as usize];
            let foot = tree.nodes[tip.parent.unwrap() as usize].position;
            let along = tip.position - foot;
            let at = placed.reference.position(leaf) - foot;
            let share = (at.dot(along) / along.length_squared()).clamp(0., 1.);
            off = off.max((at - along * share).length());
        }
        assert!(off <= step, "a petiole {off} m off its twig");
        let scales = placed.leaves.iter().map(|&l| placed.reference.scale(l));
        let area = scales.map(|s| s * s).sum::<f64>();
        let places = placed.leaves.iter().map(|l| (l[1], l[2] & 0xffff));
        (places.collect::<Vec<_>>(), area)
    };
    let ((hung, a), (raised, b)) = (seats(-1., -1.), seats(1., 1.));
    assert!(hung == raised, "a pose row moved a petiole");
    assert!((a / b - 1.).abs() < 1e-3, "a pose row resized the leaves");
}
