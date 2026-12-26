//! What a limb earns against what it costs, which decides whether it is kept.

use super::arena::Arena;
use super::pass2::SummerAssimilate;
use super::traits::Traits;

/// Which segments, each taken with all it carries, did not pay their way this
/// year. The account is the break-even's, in whole sums: what the leaves
/// earned, less those leaves' own cost and that of the sapwood that is there.
/// The break-even of one square metre spreads the wood over the most leaf the
/// limb ever bore, so by it alone a long limb down to one tuft looks cheap.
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
    let leaf_cost = traits.break_even_c(0.0, r_ls, n_sap);
    let wood_cost = traits.path_unit_cost(n_sap);
    let mut surplus = vec![0.0f64; arena.segs.len()];
    let mut live_tip = vec![false; arena.segs.len()];
    for (i, s) in arena.segs.iter().enumerate().rev() {
        if !s.alive() {
            continue;
        }
        surplus[i] += arena.seg_leaf_area(i) * (summer.p_mid[i] - leaf_cost)
            - s.sapwood * s.length * wood_cost;
        live_tip[i] |= s.terminal_alive();
        if s.parent != u32::MAX {
            surplus[s.parent as usize] += surplus[i].max(0.0);
            live_tip[s.parent as usize] |= live_tip[i];
        }
    }
    (0..surplus.len())
        .map(|i| surplus[i] <= 0.0 && !(live_tip[i] && summer.a_above_summer[i] <= 0.0))
        .collect()
}
