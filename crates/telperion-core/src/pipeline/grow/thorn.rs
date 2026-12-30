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

/// Whether the limb that begins at node `first` stands on the end `tip` of
/// the one that bears it.
fn on_tip(tree: &Tree, first: u32, tip: u32) -> bool {
    tree.nodes
        .get(first as usize)
        .is_some_and(|n| n.parent == Some(tip))
}

/// The point at the end of a limb.
#[derive(Clone, Copy, Default)]
struct LimbThorn {
    hard: f64,
    /// The length of the axis it ends, in metres.
    axis: f64,
}

impl LimbThorn {
    /// The point once its bud has grown the share `grown` of a year's `length`
    /// on: the bud takes it along, and it turns by degree into that year's own.
    fn grown_on(self, traits: &Traits, length: f64, grown: f64) -> Self {
        Self {
            hard: self.hard + (traits.hardens(length) - self.hard) * grown,
            axis: self.axis + length * grown,
        }
    }

    /// Its length in metres: no longer than the axis.
    fn length(self, traits: &Traits) -> f64 {
        (self.hard * traits.thorn_length).min(self.axis)
    }
}

/// Lays the thorn each limb runs out in, as far as it hardened, where no
/// limb grows on from its last node: the tips `seg_nodes` of the limbs drawn as `spans`.
#[allow(clippy::too_many_arguments)]
pub(super) fn end_limbs(
    arena: &Arena,
    pose: &SaggedPose,
    (first_nodes, seg_nodes): (&[u32], &[u32]),
    (spans, floor): (&[Option<SegSpan>], f64),
    traits: &Traits,
    laid: &mut Laid,
    shears: &mut Option<Shears>,
    ended: &mut Vec<(u32, TwigEnd)>,
    tree: &mut Tree,
) -> Result<()> {
    let free = free_ends(tree);
    let mut thorns: Vec<LimbThorn> = Vec::with_capacity(arena.segs.len());
    for (i, s) in arena.segs.iter().enumerate() {
        let grown = spans[i].map_or(1., |span| norm(sub(span.p1, span.p0)) / s.length);
        let from = arena.segs.get(s.parent as usize).filter(|parent| {
            // Its own bud carries a limb's axis on, or the side bud at its very
            // tip that takes over, however little that has grown yet.
            s.key == continuation_key(parent.key, s.birth_year)
                || on_tip(tree, first_nodes[i], seg_nodes[s.parent as usize])
        });
        let from = from.map_or(LimbThorn::default(), |_| thorns[s.parent as usize]);
        let thorn = from.grown_on(traits, s.length, grown.min(1.));
        thorns.push(thorn);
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
        let (hard, long) = (thorn.hard, thorn.length(traits));
        if floor > radius {
            continue;
        }
        if long < SLIVER_M {
            // It has hardly grown: its own end is the point.
            tree.nodes[last as usize].radius = sharpened(radius, hard);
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
            hidden: 0.0,
            held: arena.seg_twig_ends(i),
            shears: shears.as_mut(),
            ended: &mut *ended,
            turn: None,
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

#[cfg(all(test, feature = "geometry"))]
#[path = "thorn_tests.rs"]
mod tests;
