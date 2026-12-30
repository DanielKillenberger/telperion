//! The canopy's rows on a grown tree: the pose rows turn its leaves by degree
//! and leave every petiole where it was, and `cauline` bares twigs by degree.
use super::*;
use crate::{
    over_seeds::{over_seeds, worst_of},
    pipeline::{
        clothe, drawn, foliage::Axil, skeleton, stage, FieldRequest, GrowInput, Inputs, Request,
    },
    presets::Preset,
    tree::Tree,
    Family,
};

fn grown(f: &Family) -> Tree {
    skeleton(GrowInput::of(f).unwrap()).unwrap().tree
}

/// The leaves `f` draws on `tree`, with the twig each one sits on.
fn leaves(f: &Family, tree: &Tree) -> (Tree, stage::Prepared, Instances, Vec<u32>) {
    budding(f, tree, None)
}

/// The same leaves, with the flower buds of their axils where asked for.
fn budding(
    f: &Family,
    tree: &Tree,
    buds: Option<&mut Vec<Axil>>,
) -> (Tree, stage::Prepared, Instances, Vec<u32>) {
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
        buds,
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
fn a_grown_birchs_leaves_can_hang() {
    let mut f = Preset::SilverBirch.parameters();
    f.skeleton.seed = 1;
    (f.canopy.outward, f.canopy.forward_lean, f.canopy.lean_rise) = (0., 0., 0.);
    f.canopy.upward = -4.;
    let [up, ..] = pose(&f, &grown(&f));
    assert!(up < -0.85, "the mean leaf points {up:.2} up");
}

/// How many leaves outlast the winter is the leaf's years. Tipping a leaf up
/// or down leaves it alone; turning it about its twig shifts it by a third on
/// most trees, and never sheds the crown.
#[test]
fn a_crown_keeps_its_leaves_in_winter_however_they_sit() {
    // Of birches 1 to 16, 2 shift by more, up to 42 %. It was 4, up to 56 %,
    // before trees bent by their load.
    over_seeds("a birch's winter leaves", 8, 0.35, most_shifted).holds(5, 0.85);
}

/// The most a turn of the leaves shifts the share of them that stays.
fn most_shifted(seed: u32) -> f64 {
    let mut f = Preset::SilverBirch.parameters();
    (f.skeleton.seed, f.age) = (seed, 12.);
    f.traits.wood.leaf_years = 1.25;
    f.canopy.scatter = 0.;
    let winter = |[upward, outward, forward_lean, lean_rise]: [f64; 4]| {
        let mut f = f.clone();
        let p = &mut f.canopy;
        (p.upward, p.outward) = (upward, outward);
        (p.forward_lean, p.lean_rise) = (forward_lean, lean_rise);
        let share = |seed| {
            f.skeleton.seed = seed;
            let mut session = crate::mesh::GrowthSession::begin(f.clone()).unwrap();
            session.grow_to(12.).unwrap();
            let count = |at| session.drawn(at).unwrap().foliage.instances.len() as f64;
            count(11.5) / count(12.)
        };
        (1..=4).map(share).sum::<f64>() / 4.
    };
    let plain = winter([0.; 4]);
    assert!(plain > 0.15, "{plain:.3} of the leaves stay");
    let ends = [
        [-4., 0., 0., 0.],
        [1., 0., 0., 0.],
        [0., -1., 0., 0.],
        [0., 1., 0., 0.],
        [0., 0., -1., 0.],
        [0., 0., 1., 0.],
        [0., 0., 0., -2.],
        [0., 0., 0., 2.],
    ];
    let shares = ends.map(|pose| winter(pose) / plain);
    let shift = |s: &[f64]| worst_of(s.iter().map(|s| (s - 1.).abs()));
    assert!(shift(&shares[..2]) < 0.02, "{shares:.3?}");
    shift(&shares)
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
        let mut goes_on = vec![vec![]; tree.nodes.len()];
        for (n, node) in tree.nodes.iter().enumerate() {
            let from = node.parent.map(|p| p as usize);
            let from = from.filter(|&p| tree.nodes[p].branch == node.branch);
            from.into_iter().for_each(|p| goes_on[p].push(n));
        }
        for (&leaf, &node) in placed.leaves.iter().zip(&owners) {
            let tip = &tree.nodes[node as usize];
            let foot = tree.nodes[tip.parent.unwrap() as usize].position;
            let along = tip.position - foot;
            let at = placed.reference.position(leaf) - foot;
            let share = (at.dot(along) / along.length_squared()).clamp(0., 1.);
            // Between two straight internodes the wood is drawn bowed, by as
            // much as each turns from the way between.
            let turn = |way: Vec3| way.normalized().cross(along).length();
            let before = tree.nodes[tip.parent.unwrap() as usize].parent;
            let before = before.map_or(0., |n| turn(foot - tree.nodes[n as usize].position));
            let after = goes_on[node as usize].iter();
            let after = after.map(|n| turn(tree.nodes[*n].position - tip.position));
            let bow = (before + after.fold(0., f64::max)) * 4. / 27.;
            off = off.max((at - along * share).length() - bow);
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

#[test]
fn cauline_bares_a_grown_birchs_twigs_by_degree() {
    let mut f = Preset::SilverBirch.parameters();
    f.skeleton.seed = 1;
    let tree = grown(&f);
    let of = |cauline: f64| {
        let mut f = f.clone();
        f.canopy.cauline = cauline;
        let placed = match cauline > 0. {
            true => leaves(&f, &tree).3,
            false => vec![],
        };
        let mut tree = tree.clone();
        let inputs = Inputs::grown(&f, &tree);
        clothe(&mut tree, &inputs, Request::drawn()).unwrap();
        let request = Request {
            field: Some(FieldRequest {
                n: 8,
                limb_order: None,
            }),
            ..Request::drawn()
        };
        let planned = stage::prepare(&tree, &inputs.plan, request, true).unwrap();
        let planned = planned.leaf_plan.unwrap().total;
        let twigs: std::collections::BTreeSet<u32> = placed.iter().copied().collect();
        (placed.len() as f64, f64::from(planned), twigs)
    };
    let shares = [0., 0.25, 0.5, 0.75, 1.].map(|c| (c, of(c)));
    let (_, (all, planned, _)) = &shares[4];
    for w in shares.windows(2) {
        // A twig that bears at a smaller share bears at every larger one.
        assert!(w[0].1 .2.is_subset(&w[1].1 .2), "{} lost a twig", w[1].0);
    }
    for (c, (leaves, plan, _)) in &shares {
        for (what, share) in [("leaves", leaves / all), ("field", plan / planned)] {
            assert!((share - c).abs() < 0.05, "{what} at {c}: {share:.3}");
        }
    }
}

/// The threads a large crown is placed on change nothing in it.
#[test]
fn a_crown_placed_in_parts_is_the_crown_placed_whole() {
    let mut f = Preset::SilverBirch.parameters();
    f.skeleton.seed = 1;
    (f.bloom.flowering, f.bloom.axillary_share) = (1., 1.);
    let tree = grown(&f);
    let (mut buds, mut all_buds) = (vec![], vec![]);
    let record = |on| crate::pipeline::foliage::RECORD_UNQUANTISED.with(|r| r.set(on));
    let (_, _, parts, of_parts) = budding(&f, &tree, Some(&mut buds));
    // A thread that records its leaves places them all by itself.
    record(true);
    let (_, _, whole, of_whole) = budding(&f, &tree, Some(&mut all_buds));
    record(false);
    assert!(parts.leaves.len() > 4 * 16_384);
    assert!(parts.leaves == whole.leaves && of_parts == of_whole);
    assert!(parts.sky_visibility == whole.sky_visibility);
    assert!(buds.len() > 1000);
    assert!(buds == all_buds);
}
