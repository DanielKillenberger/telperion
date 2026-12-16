//! Cambial water-storage parenchyma (`cambial-storage-parenchyma`): dormant
//! at zero, laid down year by year, smooth along the stem and across both
//! rows, and sound through wood, roots, wind and blends.
use super::arena::{mark_main_stem, Arena};
use super::mechanics::{solve_sections, AnnualSnapshot};
use super::storage::{collar_tissue, Deposit};
use super::{GrowthSession, ModelConstants};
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
    seeded(f, 42)
}

fn seeded(f: &Family, seed: u64) -> GrowthSession {
    GrowthSession::begin(f.traits.to_traits(), ModelConstants::default(), seed)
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
    (a.segs[i].section / (a.segs[i].section - a.seg_storage(i))).sqrt()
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
/// The shipped trees' own digests against master are `crown_tests`' pins.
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
    assert!(at[0].0 < 0.05 && at[3].0 > 0.4 && at[3].1 > 2.5, "{at:?}");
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

/// R7: no neck. Up the main stem neither the radius nor the swelling ever
/// rises, and no fork of any width bears wood wider than the stem under
/// it. Where the deposit reaches the crown (a caudex keeps it at the collar, by its own
/// law) a bough that carries a fifth of the crown keeps most of the swell
/// of the stem it leaves.
#[test]
fn the_stem_tapers_into_its_boughs_without_a_neck() {
    const ROUNDING: f64 = 1.0 + 1e-9;
    for (deposit, focus) in [(8.0, 0.0), (8.0, 0.5), (8.0, 1.0), (12.0, 0.5)] {
        let g = grown(&pachycaul(deposit, focus), 50);
        let a = g.arena();
        for w in bole(a).windows(2) {
            let (below, above) = (radius(a, w[0]), radius(a, w[1]));
            assert!(
                above <= below * ROUNDING,
                "focus {focus}: {below} to {above}"
            );
            assert!(swell(a, w[1]) <= swell(a, w[0]) * ROUNDING, "focus {focus}");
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
            let (child, parent) = (radius(a, i), radius(a, p));
            assert!(child <= parent * ROUNDING, "focus {focus}: {i} at {child}");
            if focus >= 0.5 && above[i] >= 0.2 * above[0] && swell(a, p) > 1.5 {
                let kept = (swell(a, i) - 1.0) / (swell(a, p) - 1.0);
                assert!(kept > 0.5, "focus {focus}: bough {i} keeps {kept}");
            }
        }
    }
}

/// `parenchyma-taper-after-diversity`: a twig lays its wood down over other
/// years than the segment that bears it, and the deposit grows richer as the
/// water column lengthens past it, so by the year's law alone the later wood
/// of the twig held more than its parent's (seed 42 at the row's bound stood
/// 0.51 % wider at 6.8 mm, seed 13 at 8 stood 0.36 %). The sheath is one over
/// the fork: on every seed no living segment is wider than its parent, and
/// the carbon books close.
#[test]
fn no_twig_of_any_seed_stands_wider_than_the_segment_that_bears_it() {
    const ROUNDING: f64 = 1.0 + 1e-9;
    for seed in [1, 7, 13, 42] {
        for (deposit, focus) in [(8.0, 0.0), (8.0, 0.5), (8.0, 1.0), (12.0, 0.5)] {
            let mut g = seeded(&pachycaul(deposit, focus), seed);
            g.grow_to(50);
            let a = g.arena();
            sound(a);
            for i in (1..a.segs.len()).filter(|&i| a.segs[i].alive()) {
                let (child, parent) = (radius(a, i), radius(a, a.segs[i].parent as usize));
                assert!(
                    child <= parent * ROUNDING,
                    "seed {seed}, {deposit} at {focus}: {i} at {child} on {parent}"
                );
            }
            let grown = g.snapshot();
            assert!(grown.alive, "seed {seed}, {deposit} at {focus}");
            assert!(grown.max_eps_flow < 1e-9 && grown.max_eps_stock < 1e-9);
        }
    }
}

/// `parenchyma-taper-after-diversity` R1, on one year's solve: a fork given
/// more parenchyma than the segment that bears it is met by that segment in
/// parenchyma alone. The parent's wood and sapwood grow by the same
/// increment, the law's deposit on that wood falls short of what it lays,
/// and the year's bill is every segment's wood and parenchyma, each at its
/// own carbon.
#[test]
fn a_wider_fork_is_met_in_parenchyma_at_parenchyma_s_carbon() {
    let g = grown(&pachycaul(12.0, 0.5), 30);
    let (a, traits, mc) = (g.arena(), g.traits(), ModelConstants::default());
    let n = a.segs.len();
    let leaf: Vec<f64> = (0..n).map(|i| a.seg_leaf_area(i)).collect();
    let fine: Vec<f64> = (0..n).map(|i| a.seg_fine_vol(i)).collect();
    let mut above = leaf.clone();
    for i in (1..n).rev().filter(|&i| a.segs[i].alive()) {
        above[a.segs[i].parent as usize] += above[i];
    }
    let (i, p) = (1..n)
        .map(|i| (i, a.segs[i].parent as usize))
        .find(|&(i, p)| a.segs[i].alive() && p > 0 && a.seg_storage(i) > 0.0)
        .expect("a fork above the collar holds parenchyma");
    let held: Vec<f64> = (0..n).map(|i| a.seg_storage(i)).collect();
    let mut snap = AnnualSnapshot::from_segments(&a.segs, &held, traits.n_sap(30, &mc));
    let more = 2.0 * snap.t_prev[p];
    snap.t_prev[i] += more;
    snap.st_prev[i] += more;
    let r_ls = traits.r_ls(f64::from(a.segs[0].tip[2]), &mc);
    let sol = solve_sections(
        &snap,
        &a.segs,
        &leaf,
        &fine,
        &[],
        r_ls,
        mc.wind_drag_pa,
        traits,
    );
    let wood = |k: usize| sol.s_final[k] - snap.s_kept[k];
    let laid = |k: usize| sol.st_final[k] - snap.st_prev[k];
    let near = |x: f64, y: f64| (x - y).abs() <= 1e-12 * y.abs();
    assert!(near(sol.t_final[p], sol.t_final[i]), "the parent meets it");
    assert!(near(sol.t_final[p], snap.t_prev[p] + wood(p) + laid(p)));
    let law = Deposit::read(traits, traits.secondary_growth, &a.segs, &leaf, &[]);
    let by_law = law.gain(&a.segs[p], above[p]) * wood(p);
    assert!(laid(p) > by_law + snap.t_prev[p], "{} to {by_law}", laid(p));
    let bill: f64 = (0..n)
        .filter(|&k| a.segs[k].alive())
        .map(|k| (wood(k) * traits.rho_c() + laid(k) * traits.rho_storage_c()) * a.segs[k].length)
        .sum();
    assert!(near(sol.d_b_wood, bill), "{} against {bill}", sol.d_b_wood);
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
