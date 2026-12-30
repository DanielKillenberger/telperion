//! The retained leaf bases: the boots of shed fronds a stem keeps below its
//! crown, clothing the trunk in the lattice every date palm shows.
//!
//! A base is wood, not a station and not an instance. One base is two nodes
//! hung on the stem's own polyline - the point it leaves the axis and the
//! point it stands out of the bark - appended as a run of its own, so the
//! surface builder's socket and swell draw the junction as one piece of wood
//! and the bark material, the bounds, the shadow caster and the wood level of
//! detail all inherit it with no new code.
//!
//! Two things fix where a base may stand. It is appended after the radius
//! solve, so no base enters the pipe model and no trunk thickens under what it
//! carries. And the run leaves the axis at an exact height along the stem's
//! polyline rather than at the nearest node, so the lattice's vertical pitch
//! is the row's own arithmetic and not the skeleton's step distance, which
//! every preset shares.
//!
//! The spiral is the rosette's own. Base `k`, counting from the newest
//! downward, stands at `(rosette_fronds + k) * rosette_divergence` in the
//! frame the crown's fronds are turned in, so the crown's spiral and the
//! trunk's lattice are one sequence with one divergence and nothing authors a
//! second spiral.
//!
//! Every base is drawn as one outline on the bark, carried outward as a wedge.
//! At no width that is the round peg its radius sizes; as the width rises it
//! turns into the cell the spiral gives it, so neighbours come to meet edge to
//! edge and the trunk reads as the diamond lattice of flat-faced boots.
use std::ops::Range;

use super::{
    fibre::{self, Tuft},
    lattice,
};
use crate::support::{organ, organs};
use crate::{
    math::{Transcendental, Vec3},
    pipeline::{
        foliage::{self, CanopyParams},
        SLIVER_M,
    },
    tree::{Coat, Node, NodeKind, Section, SectionRing, Tree},
    Error, Result,
};

/// The most retained bases one stem may keep: a rail wide enough for any
/// trunk a table has asked to clothe.
pub const MAX_LEAF_BASES: u32 = 256;

/// The least of its own length and girth weathering leaves a base at. A base
/// worn away to nothing is no base, and a node of no radius is no wood.
const WORN: f64 = 0.05;

/// The nearest a packed base leans to the stem's axis, in degrees either way.
/// A base packed into the lattice stands out of the bark at its cell; one
/// lying along the axis would never leave it.
const UPRIGHT: f64 = 15.;

/// How many times its own reach behind the stem a round peg's outline is
/// centred. A cell widens outward with its angle round the axis; seen from
/// this far back the angle hardly opens, and a peg stays as broad as it is.
const BEHIND: f64 = 32.;

/// The sine of [`UPRIGHT`].
const LEAN: f64 = 0.258_819_045_102_520_8;

/// One retained base: the stem node it is borne on, the point it leaves the
/// axis, the radial its place on the spiral puts it on, the heading it stands
/// on, how far down the spiral it is, the stem's own girth and axis where it
/// leaves, how far the stem swings out past that girth under the base, and the
/// lattice its stem packs its bases into: the girth the
/// lattice is laid on, the stem's mean over its bases, and the full cell that
/// girth gives each base.
///
/// The radial is the spiral itself, square to the stem's own axis where the
/// base leaves it; the heading is that radial leaned back toward the axis by
/// the pitch the row states, held at least [`UPRIGHT`] off the axis as the
/// base packs.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LeafBase {
    pub at: usize,
    pub from: Vec3,
    pub radial: Vec3,
    pub heading: Vec3,
    pub age: f64,
    pub establishment: f64,
    pub girth: f64,
    pub axis: Vec3,
    pub swing: f64,
    pub bark: f64,
    pub cell: [[f64; 2]; 2],
    /// The metres of stem left above it, where a cut ended the stem.
    pub under: Option<f64>,
}

impl LeafBase {
    /// How far weathering leaves it of its length and girth: one row wears
    /// the foot of the trunk away, the lowest and oldest base the most.
    fn wear(&self, p: &CanopyParams) -> f64 {
        (1. - p.leaf_base_weathering * self.age).max(WORN)
    }

    /// Its radius as a round peg, in metres.
    fn peg(&self, p: &CanopyParams) -> f64 {
        self.girth * p.leaf_base_radius * self.establishment
    }

    /// The metres it stands out of the bark.
    fn length(&self, p: &CanopyParams) -> f64 {
        p.leaf_base_length * self.wear(p) * self.establishment
    }

    /// How far it is its cell, from the round peg at no width to 1: all cell
    /// once that is half as broad as the peg, and at full width at the latest.
    fn packed(&self, p: &CanopyParams) -> f64 {
        let half = p.leaf_base_width * self.establishment * self.narrow();
        (2. * half / self.peg(p)).max(p.leaf_base_width).min(1.)
    }

    /// Half the breadth of its whole cell at the narrowest, in metres.
    fn narrow(&self) -> f64 {
        let [a, b] = self.metres();
        (a[0] * b[1] - a[1] * b[0]) / a[0].hypot_fixed(a[1]).max(b[0].hypot_fixed(b[1]))
    }

    /// Its whole cell's half-diagonals in metres round the bark and along it.
    fn metres(&self) -> [[f64; 2]; 2] {
        self.cell.map(|[round, along]| [round * self.bark, along])
    }

    /// Its outline on the bark, two half-diagonals in metres round it and
    /// along it: the round peg and its cell, each by its share.
    fn outline(&self, p: &CanopyParams) -> [[f64; 2]; 2] {
        let [a, b] = self.metres();
        let width = p.leaf_base_width * self.establishment;
        // The peg's own half-diagonals: along the cell's first, and square to it.
        let round = (1. - self.packed(p)) * self.peg(p) / a[0].hypot_fixed(a[1]);
        [(a, a), ([-a[1], a[0]], b)]
            .map(|(peg, cell)| [0, 1].map(|k| peg[k] * round + cell[k] * width))
    }

    /// Half its breadth at the narrowest, in metres.
    fn breadth(&self, p: &CanopyParams) -> f64 {
        let cell = p.leaf_base_width * self.establishment * self.narrow();
        (1. - self.packed(p)) * self.peg(p) + cell
    }

    /// The way it stands: the radial leaned back toward the axis by the pitch
    /// the row states, a cell held clear of the axis.
    fn lean(&self, p: &CanopyParams) -> Vec3 {
        let clear = UPRIGHT * self.packed(p);
        let pitch = p.leaf_base_pitch.clamp(clear, 180. - clear);
        let (lean, upright) = pitch.to_radians().sin_cos_fixed();
        (self.axis * upright + self.radial * lean).normalized()
    }

    /// Whether all of it stands below the cut that ended its stem: a saw takes
    /// a boot it meets off with the wood above.
    fn clears(&self, p: &CanopyParams) -> bool {
        let Some(under) = self.under else { return true };
        let drawn = self.drawn(p, 0);
        let tall = drawn.corners.iter().map(|c| c[1].abs()).fold(0., f64::max);
        let tops = drawn.rings.iter().map(|r| r.rise + tall * r.scale);
        tops.fold(0., f64::max) <= under
    }

    /// The wedge it is drawn as, ending at node `node`.
    fn drawn(&self, p: &CanopyParams, node: u32) -> Section {
        // A cell stands its length out of the bark, where its place on it is;
        // a peg stands it out of a girth's reach along its heading.
        let packed = self.packed(p);
        let lean = self.radial.dot(self.heading).max(LEAN);
        let emerges = (1. - packed) * self.girth + packed * self.girth / lean;
        let reach = emerges + self.length(p);
        section(self, p, node, emerges, reach, self.wear(p))
    }

    /// Whether there is any wood of it to hang.
    fn stands(&self, p: &CanopyParams) -> bool {
        self.length(p) >= SLIVER_M && 2. * self.breadth(p) >= SLIVER_M
    }
}

/// Whether this table clothes a trunk at all. At no count or no length the
/// trunk is bare and the bark is what it always was.
fn bearing(p: &CanopyParams) -> bool {
    p.leaf_bases > 0. && p.leaf_base_length > 0.
}

/// Where this table's retained bases stand on this tree, newest first, in the
/// rosette's own spiral order. Reads the tree and changes nothing, so a tree
/// already clothed reads back the same table.
pub fn leaf_bases(tree: &Tree, p: &CanopyParams) -> Vec<LeafBase> {
    if !bearing(p) {
        return Vec::new();
    }
    let mut out = Vec::new();
    for rosette in foliage::rosettes(tree) {
        // Each stem keeps the whole bases its draw gives it, and continues
        // its own crown's spiral (fn-277).
        let key = foliage::stem_node(tree, &rosette);
        let crown = foliage::apex(p, key);
        let bases = organs(p.leaf_bases, key, organ::BASES);
        if bases == 0 {
            continue;
        }
        let Laid {
            stem,
            depth,
            coat,
            gone,
        } = laid(tree, &rosette);
        let establishment = tree.branch_crown(rosette.apex).map_or(1., |c| c.1);
        let run = coat.run;
        // The bases begin where the oldest living frond leaves the axis and
        // reach the foot of the stem, so the two sequences meet without a gap.
        let top = reach(tree, &rosette, p, run);
        let clothed = run - top;
        if clothed <= 0. {
            continue;
        }
        // One reference a stem, taken on the apex's own axis: the crown's
        // own, so the two sequences are one spiral.
        let apex = coat.pointed();
        let (reference, _) = foliage::spiral(apex);
        let oldest = f64::from(bases.saturating_sub(1));
        let spacing = clothed / oldest.max(1.);
        let first = out.len();
        let highest = (top - gone).max(0.);
        for k in 0..bases {
            let age = if oldest > 0. {
                f64::from(k) / oldest
            } else {
                0.
            };
            // What stood above a cut went with it.
            let want = top + clothed * age - gone;
            if want < 0. {
                continue;
            }
            let (at, _, _, girth) = along(tree, &stem, &depth, want);
            let (from, axis) = centreline(tree, &stem, &depth, highest, want, girth);
            let (sin, cos) = ((crown.rosette_fronds + f64::from(k))
                * p.rosette_divergence.to_radians())
            .sin_cos_fixed();
            let (normal, binormal) = carried(apex, axis, reference);
            let radial = (normal * cos + binormal * sin).normalized();
            out.push(LeafBase {
                at,
                from,
                radial,
                heading: radial,
                age,
                establishment,
                girth,
                axis,
                swing: 0.,
                bark: girth,
                cell: [[0.; 2]; 2],
                under: (gone > 0.).then_some(want),
            });
        }
        // One lattice a stem, laid on its mean girth: a cell is an angle and
        // a height, so the bases of a tapering stem still share one tiling.
        let bases = &mut out[first..];
        if bases.is_empty() {
            continue;
        }
        let bark = bases.iter().map(|b| b.girth).sum::<f64>() / bases.len() as f64;
        // The bases stand on the smoothed centreline, which is shorter than
        // the polyline by every turn smoothed away; the lattice's rows are set
        // the distance its bases actually stand apart along it.
        let pitch = if bases.len() > 1 {
            let length: f64 = bases
                .windows(2)
                .map(|w| w[0].from.distance(w[1].from))
                .sum();
            length / (bases.len() - 1) as f64
        } else {
            spacing
        };
        let cell = lattice::cell(bark, pitch, p.rosette_divergence, 1.);
        for base in bases {
            (base.bark, base.cell) = (bark, cell);
            base.heading = base.lean(p);
            let want = top + clothed * base.age - gone;
            let half = averaged(depth[depth.len() - 1], highest, want, base.girth);
            base.swing = swing(tree, &stem, &depth, [want - half, want + half], base);
        }
    }
    out.retain(|base| base.stands(p) && base.clears(p));
    out
}

/// A stem as its coat was laid down it.
pub(super) struct Laid {
    /// Its nodes from the apex down, and how deep each lies below that.
    pub stem: Vec<usize>,
    pub depth: Vec<f64>,
    /// The stem that made the coat: this one, or the one a cut left it of.
    pub coat: Coat,
    /// The metres of that stem a cut took off the top.
    pub gone: f64,
}

pub(super) fn laid(tree: &Tree, rosette: &foliage::Rosette) -> Laid {
    let (stem, depth) = polyline(tree, rosette.apex);
    let run = depth[depth.len() - 1];
    let key = foliage::stem_node(tree, rosette);
    let before = tree.stood.coats.iter().find(|coat| coat.stem == key);
    let coat = match before.filter(|coat| coat.run > run) {
        Some(coat) => *coat,
        None => Coat {
            stem: key,
            run,
            girth: tree.nodes[stem[stem.len() / 2]].radius,
            axis: [rosette.axis.x, rosette.axis.y, rosette.axis.z],
        },
    };
    let gone = coat.run - run;
    Laid {
        stem,
        depth,
        coat,
        gone,
    }
}

/// The stems of a tree whose table lays a coat on them, for a cut to remember.
pub(crate) fn coats(tree: &Tree, p: &CanopyParams) -> Vec<Coat> {
    if !bearing(p) && !fibre::bearing(p) {
        return Vec::new();
    }
    let stems = foliage::rosettes(tree).into_iter();
    stems
        .filter(|r| tree.nodes[r.apex].stem)
        .map(|r| laid(tree, &r).coat)
        .collect()
}

/// How far down a stem of length `run` the crown's oldest frond leaves it.
pub(super) fn reach(tree: &Tree, rosette: &foliage::Rosette, p: &CanopyParams, run: f64) -> f64 {
    if tree.nodes[rosette.apex].stem {
        return p.rosette_depth;
    }
    let crown = foliage::apex(p, foliage::stem_node(tree, rosette));
    let establishment = tree.branch_crown(rosette.apex).map_or(1., |c| c.1);
    p.rosette_depth * foliage::branch_fit(&crown, run, establishment)
}

/// Hang this table's retained bases and loose fibre on every stem, and each
/// frond's axis (`foliage::rachises`), as wood, appended after the radius
/// solve so none enters the pipe model. `blade` is the leaf element's length, which
/// a young frond's stations are measured against. A table that clothes no
/// trunk and draws no axis leaves the tree exactly as it found it, and so
/// does a tree that already carries these bases and axes: expansion clothes
/// whatever it is handed, and a tree handed back keeps the one set it has.
/// `drawn` is how many times its girth a stem is drawn at by height, which
/// its fibre lies on.
/// The tree records where the tail begins (`Tree::clothing`), so no leaf is
/// borne on it.
pub fn clothe(
    tree: &mut Tree,
    p: &CanopyParams,
    blade: f64,
    drawn: &dyn Fn(f64) -> f64,
) -> Result<()> {
    if !bearing(p) && !fibre::bearing(p) && !foliage::draws_rachis(p) {
        return Ok(());
    }
    foliage::validate_canopy(p)?;
    tree.validate_solved()?;
    let table = leaf_bases(tree, p);
    let tufts = fibre::tufts(tree, p, drawn);
    let axes = foliage::rachises(tree, p, blade);
    let loose = 2 * table.len() + fibre::NODES * tufts.len();
    let tail = loose + axes.iter().map(|a| a.points.len()).sum::<usize>();
    let again = clothed(tree, (&table, &tufts, &axes), p, tail);
    // Which of its wood is dead a tree never stores.
    let start = tree.nodes.len() - if again { tail } else { 0 };
    tree.dead = dead(loose, &axes, start);
    tree.fibre = match tufts.is_empty() {
        true => 0..0,
        false => (start + 2 * table.len()) as u32..(start + loose) as u32,
    };
    if again {
        tree.clothing = Some(start);
        // A stored tree keeps its nodes and not the outlines of its bases.
        let (nodes, sections) = hung((&table, &tufts, &axes), p, start);
        tree.nodes[start..].clone_from_slice(&nodes);
        if !tree.sections.ends_with(&sections) {
            tree.sections.extend(sections);
        }
        return Ok(());
    }
    let bases = room(tree.nodes.len(), loose, "leaf base nodes")?;
    let room = room(bases, tail - loose, "rachis nodes")?;
    let (nodes, sections) = hung((&table, &tufts, &axes), p, tree.nodes.len());
    if tail > 0 {
        tree.clothing = Some(tree.nodes.len());
    }
    tree.nodes.reserve(room - tree.nodes.len());
    tree.nodes.extend(nodes);
    tree.sections.extend(sections);
    tree.validate_solved()
}

/// The nodes of the dead wood that is hung from node `at`: `loose` nodes of
/// old leaf bases and fibre, then each dead frond's axis.
fn dead(loose: usize, axes: &[foliage::Rachis], at: usize) -> Vec<Range<u32>> {
    let mut end = at as u32;
    let runs = std::iter::once((loose, true));
    let runs = runs.chain(axes.iter().map(|a| (a.points.len(), a.dead)));
    let runs = runs.map(|(nodes, dead)| {
        let start = end;
        end += nodes as u32;
        (start..end, dead && nodes > 0)
    });
    runs.filter(|r| r.1).map(|r| r.0).collect()
}

/// The nodes a tree of `nodes` holds once `more` are hung on it, refused by
/// the rail's own name past what a node index holds.
pub(crate) fn room(nodes: usize, more: usize, rail: &'static str) -> Result<usize> {
    nodes
        .checked_add(more)
        .filter(|total| *total <= u32::MAX as usize)
        .ok_or(Error::ResourceLimit(rail))
}

/// Whether the tree ends in exactly the bases and axes this table hangs,
/// `tail` nodes of them, as a tree the expansion clothed once does. How far
/// out a base ends is the drawing's to say, and an earlier release said it
/// otherwise.
fn clothed(
    tree: &Tree,
    table: (&[LeafBase], &[Tuft], &[foliage::Rachis]),
    p: &CanopyParams,
    tail: usize,
) -> bool {
    let Some(start) = tree.nodes.len().checked_sub(tail) else {
        return false;
    };
    if tail == 0 || tree.nodes[start].stem {
        return false;
    }
    let (nodes, sections) = hung(table, p, start);
    let ends = 2 * table.0.len();
    let same = |(i, (own, hung)): (usize, (&Node, &Node))| {
        let mut own = own.clone();
        if i < ends && i % 2 == 1 {
            own.position = hung.position;
        }
        own == *hung
    };
    let own = &tree.nodes[start..];
    own.iter().zip(&nodes).enumerate().all(same)
        && (tree.sections.is_empty() || tree.sections.ends_with(&sections))
}

/// The bases' nodes, then the fibre's, then the axes', the first standing at
/// node `start`, and the outlines the bases are drawn as.
fn hung(
    (table, tufts, axes): (&[LeafBase], &[Tuft], &[foliage::Rachis]),
    p: &CanopyParams,
    start: usize,
) -> (Vec<Node>, Vec<Section>) {
    let (mut nodes, sections) = bases(table, p, start);
    fibre::hang(tufts, start, &mut nodes);
    foliage::hang_rachises(axes, start, &mut nodes);
    (nodes, sections)
}

/// The two nodes of every base in the table, the first standing at node
/// `start`, and the outlines they are drawn as.
fn bases(table: &[LeafBase], p: &CanopyParams, start: usize) -> (Vec<Node>, Vec<Section>) {
    let mut nodes = Vec::with_capacity(2 * table.len());
    let mut sections = Vec::new();
    for base in table {
        let wear = base.wear(p);
        let thick = base.peg(p).max(1e-6);
        let leaves = (start + nodes.len()) as u32;
        // The point it leaves the axis: a run of its own, so no stem run is
        // ever continued into a base, and wood rather than twig, so no base is
        // clothed with foliage.
        nodes.push(Node {
            position: base.from,
            parent: Some(base.at as u32),
            radius: thick,
            start_radius: thick,
            base_radius: thick,
            branch: leaves,
            kind: NodeKind::Branch,
            stem: false,
            ..Node::root()
        });
        let drawn = base.drawn(p, leaves + 1);
        nodes.push(Node {
            position: drawn.centre(&drawn.rings[2]),
            parent: Some(leaves),
            radius: thick * wear,
            start_radius: thick,
            base_radius: thick,
            branch: leaves,
            kind: NodeKind::Branch,
            stem: false,
            ..Node::root()
        });
        sections.push(drawn);
    }
    (nodes, sections)
}

/// The wedge a base is drawn as: its outline (`LeafBase::outline`),
/// standing inside the trunk, on the bark and at the outer end, and worn at
/// the end as the base is worn. A cell where the stem is thinner than the
/// lattice's girth is raised along the axis by the difference its heading
/// makes, so it meets the bark at the height its neighbours meet it.
fn section(
    base: &LeafBase,
    p: &CanopyParams,
    node: u32,
    emerges: f64,
    reach: f64,
    wear: f64,
) -> Section {
    let packed = base.packed(p);
    let (lean, upright) = (base.radial.dot(base.heading), base.axis.dot(base.heading));
    let lift = packed * (base.bark - base.girth) * upright / lean.max(LEAN);
    let behind = (1. - packed) * BEHIND * reach;
    // A cell's outline lies on the bark; a peg's stands square to its heading.
    let (sin, cos) = ((1. - packed) * upright.atan2_fixed(lean)).sin_cos_fixed();
    let axis = base.axis * cos - base.radial * sin;
    let radial = base.radial * cos + base.axis * sin;
    let ring = |along: f64, scale: f64| SectionRing {
        reach: along * radial.dot(base.heading) + lift * sin + behind,
        rise: along * axis.dot(base.heading) + lift * cos,
        scale,
    };
    // A cell is an angle round the axis, to the bit the one its stem shares.
    let width = p.leaf_base_width * base.establishment;
    let corners = match packed < 1. {
        true => base
            .outline(p)
            .map(|[round, along]| [round / (base.bark + behind), along]),
        false => base.cell.map(|c| c.map(|v| v * width)),
    };
    let mut drawn = Section {
        node,
        origin: base.from - radial * behind,
        axis,
        radial,
        across: base.axis.cross(base.radial),
        corners,
        flatness: p.leaf_base_flatness * packed,
        packed,
        rings: [ring(emerges / 2., 1.), ring(emerges, 1.), ring(reach, wear)],
    };
    let whole = emerges + p.leaf_base_length * base.establishment;
    drawn.clear(base.swing, ring(whole, 1.).reach);
    drawn
}

/// How far the stem stands out past its girth under a base. The base is set on
/// the smoothed centreline, and the trunk turns about that at every node. Only
/// the stretch `mean` of depths the centreline is averaged over there, and the
/// base's own height, can stand out from it: a trunk that turns back on itself
/// comes level with the base again metres away.
fn swing(tree: &Tree, stem: &[usize], depth: &[f64], mean: [f64; 2], base: &LeafBase) -> f64 {
    let tall = base.cell[0][1].abs().max(base.cell[1][1].abs());
    let broad = base.cell[0][0].abs().max(base.cell[1][0].abs());
    let off = |i: usize| {
        let v = tree.nodes[i].position - base.from;
        (v.dot(base.axis), v - base.axis * v.dot(base.axis))
    };
    let (first, last) = (mean[0] - tall, mean[1] + tall);
    let mut most = 0_f64;
    for (pair, run) in stem.windows(2).zip(depth.windows(2)) {
        if run[1] < first || run[0] > last {
            continue;
        }
        let ((a, from), (b, to)) = (off(pair[0]), off(pair[1]));
        // The share of the segment the stretch begins and ends at.
        let share = |d: f64| ((d - run[0]) / (run[1] - run[0]).max(1e-12)).clamp(0., 1.);
        let (begin, end) = (share(first), share(last));
        let level = |t: f64| a + (b - a) * t;
        if level(begin).min(level(end)) > tall || level(begin).max(level(end)) < -tall {
            continue;
        }
        for edge in [-tall, tall] {
            // Along a level segment the two edges are its two ends.
            let t = ((edge - a) / (b - a)).clamp(begin, end);
            let t = if t.is_nan() { begin } else { t };
            let out = from + (to - from) * t;
            // As far as it stands the way the base's nearest edge faces.
            let away = out.normalized().dot(base.radial).clamp(-1., 1.);
            let past = (away.acos_fixed() - broad).max(0.);
            most = most.max(out.length() * past.sin_cos_fixed().1);
        }
    }
    most
}

/// The crown's own frame carried down to the axis a base leaves on: the
/// reference turned by the one rotation that takes the apex's axis to this
/// one. A trunk wanders, and squaring the crown's reference onto a tilted axis
/// would turn the spiral's phase with the wander - a rotation carries the
/// phase instead, so one sequence runs the whole trunk. Where the two axes
/// stand against each other the local frame stands in for it.
fn carried(apex: Vec3, axis: Vec3, reference: Vec3) -> (Vec3, Vec3) {
    let turn = apex.cross(axis);
    let normal = if turn.length_squared() > 1e-18 {
        reference.rotate(
            turn.normalized(),
            apex.dot(axis).clamp(-1., 1.).acos_fixed(),
        )
    } else if apex.dot(axis) > 0. {
        reference
    } else {
        return foliage::frame(axis);
    };
    (normal, axis.cross(normal))
}

/// Follow the bearing axis from its apex to the fork or the foot of
/// the stem. A branch includes the fork point for interpolation only.
pub(crate) fn polyline(tree: &Tree, apex: usize) -> (Vec<usize>, Vec<f64>) {
    let fork = tree
        .branch_crown(apex)
        .and_then(|(first, _)| tree.nodes[first].parent);
    let mut stem = vec![apex];
    while let Some(parent) = tree.nodes[*stem.last().unwrap()].parent {
        let parent = parent as usize;
        if fork == Some(parent as u32) {
            stem.push(parent);
            break;
        }
        if fork.is_none() && !tree.nodes[parent].stem {
            break;
        }
        stem.push(parent);
    }
    let mut depth = Vec::with_capacity(stem.len());
    let mut run = 0.;
    depth.push(0.);
    for pair in stem.windows(2) {
        run += tree.nodes[pair[0]]
            .position
            .distance(tree.nodes[pair[1]].position);
        depth.push(run);
    }
    (stem, depth)
}

/// How far either way of the depth `at` the centreline is the mean over: two
/// girths, narrowed toward either end of the clothed run, `top` to `run`, so a
/// base near the crown or the foot stays centred on its own place.
fn averaged(run: f64, top: f64, at: f64, girth: f64) -> f64 {
    (2. * girth).min(at - top).min(run - at).max(0.)
}

/// The stem's centreline about a depth: the mean of its polyline over a
/// trunk's width either way, and the way that mean runs there. A stem's
/// polyline turns at every node by its crookedness, and a lattice laid on each
/// segment's own axis would tilt every cell against its neighbours; the trunk
/// the lattice wraps is the polyline with its turns shorter than its own
/// width smoothed away. The mean never reaches above `top`, where the crown's
/// own fronds leave the axis.
pub(super) fn centreline(
    tree: &Tree,
    stem: &[usize],
    depth: &[f64],
    top: f64,
    want: f64,
    girth: f64,
) -> (Vec3, Vec3) {
    let run = depth[depth.len() - 1];
    let mean = |at: f64| {
        const SAMPLES: u32 = 9;
        let at = at.clamp(top, run);
        let half = averaged(run, top, at, girth);
        let mut sum = Vec3::ZERO;
        for k in 0..SAMPLES {
            let d = at - half + 2. * half * f64::from(k) / f64::from(SAMPLES - 1);
            sum += along(tree, stem, depth, d).1;
        }
        sum * (1. / f64::from(SAMPLES))
    };
    let chord = mean(want - girth) - mean(want + girth);
    let axis = if chord.length_squared() > 1e-18 {
        chord.normalized()
    } else {
        along(tree, stem, depth, want).2
    };
    (mean(want), axis)
}

/// Where a depth below the apex falls on the stem: the node the base is borne
/// on, the point on the polyline, the stem's own direction there and its girth
/// there. The polyline is split for the base; the stem itself is untouched.
pub(crate) fn along(
    tree: &Tree,
    stem: &[usize],
    depth: &[f64],
    want: f64,
) -> (usize, Vec3, Vec3, f64) {
    let deepest = stem.len() - 1;
    if deepest == 0 {
        // A stem of one node is the edge below it, taken at its end.
        let node = &tree.nodes[stem[0]];
        let foot = node
            .parent
            .map_or(Vec3::ZERO, |p| tree.nodes[p as usize].position);
        let along = node.position - foot;
        let axis = match along.length_squared() > 1e-18 {
            true => along.normalized(),
            false => Vec3::Y,
        };
        return (stem[0], node.position, axis, node.radius);
    }
    let lower = depth
        .iter()
        .position(|&d| d >= want)
        .unwrap_or(deepest)
        .clamp(1, deepest);
    let (upper, at) = (stem[lower - 1], stem[lower]);
    let span = depth[lower] - depth[lower - 1];
    let t = if span > 1e-12 {
        ((want - depth[lower - 1]) / span).clamp(0., 1.)
    } else {
        0.
    };
    let (above, below) = (tree.nodes[upper].position, tree.nodes[at].position);
    let along = above - below;
    let axis = if along.length_squared() > 1e-18 {
        along.normalized()
    } else {
        Vec3::Y
    };
    // A node's radius is its distal edge and its start radius the proximal
    // one, so the stem's girth eases from the lower node's end to the upper's.
    let girth =
        tree.nodes[upper].radius + (tree.nodes[upper].start_radius - tree.nodes[upper].radius) * t;
    // A branch station belongs to its edge even when the lower end is
    // the common fork. Stem clothing retains its original parent.
    let owner = if tree.nodes[upper].stem { at } else { upper };
    (owner, above + (below - above) * t, axis, girth)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tree::Node;

    #[test]
    fn a_stem_level_with_a_base_is_asked_at_both_its_ends() {
        let ends = [0.5, 3.].map(|x| {
            let mut node = Node::root();
            node.position = Vec3::new(x, 0., 0.);
            node
        });
        let tree = Tree {
            nodes: ends.to_vec(),
            ..Default::default()
        };
        let base = LeafBase {
            at: 0,
            from: Vec3::ZERO,
            radial: Vec3::new(1., 0., 0.),
            heading: Vec3::new(1., 0., 0.),
            age: 0.,
            establishment: 1.,
            girth: 0.2,
            axis: Vec3::new(0., 1., 0.),
            swing: 0.,
            bark: 0.2,
            cell: [[0.1; 2]; 2],
            under: None,
        };
        let asked = |last: f64| swing(&tree, &[0, 1], &[0., 2.5], [0., last], &base);
        assert!((asked(2.5) - 3.).abs() < 1e-9);
        // The stretch and the base's height of 0.1 end within the segment.
        assert!((asked(1.) - 1.6).abs() < 1e-9);
    }
}
