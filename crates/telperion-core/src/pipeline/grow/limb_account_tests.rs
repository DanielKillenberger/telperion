use super::arena::{Arena, FLAG_TERMINAL_ALIVE};
use super::engine::GrowthSession;
use super::light::LightField;
use super::limb_account::in_debt;
use super::pass2::{run_pass2a_summer, run_pass2b_turnover, upkeep, SummerAssimilate};
use super::traits::{ModelConstants, Traits};
use crate::presets::Preset;

struct Beech {
    arena: Arena,
    summer: SummerAssimilate,
    light: LightField,
    traits: Traits,
    r_ls: f64,
    n_sap: f64,
}

impl Beech {
    /// A beech of twenty years and its last summer.
    fn grown() -> Self {
        Self::of(1., 20)
    }

    fn of(leaf_years: f64, age: u32) -> Self {
        let mc = ModelConstants::default();
        let mut traits = Preset::EuropeanBeech.parameters().traits.to_traits();
        traits.leaf_years = leaf_years;
        let mut s = GrowthSession::begin(traits, mc, 42);
        s.grow_to(age);
        let mut arena = s.arena().clone();
        let light = s.snapshot().light;
        let h = arena.segs.iter().map(|s| s.tip_v3()[2]).fold(0., f64::max);
        let (r_ls, n_sap) = (traits.r_ls(h, &mc), traits.n_sap(age, &mc));
        let summer = run_pass2a_summer(&mut arena, &light, r_ls, n_sap, &traits, &mc);
        Self {
            arena,
            summer,
            light,
            traits,
            r_ls,
            n_sap,
        }
    }

    fn height(&self) -> f64 {
        let tips = self.arena.segs.iter().map(|s| s.tip_v3()[2]);
        tips.fold(0., f64::max)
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
    // Out along the best limb to where it first forks: below that all it
    // carries is one limb, and lost with it.
    let mut base = t.best_limb();
    let borne = |on: usize| -> Vec<usize> {
        let limb = t.limb(on);
        let first = |i: &usize| t.arena.segs[*i].parent as usize == on;
        limb[1..].iter().copied().filter(first).collect()
    };
    while let [only] = borne(base)[..] {
        base = only;
    }
    assert!(!t.in_debt()[base]);
    let poor = *borne(base)
        .iter()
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

/// A limb with leaves only at its far end, as well lit as the tree's mean, and
/// a long bare way to them is given up; on a fifth of that way the same leaves
/// stay.
#[test]
fn a_limb_leafy_only_at_its_far_end_is_given_up() {
    let mut t = Beech::grown();
    let base = t.best_limb();
    let limb = t.limb(base);
    let far = |t: &Beech, i: usize| t.arena.segs[i].path_len - t.arena.segs[base].path_len;
    let end = limb.iter().map(|&i| far(&t, i)).fold(0., f64::max);
    let near = |i: &usize| far(&t, *i) < 0.8 * end;
    let bare: Vec<_> = limb.iter().copied().filter(near).collect();
    bare.iter().for_each(|&i| t.strip(i));
    let leaf: Vec<_> = (0..t.arena.segs.len())
        .map(|i| t.arena.seg_leaf_area(i))
        .collect();
    let earned: f64 = leaf.iter().zip(&t.summer.p_mid).map(|(a, p)| a * p).sum();
    let mean = earned / leaf.iter().sum::<f64>();
    assert!(limb.iter().map(|&i| leaf[i]).sum::<f64>() > 0.);
    limb.iter().for_each(|&i| t.summer.p_mid[i] = mean);
    assert!(!t.in_debt()[base]);
    for &i in &bare {
        t.arena.segs[i].length *= 5.;
    }
    assert!(t.in_debt()[base]);
}

/// The same poor limb stays on a tree that is as poor, and goes from one that
/// does well elsewhere.
#[test]
fn a_shaded_limb_goes_only_where_the_rest_does_better() {
    let mut t = Beech::grown();
    let base = t.best_limb();
    let limb = t.limb(base);
    let full = t.summer.p_mid.clone();
    let mut kept = |on: &[usize], by: f64| {
        t.summer.p_mid.clone_from(&full);
        on.iter().for_each(|&i| t.summer.p_mid[i] *= by);
        !t.in_debt()[base]
    };
    let all: Vec<_> = (0..full.len()).collect();
    let shade = (1..100).map(|k| f64::from(k) / 100.);
    let least = shade.into_iter().find(|&by| kept(&all, by)).unwrap();
    assert!(!kept(&limb, least), "{least}");
}

/// Part of a leaf life's year is a part of the shoots, each whole: a bearer
/// that pays has as many as before, year for year, with a whole shoot's leaf.
#[test]
fn a_bearer_that_pays_keeps_its_shoots_at_any_leaf_life() {
    for years in [1., 1.4, 1.5, 2.] {
        let (mut stayed, mut fell) = (0, 0);
        for age in 18..21 {
            let mut t = Beech::of(years, age);
            let had: Vec<_> = (0..t.arena.segs.len())
                .map(|i| t.arena.seg_shoots(i))
                .collect();
            let (r, n) = (t.r_ls, t.n_sap);
            let (s, l, mc) = (&t.summer, &t.light, ModelConstants::default());
            let end = run_pass2b_turnover(&mut t.arena, s, l, r, n, age + 1, &t.traits, &mc);
            let pays = |i: &usize| had[*i] > 0 && s.p_mid[*i] >= s.c_be_mid[*i];
            for i in (0..had.len())
                .filter(|&i| t.arena.segs[i].alive())
                .filter(pays)
            {
                let has = end.surv_shoots[i] + end.n_rep[i];
                let room = end.n_cap_by_seg[i].max(end.surv_shoots[i]);
                assert_eq!(has, had[i].min(room), "{years}");
                let leaf = f64::from(has) * t.traits.fine_shoot_leaf_m2;
                assert!((end.rep_leaf[i] - leaf).abs() <= 1e-9 * leaf, "{years}");
                stayed += end.surv_shoots[i];
                fell += end.n_rep[i];
            }
        }
        assert!(
            fell > 100 && (stayed > 100) == (years > 1.),
            "{years}: {stayed}, {fell}"
        );
    }
}
