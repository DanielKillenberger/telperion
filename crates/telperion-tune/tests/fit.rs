mod common;
use common::Root;
use serde_json::json;

#[test]
fn amend_and_export_selected_specimen() {
    let r = Root::new("fit");
    r.init("fit", &json!({"seeds":[12,13],"age":8}));
    let amend = |v| {
        r.tune(&[
            "brief",
            "fit",
            "--brief",
            &r.brief(&v),
            "--note",
            "field notes",
        ])
    };
    amend(json!({"targets":{"oops":[1,2]}})).refused("unknown-metric");
    amend(json!({"age":22})).refused("bad-brief");
    let row = "/traits/wood/rhoDry";
    let first = amend(json!({"sourced":{row:"A"},"targets":{"height_m":[100,101]}})).ok();
    assert_eq!(
        r.text(&format!(".tune/fit/{}", first["file"].as_str().unwrap())),
        "field notes"
    );
    assert_eq!(
        r.tune(&["eval", "fit"]).ok()["targets"]["height_m"]["status"],
        "below"
    );
    r.tune(&[
        "patch",
        "fit",
        "--set",
        "/traits/wood/rhoDry=600",
        "--metrics-only",
    ])
    .ok();
    amend(json!({"sourced":{row:"B"}})).ok();
    r.tune(&["checkout", "fit", "0"]).ok();
    let export = r.tune(&["export", "fit", "--iter", "1"]).ok();
    assert_eq!(export["provenance"]["rows"][row], "A");
    common::assert_json_eq(&export["family"], &r.json(".tune/fit/iter/1/family.json"));
    assert_eq!(export["family"]["skeleton"]["seed"], 12);
    assert_eq!(export["family"]["canopy"]["maxInstances"], u32::MAX);
    assert_eq!(
        export["metrics"]["height"],
        r.json(".tune/fit/iter/1/metrics.json")["seeds"]["12"]["height_m"]["value"]
    );
    common::assert_json_eq(
        &r.tune(&["export", "fit"]).ok()["family"],
        &r.json(".tune/fit/iter/0/family.json"),
    );
    assert_eq!(r.tune(&["log", "fit"]).ok()["entries"][1]["event"], "brief");
}

#[test]
fn optional_overrides_clear_and_stale_metrics_do_not_ship() {
    let r = Root::new("fit-clear");
    r.init("fit", &json!({"age":8,"seeds":[1]}));
    let path = "/supernatural/material/leafFrontRed";
    let patch = |value: &str| {
        r.tune(&[
            "patch",
            "fit",
            "--set",
            &format!("{path}={value}"),
            "--metrics-only",
        ])
        .ok()
    };
    assert_eq!(patch("0.5")["set"][path], 0.5);
    assert!(patch("null")["set"][path].is_null());
    let export = || r.tune(&["export", "fit"]);
    assert_eq!(
        export().ok()["family"].pointer(path),
        Some(&serde_json::Value::Null)
    );
    let file = ".tune/fit/iter/2/metrics.json";
    let mut m = r.json(file);
    m["generator"] = json!("obsolete");
    r.write(file, &m.to_string());
    export().refused("stale");
    r.tune(&["eval", "fit"]).ok();
    assert!(export().ok()["metrics"]["height"].is_number());
}

#[test]
fn a_session_starts_from_a_family_file_and_nothing_else() {
    let r = Root::new("fit-family");
    let base = json!({"yoshino-cherry": 1});
    r.init("cherry", &json!({"base": base, "seeds": [3, 4], "age": 9}));
    let file = r.path(".tune/cherry/iter/0/family.json");
    let file = file.display().to_string();
    let init = |name: &str, more: &[&str]| {
        let start = ["init", name, "--family", &file, "--metrics-only"];
        r.tune(&[&start, more].concat())
    };

    // The same tree, rows no stage reads and physiology included.
    init("bare", &[]).ok();
    let seeds = r.brief(&json!({"seeds": [3, 4], "targets": {"height_m": [1, 9]}}));
    let same = init("same", &["--brief", &seeds]).ok();
    assert!(same["targets"]["height_m"].is_object());
    let at = |s: &str, file: &str| r.text(&format!(".tune/{s}/iter/0/{file}"));
    for file in ["point.values", "family.json"] {
        assert!(at("same", file) == at("cherry", file), "{file} differs");
    }
    // The seeds are the brief's, never the specimen's in the file.
    assert!(at("bare", "point.values") == at("cherry", "point.values"));
    let seeds = r.json(".tune/bare/brief.json")["seeds"].clone();
    assert_eq!(seeds, json!([1, 2, 3]));
    let mean = |s: &str| r.json(&format!(".tune/{s}/iter/0/metrics.json"))["mean"].clone();
    assert_eq!(mean("same"), mean("cherry"));
    let kept = r.json(".tune/same/brief.json");
    assert!(kept["base"].is_null(), "no preset is claimed: {kept}");
    let note = r.json(".tune/same/iter/0/patch.json")["note"].clone();
    assert!(note.as_str().unwrap().contains(&file), "{note}");

    // The session goes on like any other.
    let set = "/traits/form/shootMaxM=1.1";
    r.tune(&["patch", "same", "--set", set, "--metrics-only"])
        .ok();
    r.tune(&["look", "same"]).ok();
    let older = r.brief(&json!({"age": 12}));
    assert_eq!(init("older", &["--brief", &older]).ok()["age"], 12.0);
}

#[test]
fn a_family_file_that_is_no_whole_family_starts_nothing() {
    let r = Root::new("fit-family-refused");
    r.init("s", &json!({"seeds": [1], "age": 5}));
    let whole = r.json(".tune/s/iter/0/family.json");
    let init = |more: &[&str]| {
        let file = r.path("family.json").display().to_string();
        let start = ["init", "t", "--family", &file, "--metrics-only"];
        r.tune(&[&start, more].concat())
    };
    init(&[]).refused("bad-family");
    r.write("family.json", "{");
    init(&[]).refused("bad-family");

    // An older tree, saved before a row existed.
    let mut older = whole.clone();
    let material = older["material"].as_object_mut().unwrap();
    material.remove("innerBarkRed").expect("the row");
    r.write("family.json", &older.to_string());
    let refused = init(&[]).refused("bad-family");
    assert_eq!(refused["admits"]["rows"], json!(["/material/innerBarkRed"]));

    let mut off = whole.clone();
    off["material"]["innerBarkRed"] = json!(7);
    r.write("family.json", &off.to_string());
    init(&[]).refused("bad-family");

    r.write("family.json", &whole.to_string());
    let two = r.brief(&json!({"base": {"silver-birch": 1}}));
    let refused = init(&["--brief", &two]).refused("bad-brief");
    assert_eq!(refused["path"], "base");
    assert!(!r.path(".tune/t").exists());
    let neither = r.tune(&["init", "t", "--metrics-only"]);
    assert_eq!(neither.code, 2);
}
