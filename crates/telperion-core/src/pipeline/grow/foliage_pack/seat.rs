//! The joint of its shoot a leaf stands at.
use crate::math::{Transcendental, Vec3};
use crate::pipeline::surface::{distances, twig_joint::Shoot, Paths};
use crate::tree::Tree;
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

/// The joints of a tree's shoots, each shoot being a run of wood as it is
/// drawn.
pub(super) struct Seats<'a> {
    tree: &'a Tree,
    /// Each node's way from the root; empty where no leaf moves.
    along: Vec<f64>,
    paths: Option<Paths>,
    /// How far a leaf goes to its joint.
    share: f64,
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
    /// The shoots, each with its share of `joints`.
    of: Vec<(usize, Range<usize>)>,
    /// The shoot and the place of the last leaf, and whether its joint had
    /// room, where that leaf still waits for the other of its pair: the two
    /// stand together.
    alone: Option<(usize, f64, bool)>,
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
    pub fn of(tree: &'a Tree, share: f64) -> Result<Self> {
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
        })
    }

    /// Whether leaves stand at joints here.
    pub fn joined(&self) -> bool {
        self.paths.is_some()
    }

    /// Where a leaf set at `p` on the span that ends at `node` stands, or none
    /// where a cut took that: at the nearest joint of its shoot, or where it was
    /// set if that joint is full. Those that come together stand round their
    /// joint as they stood along the wood. A flower takes no room of a leaf's.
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
        let room = mate.map_or(joints[k].1 < set + TUFT, |last| last.2);
        if leaf {
            joints[k].1 += u32::from(room);
            rows.alone = mate.is_none().then_some((run, along, room));
        }
        if !room {
            return Some(own);
        }
        let at = joints[k].0;
        let half = |other: usize| 0.5 * (at + joints[other].0);
        let low = if k > 0 {
            half(k - 1)
        } else {
            self.along[path[0]]
        };
        let high = if k + 1 < joints.len() {
            half(k + 1)
        } else {
            at + self.tree.joints.apart
        };
        let turn = ((along - low) / (high - low).max(1e-9)).clamp(0., 1.);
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
            at: p.lerp(self.on(path, b, at), self.share),
            turn: turn * std::f64::consts::TAU * self.share,
            joint: true,
        })
    }

    /// The place `along` the shoot through `path`, on its way to node `b` of
    /// it. Between two straight internodes the wood is drawn as a bend.
    fn on(&self, path: &[usize], b: usize, along: f64) -> Vec3 {
        let nodes = &self.tree.nodes;
        let [from, to] = [path[b - 1], path[b]].map(|n| nodes[n].position);
        let long = self.along[path[b]] - self.along[path[b - 1]];
        let t = ((along - self.along[path[b - 1]]) / long.max(1e-9)).clamp(0., 1.);
        let straight = self.paths.as_ref().is_some_and(|p| p.is_straight(path[b]));
        if straight || b < 2 || b + 1 == path.len() {
            return from.lerp(to, t);
        }
        let way = to - from;
        let into = (from - nodes[path[b - 2]].position).normalized();
        let out = (nodes[path[b + 1]].position - to).normalized();
        let bow = (into * (1. - t) - out * t) * way.length();
        from + way * (t * t * (3. - 2. * t)) + bow * (t * (1. - t))
    }

    /// Finds the joints of the shoot through `path` that stand clear of its
    /// bearer. A twig a saw went through has them where it had them.
    fn set_out(&self, rows: &mut Rows, run: usize, path: &[usize]) {
        let (tree, [foot, last]) = (self.tree, [path[0], path[path.len() - 1]]);
        let past = tree.past.binary_search_by_key(&(last as u32), |p| p.0);
        let past = past.map_or(0., |at| tree.past[at].1[2]);
        // Where the saw took more than is known, its joints go on.
        let known = !tree.nodes[last].cut || past > 0.;
        let past = if known { past } else { tree.joints.year };
        let shoot = Shoot {
            foot: self.along[foot],
            end: self.along[last] + past,
            whole: known,
        };
        let hidden = tree.nodes[foot].radius.min(0.8 * (shoot.end - shoot.foot));
        let first = rows.joints.len();
        let from = shoot.foot + hidden;
        tree.joints.between(shoot, from, shoot.end, &mut |j| {
            if !j.ring {
                rows.joints.push((j.at, 0));
            }
        });
        rows.of.push((run, first..rows.joints.len()));
    }
}

#[cfg(test)]
#[path = "seat_tests.rs"]
mod tests;
