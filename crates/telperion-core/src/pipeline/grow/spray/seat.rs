//! How each leaf of a shoot of narrow leaves stands on the twig. A plain
//! leaf's blade is drawn down to it, for a few triangles fewer. Of a notched
//! one the mask cuts just that part away, so it keeps its stalk.
use super::{keep_solid, stands_on_peg};
use crate::math::Vec3;
use crate::pipeline::foliage::Element;
use std::borrow::Cow;

/// How far a blade grows back past its stalk before it stands on that alone,
/// as a share of its length.
const OPEN: f64 = 0.02;

/// How the copies of one leaf stand.
pub(in crate::pipeline::grow) struct Seat<'a> {
    base: &'a Element,
    /// Where its stalk's ten vertices begin, of a leaf that has them.
    peg: Option<usize>,
    /// How far a notch has let the blade go, from 0 to 1.
    free: f64,
}

impl<'a> Seat<'a> {
    pub fn new(base: &'a Element) -> Self {
        let peg = base.anatomy.as_ref().filter(|_| stands_on_peg(base));
        Self {
            base,
            peg: peg.map(|a| a.vertices.end),
            free: (f64::from(base.basal()) / OPEN).min(1.),
        }
    }

    /// The triangles of one copy: `blade`'s, and of a notched leaf that draws
    /// no stalk one side of it, cap to cap.
    pub fn drawn(&self, blade: &'a [u32]) -> Cow<'a, [u32]> {
        let Some(peg) = self.peg.filter(|_| self.free > 0.) else {
            return blade.into();
        };
        if blade.iter().any(|&i| i as usize >= peg) {
            return blade.into();
        }
        let first = self.base.anatomy.as_ref().map_or(0, |a| a.indices.end);
        [blade, &self.base.indices[first..first + 12]]
            .concat()
            .into()
    }

    /// Lets go what a seated copy's triangles, those of `list` past `first`,
    /// hold without an area: a stalk begins at no width.
    pub fn keep(&self, positions: &[Vec3], list: &mut Vec<u32>, first: usize) {
        if self.peg.is_some() && self.free > 0. {
            let copy = list.split_off(first);
            keep_solid(positions, &copy, list);
        }
    }

    /// Seats a copy, its vertices `at`, on the twig at `foot`: the blade's
    /// lowest corner there, or as a notch opens back in its own place, while
    /// the stalk grows to its full width.
    pub fn place(&self, at: &mut [Vec3], foot: Vec3) {
        let Some(peg) = self.peg else { return };
        if self.free == 0. {
            at[0] = foot;
            return;
        }
        at[0] = foot.lerp(at[0], self.free);
        for ring in 0..2 {
            let middle = at[peg + 8 + ring];
            for v in &mut at[peg + 4 * ring..][..4] {
                *v = middle.lerp(*v, self.free);
            }
        }
    }
}
