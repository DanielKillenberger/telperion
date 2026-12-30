//! The thin twigs of a tree gathered into fewer and wider ones, at doubling
//! sizes, for a renderer that picks a size for every part of the view as it
//! does with `levels.rs`' leaves. In each box the longest twig stays as it is,
//! with all it grows from (`shoots.rs`), and they take the width of all there.
use super::{
    boxes::deep,
    cover::{Cover, OPEN, PASSING},
    shoots::Shoots,
    solved,
    wood::{cover_runs, Stretch},
    THIN,
};
use std::{cell::LazyCell, f64::consts::PI};

use crate::{
    foliage::enlarged, math::Vec3, mesh::Foliage, pipeline::grow::spray::element_optical_area,
    surface::Curve,
};

/// A straight part of a twig that is kept, for those of its boxes that are not.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TwigStick {
    pub ends: [Vec3; 2],
    /// Half the width it is drawn with.
    pub half: f64,
    /// The mean radius of the twigs it stands for, by which its bark is read.
    pub radius: f64,
    /// The mean sky visibility of those twigs.
    pub sky: f64,
    /// The run of the curve it is a part of.
    pub run: u32,
    /// Whether that run is dead.
    pub dead: bool,
}

/// The twigs of one size of box.
#[derive(Debug, Clone, PartialEq)]
pub struct TwigLevel {
    /// How wide a box is at most in metres, twice as wide deep in shade.
    pub size: f64,
    /// How far behind its place a stick belongs: a twig has its leaves all
    /// round it, but one that stands for a box lies before half of theirs. It
    /// is the box's width, times the square of the share leaves have of leaves
    /// and twigs: where they are few, most twigs have none before them.
    pub behind: f64,
    pub sticks: Vec<TwigStick>,
    pub widths: TwigWidths,
}

/// The radius in metres below which the twigs of one size were gathered, and
/// how many times as wide they are drawn.
pub type TwigWidths = [f64; 2];

/// The finest boxes, as a share of the tree's longest side.
const FINEST: f64 = 1.0 / 64.0;
/// How many sizes there are.
pub const LEVELS: usize = 5;
/// How far a twig may stray from the one it is, as a share of its box: 1.25
/// pixels where the box is halved on screen, 15 pixels wide. The finest are not
/// halved however near they are, and stray a pixel where they are 32 wide: a
/// tree of 13 metres is 14 metres off then, in a picture of 1440 lines.
const BENT: [f64; 2] = [1.0 / 32.0, 1.0 / 12.0];

/// The runs of `curve` thinner than `thin` metres in radius, gathered, the
/// finest boxes first. The sticks of each size hide, beside the runs that are
/// not, what all the wood does. Of a tree with another year soon to take its
/// place (`passing`) a rougher look will do. Its leaves are `leaves` square
/// metres (`leaf_area`). No width is searched for at the sizes whose `known`
/// ones an earlier call found for the same tree.
pub fn twig_levels(
    curve: &Curve,
    thin: f64,
    leaves: f64,
    passing: bool,
    known: &[TwigWidths],
) -> Vec<TwigLevel> {
    let twig = |radius: f64| radius < thin;
    let bounds = curve.bounds();
    let Some(bounds) = bounds.filter(|_| curve.runs.iter().any(|r| twig(r.largest_radius))) else {
        return Vec::new();
    };
    let sides = bounds.max - bounds.min;
    let across = sides.x.max(sides.y).max(sides.z);
    let round = (sides.x * sides.x + sides.z * sides.z).sqrt();
    let look = match passing {
        true => PASSING,
        false => OPEN,
    };
    let middle = bounds.min.lerp(bounds.max, 0.5);
    let covers = LazyCell::new(|| {
        let mut under = Cover::new(middle, 0.55 * round.max(sides.y), 0.25, look);
        cover_runs(curve, |r| !twig(r), &mut under);
        let mut cover = under.clone();
        cover_runs(curve, twig, &mut cover);
        (under, cover.area())
    });
    let shoots = Shoots::new(curve, twig);
    // From all sides a leaf shows half its area on the mean, and a twig a
    // quarter of pi of its own.
    let side = |s: &Stretch| s.length() * (s.radii[0] + s.radii[1]);
    let seen = 0.5 * PI * shoots.twigs.iter().map(side).sum::<f64>();
    let leafy = match seen > 0.0 {
        true => leaves / (leaves + seen),
        false => 0.0,
    };
    let mut wide = 1.0;
    let level = |k: usize| {
        let size = across * FINEST * f64::from(1 << k);
        let stray = size * BENT[k.min(1)];
        let most = size * THIN;
        let known = known.get(k);
        let mut thin = known.map_or(most, |found| found[0]);
        loop {
            let sticks = shoots.kept(size, thin, stray);
            let drawn = |wide: f64| sticks.iter().map(move |s| widened(*s, wide, most));
            let found = known.map_or_else(
                || {
                    let (under, whole) = &*covers;
                    solved(*whole, under, wide, &|wide, cover| {
                        drawn(wide).for_each(|s| cover.stroke(s.ends[0], s.ends[1], [s.half; 2]));
                    })
                },
                |found| found[1],
            );
            // Were a stick for many twigs held back by the limit, its box
            // would hide too little: more of them are kept.
            if known.is_some() || most / found >= thin {
                wide = found;
                break TwigLevel {
                    size,
                    behind: size * leafy * leafy,
                    sticks: drawn(found).collect(),
                    widths: [thin, found],
                };
            }
            let half = thin / 2.0;
            thin = half.max(most / found);
        }
    };
    (0..LEVELS).map(level).collect()
}

/// `stick` drawn `wide` times as wide but with no more than `most` for half its
/// width, or twice that deep in shade, as its box is. One that has more by
/// itself, as a twig alone in its box may, stays as it is.
fn widened(stick: TwigStick, wide: f64, most: f64) -> TwigStick {
    let most = most * deep(std::iter::once(stick.sky));
    TwigStick {
        half: (stick.half * wide).min(most.max(stick.half)),
        ..stick
    }
}

/// The area of all leaves of `foliage`, one side of each, in square metres. A
/// share of a crown stands for all of it, each leaf drawn the larger.
pub fn leaf_area(foliage: &Foliage) -> f64 {
    let placed = &foliage.instances;
    let sizes = placed.leaves.iter().map(|&l| placed.reference.scale(l));
    let grown = f64::from(enlarged(placed.source_prefix, placed.overlap));
    let area = element_optical_area(&foliage.element) * grown * grown;
    area * sizes.map(|s| s * s).sum::<f64>()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        mesh,
        presets::Preset,
        surface::{CurvePoint, CurveRun},
    };

    const UNDER: f64 = 0.014;

    fn birch() -> Curve {
        let mut f = Preset::SilverBirch.parameters();
        f.age = 15.0;
        mesh::drawn(&f).unwrap().curve
    }

    #[test]
    fn wider_boxes_hold_fewer_twigs_and_hide_as_much() {
        let curve = birch();
        let levels = twig_levels(&curve, UNDER, 1.0, false, &[]);
        assert_eq!(levels.len(), LEVELS);
        let side = |l: &TwigLevel| -> f64 {
            let of = |s: &TwigStick| s.half * (s.ends[1] - s.ends[0]).length();
            l.sticks.iter().map(of).sum()
        };
        for pair in levels.windows(2) {
            assert_eq!(pair[1].size, 2.0 * pair[0].size);
            assert!(pair[1].sticks.len() < pair[0].sticks.len());
            let ratio = side(&pair[1]) / side(&pair[0]);
            assert!((0.8..1.25).contains(&ratio), "{ratio}");
        }
    }

    #[test]
    fn no_twig_is_wider_than_its_box_allows() {
        for level in twig_levels(&birch(), UNDER, 1.0, false, &[]) {
            // Twice as wide deep in shade.
            let most = 2.0 * level.size * THIN;
            let widest = level.sticks.iter().map(|s| s.half).fold(0.0, f64::max);
            assert!(widest <= most.max(UNDER), "{widest} of {most}");
        }
    }

    #[test]
    fn a_twig_alone_in_its_box_is_widened_to_the_limit_or_not_at_all() {
        let half = |half: f64, wide: f64, sky: f64| {
            let stick = TwigStick {
                ends: [Vec3::ZERO, Vec3::Y],
                half,
                radius: half,
                sky,
                run: 0,
                dead: false,
            };
            widened(stick, wide, 0.0104).half
        };
        let near = |a: f64, b: f64| (a - b).abs() < 1e-12;
        assert!(near(half(0.010, 1.5, 1.0), 0.0104));
        assert!(near(half(0.012, 1.5, 1.0), 0.012));
        assert!(near(half(0.012, 0.5, 1.0), 0.006));
        assert!(near(half(0.010, 1.5, 0.125), 0.015), "in shade");
    }

    /// Pairs of twigs side by side, each pair in a box of its own and as one
    /// stick just within the limit, among stubs that ask for wider sticks.
    #[test]
    fn twigs_that_one_at_the_limit_cannot_stand_for_are_kept() {
        let mut curve = Curve::default();
        let mut stand = |x: f64, foot: f64, tall: f64, radius: f64| {
            let first = curve.points.len() as u32;
            curve.points.extend([foot, foot + tall].map(|y| CurvePoint {
                centre: Vec3::new(x, y, 0.0),
                radius,
                along: y,
                normal: Vec3::X,
                binormal: Vec3::Z,
                sky_visibility: 1.0,
            }));
            curve.runs.push(CurveRun {
                first,
                count: 2,
                trunk: first == 0,
                aerial: false,
                root: false,
                cut: false,
                dead: false,
                fibre: false,
                parent: 0,
                section: None,
                largest_radius: radius,
            });
        };
        // Four metres of trunk, so boxes of an eighth of a metre.
        stand(0.0, 0.0, 4.0, 0.03);
        for k in 0..12 {
            let (foot, aside) = (0.2 + 0.3 * f64::from(k), 0.007 * f64::from(k));
            for x in [0.4, 0.44] {
                stand(x + aside, foot, 0.06, 0.005);
            }
            for x in [0.4, 0.7, 1.0, 1.3] {
                for stub in [0.0, 0.02, 0.04] {
                    stand(-x - aside - stub, foot, 0.03, 0.005);
                }
            }
        }
        let finest = &twig_levels(&curve, UNDER, 1.0, false, &[])[0];
        let long = |s: &&TwigStick| s.ends[0].distance(s.ends[1]) > 0.05;
        assert_eq!(finest.sticks.iter().filter(long).count(), 24);
    }

    /// The highest twig of a tree rises a little and then hangs down.
    #[test]
    fn a_twig_that_droops_from_the_top_keeps_its_tip() {
        let mut curve = Curve::default();
        let tip = Vec3::new(0.06, 3.91, 0.0);
        let bent = [Vec3::new(0.0, 4.0, 0.0), Vec3::new(0.01, 4.03, 0.0), tip];
        for (centres, radius) in [(&[Vec3::ZERO, bent[0]][..], 0.03), (&bent[..], 0.004)] {
            let first = curve.points.len() as u32;
            curve
                .points
                .extend(centres.iter().map(|&centre| CurvePoint {
                    centre,
                    radius,
                    along: centre.y,
                    normal: Vec3::X,
                    binormal: Vec3::Z,
                    sky_visibility: 1.0,
                }));
            curve.runs.push(CurveRun {
                first,
                count: centres.len() as u32,
                trunk: first == 0,
                aerial: false,
                root: false,
                cut: false,
                dead: false,
                fibre: false,
                parent: 0,
                section: None,
                largest_radius: radius,
            });
        }
        for level in twig_levels(&curve, UNDER, 1.0, false, &[]) {
            let hangs = level.sticks.iter().any(|s| s.ends[1] == tip);
            assert!(hangs, "boxes of {} m", level.size);
        }
    }

    #[test]
    fn a_share_of_a_crown_has_the_leaf_area_of_all() {
        let mut f = Preset::SilverBirch.parameters();
        f.age = 8.0;
        let mut foliage = mesh::drawn(&f).unwrap().foliage;
        foliage.instances.overlap = 0.0;
        let whole = leaf_area(&foliage);
        let held = foliage.instances.leaves.len();
        let mut n = 0;
        foliage.instances.leaves.retain(|_| {
            n += 1;
            n % 4 == 0
        });
        foliage.instances.source_prefix = foliage.instances.leaves.len() as f32 / held as f32;
        let ratio = leaf_area(&foliage) / whole;
        assert!((0.95..1.05).contains(&ratio), "{ratio}");
    }

    #[test]
    fn every_stick_is_a_part_of_a_thin_run_of_the_tree() {
        let curve = birch();
        for stick in twig_levels(&curve, UNDER, 1.0, false, &[])
            .iter()
            .flat_map(|l| &l.sticks)
        {
            let run = &curve.runs[stick.run as usize];
            assert!(run.largest_radius < UNDER);
            let foot = |p: &CurvePoint| p.centre == stick.ends[0];
            assert!(curve.run_points(run).iter().any(foot));
            assert!(stick.half >= 0.0 && stick.radius < UNDER);
        }
    }

    #[test]
    fn known_widths_give_the_same_twigs_and_are_the_ones_used() {
        let curve = birch();
        let ask = |known: &[TwigWidths]| twig_levels(&curve, UNDER, 1.0, false, known);
        let found = ask(&[]);
        let widths: Vec<_> = found.iter().map(|l| l.widths).collect();
        assert_eq!(widths.len(), LEVELS);
        for some in [LEVELS, 2] {
            assert_eq!(ask(&widths[..some]), found);
        }
        let other: Vec<_> = widths
            .iter()
            .map(|[thin, wide]| [*thin, wide * 1.1])
            .collect();
        assert_ne!(ask(&other)[0].sticks, found[0].sticks);
    }

    #[test]
    fn twigs_in_one_place_are_parted_by_their_number() {
        let mut curve = birch();
        let twig = curve.runs.iter().find(|r| r.largest_radius < UNDER);
        let twig = twig.unwrap().clone();
        curve.runs.extend(std::iter::repeat_n(twig, 4000));
        let finest = &twig_levels(&curve, UNDER, 1.0, true, &[])[0];
        let widest = finest.sticks.iter().map(|s| s.half).fold(0.0, f64::max);
        assert!(widest <= (2.0 * finest.size * THIN).max(UNDER));
    }

    #[test]
    fn a_tree_with_no_thin_wood_has_none() {
        assert!(twig_levels(&birch(), 0.0, 1.0, false, &[]).is_empty());
        assert!(twig_levels(&Curve::default(), UNDER, 1.0, false, &[]).is_empty());
    }
}
