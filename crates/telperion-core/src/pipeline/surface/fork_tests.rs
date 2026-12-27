//! Where a codominant fork parts the trunk above the ground. The run through
//! the fork carries on into its primary and eases the trunk's girth into it
//! over the fork's diameter; the other stem leaves from a socket in its side.
//! A clump that parts at the ground, and a limb anywhere, are left alone.
use super::{samples::sample_path, shoulders::paths, Sample, SurfaceParams};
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

    // C-S8/K-S7/I-S8: parenchyma-swollen wood must still honor authored
    // `socket_containment == 0` and `fork_socket == 0` with zero sink depth.
    let mut swollen = tree;
    swollen.root_wood_radius = 0.15;
    let sw_default = sweep(&swollen, &a);
    let sw_zero_contain = sweep(&swollen, &b);
    let sw_zero_socket = sweep(
        &swollen,
        &SurfaceParams {
            fork_socket: 0.0,
            ..a
        },
    );
    fn find_branch(runs: &[(bool, Vec<usize>, Vec<Sample>)]) -> &(bool, Vec<usize>, Vec<Sample>) {
        runs.iter().find(|(trunk, ..)| !*trunk).unwrap()
    }
    let br_def = find_branch(&sw_default);
    let br_zc = find_branch(&sw_zero_contain);
    let br_zs = find_branch(&sw_zero_socket);
    assert_ne!(
        br_def.2[0].p, br_zc.2[0].p,
        "socket_containment=0 must change swollen socket depth"
    );
    assert_ne!(
        br_def.2[0].p, br_zs.2[0].p,
        "fork_socket=0 must change swollen socket depth"
    );
    // With zero sink, p0 equals the smoothed parent attachment point identically for both zero endpoints.
    assert!(
        br_zc.2[0].p.distance(br_zs.2[0].p) < 1e-12,
        "fork_socket=0 and socket_containment=0 must both produce zero sink on swollen wood"
    );
}

#[test]
fn parenchyma_swollen_codominant_fork_keeps_non_bulbous_exit_through_smoothing() {
    // C-S7 regression: thick codominant fork (`clump(true)`, `root_wood_radius = 0.15`)
    // must keep `samples[1].r <= samples[0].r` even after all 4 radius-smoothing passes.
    let (mut tree, fork) = clump(true);
    tree.root_wood_radius = 0.15;
    let runs = sweep(&tree, &plain());
    let (_, _, samples) = runs
        .iter()
        .find(|(trunk, nodes, _)| !*trunk && nodes[0] == fork)
        .expect("codominant branch run present");
    assert!(
        samples[1].r <= samples[0].r + 1e-12,
        "smoothing re-inflated exit radius above socket: r0={:.6}, r1={:.6}",
        samples[0].r,
        samples[1].r
    );
}

#[test]
fn unpinned_bent_parenchyma_fork_keeps_child_socket_aligned_to_smoothed_parent() {
    // C-S9 regression: when a thick unpinned bent parenchyma trunk smooths its centerline,
    // a child branch attached at the bend must seat onto the parent's smoothed centerline.
    let (mut tree, fork) = clump(false);
    tree.root_wood_radius = 0.15;
    // Introduce a pronounced bend right at `fork` (unpinned: no bearing edges).
    let fork_y = tree.nodes[fork].position.y;
    for n in tree.nodes.iter_mut().skip(1) {
        let dy = n.position.y - fork_y;
        if dy > 0.0 {
            n.position.x += 0.35 * dy;
        }
    }
    let zero_sink = SurfaceParams {
        fork_socket: 0.0,
        ..plain()
    };
    let runs = sweep(&tree, &zero_sink);
    let (_, trunk_nodes, trunk_samples) = runs.iter().find(|(trunk, ..)| *trunk).unwrap();
    let fork_k = trunk_nodes.iter().position(|&n| n == fork).unwrap();
    let trunk_offset = trunk_samples.len() - trunk_nodes.len();
    let parent_smoothed_p = trunk_samples[fork_k + trunk_offset].p;
    // Confirm the unpinned bend actually moved during smoothing.
    assert!(
        parent_smoothed_p.distance(tree.nodes[fork].position) > 1e-3,
        "test fixture should exercise nonzero centerline smoothing displacement"
    );
    let (_, _, branch_samples) = runs
        .iter()
        .find(|(trunk, nodes, _)| !*trunk && nodes[0] == fork)
        .expect("side branch at bent fork");
    assert!(
        branch_samples[0].p.distance(parent_smoothed_p) < 1e-12,
        "child socket {:?} drifted from smoothed parent centerline {:?}",
        branch_samples[0].p,
        parent_smoothed_p
    );

    // C-S9 / K-S8 / I-S10 regression: a 3-node bent trunk with positive `flare_depth`
    // produces 4 samples (buried foot + 3 nodes), so its middle fork moves during smoothing
    // and its attached child must also track the smoothed parent centerline identically.
    let short_nodes = vec![
        Node {
            position: Vec3::ZERO,
            radius: 0.30,
            start_radius: 0.30,
            ..Node::root()
        },
        Node {
            position: Vec3::new(0.0, 0.25, 0.0),
            parent: Some(0),
            radius: 0.28,
            start_radius: 0.28,
            base_radius: 0.28,
            branch: 1,
            stem: true,
            ..Node::root()
        },
        Node {
            position: Vec3::new(0.25, 0.50, 0.0),
            parent: Some(1),
            radius: 0.24,
            start_radius: 0.24,
            base_radius: 0.24,
            branch: 1,
            stem: true,
            ..Node::root()
        },
        Node {
            position: Vec3::new(-0.20, 0.45, 0.0),
            parent: Some(1),
            radius: 0.12,
            start_radius: 0.12,
            base_radius: 0.12,
            branch: 3,
            ..Node::root()
        },
    ];
    let short_tree = Tree {
        crossover: short_nodes.len(),
        nodes: short_nodes,
        root_wood_radius: 0.15,
        ..Tree::default()
    };
    let short_runs = sweep(&short_tree, &zero_sink);
    let (_, st_nodes, st_samples) = short_runs.iter().find(|(trunk, ..)| *trunk).unwrap();
    assert_eq!(st_nodes.len(), 3);
    assert_eq!(st_samples.len(), 4, "buried foot makes 4 trunk samples");
    let short_parent_p = st_samples[1 + (st_samples.len() - st_nodes.len())].p;
    assert!(
        short_parent_p.distance(short_tree.nodes[1].position) > 1e-4,
        "3-node bent buried trunk must exercise smoothing at middle node"
    );
    let (_, _, short_br) = short_runs
        .iter()
        .find(|(trunk, nodes, _)| !*trunk && nodes[0] == 1)
        .expect("child on 3-node bent trunk");
    assert!(
        short_br[0].p.distance(short_parent_p) < 1e-12,
        "3-node bent trunk child socket {:?} drifted from smoothed parent {:?}",
        short_br[0].p,
        short_parent_p
    );

    // C-S9 regression (fork_swell expansion): a 24 mm branch on a 34 mm trunk with
    // `fork_swell = 4.0` expands above 35 mm during `branch_run` even though every raw
    // node radius is < 35 mm; a child attached at its bent middle station must still
    // track the parent's smoothed centerline identically.
    let swell_nodes = vec![
        Node {
            position: Vec3::ZERO,
            radius: 0.034,
            start_radius: 0.034,
            ..Node::root()
        },
        Node {
            position: Vec3::new(0.0, 0.05, 0.0),
            parent: Some(0),
            radius: 0.034,
            start_radius: 0.034,
            base_radius: 0.034,
            branch: 1,
            stem: true,
            ..Node::root()
        },
        Node {
            position: Vec3::new(0.0, 0.10, 0.0),
            parent: Some(1),
            radius: 0.034,
            start_radius: 0.034,
            base_radius: 0.034,
            branch: 1,
            stem: true,
            ..Node::root()
        },
        // Bent 24 mm side branch (4 nodes including attach node 1)
        Node {
            position: Vec3::new(0.010, 0.050, 0.0),
            parent: Some(1),
            radius: 0.024,
            start_radius: 0.024,
            base_radius: 0.024,
            branch: 3,
            ..Node::root()
        },
        Node {
            position: Vec3::new(0.020, 0.050, 0.0),
            parent: Some(3),
            radius: 0.024,
            start_radius: 0.024,
            base_radius: 0.024,
            branch: 3,
            ..Node::root()
        },
        Node {
            position: Vec3::new(0.026, 0.058, 0.0),
            parent: Some(4),
            radius: 0.024,
            start_radius: 0.024,
            base_radius: 0.024,
            branch: 3,
            ..Node::root()
        },
        // Child attached at the bent middle station (node 4) of the 24 mm branch
        Node {
            position: Vec3::new(0.020, 0.062, 0.0),
            parent: Some(4),
            radius: 0.010,
            start_radius: 0.010,
            base_radius: 0.010,
            branch: 6,
            ..Node::root()
        },
    ];
    let swell_tree = Tree {
        crossover: swell_nodes.len(),
        nodes: swell_nodes,
        root_wood_radius: 0.015, // r0 / r_wood = 2.27 => pw = 1.0
        ..Tree::default()
    };
    let swell_params = SurfaceParams {
        fork_swell: 4.0,
        fork_socket: 0.0,
        ..plain()
    };
    let swell_runs = sweep(&swell_tree, &swell_params);
    let (_, par_nodes, par_samples) = swell_runs
        .iter()
        .find(|(trunk, nodes, _)| !*trunk && nodes[0] == 1)
        .expect("24 mm parent branch");
    let mid_k = par_nodes.iter().position(|&n| n == 4).unwrap();
    let par_smoothed_p = par_samples[mid_k].p;
    assert!(
        par_smoothed_p.distance(swell_tree.nodes[4].position) > 1e-5,
        "swollen 24 mm branch should smooth when fork_swell=4 expands r > 0.035"
    );
    let (_, _, child_samples) = swell_runs
        .iter()
        .find(|(trunk, nodes, _)| !*trunk && nodes[0] == 4)
        .expect("child attached at bent middle of 24 mm branch");
    assert!(
        child_samples[0].p.distance(par_smoothed_p) < 1e-12,
        "child socket {:?} drifted from swollen parent {:?}",
        child_samples[0].p,
        par_smoothed_p
    );
}

#[test]
fn partial_swelling_branch_exit_is_continuous_across_smoothing_threshold() {
    // C-S11 / K-S9 / I-S11 regression: at partial parenchyma weight (`pw = 0.5`), walking a
    // branch's exit radius strictly across the 0.035 m centerline-smoothing threshold must not jump.
    let make_tree = |br_r: f64| {
        let mut nodes = vec![Node {
            radius: 0.10,
            start_radius: 0.10,
            ..Node::root()
        }];
        let mut at = 0usize;
        for _ in 0..8 {
            let i = nodes.len();
            nodes.push(Node {
                position: nodes[at].position + Vec3::new(0.0, 0.12, 0.0),
                parent: Some(at as u32),
                radius: 0.10,
                start_radius: 0.10,
                base_radius: 0.10,
                branch: 1,
                stem: true,
                ..Node::root()
            });
            at = i;
        }
        let fork = 4usize;
        let mut bat = fork;
        for _ in 0..8 {
            let i = nodes.len();
            nodes.push(Node {
                position: nodes[bat].position + Vec3::new(0.10, 0.06, 0.0),
                parent: Some(bat as u32),
                radius: br_r,
                start_radius: br_r,
                base_radius: br_r,
                branch: 9,
                ..Node::root()
            });
            bat = i;
        }
        // r0 = 0.10, r_wood = 0.10 / 1.26 => swell_ratio = 1.26 => pw = smoothstep(1.02, 1.50, 1.26) = 0.5.
        Tree {
            crossover: nodes.len(),
            nodes,
            root_wood_radius: 0.10 / 1.26,
            ..Tree::default()
        }
    };
    let p = plain();
    let r_exit = |br_r: f64| {
        let runs = sweep(&make_tree(br_r), &p);
        runs.iter().find(|(trunk, ..)| !*trunk).unwrap().2[1].r
    };
    let below = r_exit(0.0277);
    let above = r_exit(0.0281);
    assert!(
        below < 0.035 && above > 0.035,
        "fixture must straddle the 35 mm threshold: below={below:.6}, above={above:.6}"
    );
    assert!(
        (above - below).abs() < 1e-3,
        "partial-swelling exit radius jumped across 35 mm threshold: below={below:.6}, above={above:.6}"
    );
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

#[cfg(test)]
mod feet;
#[cfg(test)]
mod parenchyma;
