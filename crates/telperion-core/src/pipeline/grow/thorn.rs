//! A shoot that hardens. Its bud gives up, so it stops short, and its last
//! stretch turns to bare wood that ends in a point: a blackthorn's side shoots,
//! a sea buckthorn's twig ends. It is the shoot's own wood, so it adds no run,
//! bends and is cut with its twig, and goes when the twig does. The end of a
//! limb runs out in a thorn too, which its bud takes along as it grows on.
use super::arena::Arena;
use super::propose::continuation_key;
use super::rng::{add, key_mix, norm, scale, sub, unit_or, V3};
use super::sag::SaggedPose;
use super::traits::Traits;
use super::trim::{Shears, Stops, TwigEnd};
use super::twigs::{push_twig_chain, to_zup, Joint, Laid, SegSpan, Shoot};
use crate::pipeline::SLIVER_M;
use crate::tree::{BudFate, NodeKind, Tree};
use crate::Result;

const TAG_THORN: u64 = 0x5448_4F52;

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

/// How much of the living end is left once it is `hard`: it is straight and
/// comes to a point before it has dried far back, so stout wood never ends blunt.
fn soft(hard: f64) -> f64 {
    let left = 1. - hard;
    left * left * left
}

/// How thin the end of a shoot `radius` thick is once it is `hard`.
fn sharpened(radius: f64, hard: f64) -> f64 {
    POINT + (radius - POINT) * soft(hard)
}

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

/// The bare, dry end of a shoot.
#[derive(Clone, Copy)]
pub(super) struct Thorn {
    /// Its length, in metres.
    pub length: f64,
    /// The radius it ends at.
    point: f64,
    /// How much of the living end is left (`soft`).
    pub soft: f64,
}

/// Gives the laid `chain` its thorn, as far as `sh` hardens. Its joints stay
/// where they are.
pub(super) fn point(traits: &Traits, sh: &Shoot, chain: &mut [Joint]) {
    let Some((tip, before)) = chain.split_last_mut() else {
        return;
    };
    // A shoot that gave way to a pair of forks has no end of its own.
    if sh.hard > 0. && !before.is_empty() && tip.forks == 0 {
        tip.thorn = Some(Thorn {
            length: sh.hard * traits.thorn_length,
            point: sharpened(tip.radius, sh.hard),
            soft: soft(sh.hard),
        });
    }
}

/// What a thorn leaves of the internode it ends.
pub(super) struct Dried {
    /// The metres of it that are bare.
    pub bare: f64,
    /// The share of its leaves that is left.
    pub leafy: f64,
}

impl Default for Dried {
    fn default() -> Self {
        Self {
            bare: 0.,
            leafy: 1.,
        }
    }
}

/// Dries the end of a shoot back from its tip. `ends` are the nodes it is laid
/// with after `from`, where it comes out of the bend at `joint`: the tip, or
/// the bend of its bud, which then dries first.
pub(super) fn dry_back(
    thorn: Thorn,
    joint: V3,
    from: (V3, f64),
    ends: &mut Vec<(V3, f64, V3)>,
) -> Dried {
    let straight = norm(sub(ends[0].0, from.0));
    let bend: f64 = ends[1..].iter().map(|e| norm(sub(e.0, ends[0].0))).sum();
    let bare = thorn.length.min(straight + bend);
    let turned = norm(sub(from.0, joint));
    let mut leafy = 1. - bare / (turned + straight + bend);
    let back = bare - bend;
    if back >= SLIVER_M || (back > 0. && ends.len() > 1) {
        let (at, radius, dir) = ends[0];
        if ends.len() > 1 {
            ends.remove(0);
        }
        let foot = 1. - back / straight;
        if foot * straight >= SLIVER_M {
            let way = scale(sub(at, from.0), foot);
            let radius = from.1 + (radius - from.1) * foot;
            ends.insert(0, (add(from.0, way), radius, dir));
        } else {
            leafy = 0.;
        }
    }
    if let Some(tip) = ends.last_mut() {
        tip.1 = thorn.point;
    }
    Dried { bare, leafy }
}

/// The share of a straight twig `length` long that is leafy under its thorn.
pub(super) fn leafy(traits: &Traits, hard: f64, length: f64) -> f64 {
    1. - (hard * traits.thorn_length / length).min(1.)
}

/// The wood no limb grows on from, by node: where limbs may end in thorns. A
/// twig there stands on its limb's end, and does not carry it on.
fn free_ends(tree: &Tree) -> Vec<bool> {
    let mut free: Vec<bool> = tree.nodes.iter().map(|n| !n.cut).collect();
    for node in tree.nodes.iter().filter(|n| n.kind != NodeKind::Twig) {
        if let Some(bearer) = node.parent {
            free[bearer as usize] = false;
        }
    }
    free
}

/// Lays the thorn each limb runs out in, as far as it hardened, where no
/// limb grows on from its last node: the tips `seg_nodes` of the limbs drawn as `spans`.
#[allow(clippy::too_many_arguments)]
pub(super) fn end_limbs(
    arena: &Arena,
    pose: &SaggedPose,
    (seg_nodes, spans, floor): (&[u32], &[Option<SegSpan>], f64),
    traits: &Traits,
    laid: &mut Laid,
    shears: &mut Option<Shears>,
    ended: &mut Vec<(u32, TwigEnd)>,
    tree: &mut Tree,
) -> Result<()> {
    let free = free_ends(tree);
    let mut hardened = Vec::with_capacity(arena.segs.len());
    for (i, s) in arena.segs.iter().enumerate() {
        let grown = spans[i].map_or(1., |span| norm(sub(span.p1, span.p0)) / s.length);
        // The bud of a limb's end takes its point along as it grows on.
        let from = arena.segs.get(s.parent as usize).map_or(0., |parent| {
            let on = s.key == continuation_key(parent.key, s.birth_year);
            f64::from(on) * hardened[s.parent as usize]
        });
        let hard = from + (traits.hardens(s.length) - from) * grown.min(1.);
        hardened.push(hard);
        let last = seg_nodes[i];
        let skipped = shears.as_ref().is_some_and(|s| !s.limbs[i]);
        if skipped || free.get(last as usize) != Some(&true) {
            continue;
        }
        let node = &tree.nodes[last as usize];
        let (radius, position) = (node.radius, node.position);
        let before = node
            .parent
            .map_or(position, |p| tree.nodes[p as usize].position);
        let dir = unit_or(to_zup(position - before), pose.headings[i]);
        let long = (hard * traits.thorn_length).min(s.length);
        if long < SLIVER_M || floor > radius {
            continue;
        }
        let key = key_mix(s.key, TAG_THORN, 0, 0);
        let foot = Joint {
            at: to_zup(position),
            radius,
            dir,
            bears: 0.,
            along: 0.,
            forks: 0,
            pair_amp: 0.,
            out: [0.; 3],
            bud: [0.; 3],
            thorn: None,
            key,
        };
        let point = Joint {
            at: add(foot.at, scale(dir, long)),
            radius: sharpened(radius, hard),
            along: 1.,
            ..foot
        };
        let mut stops = Stops {
            traits,
            seg: i as u32,
            foot: last,
            held: arena.seg_twig_ends(i),
            shears: shears.as_mut(),
            ended: &mut *ended,
        };
        let first = tree.nodes.len();
        let seats = &mut laid.seats;
        let bare = &mut Vec::new();
        let bends = (0.0, 0.0);
        let sd = pose.sides[i];
        push_twig_chain(
            tree,
            last,
            &[foot, point],
            sd,
            key,
            0.0,
            bare,
            bends,
            false,
            seats,
            &mut stops,
        )?;
        // It is the limb's own end, not a shoot on it.
        if first < tree.nodes.len() {
            let limb = &tree.nodes[last as usize];
            let (kind, branch, base) = (limb.kind, limb.branch, limb.base_radius);
            let thorn = &mut tree.nodes[first];
            (thorn.kind, thorn.branch, thorn.base_radius) = (kind, branch, base);
            thorn.shoot.bud_fate = BudFate::Terminal;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::super::twigs::bend;
    use super::*;
    use crate::{
        mesh::GrowthSession,
        pipeline::{skeleton, GrowInput},
        presets::{Family, Preset},
        tree::Node,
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
        let mut pointed = 0.;
        for tenth in 1..=10 {
            let row = f64::from(tenth) / 10.;
            let now = twigs(&grown(&shrub(row)));
            let share = now.points as f64 / now.shoots as f64;
            assert!(share >= pointed, "{row}: {share} pointed after {pointed}");
            assert!(now.shoots <= whole.shoots, "{row}: more shoots");
            assert!(now.wood <= whole.wood * 1.01, "{row}: more wood");
            pointed = share;
            // Next to it on the row stands almost the same plant.
            let near = twigs(&grown(&shrub(row - 1e-4)));
            for (a, b) in [(now.bare, near.bare), (now.wood, near.wood)] {
                assert!((a - b).abs() < 0.005 * whole.wood, "{row}: {a} after {b}");
            }
        }
        assert!(pointed > 0.9, "{pointed} pointed at the most");
    }

    /// The end of a limb is a shoot too: no stout one is left as if sawn, and
    /// the wood it ends in is no run of its own.
    #[test]
    fn a_limb_ends_in_a_point_at_every_thickness() {
        let blunt = |row: f64| {
            let tree = grown(&shrub(row));
            let limbs = tree.nodes.iter().filter(|n| n.kind != NodeKind::Twig);
            let on: HashSet<u32> = limbs.filter_map(|n| n.parent).collect();
            let ends = tree.nodes.iter().enumerate();
            let ends = ends.filter(|(i, n)| n.kind != NodeKind::Twig && !on.contains(&(*i as u32)));
            (ends.filter(|(_, n)| n.radius > 0.000_29).count(), tree)
        };
        let ((ends, _), (left, tree)) = (blunt(0.), blunt(1.));
        assert!(ends > 0 && left == 0, "{left} of {ends} limbs end blunt");
        let runs = |f: &Family| {
            let mut session = GrowthSession::begin(f.clone()).unwrap();
            session.grow_to(8.).unwrap();
            session.drawn_growth(8.).unwrap().curve.runs.len()
        };
        let (plain, thorny) = (runs(&shrub(0.)), runs(&shrub(1.)));
        assert!(thorny <= plain, "{thorny} runs after {plain}");
        let thinnest = tree.nodes.iter().map(|n| n.radius).fold(1., f64::min);
        assert_eq!(thinnest, POINT);
        let half = sharpened(0.004, 0.5);
        assert!(half < 0.004 / 7., "{half} half way");
    }

    /// A leading shoot that grows on takes its point along: played through a
    /// year it neither blinks blunt nor draws back.
    #[test]
    fn a_living_point_moves_on_with_its_shoot() {
        let mut session = GrowthSession::begin(shrub(1.)).unwrap();
        session.grow_to(7.).unwrap();
        let tip = |session: &GrowthSession, at: f64| {
            let curve = session.drawn_growth(at).unwrap().curve;
            let trunk = curve.runs[0];
            *curve.points[..(trunk.first + trunk.count) as usize]
                .last()
                .unwrap()
        };
        let mut before = tip(&session, 7.);
        session.grow_to(8.).unwrap();
        for tenth in 0..=10 {
            let now = tip(&session, 7.001 + 0.0999 * f64::from(tenth));
            assert!(now.radius < 0.000_1, "{tenth}: {} m thick", now.radius);
            assert!(now.centre.y >= before.centre.y, "{tenth}: draws back");
            before = now;
        }
    }

    type End = (V3, f64, V3);

    /// The radius and the place of the wood `at` metres on through `ends`.
    fn along(from: (V3, f64), ends: &[End], mut at: f64) -> (V3, f64) {
        let mut before = from;
        for &(to, radius, _) in ends {
            let step = norm(sub(to, before.0));
            if at <= step {
                let share = at / step;
                let place = add(before.0, scale(sub(to, before.0), share));
                return (place, before.1 + (radius - before.1) * share);
            }
            at -= step;
            before = (to, radius);
        }
        before
    }

    /// The end dries back by degree, and its tip stays where it is: whether
    /// the shoot ends straight or its bud bends it, from no thorn to one longer
    /// than the shoot.
    #[test]
    fn a_shoot_dries_back_by_degree_and_keeps_its_shape() {
        let up = [0., 0., 1.];
        let from = ([0.; 3], 0.001);
        let straight = vec![([0., 0., 0.05], 0.0006, up)];
        let bent = vec![
            ([0., 0., 0.04], 0.0007, up),
            ([0.004, 0., 0.049], 0.0006, [0.6, 0., 0.8]),
        ];
        for whole in [straight, bent] {
            let mut before = (whole.clone(), 1.);
            for step in 1..=6000 {
                let hard = f64::from(step) / 6000.;
                let thorn = Thorn {
                    length: hard * 0.06,
                    point: sharpened(0.0006, hard),
                    soft: soft(hard),
                };
                let mut ends = whole.clone();
                let Dried { bare, leafy } = dry_back(thorn, from.0, from, &mut ends);
                assert_eq!(ends.last().unwrap().0, whole.last().unwrap().0);
                assert!(bare <= 0.051 && ends.len() <= 2);
                // The leaves go by the metre that is not bare.
                let length = whole
                    .iter()
                    .fold((from.0, 0.), |(at, sum), e| (e.0, sum + norm(sub(e.0, at))));
                let left = 1. - bare / length.1;
                assert!((leafy - left).abs() < 0.003);
                assert!((leafy - before.1).abs() < 0.005, "{hard}: {leafy} leafy");
                for share in 0..=20 {
                    let at = f64::from(share) * 0.0025;
                    let (a, b) = (along(from, &ends, at), along(from, &before.0, at));
                    let moved = norm(sub(a.0, b.0));
                    assert!(moved < 1e-4, "{hard}: moves {moved} m at {at} m");
                    let thinner = (a.1 - b.1).abs();
                    assert!(thinner < 2e-5, "{hard}: {thinner} m thinner at {at} m");
                }
                before = (ends, leafy);
            }
            assert_eq!(before.1, 0.);
        }
    }

    /// So does a shoot of several internodes: the bend below its thorn tightens
    /// as the leafy wood it turns into gets short.
    #[test]
    fn the_bend_below_a_thorn_goes_by_degree() {
        let joint = |at: V3, dir: V3, radius| Joint {
            at,
            radius,
            dir,
            bears: 1.,
            along: 1.,
            forks: 0,
            pair_amp: 0.,
            out: [0.; 3],
            bud: [0.; 3],
            thorn: None,
            key: 0,
        };
        let (up, on) = ([0., 0., 1.], [0.28, 0., 0.96]);
        let mut chain = [
            joint([0.; 3], up, 0.001),
            joint([0., 0., 0.03], up, 0.0008),
            joint(add([0., 0., 0.03], scale(on, 0.03)), on, 0.0006),
        ];
        let mut before: Option<(Vec<End>, f64)> = None;
        for step in 0..=6000 {
            let hard = f64::from(step) / 6000.;
            let thorn = Thorn {
                length: hard * 0.04,
                point: sharpened(0.0006, hard),
                soft: soft(hard),
            };
            chain[2].thorn = (step > 0).then_some(thorn);
            let (mut nodes, mut ends) = (Vec::new(), vec![(chain[2].at, 0.0006, on)]);
            bend(&chain, 1, 0.3, 1., &mut nodes);
            let &(at, radius, _) = nodes.last().unwrap();
            let mut leafy = 1.;
            if step > 0 {
                leafy = dry_back(thorn, chain[1].at, (at, radius), &mut ends).leafy;
            }
            nodes.append(&mut ends);
            if let Some((was, leaves)) = before {
                assert!(
                    (leafy - leaves).abs() < 0.01,
                    "{hard}: {leafy} after {leaves}"
                );
                for share in 0..=20 {
                    let at = f64::from(share) * 0.0029;
                    let foot = (chain[0].at, chain[0].radius);
                    let (a, b) = (along(foot, &nodes, at), along(foot, &was, at));
                    let moved = norm(sub(a.0, b.0));
                    assert!(moved < 1e-4, "{hard}: moves {moved} m at {at} m");
                    let thinner = (a.1 - b.1).abs();
                    assert!(thinner < 2e-5, "{hard}: {thinner} m thinner at {at} m");
                }
            }
            before = Some((nodes, leafy));
        }
        assert_eq!(before.unwrap().1, 0.);
    }

    /// Below the detail floor a shoot bears as much as above it.
    #[test]
    fn a_chord_is_as_bare_as_the_shoot_it_stands_for() {
        let mut traits = shrub(1.).traits.to_traits();
        traits.thorn_length = 0.02;
        for (hard, length) in [(0.3, 0.05), (1., 0.05), (1., 0.01)] {
            let thorn = Thorn {
                length: hard * 0.02,
                point: POINT,
                soft: 0.,
            };
            let mut ends = vec![([0., 0., length], 0.001, [0., 0., 1.])];
            let walked = dry_back(thorn, [0.; 3], ([0.; 3], 0.002), &mut ends).leafy;
            assert!((walked - leafy(&traits, hard, length)).abs() < 1e-12);
        }
    }
}
