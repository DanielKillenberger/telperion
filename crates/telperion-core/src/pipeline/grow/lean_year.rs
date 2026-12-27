//! A lean year: income and reserve fall short of the living tissue's upkeep,
//! and the plant drops the shoots that cost it more than they earn, and then
//! leaves where they stand darkest.

use super::arena::Arena;
use super::light::LightField;
use super::pass2::{upkeep, SummerAssimilate};
use super::traits::Traits;
use crate::math::sort_by;
use std::cmp::{Ordering, Reverse};
use std::collections::BinaryHeap;

/// A shoot with all it carries, weighed by what it earns per unit of upkeep.
/// The shoot's own key breaks a tie, so memory order decides nothing.
struct Loser {
    ratio: f64,
    key: u64,
    seg: usize,
}

impl Ord for Loser {
    fn cmp(&self, other: &Self) -> Ordering {
        self.ratio
            .total_cmp(&other.ratio)
            .then(self.key.cmp(&other.key))
            .then(self.seg.cmp(&other.seg))
    }
}

impl PartialOrd for Loser {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for Loser {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other).is_eq()
    }
}

impl Eq for Loser {}

/// Marks in `summer.lean_shed` the shoots this year cannot carry, the lowest
/// earnings per upkeep first, until income and `reserve` cover what is left,
/// and takes them out of the year's income and upkeep. A bearer's sums are
/// corrected after each loss, so one that earns its keep without a costly
/// shoot stays. Returns whether the plant can pay; if not, nothing is marked.
pub(super) fn shed_costliest(
    arena: &Arena,
    summer: &mut SummerAssimilate,
    reserve: f64,
    traits: &Traits,
) -> bool {
    let n = arena.segs.len();
    let (mut earned, mut due) = (vec![0.0f64; n], vec![0.0f64; n]);
    // Stems standing on the collar: the main one may go while another stands.
    let mut stems = 0usize;
    for i in (0..n).rev().filter(|&i| arena.segs[i].alive()) {
        earned[i] += arena.seg_leaf_area(i) * summer.p_mid[i];
        due[i] += upkeep(arena, i, traits).iter().sum::<f64>();
        if let Some(p) = bearer(arena, i) {
            earned[p] += earned[i];
            due[p] += due[i];
            stems += usize::from(is_stem(arena, summer, i));
        }
    }

    let loser = |seg: usize, earned: &[f64], due: &[f64]| {
        (earned[seg] < due[seg]).then(|| {
            let (ratio, key) = (earned[seg] / due[seg], arena.segs[seg].key);
            Reverse(Loser { ratio, key, seg })
        })
    };
    let mut losers: BinaryHeap<_> = (1..n)
        .filter(|&i| arena.segs[i].alive())
        .filter_map(|i| loser(i, &earned, &due))
        .collect();
    let mut shed = vec![false; n];
    while earned[0] + reserve < due[0] {
        let Some(Reverse(worst)) = losers.pop() else {
            return false;
        };
        let i = worst.seg;
        let stem = is_stem(arena, summer, i);
        let stays = if stem { stems < 2 } else { summer.is_main[i] };
        // An entry from before a loss further out no longer holds.
        let stale = worst.ratio != earned[i] / due[i];
        if stays || stale || path(arena, i).any(|a| shed[a]) {
            continue;
        }
        shed[i] = true;
        stems -= usize::from(stem);
        let (lost, freed) = (earned[i], due[i]);
        for a in path(arena, i).skip(1) {
            earned[a] -= lost;
            due[a] -= freed;
            if a > 0 {
                losers.extend(loser(a, &earned, &due));
            }
        }
    }
    summer.c_gross = earned[0];
    summer.r_maint_due = due[0];
    summer.lean_shed = shed;
    true
}

/// A cane of a stool, or the main stem beside it.
fn is_stem(arena: &Arena, summer: &SummerAssimilate, i: usize) -> bool {
    bearer(arena, i) == Some(0) && (arena.segs[i].is_cane() || summer.is_main[i])
}

fn bearer(arena: &Arena, i: usize) -> Option<usize> {
    let p = arena.segs[i].parent;
    (p != u32::MAX).then_some(p as usize)
}

/// The segment and everything that bears it, down to the collar.
fn path(arena: &Arena, i: usize) -> impl Iterator<Item = usize> + '_ {
    std::iter::successors(Some(i), |&a| bearer(arena, a))
}

/// A plant as its year finds it: its wood and leaves, the light they stand in
/// and what they earn there.
pub(super) struct Lit {
    pub arena: Arena,
    pub light: LightField,
    pub summer: SummerAssimilate,
}

/// Drops whole leafy shoots, the worst lit first, until what is left `holds`
/// in the light it then stands in, and keeps all of them it can. `relit`
/// measures a plant again. `None` where not even the best lit shoot holds.
pub(super) fn drop_darkest(
    arena: &Arena,
    summer: &SummerAssimilate,
    mut relit: impl FnMut(Arena) -> crate::Result<Lit>,
    mut holds: impl FnMut(&mut Lit) -> bool,
) -> crate::Result<Option<Lit>> {
    let mut darkest: Vec<usize> = (0..arena.segs.len())
        .filter(|&i| arena.segs[i].alive() && arena.seg_shoots(i) > 0)
        .collect();
    sort_by(&mut darkest, |&a, &b| {
        let light = summer.p_mid[a].total_cmp(&summer.p_mid[b]);
        light.then_with(|| arena.segs[a].key.cmp(&arena.segs[b].key))
    });
    let all: u64 = darkest
        .iter()
        .map(|&i| u64::from(arena.seg_shoots(i)))
        .sum();
    let mut left_with = |keep: u64| {
        let mut left = arena.clone();
        let mut drop = all - keep;
        for &i in &darkest {
            drop -= left.drop_shoots(i, drop);
        }
        let mut lit = relit(left)?;
        Ok(holds(&mut lit).then_some(lit))
    };
    // Fewer leaves shade each other less and carry less wood, so neither few
    // nor many need hold: thin by quarters, then keep all that still does.
    let (mut many, mut few) = (all, all);
    let mut best = None;
    while best.is_none() && few > 1 {
        many = few;
        few = few * 3 / 4;
        best = left_with(few)?;
    }
    while best.is_some() && few + 1 < many {
        let mid = few + (many - few) / 2;
        match left_with(mid)? {
            Some(lit) => (few, best) = (mid, Some(lit)),
            None => many = mid,
        }
    }
    Ok(best)
}

/// Whether some leaf outlasts the turn of `year`: one with a year of its life
/// left, or one that pays to be renewed where it stands.
pub(super) fn keeps_a_leaf(
    arena: &Arena,
    summer: &SummerAssimilate,
    year: u32,
    (r_ls, n_sap): (f64, f64),
    traits: &Traits,
) -> bool {
    let stays = |birth: u16| {
        let age = f64::from(year.saturating_sub(u32::from(birth)));
        traits.leaf_years - age >= 1.0
    };
    (0..arena.segs.len())
        .filter(|&i| arena.segs[i].alive())
        .any(|i| {
            let leafy = arena.seg_cohorts(i).iter().filter(|c| c.shoot_count > 0);
            let old = |c: &super::arena::Cohort| !stays(c.birth_year);
            let falls: u32 = leafy
                .clone()
                .filter(|c| old(c))
                .map(|c| c.shoot_count)
                .sum();
            let renewed = traits.renewed_share(
                summer.p_mid[i],
                summer.c_be_mid[i],
                summer.path_sap_mid[i],
                r_ls,
                n_sap,
            );
            leafy.clone().any(|c| !old(c)) || renewed * f64::from(falls) >= 1.0
        })
}
