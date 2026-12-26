use super::arena::{Arena, FLAG_TERMINAL_ALIVE};
use super::engine::GrowthSession;
use super::limb_account::in_debt;
use super::pass2::{run_pass2a_summer, SummerAssimilate};
use super::traits::{ModelConstants, Traits};
use crate::presets::Preset;

struct Beech {
    arena: Arena,
    summer: SummerAssimilate,
    traits: Traits,
    r_ls: f64,
    n_sap: f64,
}

impl Beech {
    /// A beech of twenty years and its last summer.
    fn grown() -> Self {
        let mc = ModelConstants::default();
        let traits = Preset::EuropeanBeech.parameters().traits.to_traits();
        let mut s = GrowthSession::begin(traits, mc, 42);
        s.grow_to(20);
        let mut arena = s.arena().clone();
        let light = s.snapshot().light;
        let h = arena.segs.iter().map(|s| s.tip_v3()[2]).fold(0., f64::max);
        let (r_ls, n_sap) = (traits.r_ls(h, &mc), traits.n_sap(20, &mc));
        let summer = run_pass2a_summer(&mut arena, &light, h, r_ls, n_sap, &traits, &mc);
        Self {
            arena,
            summer,
            traits,
            r_ls,
            n_sap,
        }
    }

    fn in_debt(&self) -> Vec<bool> {
        in_debt(
            &self.arena,
            &self.summer,
            self.r_ls,
            self.n_sap,
            &self.traits,
        )
    }

    /// The segments that `base` carries, itself first.
    fn limb(&self, base: usize) -> Vec<usize> {
        let mut on = vec![false; self.arena.segs.len()];
        on[base] = true;
        for i in base + 1..on.len() {
            let s = &self.arena.segs[i];
            on[i] = s.alive() && on[s.parent as usize];
        }
        (base..on.len()).filter(|&i| on[i]).collect()
    }

    /// The side limb on the trunk with the most leaf, which pays its way.
    fn best_limb(&self) -> usize {
        let main = &self.summer.is_main;
        let on_trunk = |i: &usize| {
            let s = &self.arena.segs[*i];
            s.alive() && !main[*i] && main[s.parent as usize]
        };
        let leaf = |i: &usize| self.summer.a_above_summer[*i];
        let best = (1..main.len())
            .filter(on_trunk)
            .max_by(|a, b| leaf(a).total_cmp(&leaf(b)))
            .unwrap();
        assert!(!self.in_debt()[best]);
        best
    }

    fn strip(&mut self, i: usize) {
        let s = &self.arena.segs[i];
        let from = s.cohort_start as usize;
        for c in &mut self.arena.cohorts[from..from + s.cohort_len as usize] {
            c.leaf_area = 0.;
        }
    }
}

/// Every leaf left earns more than its break-even, and the limb still goes.
#[test]
fn a_long_limb_down_to_one_tuft_does_not_pay() {
    let mut t = Beech::grown();
    let base = t.best_limb();
    let limb = t.limb(base);
    let pays = |i: &usize| t.summer.p_mid[*i] > t.summer.c_be_mid[*i];
    let tuft = *limb
        .iter()
        .filter(|&i| t.arena.seg_leaf_area(*i) > 0. && pays(i))
        .max_by(|&&a, &&b| {
            t.arena.segs[a]
                .path_len
                .total_cmp(&t.arena.segs[b].path_len)
        })
        .unwrap();
    for &i in limb.iter().filter(|&&i| i != tuft) {
        t.strip(i);
    }
    assert!(t.arena.seg_leaf_area(tuft) > 0.);
    assert!(t.in_debt()[base]);
}

#[test]
fn a_sound_limb_is_not_lost_with_a_poor_one_it_carries() {
    let mut t = Beech::grown();
    let base = t.best_limb();
    let limb = t.limb(base);
    let borne = |i: &&usize| t.arena.segs[**i].parent as usize == base;
    let poor = *limb[1..]
        .iter()
        .filter(borne)
        .min_by(|&&a, &&b| t.summer.a_above_summer[a].total_cmp(&t.summer.a_above_summer[b]))
        .unwrap();
    for i in t.limb(poor) {
        t.summer.p_mid[i] = 0.;
    }
    let debt = t.in_debt();
    assert!(debt[poor] && !debt[base]);
}

/// A side shoot yet to bear its first leaf has earned nothing, and stays
/// while its tip lives.
#[test]
fn a_leafless_shoot_is_kept_by_its_live_tip() {
    let mut t = Beech::grown();
    let borne: Vec<bool> = {
        let mut b = vec![false; t.arena.segs.len()];
        for s in t.arena.segs.iter().filter(|s| s.alive()) {
            if s.parent != u32::MAX {
                b[s.parent as usize] = true;
            }
        }
        b
    };
    let end = (1..borne.len())
        .find(|&i| {
            let s = &t.arena.segs[i];
            s.alive() && s.terminal_alive() && !borne[i] && !t.summer.is_main[i]
        })
        .unwrap();
    t.strip(end);
    t.summer.a_above_summer[end] = 0.;
    assert!(!t.in_debt()[end]);
    t.arena.segs[end].flags &= !FLAG_TERMINAL_ALIVE;
    assert!(t.in_debt()[end]);
}

/// Leaves that would not be worth building are held while they pay their
/// upkeep and the wood below them; under that, the limb is in debt.
#[test]
fn a_limb_holds_leaves_it_would_not_build_again() {
    let mut t = Beech::grown();
    let base = t.best_limb();
    let build = t.traits.break_even_c(0., t.r_ls, t.n_sap);
    let hold = t.traits.leaf_upkeep_c(t.r_ls);
    let limb = t.limb(base);
    let leaf: f64 = limb.iter().map(|&i| t.arena.seg_leaf_area(i)).sum();
    let wood: f64 = limb
        .iter()
        .map(|&i| t.arena.segs[i].sapwood * t.arena.segs[i].length)
        .sum();
    let wood = wood * t.traits.path_unit_cost(t.n_sap) / leaf;
    let mut earning = |each: f64| {
        limb.iter().for_each(|&i| t.summer.p_mid[i] = each);
        !t.in_debt()[base]
    };
    assert!(hold + 1.01 * wood < build);
    assert!(earning(hold + 1.01 * wood));
    assert!(!earning(hold));
}
