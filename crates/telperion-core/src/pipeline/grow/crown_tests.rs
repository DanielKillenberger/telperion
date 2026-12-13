//! Crown maturation and height-relative self-pruning, in grower metres (+Z up).
use super::arena::mark_main_stem;
use super::{GrowthSession, ModelConstants, Traits};
use crate::presets::Preset;

fn traits(p: Preset) -> Traits {
    p.parameters().traits.to_traits()
}

fn grown(t: Traits, age: u32) -> GrowthSession {
    let mut g = GrowthSession::begin(t, ModelConstants::default(), 42);
    g.grow_to(age);
    g
}

fn height(g: &GrowthSession) -> f64 {
    let live = g.arena().segs.iter().filter(|s| s.alive());
    live.fold(0., |h, s| h.max(f64::from(s.tip[2])))
}

/// Leaf area the lateral wood carries between two heights, and its
/// leaf-weighted mean distance from the stem's axis.
fn foliage(g: &GrowthSession, lo: f64, hi: f64) -> (f64, f64) {
    let a = g.arena();
    let main = mark_main_stem(&a.segs);
    let (mut area, mut moment) = (0., 0.);
    for (i, s) in a.segs.iter().enumerate() {
        let [x, y, z] = s.midpoint_v3();
        if s.alive() && !main[i] && z > lo && z < hi {
            area += a.seg_leaf_area(i);
            moment += a.seg_leaf_area(i) * x.hypot(y);
        }
    }
    (area, moment / area)
}

/// FNV-1a over every segment's place, wood, age and foliage.
fn digest(g: &GrowthSession) -> u64 {
    let a = g.arena();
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

/// Every shipped preset leaves `apicalRelax` at zero, where the year's traits
/// are the tree's own. The digests were measured on 4e2cec761, before the row
/// existed, at an age by which no tree's clear height has passed the 4.2 m
/// the old ceiling held it to.
#[test]
fn no_relaxation_grows_the_tree_it_grew_before() {
    for (preset, age, was) in PINS {
        let t = traits(preset);
        assert_eq!(t.apical_relax, 0., "{preset:?}");
        let g = grown(t, age);
        let h = height(&g);
        assert_eq!(t.matured(h, &ModelConstants::default()), t);
        assert!(t.crown_clear_frac * h < 4.2, "{preset:?} clears {h}");
        assert_eq!(digest(&g), was, "{preset:?} at {age}");
    }
}

const PINS: [(Preset, u32, u64); 8] = [
    (Preset::Ordinary, 80, 0x580e_808c_dcb0_a32a),
    (Preset::OregonWhiteOak, 80, 0x9481_afce_9359_5181),
    (Preset::NorwaySpruce, 80, 0x23b1_6ff1_7bce_930a),
    (Preset::EuropeanBeech, 60, 0x6e0a_5512_2436_db26),
    (Preset::SilverBirch, 40, 0x2919_401f_cd75_79b1),
    (Preset::DatePalm, 80, 0xa523_d1e4_a76c_ef5b),
    (Preset::Telperion, 80, 0xde3d_4ebe_830e_21fe),
    (Preset::Laurelin, 80, 0x7100_160f_56fe_68ac),
];

/// The upper third of a mature crown widens against its height with every
/// step of `apicalRelax`, and the ten-year-old leader stands as tall as ever.
#[test]
fn relaxation_broadens_the_mature_crown_and_spares_the_young_leader() {
    for preset in [Preset::NorwaySpruce, Preset::SilverBirch] {
        let (mut young, mut spread) = (0., 0.);
        for relax in [0., 0.5, 1.] {
            let mut t = traits(preset);
            t.apical_relax = relax;
            let mut g = grown(t, 10);
            let sapling = height(&g);
            if relax == 0. {
                young = sapling;
            }
            assert!(
                (sapling / young - 1.).abs() < 0.03,
                "{preset:?} {relax}: {sapling}"
            );
            g.grow_to(80);
            let h = height(&g);
            let wide = foliage(&g, h * 2. / 3., h).1 / h;
            eprintln!("{preset:?} {relax}: {sapling:.3} m at 10, {h:.3} m at 80, spread {wide:.4}");
            assert!(
                h > 12. && wide > 1.05 * spread,
                "{preset:?} {relax}: {wide}"
            );
            spread = wide;
        }
    }
}

/// A tall tree sheds its laterals up to `crownClearFrac` of its height, well
/// past the 4.2 m the multiplier once stopped at, and sheds none at zero.
#[test]
fn a_tall_tree_clears_its_bole_above_four_metres() {
    for preset in [Preset::NorwaySpruce, Preset::SilverBirch] {
        let mut band = [0.; 2];
        for (kept, clear) in band.iter_mut().zip([0., 0.7]) {
            let mut t = traits(preset);
            t.crown_clear_frac = clear;
            let g = grown(t, 80);
            let h = height(&g);
            assert!(h > 12., "{preset:?} {clear}: {h}");
            *kept = foliage(&g, 4.2, 8.).0;
            eprintln!("{preset:?} {clear}: {h:.3} m, {kept:.2} m2 between 4.2 and 8 m");
        }
        assert!(band[1] < 0.1 * band[0], "{preset:?}: {band:?}");
    }
    let mut t = traits(Preset::NorwaySpruce);
    assert_eq!(t.crown_clear_frac, 0.);
    assert_eq!(t.clear_be_mult(1., 30., false, 0.), 1.);
    t.crown_clear_frac = 0.7;
    assert!(t.clear_be_mult(12., 30., false, 0.) > 1.5);
}
