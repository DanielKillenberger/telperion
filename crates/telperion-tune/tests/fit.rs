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
