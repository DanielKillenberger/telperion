//! A shaped run stands on the wood as it is drawn: moved out by what the flare
//! adds where it leaves its stem, whichever way that stem runs and whatever
//! ground it stands on.
use super::{paths::paths_with, section::standing, SurfaceParams};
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
    peg.origin = from - Vec3::Y * 9.6;
    let out = widened(peg, from);
    assert!(out[1] < 1e-6, "moved {out:?} at five metres up");
}

/// A stem and a cane beside it, each bearing one base 0.1 m over its foot.
/// The cane stands on ground a metre higher.
#[test]
fn a_canes_bases_stand_on_the_flare_of_its_own_ground() {
    let wood = |position: Vec3, parent: Option<u32>, branch: u32| Node {
        position,
        parent,
        radius: 0.2,
        start_radius: 0.2,
        base_radius: 0.2,
        branch,
        ..Node::root()
    };
    let mut nodes = vec![wood(Vec3::ZERO, None, 0)];
    for k in 1..=4_u32 {
        nodes.push(wood(Vec3::Y * f64::from(k), Some(k - 1), 1));
    }
    let foot = Vec3::new(3., 1., 0.);
    for k in 0..4_u32 {
        let up = foot + Vec3::Y * f64::from(k + 1);
        nodes.push(wood(up, Some(if k == 0 { 0 } else { 4 + k }), 5));
    }
    let mut sections = Vec::new();
    for (stem, foot) in [(1, Vec3::ZERO), (5, foot)] {
        let at = nodes.len() as u32;
        let from = foot + Vec3::Y * 0.1;
        let mut shape = base(from, Vec3::Y, 0.);
        shape.node = at + 1;
        nodes.push(wood(from, Some(stem), at));
        nodes.push(wood(shape.centre(&shape.rings[2]), Some(at), at));
        for node in nodes.iter_mut().rev().take(2) {
            node.radius = 0.02;
        }
        sections.push(shape);
    }
    let tree = Tree {
        crossover: nodes.len(),
        nodes,
        sections,
        basal_feet: vec![(5, foot)],
        stool_spread: 1.,
        ..Tree::default()
    };
    let params = SurfaceParams {
        flare_radius: 1.4,
        ..SurfaceParams::default()
    };
    let paths = paths_with(&tree, false).unwrap();
    let stands: Vec<_> = paths
        .runs
        .iter()
        .filter_map(|run| standing(&tree, 5., &params, &paths, run))
        .map(|section| section.rings[2].reach)
        .collect();
    assert_eq!(stands.len(), 2, "two bases");
    assert!(stands[0] > 0.25, "the flare is drawn at the foot");
    assert!((stands[0] - stands[1]).abs() < 1e-12, "{stands:?}");
}
