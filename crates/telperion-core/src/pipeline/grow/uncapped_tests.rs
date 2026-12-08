//! No cap of the generator's own on a crown's sprays (fn-389 R1; owner,
//! 3 Nov 2026): a crown carries one instance per composite shootlet, and only
//! a ceiling the caller sets refuses.
use crate::pipeline::{self, Request};
use crate::presets::Preset;
use crate::{Error, Family};

fn family(preset: Preset, age: Option<f64>) -> Family {
    let mut f = preset.parameters();
    if let Some(age) = age {
        f.age = age;
    }
    f.skeleton.seed = 1;
    f
}

fn request() -> Request {
    Request {
        leaves: true,
        ..Request::default()
    }
}

fn leaves(f: &Family) -> crate::pipeline::foliage::Instances {
    pipeline::build(f, request())
        .unwrap()
        .outputs
        .leaves
        .unwrap()
        .instances
}

#[test]
fn natural_crowns_carry_every_shootlet() {
    for (preset, floor) in [
        (Preset::EuropeanBeech, 45_000),
        (Preset::SilverBirch, 35_000),
    ] {
        let n = leaves(&family(preset, Some(40.0))).len();
        println!("{preset:?} at 40: {n} sprays");
        assert!(n > floor, "{preset:?}: {n} sprays");
    }
}

/// Telperion at his own age: over a hundred thousand sprays, each drawn at
/// his scale of three.
#[test]
fn telperion_carries_his_crown_at_his_scale() {
    let f = family(Preset::Telperion, None);
    let i = leaves(&f);
    let mut scales: Vec<f64> = i.leaves.iter().map(|&l| i.reference.scale(l)).collect();
    scales.sort_by(f64::total_cmp);
    let median = scales[scales.len() / 2];
    println!(
        "Telperion at {}: {} sprays, median scale {median:.3}",
        f.age,
        i.len()
    );
    assert!(i.len() > 100_000, "{} sprays", i.len());
    assert!((median - 3.0).abs() < 0.5, "median scale {median}");
}

#[test]
fn a_callers_ceiling_still_refuses_by_name() {
    let mut f = family(Preset::EuropeanBeech, Some(40.0));
    f.canopy.max_instances = 1_000;
    let refused = pipeline::build(&f, request()).err();
    assert!(
        matches!(
            refused,
            Some(Error::ResourceLimit("foliage instance budget"))
        ),
        "{refused:?}"
    );
}

#[test]
fn broadleaf_composite_sprays_carry_multi_level_lods() {
    for preset in [Preset::EuropeanBeech, Preset::SilverBirch] {
        let built = pipeline::build(&family(preset, Some(20.0)), request()).unwrap();
        let elem = built.outputs.element.unwrap();
        assert!(
            elem.levels.len() >= 2,
            "{preset:?}: expected multi-level spray LODs, got {}",
            elem.levels.len()
        );
        let coarsest_tris = elem.levels[0].indices.len() / 3;
        let finest_tris = elem.indices.len() / 3;
        assert!(
            coarsest_tris < finest_tris / 4,
            "{preset:?}: coarsest ({coarsest_tris}) not simplified vs finest ({finest_tris})"
        );
        assert_eq!(elem.levels.last().unwrap().deviation, 0.0);
        for w in elem.levels.windows(2) {
            assert!(w[0].deviation >= w[1].deviation);
        }
        let max_v = elem.positions.len() as u32;
        assert!(elem.level_indices.iter().all(|&i| i < max_v));
    }
}
