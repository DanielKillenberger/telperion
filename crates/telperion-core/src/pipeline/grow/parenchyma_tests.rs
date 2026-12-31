//! Cambial water-storage parenchyma (`cambial-storage-parenchyma`): dormant
//! at zero, laid down year by year, smooth along the stem and across both
//! rows, and sound through wood, roots, wind and blends.
use super::arena::{mark_main_stem, Arena, Segment, FLAG_ALIVE};
use super::mechanics::{solve_sections, stress_of_section, AnnualSnapshot};
use super::storage::collar_tissue;
use super::traits::GRAVITY;
use super::{GrowthSession, ModelConstants};
use crate::over_seeds::{over_seeds, worst_of};
use crate::pipeline::roots::Collar;
use crate::presets::{Family, Preset};
use std::f64::consts::PI;

const ALL: [Preset; 12] = [
    Preset::Ordinary,
    Preset::OregonWhiteOak,
    Preset::NorwaySpruce,
    Preset::ScotsPine,
    Preset::JapaneseMaple,
    Preset::EuropeanBeech,
    Preset::SilverBirch,
    Preset::WeepingWillow,
    Preset::DatePalm,
    Preset::YoshinoCherry,
    Preset::Telperion,
    Preset::Laurelin,
];

fn stored(preset: Preset, deposit: f64, focus: f64) -> Family {
    let mut f = preset.parameters();
    f.traits.wood.storage_parenchyma = deposit;
    f.traits.wood.storage_focus = focus;
    f
}

/// The gallery's pachycaul: the beech's wood on the oak's decurrent form.
fn pachycaul(deposit: f64, focus: f64) -> Family {
    let mut f = stored(Preset::EuropeanBeech, deposit, focus);
    f.traits.form = Preset::OregonWhiteOak.parameters().traits.form;
    f
}

fn begun(f: &Family) -> GrowthSession {
    GrowthSession::begin(f.traits.to_traits(), ModelConstants::default(), 42)
}

fn grown(f: &Family, age: u32) -> GrowthSession {
    let mut g = begun(f);
    g.grow_to(age);
    g
}

/// FNV-1a over every segment's place, wood and foliage, bit for bit.
fn digest(a: &Arena) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    let mut eat = |bits: u64| {
        for b in bits.to_le_bytes() {
            h = (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3);
        }
    };
    for (i, s) in a.segs.iter().enumerate() {
        for v in s.base.iter().chain(&s.tip) {
            eat(u64::from(v.to_bits()));
        }
        for v in [s.section, s.sapwood, s.pa, a.seg_leaf_area(i)] {
            eat(v.to_bits());
        }
        eat(u64::from(s.parent) << 8 | u64::from(s.flags));
    }
    h
}

fn radius(a: &Arena, i: usize) -> f64 {
    (a.segs[i].section / PI).sqrt()
}

/// A segment's radius over the radius of its structural wood alone.
fn swell(a: &Arena, i: usize) -> f64 {
    let st = a.seg_storage(i);
    if st == 0.0 {
        return 1.0;
    }
    (a.segs[i].section / (a.segs[i].section - st)).sqrt()
}

/// The living main stem from the collar up, as arena indices.
fn bole(a: &Arena) -> Vec<usize> {
    let main = mark_main_stem(&a.segs);
    (0..a.segs.len())
        .filter(|&i| main[i] && a.segs[i].alive())
        .collect()
}

/// The swell of the main stem where it passes `share` of the tree's height.
fn swell_at(a: &Arena, share: f64) -> f64 {
    let stem = bole(a);
    let top = stem.iter().map(|&i| a.segs[i].tip[2]).fold(0.0, f32::max);
    let at = stem
        .iter()
        .copied()
        .find(|&i| f64::from(a.segs[i].tip[2]) >= share * f64::from(top))
        .expect("the stem reaches its own height");
    swell(a, at)
}

fn sound(a: &Arena) {
    for (i, s) in a.segs.iter().enumerate() {
        let st = a.seg_storage(i);
        assert!(s.section.is_finite() && st.is_finite() && st >= 0.0);
        assert!(st <= s.section, "segment {i} holds more than itself");
        assert!(st < s.section || st == 0.0, "segment {i} is all parenchyma");
    }
}

/// R2: with `storageParenchyma` at zero no tree holds a side table, the roots
/// read a collar of wood, and `storageFocus` moves nothing wherever it sits.
#[test]
fn a_dormant_deposit_leaves_every_shipped_tree_bit_for_bit() {
    for preset in ALL {
        let shipped = preset.parameters();
        assert_eq!(shipped.traits.wood.storage_parenchyma, 0.0, "{preset:?}");
        assert_eq!(shipped.traits.wood.storage_focus, 0.5, "{preset:?}");
        let g = grown(&shipped, 20);
        assert!(g.arena().storage.is_empty(), "{preset:?}");
        let collar = collar_tissue(g.arena(), g.traits());
        assert_eq!(collar, Collar::WOOD, "{preset:?}");
        let was = digest(g.arena());
        for focus in [0.0, 1.0] {
            let moved = grown(&stored(preset, 0.0, focus), 20);
            assert_eq!(digest(moved.arena()), was, "{preset:?} at focus {focus}");
            assert!(moved.arena().storage.is_empty(), "{preset:?}");
        }
    }
}

/// R3 and R5: the bole swells in the grower, a year at a time on the one
/// session. No living segment ever loses parenchyma it laid down, the
/// collar never shrinks or jumps, the tree lives to 60, and the carbon
/// books close to rounding.
#[test]
fn the_bole_swells_year_by_year_without_a_pop() {
    let mut g = begun(&pachycaul(8.0, 0.5));
    let mut held = std::collections::HashMap::new();
    let mut r_was = 0.0;
    let mut at = Vec::new();
    for age in 1..=60 {
        g.grow_to(age);
        let a = g.arena();
        sound(a);
        for (i, s) in a.segs.iter().enumerate().filter(|(_, s)| s.alive()) {
            let st = a.seg_storage(i);
            let was = held.insert(s.key, st).unwrap_or(0.0);
            assert!(st >= was, "segment {i} lost parenchyma at {age}");
        }
        let r = radius(a, 0);
        assert!(r >= r_was, "the collar shrank at {age}");
        if age > 5 {
            assert!(
                r < 1.25 * r_was,
                "the collar jumped {r_was} to {r} at {age}"
            );
        }
        r_was = r;
        if [5, 15, 30, 60].contains(&age) {
            at.push((r, swell(a, 0)));
        }
    }
    assert!(at.windows(2).all(|w| w[1].0 > w[0].0), "{at:?}");
    assert!(at.windows(2).all(|w| w[1].1 > w[0].1), "{at:?}");
    assert!(at[0].0 < 0.07 && at[3].0 > 0.4 && at[3].1 > 2.5, "{at:?}");
    let grown = g.snapshot();
    assert!(grown.alive, "the pachycaul died before 60");
    assert!(grown.max_eps_flow < 1e-9 && grown.max_eps_stock < 1e-9);
}

/// R6: every step of `storageParenchyma` swells the collar further over its
/// own structural wood, starting from nothing with no step at zero, and the
/// row's upper bound reaches the pachycaul's two and a half to three and a
/// half radii.
#[test]
fn the_deposit_walks_from_nothing_to_a_bottle_without_a_step() {
    let dormant = grown(&pachycaul(0.0, 0.5), 40);
    let r0 = radius(dormant.arena(), 0);
    let faint = grown(&pachycaul(1e-6, 0.5), 40);
    assert!((radius(faint.arena(), 0) / r0 - 1.0).abs() < 1e-3);
    let mut was = 1.0;
    for step in 1..=12 {
        let g = grown(&pachycaul(f64::from(step), 0.5), 40);
        sound(g.arena());
        let now = swell(g.arena(), 0);
        assert!(now > was, "step {step}: {was} to {now}");
        assert!(now - was < 0.6, "step {step}: {was} to {now}");
        was = now;
    }
    assert!((2.5..=3.5).contains(&was), "the bound swells {was}");
}

/// R6: `storageFocus` carries the deposit up the column. The collar keeps
/// its swell throughout, the middle of the stem gains it step by step, and
/// a basal caudex leaves the upper stem its plain wood.
#[test]
fn the_focus_walks_from_a_caudex_to_a_column_without_a_step() {
    let mut mid_was = 0.0;
    for step in 0..=8 {
        let focus = f64::from(step) / 8.0;
        let g = grown(&pachycaul(8.0, focus), 40);
        let a = g.arena();
        sound(a);
        let (foot, mid) = (swell(a, 0), swell_at(a, 0.5));
        assert!(foot > 1.75, "focus {focus}: the collar swells {foot}");
        assert!(mid > mid_was, "focus {focus}: {mid_was} to {mid}");
        assert!(mid - mid_was < 0.6 || step == 0, "focus {focus}: {mid}");
        if step == 0 {
            assert!(mid < 1.1, "a caudex swells its middle {mid}");
        }
        mid_was = mid;
    }
    assert!(mid_was > 1.8, "a column swells its middle {mid_was}");
}

/// Hold flux and cambial activity constant to isolate the annual allocation
/// response. The middle focus keeps a broad lower column and constricts
/// above it. Higher focus carries the deposit into the arms.
#[test]
fn amphora_allocation_falls_most_steeply_above_the_lower_bole() {
    use super::storage::Deposit;

    let mut sample = grown(&pachycaul(12., 0.5), 2).arena().segs[0];
    sample.length = 0.02;
    sample.path_len = 1.;
    let profile = |focus| {
        let traits = pachycaul(12., focus).traits.to_traits();
        let deposit = Deposit::read(&traits, 1., &[sample], &[1.], &[]);
        [0.2, 0.55, 0.8].map(|x| {
            let mut segment = sample;
            segment.path_len = x + 0.5 * segment.length;
            deposit.gain(&segment, 1.)
        })
    };
    let [lower, upper, arm] = profile(0.5);
    assert!(lower > 10. && lower <= 11.25);
    assert!(upper < lower / 3. && arm < upper && arm > 0.);
    assert!(profile(0.)[0] < 1.);
    assert!(profile(0.92)[2] > 8.);
}

/// R7 & `monotonic-parenchyma-taper`: no neck. Up the main stem and across
/// every living fork, neither the radius nor the swelling rises above the
/// parent. Where the deposit reaches the crown (a caudex keeps it at the
/// collar, by its own law) a bough that carries a fifth of the crown keeps
/// most of the swell of the stem it leaves. The most one rises, as a share.
fn neck(seed: u64) -> f64 {
    let rise = |above: f64, below: f64| match above <= below {
        true => 0.0,
        false => above / below - 1.0,
    };
    let mut most = 0.0;
    for (deposit, focus) in [(8.0, 0.0), (8.0, 0.5), (8.0, 1.0), (12.0, 0.5)] {
        let f = pachycaul(deposit, focus);
        let mut g = GrowthSession::begin(f.traits.to_traits(), ModelConstants::default(), seed);
        g.grow_to(50);
        let snap = g.snapshot();
        assert!(
            snap.max_eps_flow < 1e-9 && snap.max_eps_stock < 1e-9,
            "seed {seed} deposit {deposit} focus {focus}: flow={} stock={}",
            snap.max_eps_flow,
            snap.max_eps_stock
        );
        let a = g.arena();
        sound(a);
        for w in bole(a).windows(2) {
            most = worst_of([most, rise(radius(a, w[1]), radius(a, w[0]))]);
            most = worst_of([most, rise(swell(a, w[1]), swell(a, w[0]))]);
        }
        let n = a.segs.len();
        let mut above = vec![0.0; n];
        for i in (0..n).rev().filter(|&i| a.segs[i].alive()) {
            above[i] += a.seg_leaf_area(i);
            if a.segs[i].parent != u32::MAX {
                above[a.segs[i].parent as usize] += above[i];
            }
        }
        for i in (1..n).filter(|&i| a.segs[i].alive()) {
            let p = a.segs[i].parent as usize;
            most = worst_of([most, rise(radius(a, i), radius(a, p))]);
            most = worst_of([most, rise(swell(a, i), swell(a, p))]);
            if focus >= 0.5 && above[i] >= 0.2 * above[0] && swell(a, p) > 1.5 {
                let kept = (swell(a, i) - 1.0) / (swell(a, p) - 1.0);
                assert!(
                    kept > 0.5,
                    "seed {seed} deposit {deposit} focus {focus}: bough {i} keeps {kept}"
                );
            }
        }
    }
    most
}

#[test]
fn the_stem_tapers_without_a_neck_across_seeds() {
    // On 6 of 24 a fork swells over its parent, by 0.7 % at most.
    over_seeds("a bottle tree's taper", 12, 1e-9, |seed| neck(seed.into())).holds(5, 0.015);
}

/// R4: parenchyma costs carbon and weighs on the wood, so the tree
/// that stores water grows less crown, and still stands at every strength.
#[test]
fn a_tree_that_stores_water_pays_for_it_and_stands() {
    let leaf = |deposit: f64| {
        let g = grown(&pachycaul(deposit, 0.5), 40);
        g.try_sag().expect("the tree stands");
        let grown = g.snapshot();
        assert!(grown.max_eps_flow < 1e-9 && grown.max_eps_stock < 1e-9);
        let a = g.arena();
        (0..a.segs.len()).map(|i| a.seg_leaf_area(i)).sum::<f64>()
    };
    let (plain, bottle, most) = (leaf(0.0), leaf(6.0), leaf(12.0));
    assert!(bottle < plain && most < bottle, "{plain} {bottle} {most}");
    assert!(most > 0.1 * plain, "the bound starves the tree: {most}");
}

/// R8: the whole pipeline draws a storing tree of every habit, wood, roots
/// and motion rig, and a blend with a dormant species. A palm has no cambium
/// and lays nothing down at any strength.
#[cfg(feature = "geometry")]
#[test]
fn every_habit_builds_through_wood_roots_wind_and_blend() {
    let aged = |mut f: Family| {
        f.age = 25.0;
        f
    };
    let habits = [
        Preset::SilverBirch,
        Preset::NorwaySpruce,
        Preset::OregonWhiteOak,
        Preset::DatePalm,
    ];
    let mut families: Vec<(String, Family)> = habits
        .iter()
        .map(|&p| (format!("{p:?}"), aged(stored(p, 8.0, 0.5))))
        .collect();
    for focus in [0.0, 0.5, 1.0] {
        families.push((format!("pachycaul {focus}"), aged(pachycaul(12.0, focus))));
    }
    let birch = aged(stored(Preset::SilverBirch, 8.0, 1.0));
    let spruce = aged(Preset::NorwaySpruce.parameters());
    let mixed = crate::blend::families(&birch, &spruce, 0.5).expect("the blend mixes");
    assert_eq!(mixed.traits.wood.storage_parenchyma, 4.0);
    assert_eq!(mixed.traits.wood.storage_focus, 1.0);
    families.push(("birch into spruce".into(), mixed));
    for (name, f) in &families {
        let m = crate::mesh::build(f).unwrap_or_else(|e| panic!("{name}: {e:?}"));
        assert!(m.wood_triangles().unwrap_or(0) > 0, "{name}");
        let b = m.bounds;
        let ends = [b.min.x, b.min.y, b.min.z, b.max.x, b.max.y, b.max.z];
        assert!(ends.iter().all(|v| v.is_finite()), "{name}: {b:?}");
        let rig = m.motion;
        let wind = [rig.height, rig.trunk_compliance, rig.trunk_freq];
        assert!(wind.iter().all(|v| v.is_finite() && *v > 0.0), "{name}");
    }
    let palm = grown(&stored(Preset::DatePalm, 12.0, 0.5), 30);
    let plain = grown(&Preset::DatePalm.parameters(), 30);
    assert!(palm.arena().storage.iter().all(|st| *st == 0.0));
    assert_eq!(digest(palm.arena()), digest(plain.arena()));
}

/// S1 regression (`monotonic-parenchyma-taper`): when capping a distal
/// branch's parenchyma reduces its counterbalance against an opposing limb,
/// the parent re-solves its mechanical load with the post-cap masses so final
/// working stress, taper monotonicity, and carbon accounting all hold.
#[test]
fn capped_storage_preserves_working_stress_under_opposing_branches() {
    let traits = pachycaul(12.0, 1.0).traits.to_traits();
    let sigma_pa = traits.sigma_work_pa();
    let seg = |parent: u32,
               key: u64,
               base: [f32; 3],
               tip: [f32; 3],
               len: f64,
               path: f64,
               sec: f64,
               order: u8| {
        let inv = 1.0 / len as f32;
        Segment {
            parent,
            key,
            drive: 0.0,
            recruitment: 1.0,
            base,
            tip,
            heading: [
                (tip[0] - base[0]) * inv,
                (tip[1] - base[1]) * inv,
                (tip[2] - base[2]) * inv,
            ],
            side: [0.0, 1.0, 0.0],
            length: len,
            path_len: path,
            section: sec,
            sapwood: sec,
            pa: 1.0,
            peak_distal_leaf: 0.0,
            dormant_buds: 0.0,
            cohort_start: 0,
            cohort_len: 0,
            birth_year: 1,
            debt_years: 0,
            order,
            flags: FLAG_ALIVE,
            wound: 0,
        }
    };
    for parent_st_prev in [0.0, 2.0e-4] {
        let segs = vec![
            seg(
                u32::MAX,
                1,
                [0.0, 0.0, 0.0],
                [0.0, 0.0, 1.0],
                1.0,
                1.0,
                1.2e-3,
                0,
            ),
            seg(0, 2, [0.0, 0.0, 1.0], [1.5, 0.0, 1.0], 1.5, 2.5, 1.0e-5, 1),
            seg(0, 3, [0.0, 0.0, 1.0], [-2.0, 0.0, 1.0], 2.0, 3.0, 1.2e-3, 1),
        ];
        let st_prev = vec![parent_st_prev, 0.0, 0.0];
        let snapshot = AnnualSnapshot::from_segments(&segs, &st_prev, 10.0);
        let leaf = [0.0, 0.5, 2.0];
        let fvol = [0.0, 0.001, 0.011];
        let sol = solve_sections(&snapshot, &segs, &leaf, &fvol, &[], 5000.0, 0.0, &traits);
        assert!(sol.t_final[0] > segs[0].section);
        if parent_st_prev > 0.0 {
            assert!(sol.st_final[1] > 0.0);
        }

        // Recompute exact gravity moments from the final deposited cross-sections.
        let mut w_sub = [0.0; 3];
        let mut q_sub = [[0.0; 2]; 3];
        for i in (0..3).rev() {
            let s = &segs[i];
            let b = s.base_v3();
            let t = s.tip_v3();
            let mid = [0.5 * (t[0] - b[0]), 0.5 * (t[1] - b[1])];
            let w_org = leaf[i] * traits.leaf_wet_kg_m2 + fvol[i] * traits.rho_green;
            let w_own = traits.rho_green * sol.t_final[i] * s.length;
            let qx = q_sub[i][0] + (w_org + w_own) * mid[0];
            let qy = q_sub[i][1] + (w_org + w_own) * mid[1];
            let m_nm = GRAVITY * qx.hypot(qy);
            let ts = sol.t_final[i] - sol.st_final[i];
            let stress = stress_of_section(m_nm, ts);
            assert!(
                stress <= 1.001 * sigma_pa + 1e-3,
                "parent_st_prev {parent_st_prev} seg {i}: post-cap stress {:.3} MPa > working {:.3} MPa (t={:.6e}, st={:.6e})",
                stress * 1e-6,
                sigma_pa * 1e-6,
                sol.t_final[i],
                sol.st_final[i]
            );
            if s.parent != u32::MAX {
                let p = s.parent as usize;
                let pb = segs[p].base_v3();
                let w_here = w_sub[i] + w_org + w_own;
                w_sub[p] += w_here;
                q_sub[p][0] += qx + w_here * (b[0] - pb[0]);
                q_sub[p][1] += qy + w_here * (b[1] - pb[1]);
            }
        }
        let ts_0 = sol.t_final[0] - sol.st_final[0];
        let q_0 = sol.st_final[0] / ts_0;
        for c in [1usize, 2] {
            let ts_c = sol.t_final[c] - sol.st_final[c];
            assert!(sol.t_final[c] <= sol.t_final[0] * (1.0 + 1e-9));
            assert!(sol.st_final[c] / ts_c <= q_0 * (1.0 + 1e-9));
            assert!(sol.st_final[c] >= st_prev[c]);
        }
        let want_db: f64 = (0..3)
            .map(|i| {
                let ts_prev_i = snapshot.t_prev[i] - st_prev[i];
                let ts_i = sol.t_final[i] - sol.st_final[i];
                let d_t = ts_i - ts_prev_i;
                let d_st = sol.st_final[i] - st_prev[i];
                (d_t * traits.rho_c() + d_st * traits.rho_storage_c()) * segs[i].length
            })
            .sum();
        assert!(
            (sol.d_b_wood - want_db).abs() <= 1e-12 * want_db.max(1.0),
            "d_b_wood {} != expected {}",
            sol.d_b_wood,
            want_db
        );
    }
}

/// S1 & S2 Round-2/3 regression (`monotonic-parenchyma-taper`): even when one
/// slow-converging opposing-branch chain needs conservative completion, only
/// the non-converged subtree freezes at `st_prev`; unrelated branches keep
/// normal parenchyma deposition so working stress, taper/swell monotonicity,
/// bough swell retention, and carbon balance all hold across the whole tree.
#[test]
fn slow_converging_opposing_chain_meets_working_stress_on_final_masses() {
    let mut traits = pachycaul(4.0, 1.0).traits.to_traits();
    traits.secondary_growth = 1.0;
    traits.rho_green = 1000.0;
    traits.leaf_wet_kg_m2 = 0.4;
    traits.working_stress_mpa = 13.0;
    let sigma_pa = traits.sigma_work_pa();
    let k = 0.000_114_493_585_711_766_21_f64;
    let seg = |parent: u32,
               key: u64,
               base: [f32; 3],
               tip: [f32; 3],
               len: f64,
               path: f64,
               sec: f64,
               sap: f64,
               order: u8| {
        let inv = 1.0 / len as f32;
        Segment {
            parent,
            key,
            drive: 0.0,
            recruitment: 1.0,
            base,
            tip,
            heading: [
                (tip[0] - base[0]) * inv,
                (tip[1] - base[1]) * inv,
                (tip[2] - base[2]) * inv,
            ],
            side: [0.0, 1.0, 0.0],
            length: len,
            path_len: path,
            section: sec,
            sapwood: sap,
            pa: 1.0,
            peak_distal_leaf: 0.0,
            dormant_buds: 0.0,
            cohort_start: 0,
            cohort_len: 0,
            birth_year: 1,
            debt_years: 0,
            order,
            flags: FLAG_ALIVE,
            wound: 0,
        }
    };
    let segs = vec![
        seg(
            u32::MAX,
            1,
            [0.0, 0.0, 0.0],
            [0.0, 0.0, 1.0],
            1.0,
            1.0,
            130.0 * k,
            130.0 * k,
            0,
        ),
        seg(
            0,
            2,
            [0.0, 0.0, 1.0],
            [0.0, 0.0, 2.0],
            1.0,
            2.0,
            6.0 * k,
            6.0 * k,
            0,
        ),
        seg(1, 3, [0.0, 0.0, 2.0], [2.0, 0.0, 2.0], 2.0, 4.0, k, k, 1),
        seg(
            0,
            4,
            [0.0, 0.0, 1.0],
            [-2.0, 0.0, 1.0],
            2.0,
            3.0,
            30.0 * k,
            30.0 * k,
            1,
        ),
        // Unrelated nearly-vertical branch + child attached to root (S2).
        seg(
            0,
            5,
            [0.0, 0.0, 1.0],
            [0.0, 0.01, 2.0],
            1.000_05,
            2.000_05,
            3.0e-6,
            1.0e-6,
            1,
        ),
        seg(
            4,
            6,
            [0.0, 0.01, 2.0],
            [0.0, 0.02, 3.0],
            1.000_05,
            3.000_1,
            2.7e-6,
            0.9e-6,
            2,
        ),
    ];
    let st_prev = vec![100.0 * k, 0.0, 0.0, 0.0, 2.0e-6, 1.8e-6];
    let snapshot = AnnualSnapshot::from_segments(&segs, &st_prev, 10.0);
    let leaf = [0.0, 0.0, 0.1, 0.0, 0.03, 0.0];
    let fvol = [
        0.0,
        0.0,
        0.001_791_897_371_388_259_3,
        0.068_772_995_075_095_96,
        0.0,
        0.0,
    ];
    let sol = solve_sections(&snapshot, &segs, &leaf, &fvol, &[], 1.0, 0.0, &traits);

    let mut w_sub = [0.0; 6];
    let mut q_sub = [[0.0; 2]; 6];
    for i in (0..6).rev() {
        let s = &segs[i];
        let b = s.base_v3();
        let t = s.tip_v3();
        let mid = [0.5 * (t[0] - b[0]), 0.5 * (t[1] - b[1])];
        let w_org = leaf[i] * traits.leaf_wet_kg_m2 + fvol[i] * traits.rho_green;
        let w_own = traits.rho_green * sol.t_final[i] * s.length;
        let qx = q_sub[i][0] + (w_org + w_own) * mid[0];
        let qy = q_sub[i][1] + (w_org + w_own) * mid[1];
        let m_nm = GRAVITY * qx.hypot(qy);
        let ts = sol.t_final[i] - sol.st_final[i];
        let stress = stress_of_section(m_nm, ts);
        assert!(
            stress <= 1.001 * sigma_pa + 1e-3,
            "seg {i}: post-cap stress {:.4} MPa > working {:.3} MPa (t={:.6e}, st={:.6e})",
            stress * 1e-6,
            sigma_pa * 1e-6,
            sol.t_final[i],
            sol.st_final[i]
        );
        if s.parent != u32::MAX {
            let p = s.parent as usize;
            let pb = segs[p].base_v3();
            let w_here = w_sub[i] + w_org + w_own;
            w_sub[p] += w_here;
            q_sub[p][0] += qx + w_here * (b[0] - pb[0]);
            q_sub[p][1] += qy + w_here * (b[1] - pb[1]);
        }
    }
    for i in 1..6 {
        let p = segs[i].parent as usize;
        let ts_p = sol.t_final[p] - sol.st_final[p];
        let ts_i = sol.t_final[i] - sol.st_final[i];
        assert!(sol.st_final[i] >= st_prev[i]);
        assert!(
            sol.st_final[i] / ts_i <= (sol.st_final[p] / ts_p) * (1.0 + 1e-9),
            "seg {i} swell {:.4} > parent {p} swell {:.4}",
            (sol.t_final[i] / ts_i).sqrt(),
            (sol.t_final[p] / ts_p).sqrt()
        );
        assert!(sol.t_final[i] <= sol.t_final[p] * (1.0 + 1e-9));
    }
    // The unrelated branch keeps depositing parenchyma and retains >50% of root swell.
    assert!(sol.st_final[4] > st_prev[4]);
    let sw_root = (sol.t_final[0] / (sol.t_final[0] - sol.st_final[0])).sqrt();
    let sw_bough = (sol.t_final[4] / (sol.t_final[4] - sol.st_final[4])).sqrt();
    assert!(
        (sw_bough - 1.0) / (sw_root - 1.0) > 0.5,
        "unrelated bough swell {sw_bough:.4} vs root {sw_root:.4}"
    );
    let want_db: f64 = (0..6)
        .map(|i| {
            let ts_prev_i = snapshot.t_prev[i] - st_prev[i];
            let ts_i = sol.t_final[i] - sol.st_final[i];
            let d_t = ts_i - ts_prev_i;
            let d_st = sol.st_final[i] - st_prev[i];
            (d_t * traits.rho_c() + d_st * traits.rho_storage_c()) * segs[i].length
        })
        .sum();
    assert!(
        (sol.d_b_wood - want_db).abs() <= 1e-12 * want_db.max(1.0),
        "d_b_wood {} != expected {}",
        sol.d_b_wood,
        want_db
    );
}

/// R9: the roots are of the collar's tissue: they reach with its structural wood
/// and fill the volume the coarse-root carbon builds, so a swollen collar
/// keeps a root plate in proportion and never asks for more than it paid.
#[test]
fn a_swollen_collar_reads_lighter_and_narrower_to_its_roots() {
    let g = grown(&pachycaul(12.0, 0.0), 40);
    let collar = collar_tissue(g.arena(), g.traits());
    let own = 1.0 / swell(g.arena(), 0);
    assert!((collar.wood_radius - own).abs() < 1e-12);
    assert!(
        collar.wood_radius < 0.5 && collar.volume > 1.0,
        "{collar:?}"
    );
    assert!(collar.volume.is_finite());
}

#[test]
fn shedding_keeps_scars_only_on_living_storage_bearers() {
    let active = grown(&super::umbellate_tests::baobab_family(42, 0.92), 100);
    let mut arena = active.arena().clone();
    assert!(!arena.scars.is_empty());
    arena.compact_dead();
    for scar in &arena.scars {
        assert!(arena.segs[scar.parent as usize].alive());
    }
    let dormant = grown(&pachycaul(0., 0.9), 40);
    assert_eq!(dormant.arena().scars.capacity(), 0);
}

#[cfg(feature = "geometry")]
mod shoulders;

#[cfg(feature = "geometry")]
mod boughs;

#[test]
fn bough_arrest_walk_retains_tissue_and_releases_subterminal_buds() {
    use super::storage::Deposit;
    let f = pachycaul(12., 0.5);
    let mut s = grown(&f, 2).arena().segs[0];
    s.order = 1;
    s.pa = 0.4;
    let mut t = f.traits.to_traits();
    t.sympodial_abort = 0.45;
    t.branch_readiness = 1.;
    s.key = 45; // A fully susceptible bud (keyed draw 0.0115).
    let mut prev = 0.;
    for i in 0..=120 {
        t.storage_parenchyma = i as f64 / 10.;
        let d = t.bough_arrest(&s);
        assert!((d - t.storage_parenchyma / (1. + t.storage_parenchyma)).abs() < 1e-12);
        let (buds, length, start) = super::bough::release(d, 1., 1., 0.4);
        if i > 0 {
            assert!(d > prev && d - prev < 0.1);
            assert!(buds > 1. && length < 1. && start > 0.4);
            let dep = Deposit::read(&t, 1., &[s], &[1.], &[]);
            let mut stem = s;
            stem.order = 0;
            assert_eq!(t.bough_arrest(&stem), 0.);
            assert!(dep.gain(&s, 0.1) > dep.gain(&stem, 0.1));
        } else {
            assert_eq!((buds, length, start), (1., 1., 0.4));
        }
        prev = d;
    }
    t.sympodial_abort = 0.;
    assert_eq!(t.bough_arrest(&s), 0.);
    t.crown_arrest = 1.;
    s.tip[2] = (2. * t.release_height_m()) as f32;
    assert!(t.bough_arrest(&s) > 0.9);
    for age in [0., 0.8, 1.] {
        s.pa = age;
        assert_eq!(t.bough_arrest(&s), 0.);
    }
}

#[test]
fn reused_sections_follow_storage_as_it_starts_and_stops() {
    use super::mechanics::{solve_sections_with_scratch, SectionScratch};

    let mut scratch = SectionScratch::default();
    for (age, deposit, rate) in [(8, 0.8, 0.8), (8, 0.8, 0.), (6, 0., 0.), (9, 0., 0.8)] {
        let tree = grown(&pachycaul(deposit, 0.5), age);
        let a = tree.arena();
        let traits = pachycaul(rate, 0.5).traits.to_traits();
        let snapshot = AnnualSnapshot::from_segments(&a.segs, &a.storage, 10.);
        let leaf: Vec<_> = (0..a.segs.len()).map(|i| a.seg_leaf_area(i)).collect();
        let fine: Vec<_> = (0..a.segs.len()).map(|i| a.seg_fine_vol(i)).collect();
        let fresh = solve_sections(&snapshot, &a.segs, &leaf, &fine, &[], 5000., 0., &traits);
        // No output from the previous probe may survive a shrink or a refill.
        scratch.t_final.fill(f64::NAN);
        scratch.s_final.fill(f64::NAN);
        let reused = solve_sections_with_scratch(
            &snapshot,
            &a.segs,
            &leaf,
            &fine,
            &[],
            5000.,
            0.,
            &traits,
            &mut scratch,
        );
        assert!(fresh.t_final.iter().any(|&section| section > 0.));
        assert_eq!(fresh.st_final.is_empty(), deposit == 0. && rate == 0.);
        assert_eq!(fresh.t_final, reused.t_final);
        assert_eq!(fresh.s_final, reused.s_final);
        assert_eq!(fresh.st_final, reused.st_final);
        assert_eq!(fresh.c_wood.to_bits(), reused.c_wood.to_bits());
    }
}
