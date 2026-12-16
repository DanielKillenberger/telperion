//! Where a codominant fork parts the trunk above the ground. The run through
//! the fork carries on into its primary and eases the trunk's girth into it
//! over the fork's diameter; the other stem leaves from a socket in its side.
//! A clump that parts at the ground, and a limb anywhere, are left alone.
use super::{paths::paths, samples::sample_path, Sample, SurfaceParams};
use crate::{
    math::Vec3,
    tree::{Node, Tree},
};

/// Node spacing along the hand-built clump, fine enough to see an ease.
const STEP: f64 = 0.05;

/// A trunk of 0.3 m to a fork a metre up, an upright stem of 0.18 m and a
/// wider stem of 0.22 m leaning 30 degrees out of it: stems, the leaning one
/// the fork's codominant sibling, if `stems`, a trunk and two limbs if not.
fn clump(stems: bool) -> (Tree, usize) {
    let mut nodes = vec![Node {
        radius: 0.3,
        start_radius: 0.3,
        ..Node::root()
    }];
    let mut grow = |from: usize, heading: Vec3, count: usize, radius: f64| {
        let mut at = from;
        for _ in 0..count {
            let i = nodes.len();
            nodes.push(Node {
                position: nodes[at].position + heading * STEP,
                parent: Some(at as u32),
                radius,
                start_radius: radius,
                base_radius: radius,
                branch: i as u32,
                stem: stems,
                ..Node::root()
            });
            at = i;
        }
        at
    };
    let fork = grow(0, Vec3::Y, 20, 0.3);
    let lean = 30_f64.to_radians();
    let leaning = grow(fork, Vec3::Y, 24, 0.18) + 1;
    grow(fork, Vec3::new(lean.sin(), lean.cos(), 0.0), 24, 0.22);
    nodes[leaning].codominant = stems.then_some(1.0);
    let tree = Tree {
        crossover: nodes.len(),
        nodes,
        ..Tree::default()
    };
    (tree, fork)
}

/// A surface with no flare, so the radii read are the girths themselves.
fn plain() -> SurfaceParams {
    SurfaceParams {
        flare_radius: 1.0,
        ..SurfaceParams::default()
    }
}

#[test]
fn socket_containment_changes_the_authored_junction_depth() {
    let (tree, _) = clump(false);
    let a = plain();
    let b = SurfaceParams {
        socket_containment: 0.,
        ..a
    };
    let first = sweep(&tree, &a);
    let second = sweep(&tree, &b);
    assert!(first.iter().zip(&second).any(|(a, b)| a.2[0].p != b.2[0].p));
}

/// The samples of every run: whether it is the trunk, its nodes and rings.
fn sweep(tree: &Tree, params: &SurfaceParams) -> Vec<(bool, Vec<usize>, Vec<Sample>)> {
    let paths = paths(tree).unwrap();
    let mut distance = vec![0.0; tree.nodes.len()];
    for (i, n) in tree.nodes.iter().enumerate().skip(1) {
        let p = n.parent.unwrap() as usize;
        distance[i] = distance[p] + tree.nodes[p].position.distance(n.position);
    }
    let mut samples = Vec::new();
    paths
        .runs
        .iter()
        .map(|run| {
            sample_path(
                tree,
                18.0,
                params,
                super::SurfaceExtra::default(),
                &paths,
                run,
                &distance,
                &mut samples,
            );
            let nodes = paths.nodes[run.start..run.end].to_vec();
            (run.trunk, nodes, samples.clone())
        })
        .collect()
}

#[test]
fn the_trunk_carries_on_into_the_primary_not_the_wider_sibling() {
    let (tree, fork) = clump(true);
    let runs = sweep(&tree, &plain());
    let (_, trunk, _) = runs.iter().find(|(trunk, ..)| *trunk).unwrap();
    let tip = tree.nodes[*trunk.last().unwrap()].position;
    assert!(tip.x.abs() < 1e-9, "the trunk ran on into the leaning stem");
    assert!(trunk.contains(&fork));
    // The leaning stem, the wider of the two, leaves from the fork's socket.
    let socketed: Vec<_> = runs
        .iter()
        .filter(|(_, nodes, _)| nodes[0] == fork)
        .collect();
    assert_eq!(socketed.len(), 1);
    let (trunk, nodes, samples) = socketed[0];
    assert!(!trunk && tree.nodes[*nodes.last().unwrap()].position.x > 0.5);
    assert!(samples[0].r < tree.nodes[fork].radius);
    // As limbs, the trunk follows the widest child, as it always has.
    let (tree, fork) = clump(false);
    let runs = sweep(&tree, &plain());
    let (_, trunk, _) = runs.iter().find(|(trunk, ..)| *trunk).unwrap();
    assert!(tree.nodes[*trunk.last().unwrap()].position.x > 0.5);
    assert!(runs.iter().any(|(_, nodes, _)| nodes[0] == fork
        && tree.nodes[*nodes.last().unwrap()].position.x.abs() < 1e-9));
}

#[test]
fn the_trunks_girth_eases_into_the_stem_over_the_forks_diameter() {
    let (tree, fork) = clump(true);
    let runs = sweep(&tree, &plain());
    let (_, nodes, samples) = runs.into_iter().find(|(trunk, ..)| *trunk).unwrap();
    // The buried root sample comes first, then one ring per node.
    let rings = &samples[samples.len() - nodes.len()..];
    let at = nodes.iter().position(|&i| i == fork).unwrap();
    let (trunk, own) = (0.3, 0.18);
    assert_eq!(rings[at].r, trunk);
    let diameter = 2.0 * trunk;
    let eased: Vec<f64> = rings[at..]
        .iter()
        .take_while(|s| s.d - rings[at].d < diameter)
        .map(|s| s.r)
        .collect();
    assert!(eased.len() > 8, "the ease spans {} rings", eased.len());
    for pair in eased.windows(2) {
        // It only ever narrows, and never by a ledge: no ring drops more
        // than a fifth of the whole difference.
        assert!(pair[1] <= pair[0] && pair[1] >= own);
        assert!(pair[0] - pair[1] < 0.2 * (trunk - own), "{pair:?}");
    }
    for s in &rings[at + eased.len()..] {
        assert_eq!(s.r, own, "the stem is not its own girth past the ease");
    }
}
