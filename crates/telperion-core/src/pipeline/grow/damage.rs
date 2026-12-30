//! A cut: the wood inside a region goes, with everything it carried, and the
//! wood left behind remembers the wound (fn-16).
use super::arena::{Arena, Segment, FLAG_ALIVE, FLAG_SEVERED, FLAG_TERMINAL_ALIVE};
use super::convert::LimbWood;
use super::propose::{continuation_key, woken_key};
use super::rings::{radius, Outline, Sawn, Taper};
use super::rng::{dot, sub};
use super::setting::Placed;
use super::solid::Solid;
use super::traits::{round_half_up_u32, Traits};
use super::twigs::SegSpan;
use super::unfolded::Leaves;
use super::whole::Whole;
use crate::math::Transcendental;
use crate::pipeline::SLIVER_M;
use crate::tree::{mix32, node_key, Before, CutTool, Drawn, Grain};
use std::collections::BTreeSet;

/// Path length toward the root over which a wound's release halves.
const WOUND_REACH_M: f64 = 1.0;

/// What a cut took. All zero where the region met no living wood.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(feature = "json", derive(serde::Serialize, serde::Deserialize))]
pub struct CutOutcome {
    /// Axes the cut went through, part-way along a segment or at a joint.
    /// Each is counted once. Zero where the cut took twigs alone.
    pub severed: u32,
    /// Segments removed whole.
    pub removed_segments: u32,
    /// Carbon taken from the tree's stocks, kg: wood, twigs and leaves,
    /// each with the root share the model ties to it.
    pub removed_carbon: f64,
    /// Reserve carbon lost with the removed sapwood, kg.
    pub removed_reserve: f64,
}

/// Structural carbon one segment holds, with its root shares, as
/// `compute_arena_stocks` counts it.
pub(super) fn carbon(arena: &Arena, i: usize, traits: &Traits) -> f64 {
    let s = &arena.segs[i];
    let st = arena.seg_storage(i);
    ((s.section - st) * s.length + arena.seg_fine_vol(i))
        * traits.rho_c()
        * (1.0 + traits.coarse_root_ratio)
        + st * s.length * traits.rho_storage_c() * (1.0 + traits.coarse_root_ratio)
        + arena.seg_leaf_area(i) * traits.lma_c * (1.0 + traits.fine_root_ratio)
}

/// Carbon in the living sapwood, which caps the reserve.
pub(super) fn sapwood(arena: &Arena) -> f64 {
    let live = arena.segs.iter().enumerate().filter(|(_, s)| s.alive());
    live.map(|(i, s)| s.sapwood * s.length + arena.seg_fine_vol(i))
        .sum()
}

/// How far along `parent` the base of `child` sits, as a share of its length.
fn attach(parent: &Segment, child: &Segment) -> f64 {
    let axis = sub(parent.tip_v3(), parent.base_v3());
    let along = dot(sub(child.base_v3(), parent.base_v3()), axis);
    (along / dot(axis, axis).max(f64::MIN_POSITIVE)).clamp(0.0, 1.0)
}

/// Takes from `reserve` the share that left with the sapwood, `before` the
/// cut. What it took.
pub(super) fn drain(arena: &Arena, before: f64, reserve: &mut f64) -> f64 {
    let lost = *reserve * (1.0 - sapwood(arena) / before.max(f64::MIN_POSITIVE));
    let lost = lost.clamp(0.0, *reserve);
    *reserve -= lost;
    lost
}

/// True where segment `i` goes with the wood it stands on, which keeps the
/// share `keep` of its length.
fn carried(segs: &[Segment], keep: &[f64], i: usize) -> bool {
    let p = segs[i].parent as usize;
    segs[i].parent != u32::MAX
        && (keep[p] == 0.0 || (keep[p] < 1.0 && attach(&segs[p], &segs[i]) > keep[p]))
}

/// The share of each segment that stays: 1 whole, 0 removed, between the two
/// severed there. A branch goes with the wood it stands on. `enters` says at
/// which share of its drawn chord a segment goes into the cut.
fn kept(
    arena: &Arena,
    drawn: &[Option<SegSpan>],
    enters: impl Fn(usize, &SegSpan) -> Option<f64>,
) -> Vec<f64> {
    let segs = &arena.segs;
    let mut keep = vec![1.0f64; segs.len()];
    for (i, s) in segs.iter().enumerate() {
        if !s.alive() || carried(segs, &keep, i) {
            keep[i] = 0.0;
            continue;
        }
        let Some(span) = &drawn[i] else {
            continue;
        };
        if let Some(t) = enters(i, span) {
            let t = t * span.end;
            if t * s.length < SLIVER_M {
                keep[i] = 0.0;
            } else if (span.end - t) * s.length >= SLIVER_M {
                keep[i] = t;
            }
        }
    }
    keep
}

/// Shortens segment `i` to the share `t` of its length, with that share of
/// its dormant buds and of each cohort's shoots.
fn truncate(arena: &mut Arena, i: usize, t: f64) {
    let s = &mut arena.segs[i];
    for a in 0..3 {
        s.tip[a] = s.base[a] + (s.tip[a] - s.base[a]) * t as f32;
    }
    let length = s.length * t;
    s.path_len -= s.length - length;
    s.length = length;
    s.dormant_buds *= t;
    s.flags &= !FLAG_TERMINAL_ALIVE;
    thin(arena, i, t);
    arena.dead_shorten(i, t);
}

/// Leaves the share `t` of each cohort's shoots on segment `i`.
pub(super) fn thin(arena: &mut Arena, i: usize, t: f64) {
    let s = arena.segs[i];
    let start = s.cohort_start as usize;
    let mut len = 0;
    for k in start..start + usize::from(s.cohort_len) {
        let mut c = arena.cohorts[k];
        let share = if c.shoot_count == 0 {
            t
        } else {
            let n = round_half_up_u32(t * f64::from(c.shoot_count));
            let share = f64::from(n) / f64::from(c.shoot_count);
            c.shoot_count = n;
            share
        };
        if share > 0.0 {
            c.leaf_area *= share;
            c.wood_vol *= share;
            arena.cohorts[start + len] = c;
            len += 1;
        }
    }
    arena.segs[i].cohort_len = len as u16;
}

/// The leaf each segment bears, itself and all that stands on it.
pub(super) fn borne_leaf(arena: &Arena) -> Vec<f64> {
    let mut leaf = vec![0.0; arena.segs.len()];
    for (i, s) in arena.segs.iter().enumerate().rev() {
        if s.alive() {
            leaf[i] += arena.seg_leaf_area(i);
            if s.parent != u32::MAX {
                leaf[s.parent as usize] += leaf[i];
            }
        }
    }
    leaf
}

/// Wood that a cut left with less than the `leaf` it bore remembers that much.
/// The year's own growth has met no summer yet, so its peak is still to come.
pub(super) fn remember(arena: &mut Arena, leaf: &[f64]) {
    let left = borne_leaf(arena);
    for (s, (&had, has)) in arena.segs.iter_mut().zip(leaf.iter().zip(left)) {
        if s.alive() && has < had {
            s.peak_distal_leaf = s.peak_distal_leaf.max(had);
        }
    }
}

/// Marks the wood nearest each cut: 255 at the cut, halving with every
/// `WOUND_REACH_M` of path toward the root. A limb that kept its wood is
/// wounded by the share of its foliage it lost, however little.
pub(super) fn wound(segs: &mut [Segment], ends: impl IntoIterator<Item = (usize, f64)>) {
    for (end, lost) in ends {
        let full = f64::from(u8::MAX) * lost;
        segs[end].wound = segs[end].wound.max(full.ceil() as u8);
        let (mut at, mut path) = (end, 0.0f64);
        while segs[at].parent != u32::MAX {
            path += segs[at].length;
            at = segs[at].parent as usize;
            let reach = (-std::f64::consts::LN_2 * path / WOUND_REACH_M).exp_fixed();
            let mark = (full * reach).round() as u8;
            if mark == 0 {
                break;
            }
            segs[at].wound = segs[at].wound.max(mark);
        }
    }
}

/// The chance that a wound wakes a bud this year on wood `length` long that
/// holds `held` of them: `rate` a metre are called, and never more than there
/// are. A piece with less than one either has it or not, `there`, and one that
/// has it answers for those that have none: so wood in many pieces wakes as
/// many as in one.
pub(super) fn released(rate: f64, length: f64, held: f64, there: bool) -> f64 {
    let called = (rate * length).min(held);
    match (there, held < 1.0) {
        (false, _) => 0.0,
        (true, true) => called / held,
        (true, false) => called,
    }
}

/// By how much a bud woke, its `draw` under the `chance`, which gives its shoot
/// its strength. The part of the chance that is a wound's counts by its share,
/// and as on wood one shoot long, where the wound has `call` buds: short pieces
/// have small chances, and their shoots are no weaker for it.
pub(super) fn margin(chance: f64, (by_wound, call): (f64, f64), draw: f64) -> f64 {
    let plain = chance - draw;
    plain + by_wound / chance * (call * (1.0 - draw / chance) - plain)
}

/// Whether the axis of the wood segment `i` stood on ends where `i` was cut from
/// it: `i` was that axis, and nothing that stays is. It may have gone on from the
/// tip or been handed the lead from the side. A bud woken along a branch, or
/// along wood a cut ended, is born with the same order, and takes no axis with it
/// unless it bears the axis's whole share, as one that was handed the lead does.
fn ends_axis(segs: &[Segment], keep: &[f64], i: usize) -> bool {
    let p = segs[i].parent as usize;
    let on = &segs[p];
    let woken = |k: &Segment| k.key == woken_key(on.key, k.birth_year);
    let goes_on =
        |k: &Segment| k.order == on.order && (!woken(k) || k.recruitment >= on.recruitment);
    let beside = segs.iter().zip(keep).skip(p + 1);
    let mut stays = beside.filter(|(k, &keep)| k.parent as usize == p && k.alive() && keep > 0.0);
    goes_on(&segs[i]) && !stays.any(|(k, _)| goes_on(k))
}

/// The axes this pass goes through for the first time. `ended` holds the
/// keys of the ends the earlier passes of the cut left. An end met again,
/// or carried off with the wood below it on its axis, is the same axis.
fn fresh(segs: &[Segment], keep: &[f64], ended: &BTreeSet<u64>) -> u32 {
    let mut again: Vec<bool> = segs.iter().map(|s| ended.contains(&s.key)).collect();
    let mut cuts = 0;
    for i in (0..segs.len()).rev() {
        let s = &segs[i];
        if !s.alive() || keep[i] == 1.0 {
            continue;
        }
        if !carried(segs, keep, i) {
            cuts += u32::from(!again[i]);
        }
        let p = s.parent as usize;
        if again[i] && keep[i] == 0.0 && s.parent != u32::MAX && s.order == segs[p].order {
            again[p] = true;
        }
    }
    cuts
}

/// The axes a cut has ended so far, by the keys of the wood they end on, and
/// the apices they were handed to.
#[derive(Default)]
pub(super) struct Ended<'a> {
    /// The tree before the first pass that took wood.
    whole: Option<Whole<'a>>,
    /// Whether the drawn limbs have told where they go into the cut. Then all
    /// of them are ended, and no later pass has any left to.
    told: bool,
    ends: BTreeSet<u64>,
    heirs: BTreeSet<u64>,
}

/// Whether segment `i` was handed the lead of an axis of lower order than the
/// wood it stands on. A bud woken on a side twig also has a lower order, one,
/// so that alone does not tell: no shoot is born with order nought on a
/// branch, nor goes on from wood with another order than it.
fn leads(segs: &[Segment], i: usize, heirs: &BTreeSet<u64>) -> bool {
    let s = &segs[i];
    s.parent != u32::MAX && {
        let on = &segs[s.parent as usize];
        let goes_on = s.key == continuation_key(on.key, s.birth_year);
        s.order < on.order && (s.order == 0 || goes_on || heirs.contains(&s.key))
    }
}

/// An axis a cut ends: its order, and the share of potential growth it bore.
type Lead = (u8, f32);

/// The axis each segment ends if it goes: its own, or that of an heir which
/// goes along with it.
fn taken_leads(segs: &[Segment], keep: &[f64], heirs: &BTreeSet<u64>) -> Vec<Lead> {
    let mut lead: Vec<Lead> = segs.iter().map(|s| (s.order, s.recruitment)).collect();
    for i in (1..segs.len()).rev() {
        let s = &segs[i];
        let gone = s.alive() && keep[i] == 0.0 && s.parent != u32::MAX;
        if gone && (lead[i].0 < s.order || leads(segs, i, heirs)) {
            let p = s.parent as usize;
            lead[p] = (lead[p].0.min(lead[i].0), lead[p].1.max(lead[i].1));
        }
    }
    lead
}

/// Hands each cut axis on. A sprout on the wood within one wound reach of
/// the end repeats the axis (`FLAG_SEVERED`). The nearest wood below the end
/// whose laterals still bear a living apex hands the axis's order to the
/// lowest-order of them, then the highest: a whorl branch's own tip, never a
/// side twig on it a few millimetres higher. The laterals of one segment
/// stand as one whorl. An end met again keeps its living heir of `heirs`.
///
/// The heir takes the axis's share of potential growth with its order. With
/// the branch's own it leads in name alone: it grows on as the side branch it
/// was, and the shoots the cut woke pass it.
///
/// An end is that of its own axis. An heir that is cut ends the axis it was
/// handed, whose order comes with the end: it is handed on from below the
/// branch the heir stood on.
fn hand_on(segs: &mut [Segment], ends: &[(usize, Option<Lead>)], heirs: &mut BTreeSet<u64>) {
    let n = segs.len();
    let higher = |segs: &[Segment], a: u32, b: u32| {
        b == u32::MAX || {
            let (a, b) = (&segs[a as usize], &segs[b as usize]);
            a.order < b.order || (a.order == b.order && a.tip[2] > b.tip[2])
        }
    };
    // The leading living apex (lowest order, then highest) each segment
    // carries, itself included, and the leading one its laterals carry.
    let mut apex = vec![u32::MAX; n];
    let mut heir = vec![u32::MAX; n];
    for i in (0..n).rev() {
        if !segs[i].alive() {
            continue;
        }
        if segs[i].terminal_alive() && higher(segs, i as u32, apex[i]) {
            apex[i] = i as u32;
        }
        let p = segs[i].parent as usize;
        if segs[i].parent == u32::MAX || apex[i] == u32::MAX {
            continue;
        }
        if higher(segs, apex[i], apex[p]) {
            apex[p] = apex[i];
        }
        let lateral = segs[i].order > segs[p].order || heirs.contains(&segs[i].key);
        if lateral && higher(segs, apex[i], heir[p]) {
            heir[p] = apex[i];
        }
    }
    for &(end, lead) in ends {
        let (mut at, mut path, mut top) = (end, 0.0f64, u32::MAX);
        let (order, share) = lead.unwrap_or((segs[end].order, segs[end].recruitment));
        loop {
            // The branch under an heir is no part of the axis.
            if segs[at].order <= order {
                if path < WOUND_REACH_M {
                    segs[at].flags |= FLAG_SEVERED;
                }
                if top == u32::MAX {
                    top = heir[at];
                }
            }
            path += segs[at].length;
            let p = segs[at].parent;
            let marked = top != u32::MAX && path >= WOUND_REACH_M;
            if p == u32::MAX || marked {
                break;
            }
            let below = segs[p as usize].order;
            let on_branch = segs[at].order > order;
            // An axis with a living tip above its foot is not ended, whatever
            // was cut beside it.
            let tip = segs.get(apex[at] as usize);
            let lives = tip.is_some_and(|tip| tip.order <= order);
            let past_foot = on_branch || (top == u32::MAX && !lives && leads(segs, at, heirs));
            if below < order || (below > order && !past_foot) {
                break;
            }
            at = p as usize;
        }
        if top != u32::MAX {
            let top = &mut segs[top as usize];
            top.order = top.order.min(order);
            top.recruitment = top.recruitment.max(share);
            heirs.insert(top.key);
        }
    }
}

/// The number a cut's unevenness is drawn from: the wood it went through, the
/// year, and where, so that a second cut on the same wood is another cut.
pub(super) fn cut_seed(key: u64, year: u32, (normal, offset): &([f64; 3], f64)) -> u32 {
    let place = normal.iter().chain([offset]).fold(0u64, |sum, v| {
        sum.rotate_left(17).wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ v.to_bits()
    });
    mix32(node_key(key, year as usize) ^ node_key(place, 0))
}

/// How segment `i` narrows: as it is drawn, or as it was before an earlier cut.
fn taper(arena: &Arena, limbs: &LimbWood, i: usize) -> Taper {
    let before = arena.sawn.iter().find(|face| face.seg == i as u32);
    before.map_or_else(|| limbs.taper(i, &arena.segs[i]), |face| face.taper)
}

/// The radius of the heartwood of segment `i`, in metres.
pub(super) fn heartwood(arena: &Arena, i: usize) -> f64 {
    let s = &arena.segs[i];
    let heartwood = s.section - s.sapwood - arena.seg_storage(i);
    radius(heartwood.max(0.0))
}

/// The face a cut in `year` leaves on segment `end`, narrowing by `taper`, along `plane`.
pub(super) fn sawn(
    arena: &Arena,
    end: usize,
    taper: Taper,
    plane: ([f64; 3], f64),
    (year, tool, grain): (u32, &CutTool, Grain),
) -> Sawn {
    let key = arena.segs[end].key;
    Sawn {
        seg: end as u32,
        year,
        heartwood: heartwood(arena, end),
        taper,
        drawn: Drawn::default(),
        plane,
        tool: *tool,
        seed: cut_seed(key, year, &plane),
        grain,
    }
}

/// One pass of a cut against the `limbs` as they are drawn. `None` where the
/// region meets no living wood, which leaves the arena untouched. Else the
/// wood inside is dead and left for the caller to compact, `reserve` scaled
/// by the sapwood that survives, and `ended` holds the ends the cut has left.
pub(super) fn sever<'a>(
    arena: &mut Arena,
    (limbs, placed, stood, outline): (&LimbWood, &Placed<'a>, &Before, &dyn Outline),
    leaves: &Leaves,
    region: &Solid,
    reserve: &mut f64,
    ended: &mut Ended<'a>,
    (year, tool, grain): (u32, &CutTool, Grain),
) -> crate::Result<Option<CutOutcome>> {
    let n = arena.segs.len();
    let traits = leaves.traits;
    let drawn = &limbs.spans;
    if ended.told {
        return Ok(None);
    }
    // A drawn limb is rounded between its joints, by less than it is long.
    let near = |i: usize| {
        let s = &arena.segs[i];
        let reach = s.length * placed.scale() + placed.slack();
        let ends = drawn[i].as_ref().map(|s| [s.p0, s.p1]);
        s.alive() && ends.is_some_and(|e| !region.clears(&e.map(|p| placed.place(i, p)), reach))
    };
    let near: Vec<bool> = (0..n).map(near).collect();
    if !near.contains(&true) {
        return Ok(None);
    }
    let first = ended.whole.is_none();
    if first {
        let met = |i: usize| near[i];
        ended.whole = Some(Whole::of(arena, limbs, placed, stood, leaves, &met, year)?);
    }
    let whole = ended.whole.as_ref().expect("read above");
    // Only the first pass finds the segments where the whole tree has them.
    let ask = || whole.entered(&|i| near[i], outline);
    let into = first.then(ask).transpose()?.flatten();
    ended.told = into.is_some();
    // A limb ends where it goes in, though a joint is less than a sliver on: what
    // stands on that joint is gone. A stub too short to end so ends as it goes in.
    let short = |i: usize, s: &SegSpan| {
        let left = 1.0 - 1.01 * SLIVER_M / (s.end * arena.segs[i].length);
        if left > 0.5 {
            left
        } else {
            1.0
        }
    };
    let keep = match into {
        Some(into) => kept(arena, drawn, |i, s| into[i].map(|t| t.min(short(i, s)))),
        None => kept(arena, drawn, |i, span| placed.enters(i, span, region)),
    };
    // The drawn line keeps a hair of each limb, and the first has none to stand on.
    let foot = |s: &SegSpan| {
        let into = placed.enters(0, s, region);
        into.is_some_and(|t| t * s.end * arena.segs[0].length < SLIVER_M)
    };
    if keep.first() == Some(&0.0) || drawn.first().and_then(Option::as_ref).is_some_and(foot) {
        return Err(crate::Error::InvalidInput("the cut leaves no tree"));
    }
    if (0..n).all(|i| keep[i] == 1.0 || !arena.segs[i].alive()) {
        return Ok(None);
    }
    let sapwood_before = sapwood(arena);
    let leaf = borne_leaf(arena);
    let mut out = CutOutcome {
        severed: fresh(&arena.segs, &keep, &ended.ends),
        ..CutOutcome::default()
    };
    // The wood each cut face is on, and of those the ends of an axis, with
    // how each narrows; and the axes to hand on, with the order of a lost lead.
    let (mut faces, mut ends, mut tapers) = (Vec::new(), Vec::new(), Vec::new());
    let lead = taken_leads(&arena.segs, &keep, &ended.heirs);
    let mut handed = Vec::new();
    for i in 0..n {
        if !arena.segs[i].alive() || keep[i] == 1.0 {
            continue;
        }
        if keep[i] > 0.0 {
            tapers.push(taper(arena, limbs, i).cut(keep[i]));
            faces.push(i);
            ends.push(i);
            handed.push((i, None));
            if lead[i].0 < arena.segs[i].order {
                handed.push((i, Some(lead[i])));
            }
            continue;
        }
        let s = arena.segs[i];
        // A branch cut flush wounds the whole wood it stood on, and a
        // continuation cut at its joint ends that wood's axis.
        let p = s.parent as usize;
        if keep[p] == 1.0 {
            if !faces.contains(&p) {
                faces.push(p);
            }
            let on = &arena.segs[p];
            let led = leads(&arena.segs, i, &ended.heirs);
            let axis_ends = ends_axis(&arena.segs, &keep, i);
            if axis_ends && !handed.contains(&(p, None)) {
                handed.push((p, None));
            }
            if led || lead[i].0 < s.order {
                handed.push((p, Some(lead[i])));
            }
            // The piece an heir went on from ends open, as that of any axis.
            let goes_on = s.key == continuation_key(on.key, s.birth_year);
            // So does one that was drawn on into this limb, the stoutest there.
            let beside = |k: &Segment| k.parent == s.parent && k.base == on.tip;
            let stouter = |k: &Segment| beside(k) && k.section > s.section;
            let drawn_on = s.base == on.tip && !arena.segs[p + 1..].iter().any(stouter);
            let ends_here = s.order == on.order || (led && goes_on) || drawn_on;
            if ends_here && !ends.contains(&p) {
                tapers.push(taper(arena, limbs, p));
                ends.push(p);
            }
        }
    }
    let share = |i: usize, s: &SegSpan| if keep[i] < 1.0 { keep[i] / s.end } else { 1.0 };
    let ends_at = |i: usize| {
        let span = drawn[i].as_ref();
        let at = span.map_or(arena.segs[i].tip_v3(), |s| {
            std::array::from_fn(|k| s.p0[k] + (s.p1[k] - s.p0[k]) * share(i, s))
        });
        placed.place(i, at)
    };
    let planes = ends.iter().map(|&i| region.nearest_face(ends_at(i)));
    let planes: Vec<_> = planes.collect();
    // An end this cut has already made stays as it was drawn then.
    let new = ends.iter().enumerate().map(|(k, &i)| {
        let share = drawn[i].as_ref().map_or(1.0, |s| share(i, s));
        let key = arena.segs[i].key;
        ended.ends.insert(key).then_some((key, share, planes[k].0))
    });
    let new: Vec<_> = new.collect();
    let shown = whole.shown(&new, outline)?;
    // The limbs it shortens or takes another from.
    let mut met: Vec<bool> = keep.iter().map(|&keep| keep < 1.0).collect();
    for (s, _) in arena
        .segs
        .iter()
        .zip(&keep)
        .filter(|(_, &keep)| keep == 0.0)
    {
        if s.alive() && s.parent != u32::MAX {
            met[s.parent as usize] = true;
        }
    }
    let unfolded = leaves.noted(arena, limbs, &|i| met[i] && keep[i] > 0.0)?;
    // Nothing below here fails: the wood goes.
    arena.unfolded = Some(unfolded);
    for (i, &keep) in keep.iter().enumerate() {
        if !arena.segs[i].alive() || keep == 1.0 {
            continue;
        }
        let before = carbon(arena, i, traits);
        if keep > 0.0 {
            truncate(arena, i, keep);
            out.removed_carbon += before - carbon(arena, i, traits);
        } else {
            out.removed_carbon += before;
            out.removed_segments += 1;
            arena.segs[i].flags &= !(FLAG_ALIVE | FLAG_TERMINAL_ALIVE);
        }
    }
    for (k, ((&end, taper), plane)) in ends.iter().zip(tapers).zip(planes).enumerate() {
        // Wood sawn again shows the new face.
        let mut faces = arena.sawn.iter();
        let first = faces.find(|face| new[k].is_none() && face.seg == end as u32);
        let known = first.map(|face| (face.drawn, Some(face.plane)));
        let (drawn, seen) = known.unwrap_or(shown[k]);
        arena.sawn.retain(|face| face.seg != end as u32);
        let sawn = sawn(
            arena,
            end,
            taper,
            seen.unwrap_or(plane),
            (year, tool, grain),
        );
        arena.sawn.push(Sawn { drawn, ..sawn });
        arena.segs[end].flags |= FLAG_SEVERED;
    }
    remember(arena, &leaf);
    wound(&mut arena.segs, faces.into_iter().map(|i| (i, 1.0)));
    hand_on(&mut arena.segs, &handed, &mut ended.heirs);
    out.removed_reserve = drain(arena, sapwood_before, reserve);
    Ok(Some(out))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pipeline::grow::engine::GrowthSession;
    use crate::pipeline::grow::traits::{GrowthTraits, ModelConstants};

    /// A trunk of two segments with a lateral half-way up the first.
    fn tree() -> Vec<Segment> {
        let traits = GrowthTraits::default().to_traits();
        let seedling = GrowthSession::begin(traits, ModelConstants::default(), 1);
        let root = seedling.arena().segs[0];
        let piece = |key, parent, base, tip, order| Segment {
            key,
            parent,
            base,
            tip,
            order,
            ..root
        };
        vec![
            piece(1, u32::MAX, [0.; 3], [0., 0., 1.], 0),
            piece(2, 0, [0., 0., 0.5], [0.5, 0., 0.5], 1),
            piece(3, 0, [0., 0., 1.], [0., 0., 2.], 0),
        ]
    }

    /// `tree` with a branch that goes on past a twig and a shoot of a woken bud,
    /// and a second branch lower down.
    fn branched() -> Vec<Segment> {
        let mut segs = tree();
        let on = |key, parent, z, order| Segment {
            key,
            parent,
            tip: [1., 0., z],
            order,
            flags: FLAG_ALIVE | FLAG_TERMINAL_ALIVE,
            ..segs[1]
        };
        let year = segs[0].birth_year;
        let more = [
            on(continuation_key(2, year), 1, 0.6, 1),
            on(5, 1, 0.7, 2),
            on(6, 1, 0.9, 1),
            on(7, 0, 0.4, 1),
        ];
        segs[1].flags = FLAG_ALIVE;
        segs.extend(more);
        segs
    }

    /// A bud woken on a twig of order two bears a shoot of order one, which
    /// leads nothing. Only its own axis goes with it.
    #[test]
    fn a_woken_shoot_on_a_twig_is_no_leader() {
        let mut segs = branched();
        segs[5].parent = 4;
        let none = BTreeSet::new();
        let mut keep = vec![1.; segs.len()];
        (keep[4], keep[5]) = (0., 0.);
        assert!(!leads(&segs, 5, &none));
        assert_eq!(taken_leads(&segs, &keep, &none)[4].0, 2);
        // The same shoot, if it was handed the lead in this cut or the trunk's.
        assert!(leads(&segs, 5, &BTreeSet::from([6])));
        segs[5].order = 0;
        assert!(leads(&segs, 5, &none));
        assert_eq!(taken_leads(&segs, &keep, &none)[4].0, 0);
    }

    /// The branch a lost leader stood on lives: the trunk's lead goes to its
    /// next branch, and no twig of the living one is raised.
    #[test]
    fn a_lost_lead_leaves_a_living_branch_as_it_was() {
        let mut segs = branched();
        // The woken shoot led and is gone. The other branch stands higher now.
        segs[5].flags = 0;
        segs[6].tip[2] = 0.95;
        let mut heirs = BTreeSet::from([6]);
        hand_on(&mut segs, &[(1, Some((0, 1.)))], &mut heirs);
        let orders: Vec<u8> = segs.iter().map(|s| s.order).collect();
        assert_eq!(orders, [0, 1, 0, 1, 2, 1, 0]);
        assert_eq!(segs[1].flags & FLAG_SEVERED, 0);
    }

    /// A branch given the trunk's lead by the same pass that ends the branch
    /// hands on what it has been given.
    #[test]
    fn an_end_hands_on_the_order_it_has_by_then() {
        let mut segs = branched();
        (segs[3].flags, segs[5].flags, segs[6].flags) = (FLAG_ALIVE, 0, 0);
        segs[1].flags = FLAG_ALIVE | FLAG_TERMINAL_ALIVE;
        segs[1].tip[2] = 0.8;
        hand_on(&mut segs, &[(0, None), (1, None)], &mut BTreeSet::new());
        assert_eq!((segs[1].order, segs[4].order), (0, 0));
    }

    /// The next branch grows with the lost leader's share, though the leader
    /// stood on a branch that bore less. Nothing beside it gains.
    #[test]
    fn an_heir_takes_the_share_of_its_axis() {
        let mut segs = branched();
        for (s, share) in segs.iter_mut().zip([1., 0.3, 1., 0.3, 0.3, 1., 0.4]) {
            s.recruitment = share;
        }
        (segs[5].parent, segs[5].order) = (4, 0);
        segs[6].tip[2] = 0.95;
        let mut keep = vec![1.; segs.len()];
        (keep[4], keep[5]) = (0., 0.);
        let lead = taken_leads(&segs, &keep, &BTreeSet::new())[1];
        assert_eq!(lead, (0, 1.));
        (segs[4].flags, segs[5].flags) = (0, 0);
        hand_on(&mut segs, &[(1, Some(lead))], &mut BTreeSet::new());
        let shares: Vec<f32> = segs.iter().map(|s| s.recruitment).collect();
        assert_eq!(shares, [1., 0.3, 1., 0.3, 0.3, 1., 1.]);
    }

    /// A bud woken along a branch bears a shoot of the branch's own order. Cut, it
    /// ends no axis, whether the branch goes on or has ended before. A branch cut
    /// at its joint does end, but not while its other fork goes on.
    #[test]
    fn a_woken_shoot_takes_no_axis_with_it() {
        let mut segs = branched();
        let (on, year) = (segs[1], segs[5].birth_year);
        segs[5].key = woken_key(on.key, year);
        segs[5].base = on.midpoint_v3().map(|x| x as f32);
        segs[5].recruitment = 0.5 * on.recruitment;
        let mut keep = vec![1.; segs.len()];
        keep[5] = 0.;
        assert!(!ends_axis(&segs, &keep, 5));
        keep[3] = 0.;
        assert!(!ends_axis(&segs, &keep, 5));
        assert!(ends_axis(&segs, &keep, 3));
        let fork = Segment { key: 8, ..segs[3] };
        segs.push(fork);
        keep.push(1.);
        assert!(!ends_axis(&segs, &keep, 3));
    }

    /// The trunk is cut over a branch, which takes the lead from its side. Cut
    /// flush in its turn, it hands the lead and its share to the tip of the next one down.
    #[test]
    fn a_leader_from_the_side_hands_on_when_it_is_cut() {
        let mut segs = branched();
        for (s, share) in segs.iter_mut().zip([1., 0.3, 1., 0.3, 0.3, 0.3, 0.4]) {
            s.recruitment = share;
        }
        segs[0].flags = FLAG_ALIVE;
        segs[6].tip[2] = 0.95;
        let mut keep = vec![1.; segs.len()];
        keep[2] = 0.;
        assert!(ends_axis(&segs, &keep, 2));
        segs[2].flags = 0;
        let mut heirs = BTreeSet::new();
        hand_on(&mut segs, &[(0, None)], &mut heirs);
        assert_eq!((segs[6].order, segs[6].recruitment), (0, 1.));
        keep[6] = 0.;
        assert!(ends_axis(&segs, &keep, 6));
        // So does a shoot that woke on the trunk and was given its lead.
        let own = segs[6].key;
        segs[6].key = woken_key(segs[0].key, segs[6].birth_year);
        assert!(ends_axis(&segs, &keep, 6));
        segs[6].key = own;
        // Beside a sprout that repeats the trunk in full, the lead stays there.
        let key = woken_key(segs[0].key, segs[6].birth_year);
        segs.push(Segment { key, ..segs[6] });
        keep.push(1.);
        assert!(!ends_axis(&segs, &keep, 6));
        segs[7].recruitment = 0.5;
        assert!(ends_axis(&segs, &keep, 6));
        segs.pop();
        segs[6].flags = 0;
        hand_on(&mut segs, &[(0, None)], &mut heirs);
        assert_eq!((segs[5].order, segs[5].recruitment), (0, 1.));
    }

    /// A shoot is cut beside the tip that the same pass has just given the lead.
    /// The tip lives and leads on, and the trunk under it is not wounded.
    #[test]
    fn a_living_leader_keeps_its_lead() {
        let mut segs = branched();
        for gone in [4, 5, 6] {
            segs[gone].flags = 0;
        }
        segs[0].flags = FLAG_ALIVE;
        (segs[1].length, segs[3].length) = (0.15, 0.15);
        // The trunk was cut 1.2 m above the whorl.
        segs[2].flags = FLAG_ALIVE;
        segs[2].length = 1.2;
        hand_on(&mut segs, &[(2, None), (3, None)], &mut BTreeSet::new());
        assert_eq!(segs[3].order, 0);
        assert_eq!(segs[0].flags & FLAG_SEVERED, 0);
        // So does a branch's leader years later, when nothing else is cut.
        (segs[0].order, segs[1].order, segs[3].order) = (1, 2, 1);
        segs.push(Segment {
            key: continuation_key(segs[3].key, segs[3].birth_year),
            parent: 3,
            ..segs[3]
        });
        segs[3].flags = FLAG_ALIVE;
        hand_on(&mut segs, &[(3, None)], &mut BTreeSet::new());
        assert_eq!(segs[0].flags & FLAG_SEVERED, 0);
    }

    #[test]
    fn cut_counts_each_axis_it_goes_through_once() {
        let segs = tree();
        let first = BTreeSet::new();
        // A lateral cut flush from whole wood is one axis, and two axes
        // the cut meets each on its own are two.
        assert_eq!(fresh(&segs, &[1., 0., 1.], &first), 1);
        assert_eq!(fresh(&segs, &[1., 0.5, 0.5], &first), 2);
        // What goes with the wood below it is not cut a second time.
        assert_eq!(fresh(&segs, &[0.4, 0., 0.], &first), 1);
        // The trunk's end, met again by a later pass, is the axis already
        // counted. A lateral below is another.
        let ended = BTreeSet::from([3]);
        assert_eq!(fresh(&segs, &[1., 1., 0.5], &ended), 0);
        assert_eq!(fresh(&segs, &[0.4, 0., 0.], &ended), 0);
        assert_eq!(fresh(&segs, &[0.6, 0., 0.], &ended), 1);
    }
}
