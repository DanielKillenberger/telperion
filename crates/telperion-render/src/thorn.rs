//! Prickles are drawn in the flowers' set: a tree's florets, their stalks and
//! then its prickles, one placement each, over one element whose levels are
//! the stalks', the prickles' and the florets' in turn. So they pass through
//! every pass a flower does, and a tree without any pays nothing.
//!
//! What tells them apart is a mark no floret's words can hold (`word`), and
//! surface coordinates below any stalk's (`COORD`). `thorn.wgsl` reads both.
use std::borrow::Cow;

use telperion_core::{
    foliage::{Element, Instances, Level, Reference},
    math::Vec3,
    mesh::{Foliage, Thorns, TreeMesh},
};

/// The surface coordinate of a prickle's foot; its point is one less.
const COORD: f32 = -4.0;
/// A level's deviation is in prickle lengths times this, so that no floret is
/// near enough to be drawn as one: a stalk's levels stand off as far.
const APART: f64 = 1e20;
/// The finest level strays by nothing, which only an element's last level may.
const LEAST: f64 = 1e-9;

/// The high half of a prickle's last word: a half float of 4 and more, which no
/// floret is large enough for, counted on from there. The remainder is how long
/// it is and how thick its limb is in its own lengths, each to an even share of a
/// doubling. No limb is thinner than a third of a prickle on it (the grower's
/// `STANDS`), and the codes reach 680 lengths: a trunk of 7 m under one of 1 cm.
const MARK: u32 = 0x4400;
const LENGTHS: Codes = Codes(1e-4, 18.0, 256);
const LIMBS: Codes = Codes(1.0 / 3.0, 5.0, 56);

/// The least value coded, the codes to a doubling, and how many there are.
struct Codes(f64, f64, u32);

impl Codes {
    fn code(&self, value: f64) -> u32 {
        let code = ((value / self.0).max(1.0).log2() * self.1).round();
        (code as u32).min(self.2 - 1)
    }
}

fn word(length: f64, radius: f64) -> u32 {
    MARK + LIMBS.code(radius / length) * LENGTHS.2 + LENGTHS.code(length)
}

/// What a tree bears on its wood besides leaves: its flowers as they are, or
/// with its prickles behind them.
pub(crate) fn borne(mesh: &TreeMesh) -> Option<Cow<'_, Foliage>> {
    let flowers = mesh.organ.as_ref();
    let Some(thorns) = &mesh.thorns else {
        return flowers.map(Cow::Borrowed);
    };
    let flowers = flowers.filter(|f| !f.instances.is_empty());
    Some(Cow::Owned(Foliage {
        element: element(flowers.map(|f| &f.element), thorns),
        instances: instances(flowers.map(|f| &f.instances), thorns),
    }))
}

/// How many placements that is, before they are joined.
pub(crate) fn count(mesh: &TreeMesh) -> usize {
    let thorns = mesh.thorns.as_ref().map(|t| &t.foliage);
    let sets = [mesh.organ.as_ref(), thorns].into_iter().flatten();
    sets.map(|set| set.instances.len()).sum()
}

/// The run each of its prickles stands on, the last of what it bears.
pub(crate) fn runs(mesh: &TreeMesh) -> &[u32] {
    mesh.thorns.as_ref().map_or(&[], |t| &t.runs)
}

/// How many of `element`'s levels from the coarsest are a flower's stalks'
/// and how many after them are prickles'.
pub(crate) fn levels(element: &Element) -> [usize; 2] {
    let starts = |level: &Level| {
        let first = element.level_indices.get(level.indices.start as usize);
        first.and_then(|&i| element.coords.get(2 * i as usize))
    };
    let front = crate::card::rachis_levels(element);
    let prickles = element.levels[..front]
        .iter()
        .filter(|l| starts(l).is_some_and(|x| *x <= COORD))
        .count();
    [front - prickles, prickles]
}

fn element(flowers: Option<&Element>, thorns: &Thorns) -> Element {
    let own = &thorns.foliage.element;
    let mut out = flowers.cloned().unwrap_or_default();
    let (base, at) = (out.positions.len() as u32, out.level_indices.len() as u32);
    // An element's own coordinates may be left out where it has none.
    out.coords.resize(2 * out.positions.len(), 0.0);
    let scale = 1.0 / thorns.length;
    out.positions
        .extend(own.positions.iter().map(|&p| p * scale));
    let up = own.coords.chunks_exact(2).map(|c| [COORD - c[0], 0.0]);
    out.coords.extend(up.flatten());
    // None of its corners turns as a cone's scale does.
    if !out.hinges.is_empty() {
        out.hinges.resize(out.positions.len(), Default::default());
    }
    out.level_indices
        .extend(own.level_indices.iter().map(|i| base + i));
    let levels = own.levels.iter().map(|level| Level {
        indices: at + level.indices.start..at + level.indices.end,
        deviation: (level.deviation * scale).max(LEAST) * APART,
    });
    let front = crate::card::rachis_levels(&out);
    out.levels.splice(front..front, levels);
    if flowers.is_none() {
        out.indices = own.indices.clone();
        if let Some(finest) = out.levels.last_mut() {
            finest.deviation = 0.0;
        }
    }
    out
}

fn instances(flowers: Option<&Instances>, thorns: &Thorns) -> Instances {
    let own = &thorns.foliage.instances;
    let none = Instances::new(own.reference);
    let flowers = flowers.unwrap_or(&none);
    let (a, b) = (flowers.reference, own.reference);
    let least = |a: Vec3, b: Vec3| Vec3::new(a.x.min(b.x), a.y.min(b.y), a.z.min(b.z));
    let low = least(a.min, b.min);
    let high = -least(-a.max(), -b.max());
    let reference = Reference::spanning(low, high);
    let count = flowers.len() + own.len();
    let mut out = Instances::new(reference);
    (out.thinned, out.source_prefix) = (flowers.thinned, flowers.source_prefix);
    out.overlap = flowers.overlap;
    out.leaves = Vec::with_capacity(count);
    let moved = |leaf: &_| a.moved(*leaf, &reference, 1.0);
    out.leaves.extend(flowers.leaves.iter().map(moved));
    let radii = thorns.radii.iter().map(|&r| f64::from(r));
    let stood = own.leaves.iter().zip(radii).map(|(&leaf, radius)| {
        let [turn, xy, z] = b.moved(leaf, &reference, 1.0);
        let length = b.scale(leaf) * thorns.length;
        [turn, xy, z & 0xffff | word(length, radius) << 16]
    });
    out.leaves.extend(stood);
    if !(flowers.sky_visibility.is_empty() && own.sky_visibility.is_empty()) {
        for from in [flowers, own] {
            let open = std::iter::repeat_n(255, from.len());
            match from.sky_visibility.is_empty() {
                true => out.sky_visibility.extend(open),
                false => out.sky_visibility.extend(&from.sky_visibility),
            }
        }
    }
    if !flowers.development.is_empty() {
        out.development.clone_from(&flowers.development);
        out.development.resize(count, [0; 4]);
    }
    if !flowers.scales.is_empty() {
        out.scales.clone_from(&flowers.scales);
        out.scales.resize(count, [0; 2]);
    }
    out
}

#[cfg(test)]
mod tests;
