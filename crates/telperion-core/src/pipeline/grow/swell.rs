//! Pachycaul swelling of a stem's clear bole (`/traits/form/trunkSwell`): the
//! bottle and barrel trunks of the baobab, the bottle tree and the silk floss.
//! The grower's pipe-model wood is left as it grew; the drawn radius of each
//! stem's bole is multiplied by a profile that stands broad on the ground,
//! peaks in the bole and is one at the crown's base, so the boughs leave wood
//! of the girth they grew on. The root collar swells with the stems on it.

use super::arena::Arena;
use super::traits::Traits;
use crate::math::Vec3;
use crate::tree::Node;
use crate::{Error, Result};

/// The share of the leaf a stem carries that has left it for its laterals
/// where its clear bole ends: the lowest scaffold, read off the foliage. The
/// twigs a bole bears below it carry less than this between them.
const BOLE_LEAF_SHARE: f64 = 0.05;

/// Where ring `st` of a segment stands, drawn with `per_own` rings to each
/// of its own nodes: on its own node (`own_at`), or between two of them on
/// the line the wood is drawn along, the first from `seat`, the node the
/// segment stands on.
pub fn ring(seat: Vec3, own_at: impl Fn(usize) -> Vec3, st: usize, per_own: usize) -> Vec3 {
    let to = st.div_ceil(per_own);
    let past = st - (to - 1) * per_own;
    if past == per_own {
        return own_at(to);
    }
    let from = if to == 1 { seat } else { own_at(to - 1) };
    from + (own_at(to) - from) * (past as f64 / per_own as f64)
}

/// Zero at 0 with no slope or curvature, one at 1 with neither.
fn rise(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * t * (10.0 + t * (6.0 * t - 15.0))
}

/// The share of its peak a bole's swelling keeps at the ground: a pachycaul
/// trunk stands on a broad foot, never on an ankle.
pub const FOOT: f64 = 0.7;

/// The swelling at `h`, a share of the clear bole from the collar (0) to the
/// crown's base (1): twice continuously differentiable everywhere, `FOOT`
/// at the collar and below it, one at `at`, and zero from the crown's base.
pub fn bell(h: f64, at: f64) -> f64 {
    if h <= 0.0 {
        FOOT
    } else if h >= 1.0 {
        0.0
    } else if h < at {
        FOOT + (1.0 - FOOT) * rise(h / at)
    } else {
        rise((1.0 - h) / (1.0 - at))
    }
}

/// The main-stem segment that carries `seg` on, if any.
fn carried_on(seg: usize, is_main: &[bool], first_child: &[u32], next_sibling: &[u32]) -> usize {
    let mut c = first_child[seg];
    while c != u32::MAX && !is_main[c as usize] {
        c = next_sibling[c as usize];
    }
    c as usize
}

/// The rings a bole is drawn with, enough for its bell to read as a curve.
const BOLE_RINGS: f64 = 24.0;

/// Every live collar's stem and the length of its clear bole.
pub struct Boles<'a> {
    arena: &'a Arena,
    is_main: &'a [bool],
    children: (&'a [u32], &'a [u32]),
    found: Vec<(usize, f64)>,
}

impl<'a> Boles<'a> {
    /// Measures each stem's clear bole. `children` are the arena's child
    /// lists, as the conversion built them.
    pub fn measure(
        arena: &'a Arena,
        is_main: &'a [bool],
        children: (&'a [u32], &'a [u32]),
    ) -> Result<Self> {
        let segs = &arena.segs;
        let n = segs.len();
        let mut leaf_above = Vec::new();
        leaf_above.try_reserve_exact(n).map_err(|_| Error::Memory {
            store: "skeleton",
            needed: (n as u64).saturating_mul(8),
        })?;
        leaf_above.resize(n, 0.0_f64);
        for i in (0..n).rev() {
            if !segs[i].alive() {
                continue;
            }
            leaf_above[i] += arena.seg_leaf_area(i);
            if segs[i].parent != u32::MAX {
                leaf_above[segs[i].parent as usize] += leaf_above[i];
            }
        }
        let next = |seg: usize| carried_on(seg, is_main, children.0, children.1);
        let found = (0..n)
            .filter(|&i| segs[i].parent == u32::MAX && segs[i].alive())
            .map(|collar| (collar, clear_bole(collar, segs, &leaf_above, next)))
            .filter(|&(_, bole)| bole > 0.0)
            .collect();
        Ok(Self {
            arena,
            is_main,
            children,
            found,
        })
    }

    fn next(&self, seg: usize) -> usize {
        carried_on(seg, self.is_main, self.children.0, self.children.1)
    }

    /// Raises `steps`, the nodes each segment is drawn with, so every bole
    /// has `BOLE_RINGS` rings: the bell is a curve only where it is sampled.
    pub fn rings(&self, steps: &mut [u32]) {
        let segs = &self.arena.segs;
        for &(collar, bole) in &self.found {
            let (mut seg, mut from) = (collar, 0.0_f64);
            while seg != u32::MAX as usize && from < bole {
                let rings = (BOLE_RINGS * segs[seg].length / bole).ceil() as u32;
                steps[seg] = steps[seg].max(rings);
                from += segs[seg].length;
                seg = self.next(seg);
            }
        }
    }

    /// Multiplies the radius of every bole by `1 + trunkSwell · bell`, and
    /// returns each swollen node with its swelling and its edge's start's,
    /// in node order. A stem
    /// growing in swells by its share of a whole stem, so it is born
    /// unswollen as it is born from nothing. The root swells to carry the
    /// feet of the stems on it, each by the wood it brings.
    /// `seg_nodes` are each segment's first and last emitted node.
    pub fn swell(
        &self,
        nodes: &mut [Node],
        seg_nodes: (&[u32], &[u32]),
        traits: &Traits,
    ) -> Vec<(u32, f64, f64)> {
        let segs = &self.arena.segs;
        let mut swollen = Vec::new();
        let next = |seg: usize| self.next(seg);
        // The wood at the root, as it grew and with each stem's foot swollen.
        let (mut grown, mut feet) = (0.0_f64, 0.0_f64);
        for s in segs.iter().filter(|s| s.parent == u32::MAX && s.alive()) {
            grown += s.section;
            feet += s.section;
        }
        for &(collar, bole) in &self.found {
            let swell = traits.trunk_swell * f64::from(segs[collar].recruitment);
            // The bole as it is drawn: each node and how far along it stands.
            // The bell is laid on that length, so its ends are flat where the
            // rings are, whatever a segment's own length says.
            let foot = nodes[0].position;
            let mut drawn = Vec::new();
            let (mut head, mut length) = (foot, 0.0_f64);
            walk(collar, segs, seg_nodes, next, |s, _, node| {
                if s < bole {
                    length += nodes[node].position.distance(head);
                    head = nodes[node].position;
                    drawn.push((node, length));
                }
            });
            if length <= 0.0 {
                continue;
            }
            let swelling = |d: f64| 1.0 + swell * bell(d / length, traits.trunk_swell_at);
            feet += segs[collar].section * (swelling(0.0) * swelling(0.0) - 1.0);
            let mut below = 0.0;
            for (node, d) in drawn {
                let girth = swelling(d);
                let at = node as u32;
                let node = &mut nodes[node];
                // The swelling engulfs the stem's wander: an axis `girth`
                // times as wide keeps the square of that less of its wander
                // about its own line, so each ring leans, and its rim steps,
                // by `girth` times less than the unswollen stem's did.
                let line = foot + (head - foot) * (d / length);
                node.position = line + (node.position - line) * (1.0 / (girth * girth));
                node.radius *= girth;
                // An edge's proximal radius is never under its distal one
                // (`Tree::validate`), so where the bole widens upward the
                // edge starts at the girth it ends on.
                let start = (node.start_radius * swelling(below)).max(node.radius);
                swollen.push((at, girth, start / node.start_radius));
                node.start_radius = start;
                below = d;
            }
        }
        // The root carries the feet of its stems, and is listed first: the
        // roots are laid out for the root that grew and drawn this much wider.
        if grown > 0.0 && feet > grown {
            let foot = (feet / grown).sqrt();
            swollen.push((0, foot, foot));
            nodes[0].radius *= foot;
            nodes[0].start_radius *= foot;
        }
        swollen.sort_unstable_by_key(|s| s.0);
        swollen
    }
}

/// Calls `each` with every node of the stem on `collar`, from the collar up:
/// how far along the stem its edge starts, the edge's length, and the node.
fn walk(
    collar: usize,
    segs: &[super::arena::Segment],
    seg_nodes: (&[u32], &[u32]),
    next: impl Fn(usize) -> usize,
    mut each: impl FnMut(f64, f64, usize),
) {
    let (mut seg, mut from) = (collar, 0.0_f64);
    while seg != u32::MAX as usize && seg_nodes.0[seg] != u32::MAX {
        let (first, last) = (seg_nodes.0[seg] as usize, seg_nodes.1[seg] as usize);
        let step = segs[seg].length / (last - first + 1) as f64;
        for (k, node) in (first..=last).enumerate() {
            each(from + step * k as f64, step, node);
        }
        from += segs[seg].length;
        seg = next(seg);
    }
}

/// The length of the stem on `collar` below its crown, in whole segments:
/// to the end of the first across which the leaf the stem still carries has
/// fallen by `BOLE_LEAF_SHARE` of what it carries at the collar, the node
/// the lowest scaffold leaves. A stem bearing no leaf is all bole.
fn clear_bole(
    collar: usize,
    segs: &[super::arena::Segment],
    leaf_above: &[f64],
    next: impl Fn(usize) -> usize,
) -> f64 {
    let crown = (1.0 - BOLE_LEAF_SHARE) * leaf_above[collar];
    let (mut seg, mut length) = (collar, 0.0_f64);
    loop {
        length += segs[seg].length;
        let on = next(seg);
        if on == u32::MAX as usize || (crown > 0.0 && leaf_above[on] <= crown) {
            return length;
        }
        seg = on;
    }
}
