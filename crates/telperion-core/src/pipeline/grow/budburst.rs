//! A year is grown when its buds open. Until then the tree of last summer
//! stands, with every twig and fruit it had, through autumn and winter.
use super::autumn::Remember;
use crate::{family::Family, foliage::BloomParams};

/// The share of its length up to which a new shoot is still in its bud.
const IN_BUD: f64 = 0.01;

/// The share of their length the year's shoots have at the time `phase` of it.
pub(super) fn elongation(p: &BloomParams, phase: f64) -> f64 {
    let (from, to) = (p.budburst - 0.04, p.budburst + 0.14);
    let t = ((phase - from) / (to - from)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

/// Whether the buds of the calendar year are still closed at `phase` of it.
pub(super) fn closed(p: &BloomParams, phase: f64) -> bool {
    elongation(p, phase) <= IN_BUD
}

/// Whether what flowered last year may still hang at `phase` of this one, when
/// its buds are open and its flowers are not.
#[cfg(feature = "geometry")]
pub(super) fn outlasts(p: &BloomParams, phase: f64) -> bool {
    let open = !closed(p, phase) && phase < p.opens;
    open && p.fruits() && 1. + phase - p.opens < p.falls()
}

#[cfg(not(feature = "geometry"))]
pub(super) fn outlasts(_: &BloomParams, _: f64) -> bool {
    false
}

/// What a tree of `family` is to remember of a summer when its buds open: the
/// wood it flowered on, where its fruit hangs on past that day.
pub(crate) fn remember(family: &Family) -> Option<Remember> {
    let bloom = &family.bloom;
    let tips = super::convert::flowering_share(&family.supernatural, bloom.flowering);
    let along = bloom.lateral_flowering.max(bloom.old_wood_flowering) > 0.;
    // The buds are open from here on, a day or two late.
    let opened = bloom.budburst - 0.02;
    (outlasts(bloom, opened) && (along || tips > 0.)).then_some(Remember { along })
}

/// How often the buds of a tree have opened by the age `at`: its years, less
/// the one that ends at the next whole age while the buds of that are closed.
pub(crate) fn springs(at: f64, p: &BloomParams) -> u32 {
    let year = at.ceil();
    let (now, start) = (p.phase(at), p.phase(0.));
    let turned = now < start;
    let opened = match (at < year, closed(p, start)) {
        (false, _) => !closed(p, now),
        // A year from winter to winter has its spring in it.
        (true, true) => turned || !closed(p, now),
        // One from summer to summer has the turn of the year before it.
        (true, false) => turned && !closed(p, now),
    };
    (year as u32).saturating_sub(u32::from(!opened))
}
