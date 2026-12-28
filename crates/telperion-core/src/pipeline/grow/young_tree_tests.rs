//! A tree's first years: the seedling its seed can pay for, and limbs that
//! rise while they are young and sink under what they come to carry.
use super::{GrowthSession, ModelConstants, Traits};
use crate::over_seeds::{over_seeds, UNDER_ONE};
use crate::presets::Preset;
use std::collections::HashMap;

fn grown(t: Traits, seed: u64, age: u32) -> GrowthSession {
    let mut g = GrowthSession::begin(t, ModelConstants::default(), seed);
    g.grow_to(age);
    g
}

fn spruce() -> Traits {
    Preset::NorwaySpruce.parameters().traits.to_traits()
}

/// The first shoot is only as long as the seed's leaves can dress, and it
/// starts with nothing in reserve.
#[test]
fn a_seedling_starts_as_long_as_its_leaves_dress() {
    let mc = ModelConstants::default();
    assert_eq!(mc.seed_init_nsc, 0.0);
    for preset in [
        Preset::NorwaySpruce,
        Preset::SilverBirch,
        Preset::OregonWhiteOak,
    ] {
        let t = preset.parameters().traits.to_traits();
        let first = f64::from(grown(t, 1, 0).arena().segs[0].length);
        assert!((0.03..0.15).contains(&first), "{preset:?} {first}");
        let mut long = t;
        long.fine_shoot_len_m *= 2.;
        assert!((long.first_shoot_m(&mc) - 2. * t.first_shoot_m(&mc)).abs() < 1e-12);
        long.fine_shoot_len_m = 1e3;
        let year = t.shoot_max_m * t.establishment(1.);
        assert_eq!(long.first_shoot_m(&mc), year, "never past a year's shoot");
    }
}

/// How steeply each piece of limb wood rises, as the sine of its pitch, by its
/// key.
fn limb_rises(g: &GrowthSession) -> HashMap<u64, f64> {
    let a = g.arena();
    let limb = |s: &&super::arena::Segment| s.alive() && s.order == 1;
    let rise = |s: &super::arena::Segment| f64::from(s.tip[2] - s.base[2]) / s.length;
    a.segs
        .iter()
        .filter(limb)
        .map(|s| (s.key, rise(s)))
        .collect()
}

/// No row says how an old limb hangs: it leaves the trunk level or rising, and
/// the load of its years bends it down. The same wood is asked twice, for old
/// limbs and young ones are not one crowd: those that are kept are those that
/// reached the light.
#[test]
fn a_spruce_limb_rises_young_and_sinks_with_what_it_carries() {
    let sunk = over_seeds("1 + limb wood old - young", 12, UNDER_ONE, |seed| {
        let mut g = grown(spruce(), u64::from(seed), 22);
        let young = limb_rises(&g);
        g.grow_to(40);
        let old = limb_rises(&g);
        let both = old.iter().filter_map(|(k, o)| young.get(k).map(|y| o - y));
        let (n, sum) = both.fold((0., 0.), |(n, sum), d| (n + 1., sum + d));
        assert!(n > 50., "{n}");
        1. + sum / n
    });
    sunk.holds(12, 1.);
}

/// Share of the leaf lying out past a fifth of the height from the trunk and
/// within a twelfth of it above the ground.
fn on_the_ground(g: &GrowthSession) -> f64 {
    let a = g.arena();
    let live = || a.segs.iter().enumerate().filter(|(_, s)| s.alive());
    let height = live().fold(0., |h: f64, (_, s)| h.max(f64::from(s.tip[2])));
    let (mut all, mut low) = (0., 0.);
    for (i, s) in live() {
        let (leaf, [x, y, z]) = (a.seg_leaf_area(i), s.midpoint_v3());
        all += leaf;
        if x.hypot(y) > height / 5. && z < height / 12. {
            low += leaf;
        }
    }
    low / all
}

/// The young spruce's first limbs lay on the ground as a mat.
#[test]
fn a_young_spruce_does_not_lie_on_the_ground() {
    let low = over_seeds("leaf on the ground / 0.05", 24, UNDER_ONE, |seed| {
        on_the_ground(&grown(spruce(), u64::from(seed), 12)) / 0.05
    });
    println!("mean {}", low.mean);
    // One of them has 2.5 % of its leaf there, half of what is allowed.
    low.holds(24, 0.6);
}

/// However the years bend them, a limb never comes off the wood that bears it.
#[test]
fn a_limb_stays_on_its_bearer() {
    for preset in [Preset::WeepingWillow, Preset::NorwaySpruce] {
        let g = grown(preset.parameters().traits.to_traits(), 1, 40);
        let segs = &g.arena().segs;
        let borne = |s: &&super::arena::Segment| {
            s.alive() && s.parent != u32::MAX && s.flags & super::arena::FLAG_STOOL == 0
        };
        for s in segs.iter().filter(borne) {
            let on = &segs[s.parent as usize];
            let [from, to, foot] = [on.base, on.tip, s.base]
                .map(|[x, y, z]| crate::math::Vec3::new(f64::from(x), f64::from(y), f64::from(z)));
            let along = (foot - from).dot(to - from) / (to - from).length_squared();
            let gap = foot.distance(from + (to - from) * along.clamp(0., 1.));
            assert!(gap < 1e-3, "{preset:?}: {gap} m off");
        }
    }
}
