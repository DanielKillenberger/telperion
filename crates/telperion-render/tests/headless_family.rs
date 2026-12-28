//! What the headless example's `--family` takes: a whole saved tree of any
//! release, or some rows to lay over the preset.
#[path = "../examples/headless/family.rs"]
mod family;

use serde_json::{json, Value};
use telperion_core::{
    params::saved,
    presets::{Family, Preset},
};

/// What the flag makes of `rows` over the ordinary tree.
fn given(name: &str, rows: &Value) -> Result<Family, String> {
    let file = format!("telperion-{}-{name}.json", std::process::id());
    let path = std::env::temp_dir().join(file);
    std::fs::write(&path, rows.to_string()).unwrap();
    let family = family::laid(Preset::Ordinary.parameters(), Some(&path), "--family");
    std::fs::remove_file(&path).unwrap();
    family
}

/// A palm as an earlier release saved it: one row under its old name, one
/// that is gone since and one that was not there yet.
fn older_palm() -> Value {
    let mut palm = saved::stated(&Preset::DatePalm.parameters());
    let material = palm["material"].as_object_mut().unwrap();
    material.remove("barkShedding").unwrap();
    material.insert("exfoliation".into(), json!(0.0));
    palm["traits"]["form"]["limbLift"] = json!(0.5);
    palm["canopy"].as_object_mut().unwrap().remove("frondSag");
    palm
}

#[test]
fn a_tree_an_earlier_release_saved_opens() {
    let palm = saved::stated(&given("older", &older_palm()).unwrap());
    assert_eq!(palm, saved::stated(&saved::open(&older_palm()).unwrap()));
    assert_eq!(palm["canopy"]["frondSag"], json!(0.0));
}

#[test]
fn some_rows_are_laid_over_the_preset() {
    let laid = given("rows", &json!({"canopy": {"frondSag": 0.5}})).unwrap();
    let mut wanted = Preset::Ordinary.parameters();
    wanted.canopy.frond_sag = 0.5;
    assert_eq!(saved::stated(&laid), saved::stated(&wanted));
}

#[test]
fn a_file_that_is_neither_is_refused_with_both_reasons() {
    let mut palm = older_palm();
    palm["canopy"]["rosetteFronds"] = json!(-1.0);
    let why = given("neither", &palm).unwrap_err();
    assert!(why.contains("--family") && why.contains("rosette"), "{why}");
    let why = given("unknown", &json!({"canopy": {"nonsense": 1.0}})).unwrap_err();
    assert!(why.contains("/canopy/nonsense"), "{why}");
}

#[test]
fn a_saved_tree_past_the_readers_limit_is_refused() {
    let mut palm = older_palm();
    palm["summary"] = json!("x".repeat(1 << 20));
    let why = given("large", &palm).unwrap_err();
    assert!(
        why.contains(saved::TOO_LARGE),
        "{}",
        &why[..why.len().min(300)]
    );
}
