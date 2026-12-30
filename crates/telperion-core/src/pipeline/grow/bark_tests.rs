use super::bark::{Bark, Rod};
use super::rng::V3;
use super::twigs::Joint;
use crate::math::Vec3;
use crate::mesh::GrowthSession;
use crate::over_seeds::over_seeds;
use crate::pipeline::Detail;
use crate::presets::Preset;
use crate::tree::{Node, NodeKind};
use std::collections::HashSet;

/// A shoot of three internodes, 1 mm thick, laid from the middle of its bearer
/// along x: it is out of that at 0.05 m, and has a joint each 0.2 m from there.
fn shoot(z: f64) -> Vec<Joint> {
    let joint = |(k, x): (usize, f64)| Joint {
        at: [x, 0.0, z],
        radius: 0.0005,
        dir: [1.0, 0.0, 0.0],
        bears: if k < 2 { 0.0 } else { 1.0 },
        along: k as f64 / 4.0,
        forks: 0,
        pair_amp: 1.0,
        out: [0.0; 3],
        bud: [0.0; 3],
        thorn: None,
        key: k as u64,
    };
    let places = [0.0, 0.05, 0.25, 0.45, 0.65];
    places.into_iter().enumerate().map(joint).collect()
}

/// A limb that stands upright at `x`.
fn upright(x: f64, radius: f64) -> Rod {
    Rod {
        from: [x, 0.0, 0.0],
        to: [x, 0.0, 2.0],
        radius,
        on: 0,
        key: 0,
    }
}

/// The joints left of the shoot at height `z` among `rods`, and its leaf.
fn left(rods: &[Rod], z: f64) -> (usize, f64) {
    let bark = Bark::new(rods.to_vec()).unwrap();
    let mut chain = shoot(z);
    let leaf = bark.end(&mut chain, 1, |p: V3| p);
    (chain.len(), leaf)
}

#[test]
fn a_shoot_ends_at_its_last_joint_before_a_limb() {
    let bearer = upright(0.0, 0.04);
    assert_eq!(left(&[bearer], 1.0), (5, 1.0));
    let (joints, leaf) = left(&[bearer, upright(0.5, 0.02)], 1.0);
    assert_eq!(joints, 4);
    assert!((leaf - 2.0 / 3.0).abs() < 1e-12, "{leaf}");
    // It passes over the end of a limb, and wood about as thin gives way.
    assert_eq!(left(&[bearer, upright(0.5, 0.02)], 2.1).0, 5);
    assert_eq!(left(&[bearer, upright(0.5, 0.0009)], 1.0).0, 5);
}

#[test]
fn a_bud_that_opens_into_other_wood_never_breaks() {
    let bearer = upright(0.0, 0.04);
    assert_eq!(left(&[bearer, upright(0.1, 0.02)], 1.0), (0, 0.0));
    // Nor one that other wood covers before it is out of its own.
    assert_eq!(left(&[bearer, upright(0.06, 0.02)], 1.0), (0, 0.0));
}

#[test]
fn a_shoot_is_bare_as_far_as_its_bearer_hides_it() {
    let rods = [upright(0.0, 0.10)];
    let bark = Bark::new(rods.to_vec()).unwrap();
    let mut chain = shoot(1.0);
    let leaf = bark.end(&mut chain, 1, |p: V3| p);
    assert!((chain[1].at[0] - 0.10).abs() < 1e-9, "{:?}", chain[1].at);
    assert!((chain[2].bears - 0.75).abs() < 1e-9);
    assert!((leaf - 2.75 / 3.0).abs() < 1e-9, "{leaf}");
    // A shoot that is not out after an internode never breaks.
    assert_eq!(left(&[upright(0.0, 0.3)], 1.0).0, 0);
}

/// How near the lines from `a` to `b` and from `c` to `d` come, and the place
/// on the first where they do.
fn nearest([a, b]: [Vec3; 2], [c, d]: [Vec3; 2]) -> (f64, Vec3) {
    let (u, v, w) = (b - a, d - c, a - c);
    let (uu, uv, vv) = (u.dot(u), u.dot(v), v.dot(v).max(1e-14));
    let across = uu * vv - uv * uv;
    let s = (uv * v.dot(w) - vv * u.dot(w)) / across.max(1e-14);
    let t = ((uv * s.clamp(0.0, 1.0) + v.dot(w)) / vv).clamp(0.0, 1.0);
    let s = ((uv * t - u.dot(w)) / uu.max(1e-14)).clamp(0.0, 1.0);
    let on = a + u * s;
    (on.distance(c + v * t), on)
}

/// The twigs of a tree whose middle runs through a limb over 2 cm thick and
/// twice as thick as they are, three of its radii or more from their own foot.
fn through(preset: Preset, age: f64, seed: u32) -> usize {
    let mut family = preset.parameters();
    (family.age, family.skeleton.seed) = (age, seed);
    let mut session = GrowthSession::begin(family).unwrap();
    session.grow_to(age).unwrap();
    let season = session.season_pose(age).unwrap();
    let (_, tree) = session.tree_at_season(season, Detail::FULL, None).unwrap();
    let nodes = &tree.nodes;
    let ends = |n: &Node| n.parent.map(|p| [nodes[p as usize].position, n.position]);
    let stout = |n: &&Node| n.radius > 0.01 && n.kind != NodeKind::Twig;
    let limbs: Vec<_> = nodes.iter().filter(stout).collect();
    let mut runs = HashSet::new();
    for twig in nodes.iter().filter(|n| n.kind == NodeKind::Twig) {
        let foot = nodes[nodes[twig.branch as usize].parent.unwrap() as usize].position;
        let way = ends(twig).unwrap();
        for limb in &limbs {
            let Some(wood) = ends(limb).filter(|_| limb.radius >= 2.0 * twig.radius) else {
                continue;
            };
            let (off, on) = nearest(way, wood);
            if off < limb.radius - 5e-4 && on.distance(foot) >= 3.0 * limb.radius {
                runs.insert(twig.branch);
            }
        }
    }
    runs.len()
}

#[test]
fn no_twig_runs_through_its_tree_s_older_wood() {
    for (preset, age) in [(Preset::SilverBirch, 9.0), (Preset::ScotsPine, 25.0)] {
        let twigs = |seed| through(preset, age, seed) as f64;
        over_seeds(&format!("{preset:?} twigs through wood"), 24, 0.0, twigs).holds(24, 0.0);
    }
}
