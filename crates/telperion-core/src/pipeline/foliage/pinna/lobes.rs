//! The coarser steps of a small blade that divides in its turn. Rows chosen
//! from the finest cannot keep its lobes, or its breadth where they are gone,
//! so these steps have corners of their own.
use super::{collapsed, pinnule::strip};
use crate::{math::Vec3, pipeline::foliage::levels::distance_to_triangle};
use std::ops::Range;

/// A lobed blade in fewer triangles: a narrow core from notch to notch, and
/// one triangle a lobe on it.
pub(super) struct Lobes {
    /// The rows drawn whole: below the first lobe, the core's, and above.
    pub(super) core: Vec<usize>,
    /// Each lobe's notch, point and next notch.
    pub(super) points: Vec<[usize; 3]>,
    /// The rows the coarse step's triangles reach between: the last its web
    /// is whole at, and the one beside the tip.
    pub(super) ends: [usize; 2],
    /// How far out the corners of their own stand that this step, the plain
    /// and the coarse one have, as multiples of the row's: each then covers
    /// what the lobes do.
    pub(super) out: [f64; 3],
}

impl Lobes {
    /// The lobes between the notches of the outline `at`, where it has any. The
    /// first `webbed` rows are held to the next blade.
    pub(super) fn of(at: &[(f64, f64)], webbed: usize) -> Option<Self> {
        let wide = |k: usize| at[k].1;
        let inner = 1..at.len().saturating_sub(1);
        let notches: Vec<usize> = inner
            .filter(|&k| wide(k) < wide(k - 1) && wide(k) < wide(k + 1))
            .collect();
        let widest = |among: Range<usize>| among.max_by(|&a, &b| wide(a).total_cmp(&wide(b)));
        let (&first, &last) = (notches.first()?, notches.last()?);
        let points: Vec<_> = notches
            .windows(2)
            .filter_map(|n| Some([n[0], widest(n[0] + 1..n[1])?, n[1]]))
            .collect();
        if points.is_empty() {
            return None;
        }
        // The rib bends little enough for one row midway to follow it.
        let mut core = vec![0, widest(1..first)?, first, notches[notches.len() / 2]];
        core.extend([last, widest(last + 1..at.len())?]);
        core.dedup();
        Some(Self {
            core,
            points,
            ends: [webbed.max(1) - 1, at.len() - 1],
            out: [1.; 3],
        })
    }

    /// The rows a corner of a step's own stands on, in the order they follow
    /// the blade's tip in, and which of `out` it goes by.
    pub(super) fn own(&self, plain: [usize; 2]) -> impl Iterator<Item = (usize, usize)> + '_ {
        let points = self.points.iter().map(|l| (l[1], 0));
        (points.chain(plain.map(|k| (k, 1)))).chain(self.ends.map(|k| (k, 2)))
    }

    /// The triangles over the core, and of each lobe with its own point after
    /// the blade's `tip`.
    pub(super) fn triangles(&self, tip: usize, footed: bool, mirrored: bool) -> Vec<[u32; 3]> {
        let mut out = strip(&self.core, tip, footed, mirrored);
        for (k, lobe) in self.points.iter().enumerate() {
            let [a, _, b] = lobe.map(|k| 1 + 2 * k as u32);
            let p = (tip + 1 + 2 * k) as u32;
            out.extend([[a, b, p], [a + 1, p + 1, b + 1]]);
        }
        out
    }

    /// The coarse step's triangles, between its own corners and the blade's
    /// tip, by which the renderer knows whose they are.
    pub(super) fn oblong(&self, tip: usize) -> Vec<[u32; 3]> {
        let l = (tip + 5 + 2 * self.points.len()) as u32;
        vec![
            [l, l + 1, l + 3],
            [l, l + 3, l + 2],
            [l + 2, l + 3, tip as u32],
        ]
    }

    /// The plain step's triangles `list` with its rows on corners of its own.
    pub(super) fn slimmed(&self, list: &mut [[u32; 3]], plain: [usize; 2], tip: usize) {
        for corner in list.iter_mut().flatten() {
            let row = plain
                .iter()
                .position(|k| (*corner as usize).wrapping_sub(1) / 2 == *k);
            if let Some(row) = row.filter(|_| *corner > 0) {
                let own = tip + 1 + 2 * (self.points.len() + row);
                *corner = own as u32 + (*corner - 1) % 2;
            }
        }
    }
}

/// How far the points `margin` of a blade that the outline of `list` leaves
/// are from it, on the mean. The outline is the edges only one triangle has. A
/// step that keeps every lobe shows by this, no longer by its worst corner.
pub(super) fn off_outline(margin: &[Vec3], points: &[Vec3], list: &[[u32; 3]]) -> f64 {
    let edges: Vec<[u32; 2]> = (list.iter())
        .filter(|t| !collapsed(points, t))
        .flat_map(|&[a, b, c]| [[a, b], [b, c], [c, a]])
        .collect();
    let alone = |&&[a, b]: &&[u32; 2]| !edges.contains(&[b, a]);
    let outline: Vec<_> = (edges.iter().filter(alone))
        .map(|e| e.map(|i| points[i as usize]))
        .collect();
    let off = |p: &Vec3| {
        let each = outline
            .iter()
            .map(|&[a, b]| distance_to_triangle(*p, a, b, b));
        each.fold(f64::INFINITY, f64::min)
    };
    let left: Vec<f64> = margin.iter().map(off).filter(|&d| d > 1e-9).collect();
    left.iter().sum::<f64>() / left.len().max(1) as f64
}
