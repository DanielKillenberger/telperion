//! The thin twigs of a tree gathered into fewer and wider ones, at doubling
//! sizes, for a renderer that picks a size for every part of the view as it
//! does with `levels.rs`' leaves. The gathering is the steps' own: in each box
//! the longest twig stays where it is and takes the width of all of them.
use super::{
    cover::{Cover, PASSING, QUICK},
    solved,
    wood::{cover_runs, Gather, Sticks},
    THIN,
};
use crate::{math::Vec3, surface::Curve};

/// One twig that stands for all in its box.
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
}

/// The twigs of one size of box.
#[derive(Debug, Clone, PartialEq)]
pub struct TwigLevel {
    /// How wide a box is at most in metres, twice as wide deep in shade.
    pub size: f64,
    pub sticks: Vec<TwigStick>,
}

/// The finest boxes, as a share of the tree's longest side.
const FINEST: f64 = 1.0 / 32.0;
const LEVELS: usize = 4;

/// The runs of `curve` thinner than `thin` metres in radius, gathered, the
/// finest boxes first. The sticks of each size hide, beside the runs that are
/// not, what all the wood does. Of a tree with another year soon to take its
/// place (`passing`) a rougher look will do.
pub fn twig_levels(curve: &Curve, thin: f64, passing: bool) -> Vec<TwigLevel> {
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
        false => QUICK,
    };
    let middle = bounds.min.lerp(bounds.max, 0.5);
    let mut under = Cover::new(middle, 0.55 * round.max(sides.y), 0.25, look);
    cover_runs(curve, |r| !twig(r), &mut under);
    let mut cover = under.clone();
    cover_runs(curve, twig, &mut cover);
    let whole = cover.area();
    let twigs = Sticks::stretches(curve, |run| match twig(run.largest_radius) {
        true => 0,
        false => usize::MAX,
    });
    let mut wide = 1.0;
    let level = |k: usize| {
        let size = across * FINEST * f64::from(1 << k);
        let gather = Gather {
            size,
            parted: true,
            tips: true,
        };
        let sticks = Sticks::gathered(&twigs, gather, size * THIN);
        wide = solved(whole, &under, wide, &|wide, cover| {
            sticks.cover(wide, cover);
        });
        TwigLevel {
            size,
            sticks: sticks.wide(wide).collect(),
        }
    };
    (0..LEVELS).map(level).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{mesh, presets::Preset};

    const UNDER: f64 = 0.014;

    fn birch() -> Curve {
        let mut f = Preset::SilverBirch.parameters();
        f.age = 15.0;
        mesh::drawn(&f).unwrap().curve
    }

    #[test]
    fn wider_boxes_hold_fewer_twigs_and_hide_as_much() {
        let curve = birch();
        let levels = twig_levels(&curve, UNDER, false);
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
        for level in twig_levels(&birch(), UNDER, false) {
            // Twice as wide deep in shade, and by the one factor all share.
            let most = 2.0 * 1.3 * level.size * THIN;
            let widest = level.sticks.iter().map(|s| s.half).fold(0.0, f64::max);
            assert!(widest <= most.max(UNDER), "{widest} of {most}");
        }
    }

    #[test]
    fn every_stick_is_a_part_of_a_thin_run_of_the_tree() {
        let curve = birch();
        for stick in twig_levels(&curve, UNDER, false)
            .iter()
            .flat_map(|l| &l.sticks)
        {
            let run = &curve.runs[stick.run as usize];
            assert!(run.largest_radius < UNDER);
            let foot = |p: &crate::surface::CurvePoint| p.centre == stick.ends[0];
            assert!(curve.run_points(run).iter().any(foot));
            assert!(stick.half >= 0.0 && stick.radius < UNDER);
        }
    }

    #[test]
    fn a_tree_with_no_thin_wood_has_none() {
        assert!(twig_levels(&birch(), 0.0, false).is_empty());
        assert!(twig_levels(&Curve::default(), UNDER, false).is_empty());
    }
}
