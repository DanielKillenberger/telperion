//! A tree's first years: the seedling its seed can pay for, and limbs that
//! rise while young and hang when old.
use super::{GrowthSession, ModelConstants, Traits};
use crate::over_seeds::{over_seeds, UNDER_ONE};
use crate::presets::Preset;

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

#[test]
fn a_limb_settles_by_degree_from_its_launch_to_the_species_own_way() {
    let own = spruce();
    let mut never = own;
    never.limb_settle_years = 0.;
    assert_eq!(never.on_limb(0.).limb_youth, 0., "dormant at zero");
    let at = |years| {
        let limb = own.on_limb(years);
        (limb.lateral_pitch_at(0.2), limb.twig_droop_at(0.2))
    };
    let launch = std::f64::consts::FRAC_PI_2 - own.insertion_rad;
    let new = at(0.);
    assert!(
        (new.0 - launch).abs() < 1e-12 && new.1 == 0.,
        "keeps the way it left"
    );
    for year in 0..60 {
        let (young, old) = (at(f64::from(year)), at(f64::from(year + 1)));
        assert!(old.0 < young.0 && old.1 > young.1, "year {year}");
    }
    let settled = (own.lateral_pitch_at(0.2), own.twig_droop_at(0.2));
    let old = at(200.);
    assert!((old.0 - settled.0).abs() < 1e-9 && (old.1 - settled.1).abs() < 1e-9);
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
    let bar = |t: Traits| {
        over_seeds("leaf on the ground / 0.05", 24, UNDER_ONE, |seed| {
            on_the_ground(&grown(t, u64::from(seed), 12)) / 0.05
        })
    };
    let mut flat = spruce();
    flat.limb_settle_years = 0.;
    let (now, flat) = (bar(spruce()), bar(flat));
    println!(
        "mean {} against {} with limbs settled at birth",
        now.mean, flat.mean
    );
    now.holds(24, 0.5);
    assert!(flat.mean > 1., "the rise is what lifts them");
}
