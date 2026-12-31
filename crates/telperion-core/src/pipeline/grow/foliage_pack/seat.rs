//! The joint of its shoot a leaf stands at.
use crate::math::{Transcendental, Vec3};
use crate::pipeline::surface::{distances, twig_joint::Shoot, Paths};
use crate::tree::{NodeKind, Tree};
use crate::Result;
use std::ops::Range;

/// `side` turned about the wood along `tangent` by `turn`.
pub(super) fn about(side: Vec3, tangent: Vec3, turn: f64) -> Vec3 {
    if turn == 0. {
        return side;
    }
    let (sin, cos) = turn.sin_cos_fixed();
    let across = tangent.cross(side);
    let on = tangent * tangent.dot(side);
    on + (side - on) * cos + across * sin
}

/// Which way round a joint its leaves turn, and how far, from 1 to -1: the way
/// the leaves of a species go that stand `spiral` from one to the next. The
/// other way would undo their own turn, and they would lie on each other. Leaves
/// half a turn apart stand across from each other without it, so there one way
/// passes into the other.
pub(super) fn hand(spiral: f64) -> f64 {
    use std::f64::consts::{FRAC_PI_6, PI};
    ((PI - spiral) / FRAC_PI_6).clamp(-1., 1.)
}

/// How far a leaf turns at a joint that has `before` leaves.
fn onward(before: u32, hand: f64) -> f64 {
    -hand * f64::from(before) * super::TURN
}

/// The joints of a tree's shoots, each shoot being a run of wood as it is
/// drawn.
pub(super) struct Seats<'a> {
    tree: &'a Tree,
    /// Each node's way from the root; empty where no leaf moves.
    along: Vec<f64>,
    paths: Option<Paths>,
    /// How far a leaf goes to its joint.
    share: f64,
    hand: f64,
}

/// The leaves a short shoot bears together. A joint takes so many past what
/// the arrangement sets there, until
/// `.flow/specs/open/buds-that-stay-short-carry-a-tree-s-inner-leaves.md`
/// gives them shoots of their own.
const TUFT: u32 = 2;

/// The joints of the shoots a limb's leaves were asked for on, and how many
/// leaves each bears so far.
#[derive(Default)]
pub(super) struct Rows {
    joints: Vec<(f64, u32)>,
    /// The shoots, each with its share of `joints`, and of one a saw went through
    /// how many of its nodes stand as they did and the places past them.
    of: Vec<(usize, Range<usize>, usize, Vec<(Vec3, f64)>)>,
    /// The shoot and the place of the last leaf, whether its joint had room and
    /// how many leaves that had before it, where that leaf still waits for the
    /// other of its pair: the two stand together.
    alone: Option<(usize, f64, bool, u32)>,
    /// The nodes the limb's own wood ends at: its leaves stand at joints of that,
    /// never of the wood it goes on from, which a saw may leave without it.
    own: Vec<usize>,
}

impl Rows {
    pub fn on(own: impl Iterator<Item = u32>) -> Self {
        let own = own.map(|node| node as usize).collect();
        Self {
            own,
            ..Self::default()
        }
    }
}

/// Where a leaf stands: its node, its place, and how far it turns about the
/// wood on the way there.
pub(super) struct Seat {
    pub node: u32,
    pub at: Vec3,
    pub turn: f64,
    /// Whether that is at a joint.
    pub joint: bool,
}

impl<'a> Seats<'a> {
    pub fn of(tree: &'a Tree, share: f64, hand: f64) -> Result<Self> {
        let moves = tree.joints.high > 0. && share > 0.;
        let (along, paths) = match moves {
            true => (distances(tree)?, Some(Paths::of(tree)?)),
            false => (Vec::new(), None),
        };
        Ok(Self {
            tree,
            along,
            paths,
            share,
            hand,
        })
    }

    /// Whether leaves stand at joints here.
    pub fn joined(&self) -> bool {
        self.paths.is_some()
    }

    /// Where a leaf set at `p` on the span that ends at `node` stands, or none
    /// where a cut took that: at the nearest joint of its shoot, or where it was
    /// set if that joint is full. Those that come together stand round their
    /// joint one after another. A flower takes no room of a leaf's.
    pub fn seat(&self, rows: &mut Rows, node: u32, p: Vec3, leaf: bool) -> Option<Seat> {
        let own = Seat {
            node,
            at: p,
            turn: 0.,
            joint: false,
        };
        let Some(paths) = &self.paths else {
            return Some(own);
        };
        let nodes = &self.tree.nodes;
        let end = node as usize;
        let from = nodes[end].parent.unwrap() as usize;
        let way = nodes[end].position - nodes[from].position;
        let share = (p - nodes[from].position).dot(way) / way.length_squared().max(1e-18);
        let along = self.along[from] + share.max(0.) * (self.along[end] - self.along[from]);
        let run = paths.run_of(end);
        let path = paths.path(run);
        let known = rows.of.iter().rposition(|row| row.0 == run);
        let known = known.unwrap_or_else(|| {
            self.set_out(rows, run, path);
            rows.of.len() - 1
        });
        let line = (rows.of[known].2, &*rows.of[known].3);
        let joints = &mut rows.joints[rows.of[known].1.clone()];
        if joints.is_empty() {
            return Some(own);
        }
        // Each joint has the wood half-way to the next on either side.
        let past = joints
            .partition_point(|j| j.0 < along)
            .min(joints.len() - 1);
        let k = past - usize::from(past > 0 && 2. * along < joints[past - 1].0 + joints[past].0);
        let set = 1 + self.tree.joints.paired.round() as u32;
        let mate = rows.alone;
        let mate = mate.filter(|last| last.0 == run && (last.1 - along).abs() < 1e-9);
        let (room, before) = mate.map_or((joints[k].1 < set + TUFT, joints[k].1), |l| (l.2, l.3));
        if leaf {
            joints[k].1 += u32::from(room);
            rows.alone = mate.is_none().then_some((run, along, room, before));
        }
        if !room {
            return Some(own);
        }
        let at = joints[k].0;
        let b = path.partition_point(|&n| self.along[n] < at).max(1);
        if b == path.len() {
            return None;
        }
        Some(Seat {
            node: if self.share > 0.5 {
                path[b] as u32
            } else {
                node
            },
            at: p.lerp(self.on(path, line, at), self.share),
            turn: onward(before, self.hand) * self.share,
            joint: true,
        })
    }

    /// The place `along` the shoot through `path`, whose nodes past the first
    /// `stand` a saw left elsewhere than the places `were`. It lies on the wood
    /// as that is drawn, whose bends `surface::frames` eases from one straight
    /// internode into the next.
    fn on(&self, path: &[usize], (stand, were): (usize, &[(Vec3, f64)]), along: f64) -> Vec3 {
        let (nodes, last) = (&self.tree.nodes, stand + were.len() - 1);
        let place = |k: usize| match k < stand {
            true => (nodes[path[k]].position, self.along[path[k]]),
            false => were[k - stand],
        };
        // Past the cut a twig goes on in straight internodes, and a limb in none.
        let twig = nodes[path[path.len() - 1]].kind == NodeKind::Twig;
        let straight = |k: usize| match (path.get(k), &self.paths) {
            (Some(&node), Some(paths)) => paths.is_straight(node),
            _ => twig,
        };
        let way = |k: usize| place(k).0 - place(k - 1).0;
        let tangent = |k: usize| {
            let on = match k {
                0 => way(1),
                k if k == last || straight(k) => way(k),
                k if straight(k + 1) => way(k + 1),
                k => {
                    let (before, after) = (way(k), way(k + 1));
                    before.normalized() * after.length() + after.normalized() * before.length()
                }
            };
            on.normalized()
        };
        let b = (1..last).find(|&k| place(k).1 >= along).unwrap_or(last);
        let [(from, start), (_, end)] = [b - 1, b].map(place);
        let t = ((along - start) / (end - start).max(1e-9)).clamp(0., 1.);
        let bow = (tangent(b - 1) * (1. - t) - tangent(b) * t) * way(b).length();
        from + way(b) * (t * t * (3. - 2. * t)) + bow * (t * (1. - t))
    }

    /// Finds the joints of the shoot through `path` that stand clear of its
    /// bearer. A twig a saw went through has them where it had them.
    fn set_out(&self, rows: &mut Rows, run: usize, path: &[usize]) {
        let (tree, [foot, last]) = (self.tree, [path[0], path[path.len() - 1]]);
        let met = tree.onward.binary_search_by_key(&(last as u32), |o| o.node);
        let met = met.ok().map(|at| &tree.onward[at]);
        let stand = met.map_or(path.len(), |o| {
            path.partition_point(|&n| n < o.from as usize)
        });
        let mut end = (
            tree.nodes[path[stand - 1]].position,
            self.along[path[stand - 1]],
        );
        let were = met.map_or(&[][..], |o| &o.joints).iter().map(|&p| {
            end = (p, end.1 + p.distance(end.0));
            end
        });
        let were: Vec<_> = were.collect();
        // Where the saw took more than is known, its joints go on.
        let known = !tree.nodes[last].cut || met.is_some();
        let past = if known { 0. } else { tree.joints.year };
        let shoot = Shoot {
            foot: self.along[foot],
            end: were.last().map_or(self.along[last], |w| w.1) + past,
            whole: known,
        };
        let hidden = tree.nodes[foot].radius.min(0.8 * (shoot.end - shoot.foot));
        let first = rows.joints.len();
        let own = rows.own.iter().filter(|n| path.binary_search(n).is_ok());
        let own = own.map(|&n| self.along[tree.nodes[n].parent.unwrap() as usize]);
        let own = own.reduce(f64::min).unwrap_or(0.);
        let from = (shoot.foot + hidden).max(own);
        tree.joints.between(shoot, from, shoot.end, &mut |j| {
            if !j.ring {
                rows.joints.push((j.at, 0));
            }
        });
        rows.of.push((run, first..rows.joints.len(), stand, were));
    }
}

#[cfg(test)]
#[path = "seat_tests.rs"]
mod tests;
