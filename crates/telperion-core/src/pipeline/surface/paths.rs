use super::{filled, reserved};
use crate::{
    tree::{NodeKind, Tree},
    Error, Result,
};
pub(super) struct Run {
    pub start: usize,
    pub end: usize,
    pub trunk: bool,
    /// Index of the topological parent `Run` in `Paths::runs`, or `usize::MAX` for a root run.
    pub parent: usize,
    /// Index in Paths::nodes of the parent ring this socket follows.
    pub socket: usize,
}
pub(super) struct Paths {
    #[cfg(feature = "geometry")]
    pub relief: Vec<super::CambialSite>,
    pub nodes: Vec<usize>,
    /// Endpoints of bearing twig edges. Bark relief may add girth at these
    /// joints but must not move their axes away from the packed leaves.
    pub pinned: Vec<bool>,
    /// Distal node of each straight internode of a carried shoot: a
    /// bearing edge, the axis of a rigid spray, or the shoot's first.
    pub straight: Vec<bool>,
    pub runs: Vec<Run>,
    /// Topological owning `Paths::runs` index for every `Tree` node when
    /// `track_nodes` is enabled; empty (zero allocation) otherwise.
    pub node_to_path: Vec<usize>,
}
impl Paths {
    /// Whether the wood into sample `i` of run `id` is a carried shoot's
    /// straight internode. A trunk run has none, and a root's run is past
    /// the paths.
    pub fn straight_into(&self, id: usize, i: usize) -> bool {
        self.runs.get(id).is_some_and(|run| {
            !run.trunk
                && self.nodes[run.start..run.end]
                    .get(i)
                    .is_some_and(|&node| self.straight.get(node) == Some(&true))
        })
    }
}
/// The tree's runs: each carries on into the widest child that is not a
/// codominant sibling.
pub(super) fn paths_with(tree: &Tree, track_nodes: bool) -> Result<Paths> {
    let nodes = &tree.nodes;
    let n = nodes.len();
    let mut result = Paths {
        #[cfg(feature = "geometry")]
        relief: Vec::new(),
        nodes: reserved(
            n.checked_mul(2)
                .ok_or(Error::ResourceLimit("surface paths"))?,
        )?,
        runs: reserved(n)?,
        pinned: Vec::new(),
        straight: Vec::new(),
        node_to_path: if track_nodes {
            filled(n, 0)?
        } else {
            Vec::new()
        },
    };
    if n < 2 {
        return Ok(result);
    }
    // A rigid spray also needs support on a slender structural stem.
    // For a cubic with one free end the transverse Hermite weight peaks
    // at 4/27. Keep natural tangents where the bend fits inside the wood.
    let mut edges = tree
        .bearing_edges()
        .filter(|&i| {
            let node = &nodes[i];
            if node.kind == NodeKind::Twig {
                return true;
            }
            let parent = &nodes[node.parent.unwrap() as usize];
            let Some(before) = parent.parent else {
                return false;
            };
            let chord = node.position - parent.position;
            let incoming = (parent.position - nodes[before as usize].position).normalized();
            let tangent = (incoming + chord.normalized()).normalized();
            chord.cross(tangent).length() * (4. / 27.) > node.radius
        })
        .peekable();
    if edges.peek().is_some() {
        result.pinned = filled(n, false)?;
        result.straight = filled(n, false)?;
        for i in edges {
            result.straight[i] = true;
            result.pinned[i] = true;
            result.pinned[nodes[i].parent.unwrap() as usize] = true;
        }
    }
    let mut stands = filled(n, 0)?;
    let mut first = filled(n, usize::MAX)?;
    let mut last = filled(n, usize::MAX)?;
    let mut next = filled(n, usize::MAX)?;
    let mut leaders = filled(n, usize::MAX)?;
    let mut widest = filled(n, usize::MAX)?;
    for i in 1..n {
        let at = stands[nodes[i].parent.unwrap() as usize];
        if nodes[i].position.distance(nodes[at].position) > 1e-9 {
            stands[i] = i;
            if first[at] == usize::MAX {
                first[at] = i;
            } else {
                next[last[at]] = i;
            }
            last[at] = i;
            // A terminal arm ends at its apex even when its only child
            // is a boot or rachis. In particular, a packed boot has its
            // own two or three rings and cannot continue a longer run.
            if tree.in_clothing(i) && !tree.in_clothing(at) && !nodes[at].stem {
                continue;
            }
            if !result.pinned.is_empty() && nodes[i].kind == NodeKind::Twig {
                // A carried shoot is one run from where it leaves its
                // bearer, or its seat on it, through every bend. Its first
                // internode is as straight as the ones that bear, and two
                // straight internodes that meet end the run between them:
                // one tangent cannot follow both.
                let p = &nodes[nodes[i].parent.unwrap() as usize];
                let shoot = p.kind == NodeKind::Twig && p.branch == nodes[i].branch;
                result.straight[i] |= !shoot;
                if result.straight[i] && (!shoot || result.straight[at]) {
                    continue;
                }
            }
            // A cane owns its first ring even when it outgrows the bearer.
            if tree.cane_foot(i).is_some() {
                continue;
            }
            let wider = |k: usize| k == usize::MAX || nodes[i].start_radius > nodes[k].start_radius;
            if wider(widest[at]) {
                widest[at] = i;
            }
            // A codominant sibling leaves its fork on a run of its own: the
            // run through the fork carries on into the widest wood that is
            // not one, the fork's primary.
            if nodes[i].codominant.is_none() && wider(leaders[at]) {
                leaders[at] = i;
            }
        } else {
            stands[i] = at;
        }
    }
    // A node every child of which is a codominant sibling carries on into
    // the widest, as everywhere else.
    for at in 0..n {
        if leaders[at] == usize::MAX {
            leaders[at] = widest[at];
        }
    }
    let mut seeds = reserved(n)?;
    if leaders[0] != usize::MAX {
        seeds.push((0, leaders[0], usize::MAX));
    }
    let mut k = first[0];
    while k != usize::MAX {
        if k != leaders[0] {
            seeds.push((0, k, usize::MAX));
        }
        k = next[k];
    }
    let mut s = 0;
    while s < seeds.len() {
        let (socket, mut at, parent) = seeds[s];
        let attach = if parent == usize::MAX {
            0
        } else {
            result.nodes[socket]
        };
        let run_id = result.runs.len();
        let start = result.nodes.len();
        result.nodes.extend([attach, at]);
        if track_nodes {
            result.node_to_path[at] = run_id;
        }
        loop {
            let leader = leaders[at];
            let mut k = first[at];
            while k != usize::MAX {
                if k != leader {
                    seeds.push((result.nodes.len() - 1, k, run_id));
                }
                k = next[k];
            }
            if leader == usize::MAX {
                break;
            }
            result.nodes.push(leader);
            if track_nodes {
                result.node_to_path[leader] = run_id;
            }
            at = leader;
        }
        result.runs.push(Run {
            start,
            end: result.nodes.len(),
            // Every run that leaves the root is a trunk run: a buried root
            // sample, the flare its own height earns it, and no fork socket
            // where it meets the ground. A tree on one stem has exactly one,
            // which is the run that was the trunk before stems were a row.
            // A stem a clump parts from its first above the ground leaves
            // wood and not the ground, so it is swept from the socket of the
            // trunk below the fork like any run that forks off, unburied.
            trunk: attach == 0,
            parent,
            socket,
        });
        s += 1;
    }
    if track_nodes {
        for i in 1..n {
            if stands[i] != i {
                result.node_to_path[i] = result.node_to_path[stands[i]];
            }
        }
    }
    Ok(result)
}
