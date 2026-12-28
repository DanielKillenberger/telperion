//! fn-354: the drawing eases a change of section along a run (host,
//! corrected 11 Nov evening; fn-360 made the ease one rule for every drop).
//! Where the wood thins from one node to the next going up the run, across
//! a lateral that takes over a bearer that ends, the drawn girth falls no
//! faster than 1 in 1; a lateral that starts its own run is drawn at its own
//! base.
use super::{samples::sample_path, shoulders::paths, Sample, SurfaceParams};
use crate::{
    math::Vec3,
    tree::{Node, Tree},
};

/// Node spacing along the stem.
const STEP: f64 = 0.05;

/// A stem of 0.5 m for a metre and a lateral of 0.02 m (`wide`: 0.3 m)
/// leaving it at its tenth node. Above the metre the run goes on at 0.1 m
/// for two more: the same axis, or (`taken`) a lateral that takes over
/// the stem, which ends there.
fn stepped(wide: bool, taken: bool) -> Tree {
    let mut nodes = vec![Node {
        radius: 0.5,
        start_radius: 0.5,
        ..Node::root()
    }];
    let push = |nodes: &mut Vec<Node>, parent: usize, at: Vec3, radius: f64, branch: u32| {
        let i = nodes.len();
        nodes.push(Node {
            position: at,
            parent: Some(parent as u32),
            radius,
            start_radius: radius,
            base_radius: radius,
            branch,
            ..Node::root()
        });
        i
    };
    let mut at = 0;
    for k in 0..20 {
        at = push(&mut nodes, at, Vec3::Y * (STEP * (k + 1) as f64), 0.5, 1);
    }
    let lateral = if wide { 0.3 } else { 0.02 };
    let mut side = 10;
    for k in 0..10 {
        let to = nodes[10].position + Vec3::X * (STEP * (k + 1) as f64);
        side = push(&mut nodes, side, to, lateral, 100);
    }
    let branch = if taken { 200 } else { 1 };
    for k in 20..60 {
        at = push(
            &mut nodes,
            at,
            Vec3::Y * (STEP * (k + 1) as f64),
            0.1,
            branch,
        );
    }
    Tree {
        crossover: nodes.len(),
        nodes,
        ..Tree::default()
    }
}

/// A surface with no flare and no swell at a socket, so the radii read are
/// the girths themselves.
fn plain() -> SurfaceParams {
    SurfaceParams {
        flare_radius: 1.0,
        fork_swell: 1.0,
        ..SurfaceParams::default()
    }
}

/// Each run's first node and its rings, one a node.
fn rings(tree: &Tree) -> Vec<(usize, Vec<Sample>)> {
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
                &plain(),
                super::SurfaceExtra::default(),
                &paths,
                run,
                &distance,
                &mut samples,
            );
            let n = run.end - run.start;
            (
                paths.nodes[run.start],
                samples[samples.len() - n..].to_vec(),
            )
        })
        .collect()
}

/// Along the run the drawn girth never falls faster than 1 in 1, within
/// one axis and across a takeover alike: the drop of 0.4 m eases over twice
/// the girth where it began, 1 m (fn-360), and the wood below it and past
/// the ease is drawn at its own radius.
#[test]
fn a_run_never_thins_faster_than_one_in_one() {
    for taken in [false, true] {
        let tree = stepped(false, taken);
        let runs = rings(&tree);
        let (_, stem) = runs.iter().find(|(first, _)| *first == 0).unwrap();
        for pair in stem.windows(2) {
            let fall = pair[0].r - pair[1].r;
            assert!(
                fall <= pair[1].d - pair[0].d + 1e-12,
                "{taken}: {fall} at {}",
                pair[1].d
            );
        }
        let at = |y: f64| stem.iter().find(|s| (s.p.y - y).abs() < 1e-9).unwrap().r;
        assert_eq!(at(1.0), 0.5, "{taken}: below the drop");
        // Half way along the ease, half way down: (1 - t)²(1 + 2t) at 0.5.
        assert!(
            (at(1.5) - 0.3).abs() < 1e-9,
            "{taken}: the ease: {}",
            at(1.5)
        );
        assert_eq!(at(2.05), 0.1, "{taken}: past the ease");
    }
}

/// A lateral that starts its own run, thinner or wider than the stem's
/// shoulder, is drawn at its own wood from its base.
#[test]
fn a_lateral_starting_its_own_run_keeps_its_base() {
    for wide in [false, true] {
        let tree = stepped(wide, false);
        let runs = rings(&tree);
        let (_, lateral) = runs.iter().find(|(first, _)| *first == 10).unwrap();
        let own = tree.nodes[21].radius;
        let radii: Vec<f64> = lateral[1..].iter().map(|s| s.r).collect();
        assert!(radii.iter().all(|&r| r == own), "{wide}: {radii:?}");
    }
}

#[test]
fn loaded_collar_stays_seated_and_walks_with_swell() {
    let mut tree = stepped(true, false);
    // One genuine elbow beyond the collar, between straight internodes.
    for k in 21..31 {
        tree.nodes[k].branch = 21;
        tree.nodes[k].position.x = (k - 20) as f64 * 0.3;
        tree.nodes[k].position.z = (k as f64 - 27.0).max(0.0) * 0.12;
    }
    tree.keys = (0..tree.nodes.len() as u32)
        .map(crate::tree::mix32)
        .collect();
    let limb = |tree: &Tree, swell| {
        let params = SurfaceParams {
            fork_swell: swell,
            ..plain()
        };
        let curve = super::curve(tree, 18.0, &params).unwrap();
        let run = curve.runs.iter().find(|r| !r.trunk).unwrap();
        curve.run_points(run).to_vec()
    };
    let at = tree.nodes[10].position;
    let mut previous = limb(&tree, 1.0);
    for k in 1..=100 {
        let now = limb(&tree, 1.0 + 0.0035 * f64::from(k));
        assert_eq!(now.len(), previous.len());
        for (a, b) in now.iter().zip(&previous) {
            assert!(a.centre.distance(b.centre) + (a.radius - b.radius).abs() < 0.004);
        }
        // The whole socket lies inside the parent's cylindrical facets.
        assert_eq!(now[0].centre, previous[0].centre);
        assert!(now[0].centre.distance(at).hypot(now[0].radius) < 0.49);
        previous = now;
    }
    assert_eq!(previous, limb(&tree, 1.35));
    assert!(previous[1].centre.y < at.y && previous[1].radius > 0.4);
    assert!(previous[7].centre.z < 0.0);
    assert!(previous[7].radius > previous[6].radius && previous[7].radius > previous[8].radius);
    tree.keys[27] ^= 123;
    assert_ne!(previous[7].centre, limb(&tree, 1.35)[7].centre);
    tree.clothing = Some(21);
    let rachis = limb(&tree, 1.35);
    assert_eq!(rachis[1].centre, tree.nodes[21].position);
    assert_eq!(rachis[7].centre, tree.nodes[27].position);
}

#[test]
fn a_child_socket_follows_the_crook_even_with_no_sink() {
    for wide in [false, true] {
        a_child_socket_follows_the_crook(wide);
    }
}

fn a_child_socket_follows_the_crook(wide: bool) {
    let mut tree = stepped(wide, false);
    for n in &mut tree.nodes[21..31] {
        n.branch = 21;
    }
    tree.nodes[27].position.z += 0.015;
    tree.nodes.push(Node {
        position: tree.nodes[27].position + Vec3::Y * 0.4,
        parent: Some(27),
        radius: 0.005,
        start_radius: 0.005,
        base_radius: 0.005,
        branch: tree.nodes.len() as u32,
        ..Node::root()
    });
    let params = SurfaceParams {
        fork_socket: 0.0,
        ..SurfaceParams::default()
    };
    let curve = super::curve(&tree, 18.0, &params).unwrap();
    let child = curve.runs.iter().find(|run| run.count == 2).unwrap();
    let parent = &curve.runs[child.parent as usize];
    let knuckle = curve.run_points(parent)[7];
    // Thin wood keeps its crook and swells round it. On stout wood the bark
    // would fold there, so the crook is spread.
    assert_eq!(knuckle.centre.z < tree.nodes[27].position.z, wide);
    assert_eq!(curve.run_points(child)[0].centre, knuckle.centre);
    assert_eq!(
        curve.run_points(child)[1].centre,
        tree.nodes.last().unwrap().position
    );
}

/// A jog of 15 mm half way up a stem is drawn as it grew while the stem is
/// thin, and goes by degree as it thickens.
#[test]
fn a_jog_fades_as_the_stem_thickens() {
    let jog = 0.015;
    let left = |radius: f64| {
        let mut tree = stepped(false, false);
        for node in &mut tree.nodes {
            (node.radius, node.start_radius, node.base_radius) = (radius, radius, radius);
        }
        tree.nodes[40].position.z += jog;
        let runs = rings(&tree);
        let stem = &runs.iter().find(|(first, _)| *first == 0).unwrap().1;
        stem.iter().map(|s| s.p.z).fold(0.0, f64::max)
    };
    assert_eq!(left(0.035), jog);
    let mut before = jog;
    for k in 1..=4650 {
        let now = left(0.035 + 0.0001 * f64::from(k));
        assert!(
            now <= before + 2e-4 && before - now < 6e-4,
            "{k}: {before} to {now}"
        );
        before = now;
    }
    assert!(before < 0.25 * jog, "{before}");
}

#[test]
fn furrows_follow_the_stem_and_fade_on_fine_wood() {
    use crate::{pipeline::Inputs, Family};
    let tree = stepped(true, false);
    let mut family = Family::default();
    family.material.ridge_scale = 0.04;
    family.material.furrow_strength = 0.0;
    family.material.mature_furrow_strength = 1.0;
    family.material.mature_span = 0.2;
    let depth = |f: &Family| Inputs::grown(f, &tree).surface.extra.furrow_depth;
    family.material.mature_radius = 0.5;
    assert_eq!(depth(&family), 0.0);
    family.material.mature_radius = 0.4;
    let half = depth(&family);
    family.material.mature_radius = 0.3;
    let full = depth(&family);
    assert!(half > 0.0 && (2.0 * half - full).abs() < 1e-12);
    // Pure height-graded maturation activates mature furrows at the stem base
    // even when radius maturation is off.
    family.material.mature_radius = 0.0;
    assert_eq!(depth(&family), 0.0);
    family.material.upper_bark_height = 4.0;
    family.material.upper_bark_span = 2.0;
    assert!((depth(&family) - full).abs() < 1e-12);
    family.traits.form.branch_readiness = 0.0;
    assert_eq!(depth(&family), 0.0);
    assert_eq!(super::fluting::furrow_weight(0.006), 0.0);
    assert_eq!(super::fluting::furrow_weight(0.15), 1.0);
}

#[test]
fn bark_sweep_preserves_disabled_ridges_and_invalid_authored_depth() {
    use crate::{pipeline::Inputs, Family};
    let tree = stepped(true, false);
    let mut family = Family::default();
    let section = |f: &Family| Inputs::grown(f, &tree).surface;
    family.material.ridge_scale = 0.04;
    family.material.furrow_strength = 1.0;
    family.surface.cambial_fluting = -0.01;
    assert!(
        section(&family).params.validate().is_err(),
        "negative cambial fluting repaired by furrows"
    );
    family.surface.cambial_fluting = 0.0;
    for onset in [0.0, 0.25] {
        family.material.mature_radius = onset;
        family.material.mature_furrow_strength = 1.0;
        family.material.ridge_scale = 0.0;
        assert_eq!(section(&family).extra.furrow_depth, 0.0);
        family.material.ridge_scale = 0.00005;
        let halfway = section(&family).extra.furrow_depth;
        family.material.ridge_scale = 0.0001;
        assert!(
            halfway > 0.0 && (2.0 * halfway - section(&family).extra.furrow_depth).abs() < 1e-12
        );
    }
}
