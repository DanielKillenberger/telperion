//! A shaped run stands on the wood as it is drawn: moved out by what the flare
//! adds where it leaves its stem, whichever way that stem runs and whatever
//! ground it stands on.
use super::{
    paths::paths_with, samples::sample_path, section::standing, SurfaceExtra, SurfaceParams,
};
use crate::{
    math::Vec3,
    tree::{Node, Section, SectionRing, Tree},
};

/// A base 4 cm out of a stem of 0.2 m whose axis runs `axis`, off a point on
/// it: a cell, or a peg whose cylinder stands about an axis `behind` it.
fn base(from: Vec3, axis: Vec3, behind: f64) -> Section {
    let radial = Vec3::X;
    let ring = |out: f64| SectionRing {
        reach: out + behind,
        rise: 0.,
        scale: 1.,
    };
    let round = 0.1 / (0.2 + behind);
    Section {
        node: 0,
        origin: from - radial * behind,
        axis,
        radial,
        across: axis.cross(radial),
        corners: [[round, 0.05], [round, -0.05]],
        flatness: 0.,
        packed: 1.,
        rings: [ring(0.1), ring(0.2), ring(0.24)],
    }
}

/// The wood is 8 cm wider at the ground and less by a metre up.
fn more(y: f64) -> f64 {
    0.08 * (-y.max(0.) / 0.3).exp()
}

fn widened(mut section: Section, from: Vec3) -> [f64; 2] {
    let was = section.rings;
    section.widen(from, more);
    [1, 2].map(|k: usize| section.rings[k].reach - was[k].reach)
}

#[test]
fn a_base_moves_out_alike_on_a_stem_that_climbs_and_one_that_falls() {
    let from = Vec3::Y * 0.2;
    let up = widened(base(from, Vec3::Y, 0.), from);
    let down = widened(base(from, -Vec3::Y, 0.), from);
    assert_eq!(up, down);
    assert!(0. < up[0] && up[0] < up[1], "the end is not drawn under");
}

#[test]
fn a_peg_moves_out_by_the_wood_it_leaves_and_not_by_its_cylinders_axis() {
    // It points up, so the axis its cylinder stands about is far below.
    let from = Vec3::Y * 5.;
    let mut peg = base(from, Vec3::X, 9.6);
    (peg.radial, peg.across) = (Vec3::Y, -Vec3::Z);
    (peg.origin, peg.packed) = (from - Vec3::Y * 9.6, 0.);
    let out = widened(peg, from);
    assert!(out[1] < 1e-6, "moved {out:?} at five metres up");
}

#[test]
fn a_peg_keeps_its_size_where_the_flare_is_steep() {
    let from = Vec3::Y * 0.1;
    let mut peg = base(from, Vec3::Y, 9.6);
    peg.packed = 0.;
    let was = peg;
    peg.widen(from, more);
    let long = |s: &Section| s.centre(&s.rings[2]).distance(s.centre(&s.rings[1]));
    let broad = |s: &Section| {
        s.vertex(&s.rings[1], 1., 0.)
            .distance(s.centre(&s.rings[1]))
    };
    assert!(peg.rings[1].reach > was.rings[1].reach + 0.05);
    assert!((long(&peg) - long(&was)).abs() < 1e-12);
    assert!((broad(&peg) - broad(&was)).abs() < 1e-4);
}

/// A stem and a cane that forks off it and stands on ground a metre higher,
/// each bearing one base 0.1 m over its foot.
#[test]
fn a_canes_bases_stand_on_the_cane_as_it_is_drawn() {
    let wood = |position: Vec3, parent: Option<u32>, branch: u32| Node {
        position,
        parent,
        radius: 0.2,
        start_radius: 0.2,
        base_radius: 0.2,
        branch,
        ..Node::root()
    };
    let up = |k: u32| Vec3::Y * (0.1 * f64::from(k));
    let mut nodes = vec![wood(Vec3::ZERO, None, 0)];
    nodes.extend((1..=10).map(|k| wood(up(k), Some(k - 1), 1)));
    let foot = Vec3::new(3., 1., 0.);
    nodes.extend((1..=10).map(|k| wood(foot + up(k), Some(if k == 1 { 5 } else { 9 + k }), 11)));
    let mut sections = Vec::new();
    for bearer in [1, 11] {
        let (at, from) = (nodes.len() as u32, nodes[bearer].position);
        let mut shape = base(from, Vec3::Y, 0.);
        shape.node = at + 1;
        nodes.push(wood(from, Some(bearer as u32), at));
        nodes.push(wood(shape.centre(&shape.rings[2]), Some(at), at));
        for node in nodes.iter_mut().rev().take(2) {
            (node.radius, node.start_radius, node.base_radius) = (0.02, 0.02, 0.02);
        }
        sections.push(shape);
    }
    let tree = Tree {
        crossover: nodes.len(),
        nodes,
        sections,
        basal_feet: vec![(11, foot)],
        basal_reiters: vec![11],
        stool_spread: 1.,
        ..Tree::default()
    };
    let params = SurfaceParams {
        flare_radius: 1.4,
        fork_swell: 1.,
        ..SurfaceParams::default()
    };
    let extra = SurfaceExtra::default();
    let paths = paths_with(&tree, false).unwrap();
    let mut distance = vec![0.; tree.nodes.len()];
    for i in 1..tree.nodes.len() {
        let bearer = tree.nodes[i].parent.unwrap() as usize;
        let step = tree.nodes[i].position.distance(tree.nodes[bearer].position);
        distance[i] = distance[bearer] + step;
    }
    let mut bases = 0;
    for run in &paths.runs {
        let Some(section) = standing(&tree, 5., &params, &paths, run) else {
            continue;
        };
        let bearer = &paths.runs[run.parent];
        let mut drawn = Vec::new();
        sample_path(
            &tree, 5., &params, extra, &paths, bearer, &distance, &mut drawn,
        );
        // The bearer's ring at the node the base leaves from.
        let nodes = &paths.nodes[bearer.start..bearer.end];
        let at = nodes.iter().position(|&i| i == paths.nodes[run.start]);
        let k = at.unwrap() + drawn.len() - nodes.len();
        let (under, over, reach) = (drawn[k].r, drawn[k + 1].r, section.rings[1].reach);
        assert!(under > 0.22, "the flare is drawn at the foot");
        assert!(over <= reach && reach <= under, "{over} {reach} {under}");
        bases += 1;
    }
    assert_eq!(bases, 2);
}
