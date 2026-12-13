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
    assert_eq!(export["family"], r.json(".tune/fit/iter/1/family.json"));
    assert_eq!(export["family"]["skeleton"]["seed"], 12);
    assert_eq!(
        export["metrics"]["height"],
        r.json(".tune/fit/iter/1/metrics.json")["seeds"]["12"]["height_m"]["value"]
    );
    assert_eq!(
        r.tune(&["export", "fit"]).ok()["family"],
        r.json(".tune/fit/iter/0/family.json")
    );
    assert_eq!(r.tune(&["log", "fit"]).ok()["entries"][1]["event"], "brief");
}
