//! The joint of its shoot a leaf stands at.
use crate::math::Vec3;
use crate::pipeline::surface::twig_joint;
use crate::tree::Tree;
use crate::Result;

/// A tree's joints, by the way along its wood from the root.
pub(super) struct Joints<'a> {
    tree: &'a Tree,
    /// Each node's way from the root; empty where no leaf moves.
    along: Vec<f64>,
    /// How far a leaf goes to its joint.
    share: f64,
}

impl<'a> Joints<'a> {
    pub fn of(tree: &'a Tree, share: f64) -> Result<Self> {
        let along = match tree.joints > 0. && share > 0. {
            true => crate::pipeline::surface::distances(tree)?,
            false => Vec::new(),
        };
        Ok(Self { tree, along, share })
    }

    /// Where a leaf set at `p` on the span that ends at `node` stands: at the
    /// nearest joint of its shoot. A span too short for one hands its leaf to
    /// the wood before it, and the first of a shoot to its own end.
    pub fn seat(&self, node: u32, p: Vec3) -> Vec3 {
        if self.along.is_empty() {
            return p;
        }
        let nodes = &self.tree.nodes;
        let mut end = node as usize;
        let mut from = nodes[end].parent.unwrap() as usize;
        let way = nodes[end].position - nodes[from].position;
        let on = (p - nodes[from].position).dot(way) / way.length_squared().max(1e-18);
        let long = self.along[end] - self.along[from];
        let at = self.along[from] + on.clamp(0., 1.) * long;
        let apart = self.tree.joints;
        let nearest = |a: f64, b: f64| {
            let off = |j: &f64| (j - at).abs();
            twig_joint::between(a, b, apart).min_by(|a, b| off(a).total_cmp(&off(b)))
        };
        let mut joint = nearest(self.along[from], self.along[end]);
        if joint.is_none() {
            let before = nodes[from]
                .parent
                .filter(|_| nodes[from].branch == nodes[end].branch);
            if let Some(before) = before {
                (from, end) = (before as usize, from);
                joint = nearest(self.along[from], self.along[end]);
            }
        }
        let [a, b] = [from, end].map(|n| nodes[n].position);
        let seat = match joint {
            Some(joint) => {
                let long = (self.along[end] - self.along[from]).max(1e-9);
                a.lerp(b, (joint - self.along[from]) / long)
            }
            None => nodes[node as usize].position,
        };
        p.lerp(seat, self.share)
    }
}
