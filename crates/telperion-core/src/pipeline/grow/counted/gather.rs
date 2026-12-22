//! Boughs of one axis that stand in one cell are carried as one real bough
//! and a count. The bough that stays is drawn by leaf area, so every sum over
//! the crown keeps its expected value; it then grows by the law like any other.
use super::super::arena::{mark_main_stem, Arena, Count, Segment, FLAG_ALIVE, FLAG_TERMINAL_ALIVE};
use super::super::rng::{add, key_mix, norm, scale, sub, unit_f64, V3};
use super::super::traits::{ModelConstants, Traits};
use super::{starts_axis, Fate};
use crate::math::Transcendental;
use std::collections::HashMap;

/// The axis, the cell and the final size that boughs counted together share.
type Class = (usize, [i32; 3], i32);

const TAG_STAYS: u64 = 0x5354_4159;
const TAG_HANGS: u64 = 0x4841_4E47;
/// Pulls that nearly cancel in the bough that stays cannot be scaled back up
/// without bound.
const PULL_MOST: f64 = 3.0;

/// Hangs a counted segment's leaves: its own where they are, its copies' over
/// a box that keeps the mean and the spread of their places, one point drawn in
/// each of its eighths.
pub(in super::super) fn hang(count: &Count, key: u64, at: V3, area: f64, out: &mut Vec<(V3, f64)>) {
    out.push((at, area));
    let others = count.copies - 1.0;
    if others <= 1e-9 {
        return;
    }
    let (mean, side) = count.around();
    let part = area * others / 8.0;
    for corner in 0..8 {
        let p = std::array::from_fn(|a| {
            let u = unit_f64(key_mix(key, TAG_HANGS, corner, a as u64));
            let sign = if corner >> a & 1 == 0 { -u } else { u };
            at[a] + mean[a] + sign * side[a]
        });
        out.push((p, part));
    }
}

/// Which list of places each segment hangs by, and the lists: an axis and its
/// copies, each copy moved as one piece, one drawn for every bough counted.
pub fn places(arena: &Arena) -> (Vec<u32>, Vec<Vec<(V3, f64)>>) {
    let mut lists = vec![vec![([0.0; 3], 1.0)]];
    let mut of = vec![0u32; arena.segs.len()];
    if arena.counts.is_empty() {
        return (of, lists);
    }
    for (i, foot) in feet(arena).into_iter().enumerate() {
        let count = &arena.counts[i];
        of[i] = match (count.copies > 1.0 + 1e-9, foot == i) {
            (false, _) => 0,
            (true, false) => of[foot],
            (true, true) => {
                lists.push(copies(count, arena.segs[i].key));
                lists.len() as u32 - 1
            }
        };
    }
    (of, lists)
}

fn copies(count: &Count, key: u64) -> Vec<(V3, f64)> {
    let (mean, side) = count.around();
    let others = count.copies - 1.0;
    let n = others.ceil();
    let copy = |k: u64| {
        let p = std::array::from_fn(|a| {
            let u = unit_f64(key_mix(key, TAG_HANGS, k, a as u64));
            let sign = if k >> a & 1 == 0 { -u } else { u };
            mean[a] + sign * side[a]
        });
        (p, others / n)
    };
    let own = std::iter::once(([0.0; 3], 1.0));
    own.chain((0..n as u64).map(copy)).collect()
}

impl Count {
    /// The middle and half the sides of the box the copies hang in, from the
    /// resolved one: it keeps the mean and the spread of their places.
    fn around(&self) -> (V3, V3) {
        let share = self.copies / (self.copies - 1.0);
        let mean = scale(self.place, share);
        let side = std::array::from_fn(|a| {
            let square = (self.spread[a] + self.place[a].powi(2)) * share;
            (3.0 * (square - mean[a].powi(2)).max(0.0)).sqrt()
        });
        (mean, side)
    }
}

/// Sums over everything a segment bears, itself and all copies included.
#[derive(Clone, Copy, Default)]
struct Borne {
    leaf: f64,
    leaf_at: V3,
    weight: f64,
    weight_at: V3,
}

impl Borne {
    fn add(&mut self, o: &Self) {
        self.leaf += o.leaf;
        self.leaf_at = add(self.leaf_at, o.leaf_at);
        self.weight += o.weight;
        self.weight_at = add(self.weight_at, o.weight_at);
    }
}

/// A bough and every copy it stands for, while its cell is being counted.
#[derive(Clone, Copy)]
struct Bough {
    foot: usize,
    bearer: usize,
    leaf: f64,
    centre: V3,
    /// One copy's sideways pull, and the sum of all copies'.
    pull: [f64; 2],
    pulls: [f64; 2],
    first: Count,
    count: Count,
}

impl Bough {
    fn read(arena: &Arena, foot: usize, all: &Borne) -> Self {
        let count = arena.counts[foot];
        let centre = sub(scale(all.leaf_at, 1.0 / all.leaf), count.place);
        let hub = scale(all.weight_at, 1.0 / all.weight.max(1e-300));
        let arm = sub(sub(hub, count.place), arena.segs[foot].base_v3());
        let pull = [arm[0], arm[1]].map(|x| x * all.weight / count.copies);
        Self {
            foot,
            bearer: arena.segs[foot].parent as usize,
            leaf: all.leaf,
            centre,
            pull,
            pulls: count.pulled(pull),
            first: count,
            count,
        }
    }

    /// This bough, standing for `other` and its copies as well.
    fn with(mut self, other: &Self) -> Self {
        let leaf = self.leaf + other.leaf;
        let (mine, theirs) = (self.leaf / leaf, other.leaf / leaf);
        let shift = add(sub(other.centre, self.centre), other.count.place);
        let place = add(scale(self.count.place, mine), scale(shift, theirs));
        let square = |c: &Count, mean: V3, a: usize| c.spread[a] + mean[a].powi(2);
        self.count.spread = std::array::from_fn(|a| {
            mine * square(&self.count, self.count.place, a)
                + theirs * square(&other.count, shift, a)
                - place[a].powi(2)
        });
        self.count.place = place;
        self.count.copies /= mine;
        self.count.borne /= mine;
        self.pulls = [0, 1].map(|a| self.pulls[a] + other.pulls[a]);
        self.count.pull = turn(self.pull, self.pulls, self.count.borne);
        self.leaf = leaf;
        self
    }
}

/// The complex number that turns `borne` copies of `one` into `all`.
fn turn(one: [f64; 2], all: [f64; 2], borne: f64) -> [f64; 2] {
    let square = one[0] * one[0] + one[1] * one[1];
    if square <= 0.0 {
        return [0.0; 2];
    }
    let c = (all[0] * one[0] + all[1] * one[1]) / (square * borne);
    let s = (all[1] * one[0] - all[0] * one[1]) / (square * borne);
    let k = (PULL_MOST / (c * c + s * s).sqrt().max(1e-300)).min(1.0);
    [c * k, s * k]
}

/// How much longer an axis will grow, if its place in the light stays as this
/// year's flush found it: the law's own yearly steps from here on.
fn to_come(tip: &Segment, traits: &Traits) -> f64 {
    if !tip.terminal_alive() {
        return 0.0;
    }
    let mc = ModelConstants::default();
    let per_vigor = tip.length / traits.vigor(tip.pa, &mc).max(1e-300);
    let (mut pa, mut sum) = (tip.pa, 0.0);
    while pa < 1.0 {
        pa = traits.pa_step_yr(pa, &mc);
        let flush = per_vigor * traits.vigor(pa, &mc);
        if flush < mc.min_flush_m {
            break;
        }
        sum += flush;
    }
    sum
}

/// How far a bough reaches from its own foot, and how far the law will still
/// take it.
#[derive(Clone, Copy, Default)]
struct Reach {
    now: f64,
    then: f64,
}

/// Every bough's sums and reach; what is to come only where a fate asks for it.
fn measure(arena: &Arena, feet: &[usize], fate: Fate, traits: &Traits) -> (Vec<Borne>, Vec<Reach>) {
    let n = arena.segs.len();
    let (mut sums, mut reach) = (vec![Borne::default(); n], vec![Reach::default(); n]);
    for i in (0..n).rev().filter(|&i| arena.segs[i].alive()) {
        let (s, count) = (&arena.segs[i], &arena.counts[i]);
        let at = add(s.midpoint_v3(), count.place);
        let leaf = count.copies * arena.seg_leaf_area(i);
        let wood = s.section * s.length + arena.seg_fine_vol(i);
        let weight = leaf * traits.leaf_wet_kg_m2 + count.copies * wood * traits.rho_green;
        sums[i].add(&Borne {
            leaf,
            leaf_at: scale(at, leaf),
            weight,
            weight_at: scale(at, weight),
        });
        if s.parent != u32::MAX {
            let borne = sums[i];
            sums[s.parent as usize].add(&borne);
        }
        let ahead = if fate == Fate::Any {
            0.0
        } else {
            to_come(s, traits)
        };
        let mut foot = feet[i];
        while foot != 0 {
            let far = norm(sub(s.tip_v3(), arena.segs[foot].base_v3()));
            reach[foot].now = reach[foot].now.max(far);
            reach[foot].then = reach[foot].then.max(far + ahead);
            foot = feet[arena.segs[foot].parent as usize];
        }
    }
    (sums, reach)
}

/// The leaf `moved` hangs elsewhere on the same axis now. The internodes
/// between lost or gained it by count only, not by growth or shedding.
fn rehang(arena: &mut Arena, sums: &mut [Borne], from: usize, to: usize, moved: f64) {
    let (mut at, end, sign) = if from > to {
        (from, to, -1.0)
    } else {
        (to, from, 1.0)
    };
    while at > end {
        let before = sums[at].leaf;
        sums[at].leaf = (before + sign * moved).max(0.0);
        let ratio = sums[at].leaf / before.max(1e-300);
        let s = &mut arena.segs[at];
        s.peak_distal_leaf *= ratio;
        s.sapwood = (s.sapwood * ratio).min(s.section);
        at = s.parent as usize;
    }
}

/// Which axis each segment belongs to, by the index of its first segment.
pub(super) fn feet(arena: &Arena) -> Vec<usize> {
    let mut feet = vec![0; arena.segs.len()];
    for i in 1..feet.len() {
        feet[i] = if starts_axis(arena, i) {
            i
        } else {
            feet[arena.segs[i].parent as usize]
        };
    }
    feet
}

/// Counts every group of boughs shorter than `size` on one axis and in one
/// cell of `size`. True when any was; the boughs counted away are left dead.
pub(in super::super) fn gather(
    arena: &mut Arena,
    counting: &super::Counting,
    year: u32,
    traits: &Traits,
) -> bool {
    let size = counting.bough;
    let n = arena.segs.len();
    arena.counts.resize(n, Count::ONE);
    let main = mark_main_stem(&arena.segs);
    let feet = feet(arena);
    let (mut sums, reach) = measure(arena, &feet, counting.fate, traits);
    let mut gone = vec![false; n];
    let mut stays: HashMap<Class, Bough> = HashMap::new();
    for i in 1..n {
        gone[i] = gone[arena.segs[i].parent as usize] || !arena.segs[i].alive();
        let old = year >= u32::from(arena.segs[i].birth_year) + counting.settled;
        let far = match counting.fate {
            Fate::Short => reach[i].then,
            _ => reach[i].now,
        };
        let bough = feet[i] == i && !main[i] && far < size && sums[i].leaf > 0.0;
        if gone[i] || !old || !bough {
            continue;
        }
        let bough = Bough::read(arena, i, &sums[i]);
        let axis = feet[bough.bearer];
        let cell = arena.segs[i]
            .base
            .map(|x| (f64::from(x) / size).floor() as i32);
        let octave = match counting.fate {
            Fate::Alike => reach[i].then.log2_fixed().floor() as i32,
            _ => 0,
        };
        let class = (axis, cell, octave);
        let Some(held) = stays.get_mut(&class) else {
            stays.insert(class, bough);
            continue;
        };
        let u = unit_f64(key_mix(
            arena.segs[held.foot].key,
            arena.segs[i].key,
            TAG_STAYS,
            u64::from(year),
        ));
        let (stay, leave) = if u * (held.leaf + bough.leaf) < held.leaf {
            (*held, bough)
        } else {
            (bough, *held)
        };
        gone[leave.foot] = true;
        rehang(arena, &mut sums, leave.bearer, stay.bearer, leave.leaf);
        *held = stay.with(&leave);
    }
    settle(arena, &gone, &stays)
}

/// Writes the new counts down each bough that stays and ends those counted.
fn settle(arena: &mut Arena, gone: &[bool], stays: &HashMap<Class, Bough>) -> bool {
    let grown = stays.values().filter(|b| b.count != b.first);
    let grown: HashMap<usize, &Bough> = grown.map(|b| (b.foot, b)).collect();
    if grown.is_empty() {
        return false;
    }
    let n = arena.segs.len();
    // Per segment: how many times its count grew, and how its place moved.
    let mut change = vec![(1.0f64, [0.0f64; 3], [0.0f64; 3]); n];
    let mut dead = gone.to_vec();
    for i in 1..n {
        let parent = arena.segs[i].parent as usize;
        dead[i] |= dead[parent];
        change[i] = change[parent];
        if let Some(b) = grown.get(&i) {
            let c = &mut change[i];
            c.0 *= b.count.copies / b.first.copies;
            c.1 = add(c.1, sub(b.count.place, b.first.place));
            c.2 = add(c.2, sub(b.count.spread, b.first.spread));
            arena.counts[i].borne = b.count.borne;
            arena.counts[i].pull = b.count.pull;
        }
        let (count, c) = (&mut arena.counts[i], &change[i]);
        count.copies *= c.0;
        count.place = add(count.place, c.1);
        count.spread = add(count.spread, c.2).map(|v| v.max(0.0));
        if dead[i] {
            arena.segs[i].flags &= !(FLAG_ALIVE | FLAG_TERMINAL_ALIVE);
        }
    }
    true
}
