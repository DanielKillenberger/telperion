//! A dead or cut limb grown as several short pieces bends like the one limb it
//! is (`a-chain-of-short-pieces-bends-in-the-wind-as-one-beam`).
use super::{
    branch::Branches,
    push_tests::{stroke, Branch, Tree},
};
use crate::{
    math::Vec3,
    presets::Preset,
    surface::{Curve, CurvePoint, CurveRun},
};

/// The least length of a beam, in radii.
const BEAM: f64 = 10.0;

impl Tree {
    /// The runs `branch` is swept in, base to tip.
    fn pieces(&self, branch: &Branch) -> Vec<usize> {
        let mut pieces = vec![branch.last];
        while pieces[0] != branch.first {
            pieces.insert(0, self.built.curve.runs[pieces[0]].parent as usize);
        }
        pieces
    }

    /// The stubs a cut left that are long enough for a beam and swept in
    /// pieces none of which is, thicker than a twig.
    fn chains(&self) -> Vec<Branch> {
        let short = |&run: &usize| {
            let (base, tip, _) = self.ends(run);
            (tip - base).length() <= BEAM * self.built.curve.runs[run].largest_radius
        };
        let mut all = self.stubs(2.0, 120.0);
        all.retain(|b| self.pieces(b).iter().all(short));
        all
    }

    /// This tree with `branch` swept in one run, and that branch.
    fn in_one_run(&self, branch: &Branch) -> (Self, Branch) {
        let pieces = self.pieces(branch);
        let (first, gone) = (pieces[0], &pieces[1..]);
        let mut built = self.built.clone();
        let curve = &mut built.curve;
        let from = curve.points.len();
        for &piece in &pieces {
            let points = self.built.curve.run_points(&self.built.curve.runs[piece]);
            curve.points.extend(points);
        }
        curve.runs[first].count = (curve.points.len() - from) as u32;
        curve.runs[first].first = from as u32;
        let girth = |&p: &usize| self.built.curve.runs[p].largest_radius;
        curve.runs[first].largest_radius = pieces.iter().map(girth).fold(0.0, f64::max);
        let left = |run: usize| run - gone.iter().filter(|&&g| g < run).count();
        for run in curve.runs.iter_mut().filter(|r| r.parent != u32::MAX) {
            let on = run.parent as usize;
            run.parent = left(if gone.contains(&on) { first } else { on }) as u32;
        }
        let mut run = 0..;
        curve.runs.retain(|_| !gone.contains(&run.next().unwrap()));
        let run = left(first);
        let one = Branch {
            first: run,
            last: run,
            bearer: left(branch.bearer),
            ..*branch
        };
        let radius = self.radius;
        (Self { built, radius }, one)
    }
}

/// The first `count` cut trees of a species, by seed, that keep such a stub,
/// and those stubs. On 27 Dec 2026, 22 spruces of 24 did and 4 cherries.
fn with_chains(preset: Preset, count: usize) -> Vec<(Tree, Vec<Branch>)> {
    let cut = (1..=96).map(|seed| {
        let tree = Tree::cut(preset, 0.6, seed);
        let chains = tree.chains();
        (tree, chains)
    });
    let found = cut.filter(|(_, chains)| !chains.is_empty());
    let found: Vec<_> = found.take(count).collect();
    assert_eq!(found.len(), count, "too few of {preset:?} have such a stub");
    found
}

/// Every such stub turns under a stroke as the same wood does swept in one
/// run. The two are one beam to the solver, so what is left between them is
/// the rounding of sums taken in another order: a hundredth is far above it
/// and far below what a person can see.
#[test]
fn a_chain_of_short_pieces_bends_as_one_run_does() {
    let mut turns = Vec::new();
    let mut trees = with_chains(Preset::NorwaySpruce, 8);
    trees.extend(with_chains(Preset::YoshinoCherry, 1));
    for (tree, chains) in trees {
        for chain in &chains {
            let (whole, one) = tree.in_one_run(chain);
            turns.push([stroke(&tree, chain).1, stroke(&whole, &one).1]);
        }
    }
    println!("degrees, in pieces and in one run: {turns:.4?}");
    // The stroke must move the wood, or the two would agree at rest: half a
    // degree is four times the 0.124 that a chain without a beam turned. Some
    // stubs are stiff even in one run: of those of 48 spruces 113 of 131 turn
    // that far, 111 of 127 before trees lost their hidden rules, and of these
    // trees' own 19 of 24. Seven in ten must.
    let moved = turns.iter().filter(|[_, one]| *one > 0.5).count();
    assert!(10 * moved >= 7 * turns.len(), "one run turns {turns:.3?}");
    for [pieces, one] in &turns {
        assert!((pieces - one).abs() < 0.01 * one, "{turns:.3?}");
    }
}

/// A limb of two short pieces is as thick as its thickest, as the same wood in
/// one run is: neither is a twig because its base is thinner than one.
#[test]
fn a_chain_is_as_thick_as_its_thickest_piece() {
    let at = |x: f64, y: f64, radius: f64| CurvePoint {
        centre: Vec3::new(x, y, 0.0),
        radius,
        along: x + y,
        normal: Vec3::X,
        binormal: Vec3::Z,
        sky_visibility: 1.0,
    };
    let run = |first, count, parent, largest_radius| CurveRun {
        first,
        count,
        trunk: parent == u32::MAX,
        aerial: false,
        cut: false,
        dead: false,
        fibre: false,
        root: false,
        parent,
        section: None,
        largest_radius,
    };
    let limb = [
        (0.0, 0.0019),
        (0.018, 0.0019),
        (0.018, 0.0021),
        (0.036, 0.0021),
    ];
    let mut points = vec![at(0.0, 0.0, 0.05), at(0.0, 2.0, 0.05)];
    points.extend(limb.map(|(x, radius)| at(x, 1.0, radius)));
    let read = |limb: &[CurveRun]| {
        let runs = [&[run(0, 2, u32::MAX, 0.05)], limb].concat();
        let points = points.clone();
        let all = Branches::read(&Curve {
            points,
            runs,
            ..Curve::default()
        });
        assert_eq!(all.list.len(), 2, "the limb is one branch");
        (all.list[1].bends, all.list[1].radius)
    };
    let one = read(&[run(2, 4, 0, 0.0021)]);
    assert_eq!(one, (true, 0.0021));
    assert_eq!(read(&[run(2, 2, 0, 0.0019), run(4, 2, 1, 0.0021)]), one);
}

/// Pieces that only name each other as bearer have no end to follow: each is
/// read once.
#[test]
fn pieces_that_bear_each_other_are_read_once() {
    let (tree, chains) = with_chains(Preset::YoshinoCherry, 1).remove(0);
    let chain = &chains[0];
    let mut run = tree.built.curve.runs[chain.first];
    let foot = tree.built.curve.run_points(&run)[0];
    let mut tip = foot;
    tip.centre.y += 1e-3;
    (run.first, run.count) = (0, 2);
    let runs = [1, 0].map(|parent| CurveRun { parent, ..run });
    let curve = Curve {
        points: vec![foot, tip],
        runs: runs.into(),
        ..Curve::default()
    };
    assert_eq!(Branches::read(&curve).list.len(), 2);
}
