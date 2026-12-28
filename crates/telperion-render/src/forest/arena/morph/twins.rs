//! Corners of a level's own that stand for corners the whole leaf has.
//!
//! A coarse leaf is drawn a little wider than the corners it was thinned from
//! (`cover.rs` in the core), on corners of its own with the same surface
//! coordinates. Such a leaf is still nested in the finer one, and no disjoint
//! partner of it: the finer corners move onto where its own stand. A
//! level that shares no corner with the finer one is handed over whole.

use std::collections::HashMap;

use super::connected_components;

/// One level's triangles over the whole element's corners.
pub(super) struct Twins {
    pub(super) indices: Vec<u32>,
    /// The whole element's corner each of the level's own stands for, and the
    /// own one of each.
    whole: HashMap<usize, usize>,
    own: HashMap<usize, usize>,
}

impl Twins {
    /// The corner of the whole element `v` stands for: itself, unless it is
    /// one of the level's own.
    pub(super) fn stands_for(&self, v: usize) -> usize {
        *self.whole.get(&v).unwrap_or(&v)
    }

    /// The level's own corner that stands for `v`, or `v` where it has none.
    pub(super) fn own(&self, v: usize) -> usize {
        *self.own.get(&v).unwrap_or(&v)
    }

    /// `level` with each corner of its own put back on the corner of `whole`
    /// that has its surface coordinates on the same leaf.
    pub(super) fn of(positions: &[f32], coords: &[f32], level: &[u32], whole: &[u32]) -> Self {
        let count = positions.len() / 3;
        let mut out = Self {
            indices: level.to_vec(),
            whole: HashMap::new(),
            own: HashMap::new(),
        };
        if coords.len() < 2 * count || level.iter().chain(whole).any(|&i| i as usize >= count) {
            return out;
        }
        let mut leaf_of = vec![None; count];
        for (k, leaf) in connected_components(count, whole).iter().enumerate() {
            leaf.iter().for_each(|&v| leaf_of[v] = Some(k));
        }
        if level.iter().all(|&i| leaf_of[i as usize].is_some()) {
            return out;
        }
        let coord = |v: usize| [coords[2 * v].to_bits(), coords[2 * v + 1].to_bits()];
        // The fingers of a joined leaf share coordinates: of the corners those
        // name, the nearest is meant.
        let mut corners: HashMap<(usize, [u32; 2]), Vec<usize>> = HashMap::new();
        for v in 0..count {
            if let Some(leaf) = leaf_of[v] {
                corners.entry((leaf, coord(v))).or_default().push(v);
            }
        }
        let apart = |a: usize, b: usize| -> f32 {
            let each = (0..3).map(|k| positions[3 * a + k] - positions[3 * b + k]);
            each.map(|d| d * d).sum()
        };
        let nearest = |v: usize, leaf: usize| {
            let of = corners.get(&(leaf, coord(v)))?.iter().copied();
            of.min_by(|&a, &b| apart(v, a).total_cmp(&apart(v, b)))
        };
        for part in connected_components(count, level) {
            // Its base and tip are still the leaf's and say which it is. A
            // step's blades share none, and stand for no one leaf.
            let Some(leaf) = part.iter().find_map(|&v| leaf_of[v]) else {
                continue;
            };
            let own = part.iter().filter(|&&v| leaf_of[v].is_none());
            let pairs = own.map(|&v| Some((v, nearest(v, leaf)?)));
            for (v, stands_for) in pairs.collect::<Option<Vec<_>>>().unwrap_or_default() {
                out.whole.insert(v, stands_for);
                out.own.insert(stands_for, v);
            }
        }
        for i in &mut out.indices {
            if let Some(&v) = out.whole.get(&(*i as usize)) {
                *i = v as u32;
            }
        }
        out
    }
}
