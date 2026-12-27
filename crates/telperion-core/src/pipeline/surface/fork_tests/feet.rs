//! Where the branches of a tree that stores water stand.
use super::super::paths::Run;
use super::super::samples::SAMPLED;
use super::*;
use std::collections::BTreeSet;

/// A trunk with limbs, on each limb branches and on each of those twigs, all
/// stout enough to be smoothed, on a stem that stores water.
fn storing() -> Tree {
    let mut nodes = vec![Node {
        radius: 0.12,
        start_radius: 0.12,
        ..Node::root()
    }];
    let mut bearers = vec![(0, Vec3::Y, 0.12)];
    for order in 0..4 {
        for (from, heading, radius) in std::mem::take(&mut bearers) {
            let mut at = from;
            for k in 0..7 {
                let i = nodes.len();
                let bend = Vec3::new(0.0, 0.0, if k % 2 == 0 { 0.02 } else { -0.02 });
                nodes.push(Node {
                    position: nodes[at].position + heading * 0.12 + bend,
                    parent: Some(at as u32),
                    radius,
                    start_radius: radius,
                    base_radius: radius,
                    branch: i as u32,
                    stem: order == 0,
                    ..Node::root()
                });
                at = i;
                if (2..5).contains(&k) {
                    let side = if order % 2 == 0 { Vec3::X } else { Vec3::Y };
                    let out = (heading + side * f64::from(k - 1)).normalized();
                    bearers.push((i, out, radius * 0.8));
                }
            }
        }
    }
    // One twig ends in a boot, which stands on its last node.
    let (tip, boot) = (nodes.len() - 1, nodes.len());
    nodes.push(Node {
        position: nodes[tip].position + Vec3::X * 0.05,
        parent: Some(tip as u32),
        ..nodes[tip].clone()
    });
    Tree {
        crossover: nodes.len(),
        nodes,
        root_wood_radius: 0.05,
        clothing: Some(boot),
        ..Tree::default()
    }
}

/// Every run is sampled for itself, and a run that bears others along its
/// length once more to place them all, however many there are and however deep
/// they stand. The end of a run is not smoothed, and asks for no sample.
#[test]
fn no_run_is_sampled_again_for_each_branch_on_it() {
    let tree = storing();
    let before = SAMPLED.get();
    let runs = sweep(&tree, &plain());
    let sampled = SAMPLED.get() - before;
    let paths = paths(&tree).unwrap();
    let inner = |run: &&Run| !run.trunk && run.socket + 1 < paths.runs[run.parent].end;
    let bearers: BTreeSet<_> = paths.runs.iter().filter(inner).map(|r| r.parent).collect();
    assert_eq!((runs.len(), bearers.len()), (41, 13));
    assert_eq!(sampled, runs.len() + bearers.len());
}

/// A branch's foot stands in its bearer as the bearer is drawn, at every order.
#[test]
fn a_branch_stands_on_its_bearer_as_drawn() {
    let tree = storing();
    let paths = paths(&tree).unwrap();
    let runs = sweep(&tree, &plain());
    let mut moved = 0;
    for (run, (_, nodes, samples)) in paths.runs.iter().zip(&runs).filter(|(r, _)| !r.trunk) {
        let (parent, ring) = (&paths.runs[run.parent], &runs[run.parent].2);
        let socket = run.socket - parent.start + ring.len() - (parent.end - parent.start);
        // The foot sinks along the branch from the joint where it is drawn.
        let at = |i: usize| tree.nodes[nodes[i]].position;
        let away = (at(1) - at(0)).normalized();
        let off = (samples[0].p - ring[socket].p).cross(away).length();
        assert!(off < 1e-12, "a foot stands {off} m beside its bearer");
        moved += usize::from(ring[socket].p.distance(at(0)) > 1e-4);
    }
    assert!(moved > 20, "only {moved} joints are smoothed");
}
