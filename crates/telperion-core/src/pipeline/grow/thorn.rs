//! A shoot that hardens. Its bud gives up, so it stops short, and its last
//! stretch turns to bare wood that ends in a point: a blackthorn's side shoots,
//! a sea buckthorn's twig ends. It is the shoot's own wood, so it adds no run,
//! bends and is cut with its twig, and goes when the twig does.
use super::rng::{add, norm, scale, sub, unit_or};
use super::traits::Traits;
use super::twigs::{Joint, Shoot};
use crate::pipeline::SLIVER_M;

/// How late the longest shoot begins to harden, as a share of the row. A short
/// one, whose growth was nearly done, begins at once.
const LATEST: f64 = 0.9;

/// The shoot, in thorns' lengths, that is half as late as the longest.
const HALF_LATE: f64 = 4.;

/// The length a hardened shoot nears however long it would have grown, in
/// thorns: the thorn, and wood under it that still bears leaves.
const STOPS_AT: f64 = 4.;

/// The radius of a grown point, in metres.
pub(super) const POINT: f64 = 5e-5;

impl Traits {
    /// How far a shoot that would grow `length` long hardens, in `[0, 1]`.
    pub(super) fn hardens(&self, length: f64) -> f64 {
        if self.shoot_hardening <= 0. {
            return 0.;
        }
        let late = LATEST * length / (length + HALF_LATE * self.thorn_length);
        ((self.shoot_hardening - late) / (1. - late)).clamp(0., 1.)
    }

    /// The length it stops at.
    pub(super) fn stopped(&self, length: f64) -> f64 {
        let most = STOPS_AT * self.thorn_length;
        length / (1. + self.hardens(length) * length / most)
    }
}

/// Turns the end of the laid `chain` into a thorn as far as `sh` hardens. It
/// dries back from its tip: the thorn lengthens from nothing and bears no leaf.
pub(super) fn point(traits: &Traits, sh: &Shoot, chain: &mut Vec<Joint>) {
    let last = chain.len() - 1;
    // A shoot that gave way to a pair of forks has no end of its own.
    if sh.hard <= 0. || last == 0 || chain[last].forks > 0 {
        return;
    }
    let (from, mut tip) = (chain[last - 1], chain[last]);
    let whole = norm(sub(tip.at, from.at));
    let bare = (sh.hard * traits.thorn_length).min(whole);
    let foot = 1. - bare / whole;
    let mut below = Joint {
        at: add(from.at, scale(tip.dir, foot * whole)),
        radius: from.radius + (tip.radius - from.radius) * foot,
        bears: tip.bears * foot,
        along: from.along + (tip.along - from.along) * foot,
        bud: [0.; 3],
        ..tip
    };
    tip.radius += sh.hard * (POINT - tip.radius);
    // Its bud no longer turns the end: a thorn is straight.
    if tip.bud != [0.; 3] {
        let straight = add(scale(tip.bud, 1. - sh.hard), scale(tip.dir, sh.hard));
        tip.bud = unit_or(straight, tip.dir);
    }
    if bare < SLIVER_M {
        below.at = tip.at;
        (below.radius, below.along, below.bud) = (tip.radius, tip.along, tip.bud);
        chain[last] = below;
    } else {
        tip.bears = 0.;
        if whole - bare < SLIVER_M {
            chain.pop();
        } else {
            chain[last] = below;
        }
        chain.push(tip);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        pipeline::{skeleton, GrowInput},
        presets::{Family, Preset},
        tree::{BudFate, Node, NodeKind, Tree},
    };
    use std::collections::HashSet;

    fn shrub(hardening: f64) -> Family {
        let mut f = Preset::EuropeanBeech.parameters();
        f.age = 8.;
        let t = &mut f.traits.form;
        t.height_scale = 4.;
        t.shoot_max_m = 0.3;
        t.shoot_hardening = hardening;
        f
    }

    fn grown(f: &Family) -> Tree {
        skeleton(GrowInput::of(f).unwrap()).unwrap().tree
    }

    /// The shoots of a tree, its points, their bare wood and all the wood of
    /// its twigs, in metres.
    struct Twigs {
        shoots: usize,
        points: usize,
        bare: f64,
        wood: f64,
    }

    fn twigs(tree: &Tree) -> Twigs {
        let mut out = Twigs {
            shoots: 0,
            points: 0,
            bare: 0.,
            wood: 0.,
        };
        let carried = tree.carried.as_ref().unwrap();
        let spans = carried.bearers.iter().flat_map(|b| &b.spans);
        let leafy: HashSet<u32> = spans.map(|s| s.node).collect();
        let side = |n: &&Node| n.shoot.bud_fate == BudFate::Lateral;
        let forked: HashSet<u32> = tree
            .nodes
            .iter()
            .filter(side)
            .filter_map(|n| n.parent)
            .collect();
        for (i, n) in tree.nodes.iter().enumerate() {
            if n.kind != NodeKind::Twig {
                continue;
            }
            out.shoots += usize::from(n.shoot.bud_fate == BudFate::Lateral);
            out.wood += tree.grown[i];
            // No living tip is this thin.
            if n.radius < 0.000_29 {
                let i = i as u32;
                assert!(!forked.contains(&i), "a shoot leaves the thorn {i}");
                assert!(!leafy.contains(&i), "the thorn {i} bears leaf");
                out.points += 1;
                out.bare += tree.grown[i as usize];
            }
        }
        out
    }

    #[test]
    fn at_nought_a_thorn_s_length_changes_nothing() {
        let mut f = shrub(0.);
        let plain = grown(&f);
        f.traits.form.thorn_length = 0.2;
        let other = grown(&f);
        assert!(plain.nodes == other.nodes);
        assert_eq!(twigs(&plain).points, 0);
    }

    #[test]
    fn a_short_shoot_hardens_before_a_long_one() {
        let mut t = shrub(0.4).traits.to_traits();
        t.thorn_length = 0.02;
        let hard = [0.02, 0.05, 0.1, 0.5].map(|len| t.hardens(len));
        assert!(hard.windows(2).all(|w| w[0] >= w[1]), "{hard:?}");
        assert!(hard[0] > 0. && hard[3] == 0., "{hard:?}");
        for len in [0.01, 0.1, 1., 3.] {
            t.shoot_hardening = 1.;
            assert_eq!(t.hardens(len), 1.);
            assert!(t.stopped(len) < len.min(STOPS_AT * t.thorn_length));
            t.shoot_hardening = 0.;
            assert_eq!(t.stopped(len), len);
        }
    }

    #[test]
    fn shoots_harden_by_degree_and_none_is_added() {
        let whole = twigs(&grown(&shrub(0.)));
        let mut points = 0;
        for tenth in 1..=10 {
            let row = f64::from(tenth) / 10.;
            let now = twigs(&grown(&shrub(row)));
            assert!(now.points >= points, "{row}: fewer points");
            assert!(now.shoots <= whole.shoots, "{row}: more shoots");
            assert!(now.wood <= whole.wood * 1.01, "{row}: more wood");
            points = now.points;
            // Next to it on the row stands almost the same plant.
            let near = twigs(&grown(&shrub(row - 1e-4)));
            for (a, b) in [(now.bare, near.bare), (now.wood, near.wood)] {
                assert!((a - b).abs() < 0.005 * whole.wood, "{row}: {a} after {b}");
            }
        }
        assert!(points * 3 > whole.shoots, "{points} of {}", whole.shoots);
    }
}
