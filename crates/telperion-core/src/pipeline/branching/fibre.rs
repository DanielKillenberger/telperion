//! The loose fibre a stem wears below its crown. Two plants make it from two
//! tissues. A tree fern's stem sends roots down its own outside: they last,
//! so the coat is whole to the foot. A palm's dead leaf leaves the woven
//! fibre of its sheath: short, crossed every way, and gone with the years.
//! One law draws both, by how much a stem makes, how long it grows and how
//! fast it wears.
//!
//! A strand is a thin round run of wood hung after the radius solve, as a
//! leaf base is. It lies on the coat at the angle it grew at, less the longer
//! and heavier it is, and breaks the trunk's outline; the coat itself is the
//! bark's own relief.
use super::leaf_bases::{centreline, laid, reach, Laid};
use crate::{
    math::{smoothstep, Transcendental, Vec3},
    pipeline::foliage::{self, CanopyParams},
    support::{evenly, organ, placement_key},
    tree::{Node, NodeKind, Tree},
};

/// Loose strands on a square metre of bark at a full share.
const STRANDS: f64 = 500.;
/// A strand's radius in metres, and the share of it left at its loose end.
const RADIUS: f64 = 0.004;
const FRAYED: f64 = 0.4;
/// The length at which the weight of a fibre has halved the angle it grew
/// at, and the widest that angle is, in radians.
const HANGS: f64 = 0.15;
const CROSSED: f64 = 1.4;
/// The share of the stem's girth a strand's curve rises above its root inside
/// the wood, at the most: 4/27 of its way out of the middle, and its own radius.
const RISES: f64 = 0.2;
/// The nodes one strand is drawn through.
pub(super) const NODES: usize = 2;

/// One strand: the stem node that bears it, its points and their radii.
pub(super) struct Tuft {
    at: usize,
    points: [Vec3; NODES],
    radii: [f64; NODES],
}

/// Whether this table hangs any fibre.
pub(super) fn bearing(p: &CanopyParams) -> bool {
    p.stem_fibre > 0. && p.stem_fibre_length > 0. && p.rosette_fronds > 0.
}

/// Every strand on this tree, down each stem from its crown.
pub(super) fn tufts(tree: &Tree, p: &CanopyParams, drawn: &dyn Fn(f64) -> f64) -> Vec<Tuft> {
    if !bearing(p) {
        return Vec::new();
    }
    let mut out = Vec::new();
    for rosette in foliage::rosettes(tree) {
        let stem = foliage::stem_node(tree, &rosette);
        let Laid {
            stem: nodes,
            depth,
            coat,
            gone,
        } = laid(tree, &rosette);
        if nodes.len() < 2 {
            continue;
        }
        let run = coat.run;
        let top = reach(tree, &rosette, p, run);
        let clothed = run - top;
        let bark = std::f64::consts::TAU * coat.girth * clothed;
        let slots = (STRANDS * bark.max(0.)).ceil() as u32;
        let (reference, _) = foliage::frame(coat.pointed());
        // The face a cut left at this stem's end, and where it stands.
        let face = tree.faces.iter().find(|f| f.at as usize == nodes[0]);
        let face = face.map(|f| (f.plane.normal, tree.nodes[nodes[0]].position));
        for slot in 0..slots {
            let key = placement_key(stem, slot);
            let draw = |of: u32| 0.5 + 0.5 * evenly(key, organ::FIBRE + of);
            let age = (f64::from(slot) + draw(0)) / f64::from(slots);
            let kept = p.stem_fibre * (1. - p.stem_fibre_wear * age);
            // A strand comes in from nothing as the share reaches its draw.
            let grown = smoothstep(0., 0.2, 1.2 * kept - draw(1));
            if grown <= 0. {
                continue;
            }
            let want = top + clothed * age - gone;
            if want < 0. {
                continue;
            }
            let (at, _, _, girth) = super::along(tree, &nodes, &depth, want);
            let (from, axis) = centreline(tree, &nodes, &depth, (top - gone).max(0.), want, girth);
            let (sin, cos) = (std::f64::consts::TAU * draw(2)).sin_cos_fixed();
            let normal = (reference - axis * reference.dot(axis)).normalized();
            let radial = (normal * cos + axis.cross(normal) * sin).normalized();
            let on = |at: Vec3, out: Vec3, off: f64| at + out * (girth * drawn(at.y) + off);
            let root = on(from, radial, 0.);
            // It rises a little inside the wood before it comes out: rooted
            // this near a cut it went with the wood above. A stem seldom
            // stands square to its face, so one side of it is nearer.
            let under = face.map_or(want, |(out, end)| want.min(out.dot(end - root)));
            if under < gone.min(RISES * girth) {
                continue;
            }
            // No longer than the way to the soil.
            let length =
                (p.stem_fibre_length * grown * (0.5 + 0.5 * draw(3))).min(run - gone - want);
            let strays = CROSSED * evenly(key, organ::FIBRE + 4);
            let (across, down) = (strays * HANGS / (HANGS + length)).sin_cos_fixed();
            // It goes round the stem as it goes down. Few stand off far:
            // most lie on the coat.
            let thick = RADIUS * grown.sqrt();
            let loose = length * 0.16 * draw(5).powi(6);
            let round = radial.rotate(axis, length * across / girth);
            let low = from - axis * (length * down);
            out.push(Tuft {
                at,
                points: [root, on(low, round, thick + loose)],
                // All wood is drawn wider near the foot; a strand is not.
                radii: [thick / drawn(from.y), FRAYED * thick / drawn(low.y)],
            });
        }
    }
    out
}

/// The nodes of every strand appended to `nodes`, whose first stands at
/// node `start` of the tree.
pub(super) fn hang(tufts: &[Tuft], start: usize, nodes: &mut Vec<Node>) {
    for tuft in tufts {
        let first = (start + nodes.len()) as u32;
        let base = tuft.radii[0];
        for k in 0..NODES {
            let before = k.checked_sub(1);
            nodes.push(Node {
                position: tuft.points[k],
                parent: Some(before.map_or(tuft.at as u32, |b| first + b as u32)),
                radius: tuft.radii[k].max(1e-6),
                start_radius: before.map_or(base, |b| tuft.radii[b]).max(1e-6),
                base_radius: base.max(1e-6),
                branch: first,
                kind: NodeKind::Branch,
                stem: false,
                ..Node::root()
            });
        }
    }
}
