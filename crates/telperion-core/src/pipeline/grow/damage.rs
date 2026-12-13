//! A cut: the wood inside a region goes, with everything it carried, and the
//! wood left behind remembers the wound (fn-16).
use super::arena::{Arena, Segment, FLAG_ALIVE, FLAG_SEVERED, FLAG_TERMINAL_ALIVE};
use super::rng::{dot, sub};
use super::sag::SaggedPose;
use super::solid::Solid;
use super::traits::{round_half_up_u32, Traits};
use crate::math::Transcendental;

/// A segment keeps an end shorter than this, and loses a stub shorter than
/// this, so the passes of one cut end. An f32 tip 100 m out resolves 8 µm.
const SLIVER_M: f64 = 1e-4;
/// Path length toward the root over which a wound's release halves.
const WOUND_REACH_M: f64 = 1.0;

/// What a cut took. All zero where the region met no living wood.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(feature = "json", derive(serde::Serialize, serde::Deserialize))]
pub struct CutOutcome {
    /// Axes ended by the cut, part-way along a segment or at a joint.
    pub severed: u32,
    /// Segments removed whole.
    pub removed_segments: u32,
    /// Carbon taken from the tree's stocks, kg: wood, fine wood and leaves,
    /// each with the root share the model ties to it.
    pub removed_carbon: f64,
    /// Reserve carbon lost with the removed sapwood, kg.
    pub removed_reserve: f64,
}

/// Structural carbon one segment holds, with its root shares, as
/// `compute_arena_stocks` counts it.
fn carbon(arena: &Arena, i: usize, traits: &Traits) -> f64 {
    let s = &arena.segs[i];
    (s.section * s.length + arena.seg_fine_vol(i))
        * traits.rho_c()
        * (1.0 + traits.coarse_root_ratio)
        + arena.seg_leaf_area(i) * traits.lma_c * (1.0 + traits.fine_root_ratio)
}

/// Carbon in the living sapwood, which caps the reserve.
fn sapwood(arena: &Arena) -> f64 {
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

/// The share of each segment that stays: 1 whole, 0 removed, between the two
/// severed there. A branch goes with the wood it stands on.
fn kept(arena: &Arena, pose: &SaggedPose, region: &Solid) -> Vec<f64> {
    let segs = &arena.segs;
    let mut keep = vec![1.0f64; segs.len()];
    for (i, s) in segs.iter().enumerate() {
        if !s.alive() {
            keep[i] = 0.0;
            continue;
        }
        if s.parent != u32::MAX {
            let p = s.parent as usize;
            if keep[p] == 0.0 || (keep[p] < 1.0 && attach(&segs[p], s) > keep[p]) {
                keep[i] = 0.0;
                continue;
            }
        }
        if let Some(t) = region.first_inside(pose.bases[i], pose.tips[i]) {
            if t * s.length < SLIVER_M {
                keep[i] = 0.0;
            } else if (1.0 - t) * s.length >= SLIVER_M {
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
            c.orig_leaf_area *= share;
            c.leaf_area *= share;
            c.wood_vol *= share;
            arena.cohorts[start + len] = c;
            len += 1;
        }
    }
    arena.segs[i].cohort_len = len as u16;
}

/// Marks the wood nearest each cut: 255 at the cut, halving with every
/// `WOUND_REACH_M` of path toward the root.
fn wound(segs: &mut [Segment], ends: &[usize]) {
    for &end in ends {
        segs[end].wound = u8::MAX;
        let (mut at, mut path) = (end, 0.0f64);
        while segs[at].parent != u32::MAX {
            path += segs[at].length;
            at = segs[at].parent as usize;
            let reach = (-std::f64::consts::LN_2 * path / WOUND_REACH_M).exp_fixed();
            let mark = (255.0 * reach).round() as u8;
            if mark == 0 {
                break;
            }
            segs[at].wound = segs[at].wound.max(mark);
        }
    }
}

/// Hands each cut axis on at its end, the wood within one wound reach of
/// the cut. A sprout there repeats the axis (`FLAG_SEVERED`), and of the
/// living apexes the end's laterals carry, the highest takes the axis's order.
fn hand_on(segs: &mut [Segment], ends: &[usize]) {
    let n = segs.len();
    let higher = |segs: &[Segment], a: u32, b: u32| {
        b == u32::MAX || segs[a as usize].tip[2] > segs[b as usize].tip[2]
    };
    // The highest living apex each segment carries, itself included, and
    // the highest its laterals carry.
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
        if segs[i].order > segs[p].order && higher(segs, apex[i], heir[p]) {
            heir[p] = apex[i];
        }
    }
    for &end in ends {
        let order = segs[end].order;
        let (mut at, mut path, mut top) = (end, 0.0f64, u32::MAX);
        loop {
            segs[at].flags |= FLAG_SEVERED;
            if heir[at] != u32::MAX && higher(segs, heir[at], top) {
                top = heir[at];
            }
            path += segs[at].length;
            let p = segs[at].parent;
            if p == u32::MAX || segs[p as usize].order != order || path >= WOUND_REACH_M {
                break;
            }
            at = p as usize;
        }
        if top != u32::MAX {
            let top = &mut segs[top as usize];
            top.order = top.order.min(order);
        }
    }
}

/// One pass of a cut against the tree as `pose` draws it. `None` where the
/// region meets no living wood, which leaves the arena untouched. Else the
/// wood inside is gone, the arena compact, and `reserve` scaled by the
/// sapwood that survives.
pub(super) fn sever(
    arena: &mut Arena,
    pose: &SaggedPose,
    region: &Solid,
    reserve: &mut f64,
    traits: &Traits,
) -> crate::Result<Option<CutOutcome>> {
    let n = arena.segs.len();
    let keep = kept(arena, pose, region);
    if keep.first().is_some_and(|&k| k == 0.0) {
        return Err(crate::Error::InvalidInput("the cut leaves no tree"));
    }
    if (0..n).all(|i| keep[i] == 1.0 || !arena.segs[i].alive()) {
        return Ok(None);
    }
    let sapwood_before = sapwood(arena);
    let mut out = CutOutcome::default();
    // The wood each cut face is on, and of those the ends of an axis.
    let (mut faces, mut ends) = (Vec::new(), Vec::new());
    for i in 0..n {
        if !arena.segs[i].alive() || keep[i] == 1.0 {
            continue;
        }
        let before = carbon(arena, i, traits);
        if keep[i] > 0.0 {
            truncate(arena, i, keep[i]);
            out.removed_carbon += before - carbon(arena, i, traits);
            faces.push(i);
            ends.push(i);
            continue;
        }
        out.removed_carbon += before;
        out.removed_segments += 1;
        let s = arena.segs[i];
        arena.segs[i].flags &= !(FLAG_ALIVE | FLAG_TERMINAL_ALIVE);
        // A branch cut flush wounds the whole wood it stood on, and a
        // continuation cut at its joint ends that wood's axis.
        let p = s.parent as usize;
        if keep[p] == 1.0 {
            if !faces.contains(&p) {
                faces.push(p);
            }
            if s.order == arena.segs[p].order && !ends.contains(&p) {
                ends.push(p);
            }
        }
    }
    out.severed = ends.len() as u32;
    wound(&mut arena.segs, &faces);
    hand_on(&mut arena.segs, &ends);
    arena.compact_dead();
    let lost = *reserve * (1.0 - sapwood(arena) / sapwood_before.max(f64::MIN_POSITIVE));
    out.removed_reserve = lost.clamp(0.0, *reserve);
    *reserve -= out.removed_reserve;
    Ok(Some(out))
}
