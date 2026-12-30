//! The joint of its shoot a leaf stands at.
use crate::math::{Transcendental, Vec3};
use crate::pipeline::surface::{distances, twig_joint::Shoot, Paths};
use crate::tree::Tree;
use crate::Result;

/// `side` turned about the wood along `tangent` by `turn`.
pub(super) fn about(side: Vec3, tangent: Vec3, turn: f64) -> Vec3 {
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

/// The joints of the last shoot asked for: its leaves come one after another.
#[derive(Default)]
pub(super) struct Row {
    of: Option<(usize, u32)>,
    joints: Vec<f64>,
    stretch: [f64; 2],
}

/// Where a leaf stands: its node, its place, and how far it turns about the
/// wood on the way there.
pub(super) struct Seat {
    pub node: u32,
    pub at: Vec3,
    pub turn: f64,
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

    /// Where a leaf set at `p` on the span that ends at `node` stands. A
    /// shoot's leaves go round all its joints evenly, in the order they had
    /// along it: a stopgap while it bears more leaves than it has joints, until
    /// `.flow/specs/open/buds-that-stay-short-carry-a-tree-s-inner-leaves.md`.
    /// Those that come together stand round their joint as they stood along
    /// the wood.
    pub fn seat(&self, row: &mut Row, node: u32, p: Vec3) -> Seat {
        let own = Seat {
            node,
            at: p,
            turn: 0.,
        };
        let Some(paths) = &self.paths else {
            return own;
        };
        let nodes = &self.tree.nodes;
        let end = node as usize;
        let from = nodes[end].parent.unwrap() as usize;
        let way = nodes[end].position - nodes[from].position;
        let on = (p - nodes[from].position).dot(way) / way.length_squared().max(1e-18);
        let along = self.along[from] + on.clamp(0., 1.) * (self.along[end] - self.along[from]);
        let run = paths.run_of(end);
        let path = paths.path(run);
        let [foot, last] = [path[0], path[path.len() - 1]];
        let shoot = Shoot {
            foot: self.along[foot],
            end: self.along[last],
            whole: !nodes[last].cut,
        };
        let law = &self.tree.joints;
        let year = law.year(&shoot, along);
        if row.of != Some((run, year)) {
            row.of = Some((run, year));
            row.stretch = law.seats(&shoot, year, nodes[foot].radius, &mut row.joints);
        }
        let [low, high] = row.stretch;
        let on = ((along - low) / (high - low).max(1e-9)).clamp(0., 1.) * row.joints.len() as f64;
        let Some(&joint) = row
            .joints
            .get((on as usize).min(row.joints.len().max(1) - 1))
        else {
            return own;
        };
        let k = path.partition_point(|&n| self.along[n] < joint);
        let k = k.clamp(1, path.len() - 1);
        let [a, b] = [path[k - 1], path[k]];
        let t = (joint - self.along[a]) / (self.along[b] - self.along[a]).max(1e-9);
        let at = nodes[a].position.lerp(nodes[b].position, t.clamp(0., 1.));
        Seat {
            node: if self.share > 0.5 { b as u32 } else { node },
            at: p.lerp(at, self.share),
            turn: on.fract() * std::f64::consts::TAU * self.share,
        }
    }
}

#[cfg(test)]
#[path = "seat_tests.rs"]
mod tests;
