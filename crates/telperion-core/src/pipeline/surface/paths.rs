use super::{filled, reserved};
use crate::{
    tree::{BudFate, NodeKind, Tree},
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
pub(crate) struct Paths {
    #[cfg(feature = "geometry")]
    pub relief: Vec<super::CambialSite>,
    #[cfg(feature = "geometry")]
    /// How far from where it grew each run's joint is drawn
    /// (`samples::Standing::shift`). Read once the relief stands;
    /// the strands added to it later move no joint.
    pub shifts: std::sync::OnceLock<Vec<crate::math::Vec3>>,
    pub nodes: Vec<usize>,
    /// Endpoints of straight bearing edges. Bark relief may add girth at these
    /// joints but must not move their axes away from the packed leaves.
    pub pinned: Vec<bool>,
    /// Distal node of each straight internode: a slender structural
    /// bearing edge, the axis of a rigid spray, or the shoot's first.
    pub straight: Vec<bool>,
    pub(super) runs: Vec<Run>,
    /// Topological owning `Paths::runs` index for every `Tree` node when
    /// `track_nodes` is enabled; empty (zero allocation) otherwise.
    pub node_to_path: Vec<usize>,
}
impl Paths {
    /// The runs `tree`'s wood is drawn as, known by its nodes.
    pub(crate) fn of(tree: &Tree) -> Result<Self> {
        paths_with(tree, true)
    }

    /// The run node `node` lies on, past its foot.
    pub(crate) fn run_of(&self, node: usize) -> usize {
        self.node_to_path[node]
    }

    /// The nodes of run `id`, from the one it starts at on its bearer.
    pub(crate) fn path(&self, id: usize) -> &[usize] {
        &self.nodes[self.runs[id].start..self.runs[id].end]
    }

    /// Whether the wood that ends at `node` is one straight internode.
    pub fn is_straight(&self, node: usize) -> bool {
        self.straight.get(node) == Some(&true)
    }

    /// Map sample indices to bearing edges once per run. A buried foot
    /// precedes the trunk's first node. Root runs have no path nodes.
    pub fn straight_edges(&self, id: usize, samples: usize) -> impl Fn(usize) -> bool + '_ {
        let nodes = self
            .runs
            .get(id)
            .map_or(&[][..], |run| &self.nodes[run.start..run.end]);
        let offset = samples.saturating_sub(nodes.len());
        move |i| {
            i > offset
                && nodes
                    .get(i - offset)
                    .is_some_and(|&node| self.straight.get(node) == Some(&true))
        }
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
        #[cfg(feature = "geometry")]
        shifts: std::sync::OnceLock::new(),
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
    let past = tree.past.iter().map(|p| p.0 as usize);
    let opening = past.filter(|&i| nodes[i].kind != NodeKind::Twig);
    let mut edges = tree
        .bearing_edges()
        .chain(opening)
        .filter(|&i| {
            let node = &nodes[i];
            if node.kind == NodeKind::Twig {
                return true;
            }
            let parent = &nodes[node.parent.unwrap() as usize];
            let Some(before) = parent.parent else {
                return false;
            };
            let (mut chord, mut radius) = (node.position - parent.position, node.radius);
            if let Ok(at) = tree.past.binary_search_by_key(&(i as u32), |p| p.0) {
                // A cut leaves it the shoot it was.
                let [on, end] = tree.past[at].1;
                chord = chord * (1.0 + on / chord.length().max(1e-12));
                radius = end;
            }
            let incoming = (parent.position - nodes[before as usize].position).normalized();
            let tangent = (incoming + chord.normalized()).normalized();
            chord.cross(tangent).length() * (4. / 27.) > radius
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
    // The widest side shoot at each joint that bears more, for a limb whose
    // own tip is dead.
    let mut bears = filled(n, false)?;
    for i in (1..n).filter(|&i| !tree.is_dead_foot(i)) {
        bears[nodes[i].parent.unwrap() as usize] = true;
    }
    let unlaid = tree.bearing.iter().map(|&i| i as usize);
    for i in tree.bearing_edges().chain(unlaid) {
        bears[i] = true;
    }
    let mut onward = filled(n, usize::MAX)?;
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
            // A dead limb never leads the living wood on.
            if nodes[i].dead && !nodes[at].dead {
                continue;
            }
            // A terminal arm ends at its apex even when its only child
            // is a boot or rachis. A packed boot has its own two or three
            // rings and continues no run, a stem's neither: where the stem
            // goes on only into a codominant sibling, the boot is no leader.
            // Its section stands at the end of its first piece of wood, which
            // is this node where the base starts on the joint itself.
            let boot = || tree.section(i).or(tree.section(i + 1)).is_some();
            if tree.in_clothing(i) && !tree.in_clothing(at) && (!nodes[at].stem || boot()) {
                continue;
            }
            if !result.straight.is_empty() {
                // A carried shoot starts a straight run at its own socket.
                if nodes[i].kind == NodeKind::Twig {
                    let p = &nodes[nodes[i].parent.unwrap() as usize];
                    if p.kind != NodeKind::Twig || p.branch != nodes[i].branch {
                        result.straight[i] = true;
                        continue;
                    }
                }
                // One tangent cannot follow two adjacent straight chords.
                if result.straight[i] && result.straight[at] {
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
            if bears[i]
                && nodes[i].kind != NodeKind::Twig
                && nodes[i].shoot.bud_fate == BudFate::Lateral
                && tree
                    .past
                    .binary_search_by_key(&(i as u32), |p| p.0)
                    .is_err()
                && wider(onward[at])
            {
                onward[at] = i;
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
        // Nor does a limb stop at a dead tip while a side shoot at least half
        // as stout goes on from the same joint. A stem never becomes a limb. A
        // sawn stub is no dead tip: it leads as it did before the cut.
        let (leader, on) = (leaders[at], onward[at]);
        if leader != usize::MAX
            && on != usize::MAX
            && !bears[leader]
            && !nodes[leader].cut
            && nodes[leader].kind != NodeKind::Twig
            && nodes[leader].stem == nodes[on].stem
            && nodes[on].start_radius >= 0.5 * nodes[leader].radius
        {
            leaders[at] = on;
        }
    }
    // A limb ends at its cut face, whatever still stands on that joint.
    for face in &tree.faces {
        leaders[stands[face.at as usize]] = usize::MAX;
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
        // A dead limb starts on a foot of its own inside the living wood.
        if !tree.is_dead_foot(at) || first[at] == usize::MAX {
            result.nodes.push(attach);
        }
        result.nodes.push(at);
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
    // Room was taken for a run at every node; a sweep holds these throughout.
    result.nodes.shrink_to_fit();
    result.runs.shrink_to_fit();
    Ok(result)
}

#[cfg(test)]
#[test]
fn adjacent_structural_spray_seats_have_independent_tangents() {
    use crate::{
        math::Vec3,
        pipeline::grow::foliage_pack::{CarriedBearer, CarriedCrown, CarriedSpan},
        tree::Node,
    };

    let mut tree = Tree::default();
    for p in [
        Vec3::ZERO,
        Vec3::Y,
        Vec3::Y + Vec3::X,
        Vec3::Y * 2. + Vec3::X,
    ] {
        tree.nodes.push(Node {
            parent: tree.nodes.len().checked_sub(1).map(|i| i as u32),
            position: p,
            radius: 0.002,
            start_radius: 0.002,
            ..Node::root()
        });
    }
    tree.carried = Some(CarriedCrown {
        traits: crate::Family::default().traits.to_traits(),
        scale: 1.,
        senescence: 0.,
        season_leaf_keep: 1.,
        season_leaf_scale: 1.,
        total_leaf: 1.,
        bearers: vec![CarriedBearer {
            whole: None,
            seg_key: 1,
            node_idx: 1,
            pa: 0.,
            eff_leaf: 1.,
            light: 0.5,
            sd: [0., 1., 0.],
            spans: [2, 3]
                .map(|node| CarriedSpan {
                    node,
                    pair_retention: 1.,
                    weight: 0.5,
                })
                .to_vec(),
        }],
    });
    let paths = paths_with(&tree, true).unwrap();
    assert_ne!(paths.node_to_path[2], paths.node_to_path[3]);
    assert!(paths.runs[0].trunk);
    assert!(paths.straight_edges(0, 3)(2));
    let buried = paths.straight_edges(0, 4);
    assert!(!buried(2) && buried(3));
    assert!(paths.straight_edges(1, 2)(1));
}

/// A stem that goes on only into a codominant sibling still carries its run
/// into that sibling, and the packed boot at the same joint keeps its own.
#[cfg(test)]
#[test]
fn a_packed_boot_never_takes_the_run_of_its_stem() {
    // The boot leaves the axis a little above the joint it hangs on, or on it.
    for (above, own) in [(0.1, &[1, 3, 4][..]), (0., &[1, 4])] {
        assert_eq!(runs_beside_a_boot(above), [&[0, 1, 2][..], own]);
    }
}

#[cfg(test)]
fn runs_beside_a_boot(above: f64) -> Vec<Vec<usize>> {
    use crate::{
        math::Vec3,
        tree::{Node, Section, SectionRing},
    };
    let mut tree = Tree::default();
    let up = |y: f64| Vec3::Y * y;
    for (parent, position, radius, stem) in [
        (None, Vec3::ZERO, 0.1, true),
        (Some(0), up(1.), 0.1, true),
        (Some(1), up(2.), 0.05, true),
        (Some(1), up(1.), 0.08, false),
        (Some(3), up(1.) + Vec3::X * 0.2, 0.08, false),
    ] {
        tree.nodes.push(Node {
            parent,
            position,
            radius,
            start_radius: radius,
            stem,
            ..Node::root()
        });
    }
    tree.nodes[2].codominant = Some(0.);
    tree.nodes[3].position.y += above;
    tree.clothing = Some(3);
    let ring = SectionRing {
        reach: 0.1,
        rise: 0.,
        scale: 1.,
    };
    tree.sections.push(Section {
        node: 4,
        origin: up(1. + above),
        axis: Vec3::Y,
        radial: Vec3::X,
        across: Vec3::Z,
        corners: [[0.1, 0.], [0., 0.1]],
        flatness: 1.,
        packed: 1.,
        rings: [ring; 3],
    });
    let paths = paths_with(&tree, false).unwrap();
    let nodes = |run: &Run| paths.nodes[run.start..run.end].to_vec();
    paths.runs.iter().map(nodes).collect()
}

/// A limb is one run for as far as its wood goes: none stops at a leftover
/// of its own shoot while wood at least half as stout leaves the same joint
/// on a run of its own, which draws a cap and a new socket mid-limb.
#[cfg(test)]
#[test]
fn a_limb_is_one_run_to_the_end_of_its_wood() {
    use crate::{pipeline, presets, presets::Preset};
    let mut cut = Vec::new();
    for &(_, id, _, _) in presets::CATALOGUE {
        for seed in [1, 42] {
            let mut f = Preset::from_id(id).unwrap().parameters();
            f.skeleton.seed = seed;
            let built = pipeline::build(&f, pipeline::Request::default()).unwrap();
            let tree = &built.skeleton.tree;
            let paths = paths_with(tree, false).unwrap();
            let wood = |i: usize| tree.nodes[i].kind != NodeKind::Twig && !tree.in_clothing(i);
            let mut bears = vec![false; tree.nodes.len()];
            for node in &tree.nodes[1..] {
                bears[node.parent.unwrap() as usize] = true;
            }
            let mut stubs = 0;
            for run in &paths.runs {
                let end = paths.nodes[run.end - 1];
                let r = tree.nodes[end].radius;
                // A side branch of one edge starts at the joint, not through it.
                let through = run.end - run.start > 2;
                if !through || !wood(end) || r < 0.01 * f.supernatural.scale {
                    continue;
                }
                let carried_on = (1..tree.nodes.len()).any(|i| {
                    i != end
                        && tree.nodes[i].parent == tree.nodes[end].parent
                        && bears[i]
                        && wood(i)
                        && tree.nodes[i].start_radius >= 0.5 * r
                });
                stubs += usize::from(!bears[end] && carried_on);
            }
            if stubs > 0 {
                cut.push((id, seed, stubs));
            }
        }
    }
    assert!(cut.is_empty(), "limbs cut mid-way: {cut:?}");
}

/// A limb whose own tip is dead runs on into a side shoot at least half as
/// stout that bears more, and leaves a thinner one a run of its own.
#[cfg(test)]
#[test]
fn a_run_goes_past_a_dead_tip_into_wood_half_as_stout() {
    use crate::{math::Vec3, tree::Node};
    for (side, on) in [(0.026, &[0, 1, 3, 4][..]), (0.024, &[0, 1, 2])] {
        let mut tree = Tree::default();
        for (parent, x, y, radius) in [
            (None, 0., 0., 0.1),
            (Some(0), 0., 1., 0.1),
            (Some(1), 0., 1.2, 0.05),
            (Some(1), 0.3, 1.3, side),
            (Some(3), 0.6, 1.6, side),
        ] {
            tree.nodes.push(Node {
                parent,
                position: Vec3::new(x, y, 0.),
                radius,
                start_radius: radius,
                ..Node::root()
            });
        }
        tree.nodes[3].shoot.bud_fate = BudFate::Lateral;
        let paths = paths_with(&tree, false).unwrap();
        let run = &paths.runs[0];
        assert_eq!(&paths.nodes[run.start..run.end], on);
    }
}
