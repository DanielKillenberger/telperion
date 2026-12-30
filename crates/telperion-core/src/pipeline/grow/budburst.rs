//! The one calendar of a tree's life: how often its buds have opened by an age,
//! in which year it last flowered, and how old its wood is by then. A year is
//! grown when its buds open. Until then the tree of last summer stands, with
//! every twig and fruit it had, through autumn and winter.
use super::autumn::Remember;
use crate::{family::Family, foliage::BloomParams};

/// How far into the time a new shoot takes to lengthen it leaves its bud, a
/// hundredth of its length long.
const OUT_OF_BUD: f64 = 0.05891;

/// When a new shoot sets out, and when it has its length.
fn lengthens(p: &BloomParams) -> (f64, f64) {
    (p.budburst - 0.04, p.budburst + 0.14)
}

/// The share of their length the year's shoots have at the time `phase` of it.
pub(super) fn elongation(p: &BloomParams, phase: f64) -> f64 {
    let (from, to) = lengthens(p);
    let t = ((phase - from) / (to - from)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

/// The last moment of the calendar year at which its buds are closed.
pub(crate) fn opening(p: &BloomParams) -> f64 {
    let (from, to) = lengthens(p);
    from + OUT_OF_BUD * (to - from)
}

/// Whether the buds of the calendar year are still closed at `phase` of it.
pub(super) fn closed(p: &BloomParams, phase: f64) -> bool {
    phase <= opening(p)
}

/// Whether a tree of `family` flowers at its ends, and along its shoots or on
/// old wood.
fn flowering(family: &Family) -> [bool; 2] {
    let bloom = &family.bloom;
    let ends = super::convert::flowering_share(&family.supernatural, bloom.flowering);
    let along = bloom.lateral_flowering.max(bloom.old_wood_flowering);
    [ends > 0., along > 0.]
}

/// Whether a tree of `family` flowers anywhere, so that fruit can hang on it.
pub(crate) fn flowers(family: &Family) -> bool {
    flowering(family).contains(&true)
}

/// Whether what flowered last year still hangs at `phase` of this one, whose
/// flowers are not open yet.
#[cfg(feature = "geometry")]
fn hangs(p: &BloomParams, phase: f64) -> bool {
    phase < p.opens && p.fruits() && 1. + phase - p.opens < p.falls()
}

#[cfg(not(feature = "geometry"))]
fn hangs(_: &BloomParams, _: f64) -> bool {
    false
}

/// Whether last year's fruit may hang at `phase` on a tree whose buds are open.
pub(super) fn outlasts(p: &BloomParams, phase: f64, flowers: bool) -> bool {
    !closed(p, phase) && flowers && hangs(p, phase)
}

/// Whether a limb still carries its twigs as last summer laid them: until its
/// new shoots have their length, and as long as last year's fruit hangs there.
pub(super) fn keeps(p: &BloomParams, phase: f64, flowers: bool) -> bool {
    !closed(p, phase) && (elongation(p, phase) < 1. || outlasts(p, phase, flowers))
}

/// What a tree of `family` is to remember of a summer when its buds open: how
/// its twigs were laid, and what it flowered on, where its fruit hangs on past
/// that day.
pub(crate) fn remember(family: &Family) -> Option<Remember> {
    let bloom = &family.bloom;
    let [_, along] = flowering(family);
    let fruit = flowers(family) && hangs(bloom, opening(bloom));
    let twigs = family.traits.to_traits().cauline_frac > 0.;
    (fruit || twigs).then_some(Remember {
        fruit,
        along,
        canopy: family.canopy,
    })
}

/// How often the buds of a tree have opened by the age `at`: once in every
/// calendar year of its life, the one `at` lies in counted once they are open.
/// A tree of whole years has had as many springs, or one less where its
/// birthday is in winter.
pub(crate) fn springs(at: f64, p: &BloomParams) -> u32 {
    let (now, birthday) = (p.phase(at), p.phase(0.));
    let year = (at.floor() as u32).saturating_add(u32::from(now < birthday));
    year.saturating_sub(u32::from(closed(p, now)))
}

/// The age `at` counted from the tree's first spring on, in which its wood and
/// its fronds are dated: a year less where its birthday is in winter.
pub(crate) fn dated(at: f64, p: &BloomParams) -> f64 {
    at - f64::from(u8::from(closed(p, p.phase(0.))))
}

/// The year of its life in which a tree of so many `springs` last flowered, at
/// the time `now` of the calendar year.
#[cfg(feature = "geometry")]
pub(crate) fn flowered(springs: u32, p: &BloomParams, now: f64) -> i64 {
    let year = i64::from(springs) + i64::from(closed(p, now));
    year - i64::from(now < p.opens)
}
