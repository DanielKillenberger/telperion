//! What a limb earns against what it costs, which decides whether it is kept.

use super::arena::Arena;
use super::pass2::{upkeep, SummerAssimilate};
use super::traits::Traits;

/// The part of the whole tree's mean gain, by leaf, that a limb must make to
/// be kept. Shade alone does not kill a limb: of birch branches shaded singly
/// 90 % were dead after two summers, and none where the whole tree was shaded
/// (Henriksson 2001, Oecologia 126, 482-486; Sprugel 2002, Tree Physiology 22,
/// 1119-1124). That the tree's own mean sets the mark is from there; that half
/// of it does is chosen.
const FAIR_SHARE: f64 = 0.5;

/// Which segments, each taken with all it carries, did not pay their way this
/// year: what the leaves earned, less the upkeep of all that lives, the
/// sapwood laid down to replace its oldest ring, a year's part of building
/// the leaves, and what the same leaves would bring elsewhere on the tree, by
/// `FAIR_SHARE`.
///
/// The break-even of one square metre spreads the wood over the most leaf the
/// limb ever bore, so by it alone a long limb down to one tuft looks cheap.
/// Here the limb owes for all of its wood.
///
/// A part that does not pay is left out of its bearer's sum, because it goes
/// by itself: a sound limb is not lost with a poor one it carries. A limb
/// without a leaf has had nothing to earn with, so while it has a live tip,
/// which stays alive only in light that would pay for leaves, it is not in debt.
pub(super) fn in_debt(
    arena: &Arena,
    summer: &SummerAssimilate,
    r_ls: f64,
    n_sap: f64,
    traits: &Traits,
) -> Vec<bool> {
    let ring_cost = traits.c_wood_cr() / n_sap;
    let leaf_cost = traits.fine_shoot_build_cost(r_ls)
        / (traits.fine_shoot_leaf_m2 * traits.leaf_years.max(1.0));
    let living = |i: &usize| arena.segs[*i].alive();
    let gain = |i: usize| {
        let s = &arena.segs[i];
        arena.seg_leaf_area(i) * (summer.p_mid[i] - leaf_cost)
            - upkeep(arena, i, traits).iter().sum::<f64>()
            - s.sapwood * s.length * ring_cost
    };
    let n = arena.segs.len();
    let (all, leaf) = (0..n).filter(living).fold((0.0, 0.0), |(all, leaf), i| {
        (all + gain(i), leaf + arena.seg_leaf_area(i))
    });
    let owed = if leaf > 0.0 {
        FAIR_SHARE * (all / leaf).max(0.0)
    } else {
        0.0
    };
    let mut surplus = vec![0.0f64; n];
    let mut live_tip = vec![false; n];
    for i in (0..n).rev().filter(living) {
        let s = &arena.segs[i];
        surplus[i] += gain(i) - arena.seg_leaf_area(i) * owed;
        live_tip[i] |= s.terminal_alive();
        if s.parent != u32::MAX {
            surplus[s.parent as usize] += surplus[i].max(0.0);
            live_tip[s.parent as usize] |= live_tip[i];
        }
    }
    (0..n)
        .map(|i| surplus[i] <= 0.0 && !(live_tip[i] && summer.a_above_summer[i] <= 0.0))
        .collect()
}
