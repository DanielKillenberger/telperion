//! What light a shoot had to form its flower buds in: last summer's, with
//! every leaf that stood then. A shoot shed after that summer has shaded its
//! neighbours' buds, and opens the crown for the next ones only.

use super::arena::Arena;
use super::light::LightField;
use super::trait_curves::smoothstep;
use crate::{math::ranked, tree::Tree, Error, Result};

/// The shares of the light on the plant's well-lit shoots at which a shoot
/// forms no flower bud, and from which it forms as many as any. Apple needs
/// 30 % of full sun for flower bud development (Virginia Cooperative
/// Extension 422-021, 2009).
pub(super) const NONE: f64 = 0.1;
pub(super) const FULL: f64 = 0.3;
/// A plant's well-lit shoots are those that carry the best-lit tenth of its
/// leaves. One leader standing clear of the crown does not set the mark.
const WELL_LIT: f64 = 0.1;

/// How readily each node's shoot forms flower buds, from 0 in deep shade to
/// 1: a limb by the light at its middle, against its well-lit ones, and
/// a twig as the limb that bears it. `first` and `tip` are each limb's
/// nodes.
pub(super) fn response(
    tree: &Tree,
    arena: &Arena,
    light: &LightField,
    nodes: [&[u32]; 2],
) -> Result<Vec<f64>> {
    let lit = Lit::of(arena, light)?;
    on_nodes(tree, arena, nodes, |i| lit.share(i))
}

/// The light on each limb of a tree, and on its well-lit ones.
pub(super) struct Lit {
    limbs: Vec<f64>,
    mark: f64,
}

impl Lit {
    pub(super) fn of(arena: &Arena, light: &LightField) -> Result<Self> {
        let count = arena.segs.len();
        let (mut limbs, mut leaves) = (store(count)?, store(count)?);
        limbs.resize(count, 0.0);
        for (i, s) in arena.segs.iter().enumerate().filter(|(_, s)| s.alive()) {
            limbs[i] = light.sample(s.midpoint_v3());
            leaves.push((limbs[i], arena.seg_leaf_area(i)));
        }
        let mark = well_lit(&leaves);
        Ok(Self { limbs, mark })
    }

    pub(super) fn share(&self, limb: usize) -> f64 {
        smoothstep(NONE * self.mark, FULL * self.mark, self.limbs[limb])
    }
}

/// The `share` of each living limb on its nodes, and on its twigs'.
pub(super) fn on_nodes(
    tree: &Tree,
    arena: &Arena,
    [first, tip]: [&[u32]; 2],
    share: impl Fn(usize) -> f64,
) -> Result<Vec<f64>> {
    let nodes = tree.nodes.len();
    let mut lit = store(nodes)?;
    lit.resize(nodes, 0.0);
    for (i, _) in arena.segs.iter().enumerate().filter(|(_, s)| s.alive()) {
        if first[i] != u32::MAX && tip[i] != u32::MAX && first[i] <= tip[i] {
            lit[first[i] as usize..=tip[i] as usize].fill(share(i));
        }
    }
    for i in tree.crossover..nodes {
        lit[i] = tree.nodes[i].parent.map_or(0.0, |p| lit[p as usize]);
    }
    Ok(lit)
}

/// The least light on the best-lit `WELL_LIT` of the leaves, of each limb's
/// light and leaf area.
pub(super) fn well_lit(leaves: &[(f64, f64)]) -> f64 {
    // The best lit first; of those lit alike, the one with the most leaf.
    let leafy = ranked(leaves.iter().zip(0..).map(|(l, i)| (-l.1, i)));
    let lit = ranked(leafy.iter().zip(0..).map(|(&i, n)| (-leaves[i].0, n)));
    let sorted = || lit.iter().map(|&n| leaves[leafy[n]]);
    let mut left = WELL_LIT * sorted().map(|l| l.1).sum::<f64>();
    let marks = sorted().find(|l| {
        left -= l.1;
        left <= 0.0
    });
    marks.map_or(0.0, |l| l.0)
}

fn store<T>(len: usize) -> Result<Vec<T>> {
    let mut v = Vec::new();
    v.try_reserve_exact(len).map_err(|_| Error::Memory {
        store: "flower light",
        needed: (len * std::mem::size_of::<T>()) as u64,
    })?;
    Ok(v)
}
