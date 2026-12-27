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
    assert!(family.traits.form.whorl_strength >= 0.5 && family.traits.form.twig_droop_hi >= 1.5);
    assert!(!family.skeleton.bias.supernatural.enabled);
    assert_eq!(family.element.section_roundness, 1.0);
    assert_eq!(family.element.lobe_count, 0);
    assert!(family.element.connector_length > 0.0);
    assert_eq!(family.canopy.surface_contact, 1.0);
    assert_eq!(family.canopy.lean_rise, 1.0);
    assert!(family.canopy.forward_lean > 0.0 && family.canopy.shoot_radius > 0.0);
    assert_eq!(family.skeleton.twigs.twig.stations_per_internode, 1);
    assert!(Preset::from_id("Picea abies").is_none());
}
