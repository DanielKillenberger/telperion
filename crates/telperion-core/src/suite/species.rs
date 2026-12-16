#[path = "species/budget.rs"]
mod budget;

use std::{
    panic::{catch_unwind, AssertUnwindSafe},
    sync::atomic::{AtomicUsize, Ordering},
};

use serde_json::Value;
use telperion_core::presets::Preset;

fn profiles() -> Value {
    let mut root: Value =
        serde_json::from_str(include_str!("../../../../.flow/evidence/fn9/profiles.json")).unwrap();
    let extra: Value = serde_json::from_str(include_str!(
        "../../../../.flow/evidence/fn34/profiles.json"
    ))
    .unwrap();
    let profiles = root["profiles"].as_array_mut().unwrap();
    for profile in extra["profiles"].as_array().unwrap() {
        profiles.push(profile.clone());
    }
    root
}

#[test]
fn oak_identity_resolves_to_frozen_profile_and_native_anatomy() {
    let preset = Preset::from_id("oregon-white-oak").unwrap();
    assert_eq!(preset, Preset::OregonWhiteOak);
    let manifest = profiles();
    let profile = manifest["profiles"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["id"] == preset.profile_id().unwrap())
        .unwrap();
    assert_eq!(profile["scientific_name"], "Quercus garryana");
    assert_eq!(profile["readiness"], "ready");
    let family = preset.parameters();
    assert!(family.traits.form.apical_control < 0.7 && family.traits.form.wander_rad_per_m > 0.2);
    assert!(!family.skeleton.bias.supernatural.enabled);
    assert!(family.element.lobe_count == 5 && family.element.lobe_depth > 0.5);
    assert_eq!(family.element.section_roundness, 0.0);
    assert_eq!(family.canopy.forward_lean, 0.25);
    assert_eq!(family.canopy.lean_rise, 0.0);
    assert_eq!(family.canopy.surface_contact, 0.0);
    assert_eq!(family.skeleton.twigs.twig.stations_per_internode, 1);
    assert!(Preset::from_id("Quercus garryana").is_none());
    assert!(Preset::from_id("unknown").is_none());
    for (id, preset) in [
        ("ordinary", Preset::Ordinary),
        ("telperion", Preset::Telperion),
        ("laurelin", Preset::Laurelin),
    ] {
        assert_eq!(Preset::from_id(id), Some(preset));
        assert_eq!(preset.profile_id(), None);
    }
}

#[test]
fn birch_identity_resolves_to_frozen_profile_and_native_anatomy() {
    let preset = Preset::from_id("silver-birch").unwrap();
    assert_eq!(preset, Preset::SilverBirch);
    assert_eq!(preset.profile_id(), Some("silver-birch"));
    let manifest = profiles();
    let profile = manifest["profiles"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["id"] == preset.profile_id().unwrap())
        .unwrap();
    assert_eq!(profile["scientific_name"], "Betula pendula");
    assert_eq!(profile["readiness"], "ready");
    let family = preset.parameters();
    assert_eq!(family.age, 40.0);
    assert!(family.traits.form.twig_droop_hi >= 1.5);
    assert!(!family.skeleton.bias.supernatural.enabled);
    assert_eq!(family.element.lobe_count, 0);
    assert_eq!(family.element.palmate, 0.);
    assert_eq!(family.element.serration_count, 22.);
    assert_eq!(family.element.serration_depth, 0.55);
    assert!(family.element.tip_sharpness > 1.0);
    assert_eq!(family.canopy.divergence, 180.0);
    assert!(Preset::from_id("Betula pendula").is_none());
}

#[test]
fn spruce_identity_resolves_to_frozen_profile_and_native_anatomy() {
    let preset = Preset::from_id("norway-spruce").unwrap();
    assert_eq!(preset, Preset::NorwaySpruce);
    assert_eq!(preset.profile_id(), Some("norway-spruce"));
    let manifest = profiles();
    let profile = manifest["profiles"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["id"] == preset.profile_id().unwrap())
        .unwrap();
    assert_eq!(profile["scientific_name"], "Picea abies");
    assert_eq!(profile["readiness"], "ready");
    let family = preset.parameters();
    assert!(family.traits.form.whorl_strength > 0.8 && family.traits.form.twig_droop_hi >= 1.5);
    assert!(!family.skeleton.bias.supernatural.enabled);
    assert_eq!(family.element.section_roundness, 1.0);
    assert_eq!(family.element.lobe_count, 0);
    assert!(family.element.connector_length > 0.0);
    assert_eq!(family.canopy.surface_contact, 1.0);
    assert_eq!(family.canopy.lean_rise, 1.2);
    assert!(family.canopy.forward_lean > 0.0 && family.canopy.shoot_radius > 0.0);
    assert_eq!(family.skeleton.twigs.twig.stations_per_internode, 1);
    assert!(Preset::from_id("Picea abies").is_none());
}

#[test]
fn charges_never_outrun_the_limit_and_a_panicking_seed_releases_its_own() {
    let budget = budget::Budget::with(96 * (1 << 20), 6);
    let limit = budget.charge_limit();
    let shares = [2_u64, 3, 6, 4, 5];
    let seeds = 60;
    let next = AtomicUsize::new(0);
    std::thread::scope(|scope| {
        for _ in 0..6 {
            scope.spawn(|| loop {
                let k = next.fetch_add(1, Ordering::Relaxed);
                if k >= seeds {
                    break;
                }
                let failed = catch_unwind(AssertUnwindSafe(|| {
                    let _charge = budget.charge(&format!("trial {k}"), limit / shares[k % 5]);
                    let standing = budget.charged();
                    assert!(
                        standing <= limit,
                        "charges stood at {standing} bytes over a limit of {limit} bytes"
                    );
                    assert!(k % 5 != 4, "trial {k} fails on purpose");
                }))
                .is_err();
                assert_eq!(failed, k % 5 == 4);
            });
        }
    });
    assert_eq!(
        budget.charged(),
        0,
        "a charge outlived the seed that took it"
    );
    assert!(
        budget.peak() <= limit,
        "peak charge {} over {limit}",
        budget.peak()
    );
    for predicted in [0, 1, limit / 2, limit, limit * 2, u64::MAX] {
        assert!(
            budget.admission(predicted) > 0,
            "admission was none at {predicted} bytes"
        );
    }
    assert_eq!(budget.admission(limit / 4), 4);
    assert_eq!(
        budget.admission(limit / 100),
        6,
        "admission clamps to the cores"
    );
}

#[test]
fn a_saturated_budget_still_stands_under_the_ceiling() {
    const NAME: &str = "suite::species::a_saturated_budget_still_stands_under_the_ceiling";
    if std::env::var_os(budget::SATURATION).is_some() {
        return budget::saturate();
    }
    let run = std::process::Command::new(std::env::current_exe().unwrap())
        .args([NAME, "--exact", "--nocapture", "--test-threads=1"])
        .env(budget::SATURATION, "1")
        .output()
        .unwrap();
    let said =
        String::from_utf8_lossy(&run.stdout).into_owned() + &String::from_utf8_lossy(&run.stderr);
    assert!(run.status.success(), "the saturation run failed:\n{said}");
    assert!(
        said.contains("saturated ") && said.contains("1 passed"),
        "the saturation run selected nothing:\n{said}"
    );
    println!("{said}");
}
