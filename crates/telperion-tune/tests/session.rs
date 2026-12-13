//! A session's life without a picture: `init`, `patch`, a build the
//! generator refuses, and `log`, `checkout` and `diff`.
mod common;

use common::Root;
use serde_json::{json, Value};

/// A young tree at two seeds: quick to grow, and enough to take a mean of.
fn brief() -> Value {
    json!({"seeds": [1, 2], "age": 8})
}

fn number(value: &Value) -> f64 {
    value
        .as_f64()
        .unwrap_or_else(|| panic!("{value} is not a number"))
}

#[test]
fn init_refuses_what_it_cannot_start_and_creates_nothing() {
    let root = Root::new("init-refused");
    let init = |brief: Value| {
        let path = root.brief(&brief);
        root.tune(&["init", "s", "--brief", &path, "--metrics-only"])
    };
    let preset = init(json!({"base": {"silver-larch": 1}})).refused("unknown-preset");
    assert_eq!(preset["path"], "silver-larch");
    let metric =
        init(json!({"age": 8, "targets": {"height_ft": [1, 2]}})).refused("unknown-metric");
    assert_eq!(metric["path"], "height_ft");
    let known: Vec<&str> = (metric["admits"].as_array().unwrap().iter())
        .map(|m| m.as_str().unwrap())
        .collect();
    assert!(known.contains(&"height_m") && known.contains(&"crown_profile.9"));
    let row = init(json!({"sourced": {"/traits/wood/rhoWet": "a paper"}})).refused("unknown-row");
    assert_eq!(row["path"], "/traits/wood/rhoWet");
    let field = init(json!({"species": "birch"})).refused("bad-brief");
    assert_eq!(field["path"], "species");
    init(json!({"targets": {"height_m": [9, 3]}})).refused("bad-brief");
    // A field of the wrong shape is refused, never read as unstated.
    let listed = init(json!({"targets": ["height_m"]})).refused("bad-brief");
    assert_eq!(listed["path"], "targets");
    init(json!({"sourced": "Ross 2010"})).refused("bad-brief");
    for field in ["targets", "sourced", "names", "age"] {
        let null = init(json!({field: null})).refused("bad-brief");
        assert_eq!(null["path"], field);
    }
    // An id core could not name a variant after, and a name its registry
    // could not hold in a string.
    for id in ["3-oak", "grey--alder", "grey-alder-", "Grey-alder", "self"] {
        let refused = init(json!({"id": id})).refused("bad-brief");
        assert_eq!(refused["path"], "id", "{id}");
    }
    for common in [
        "Grey \"speckled\" alder",
        "Grey alder\n# note",
        "back\\slash",
        " ",
    ] {
        let names = json!({"common": common, "scientific": "Alnus incana"});
        let refused = init(json!({"id": "grey-alder", "names": names})).refused("bad-brief");
        assert_eq!(refused["path"], "names", "{common}");
    }
    let missing = root.tune(&[
        "init",
        "s",
        "--brief",
        "/no/such/brief.json",
        "--metrics-only",
    ]);
    missing.refused("bad-brief");
    assert!(
        !root.path(".tune").exists(),
        "a refused init leaves nothing"
    );
}

#[test]
fn init_keeps_the_brief_the_base_and_what_it_measured() {
    let root = Root::new("init");
    let stated = json!({
        "base": {"ordinary": 3.0, "silver-birch": 1.0}, "seeds": [4, 9], "age": 8,
        "targets": {"height_m": [0.5, 30]},
    });
    let reply = root.init("s", &stated);
    assert_eq!(reply["iter"], 0);
    assert_eq!(reply["status"], "ok");
    assert_eq!(reply["age"], 8.0);
    assert_eq!(reply["met"], true);
    assert!(
        reply.get("images").is_none(),
        "--metrics-only draws nothing"
    );

    assert_eq!(root.text(".tune/s/HEAD").trim(), "0");
    let kept = root.json(".tune/s/brief.json");
    assert_eq!(kept["base"], stated["base"]);
    assert_eq!(kept["seeds"], stated["seeds"]);
    assert_eq!(
        kept["id"], "s",
        "the session's name where the brief states no id"
    );
    assert_eq!(
        root.json(".tune/s/iter/0/patch.json")["parent"],
        Value::Null
    );
    let metrics = root.json(".tune/s/iter/0/metrics.json");
    let seeds: Vec<&String> = metrics["seeds"].as_object().unwrap().keys().collect();
    assert_eq!(seeds, ["4", "9"]);
    let ledger = root.text(".tune/s/ledger.jsonl");
    assert_eq!(ledger.lines().count(), 1);

    // The base is the presets' centroid: between the two on a row they differ on.
    let dials = root
        .tune(&["dials", "--session", "s", "--group", "/traits/form"])
        .ok();
    let reach = (dials["rows"].as_array().unwrap().iter())
        .find(|r| r["path"] == "/traits/form/shootMaxM")
        .expect("the row");
    let (at, span) = (number(&reach["current"]), &reach["span"]);
    assert!(number(&span[0]) < at && at < number(&span[1]), "{reach}");

    let brief = root.path("brief.json").display().to_string();
    let again = root.tune(&["init", "s", "--brief", &brief, "--metrics-only"]);
    again.refused("session-exists");
}

#[test]
fn patch_steps_from_head_and_measures_every_seed() {
    let root = Root::new("patch");
    let start = root.init("s", &brief());
    let height = number(&start["metrics"]["height_m"]);
    // One target the base meets and one it is a known distance below.
    let mut aimed = brief();
    aimed["targets"] = json!({
        "height_m": [height - 1.0, height + 1.0],
        "crown_width_m": [100.0, 110.0],
    });
    let reply = root.init("aimed", &aimed);
    let width = number(&reply["metrics"]["crown_width_m"]);
    assert_eq!(reply["targets"]["height_m"]["status"], "inside");
    assert_eq!(reply["targets"]["height_m"]["distance"], 0.0);
    assert_eq!(reply["targets"]["crown_width_m"]["status"], "below");
    let far = number(&reply["targets"]["crown_width_m"]["distance"]);
    assert!((far - (100.0 - width) / 10.0).abs() < 1e-12, "{far}");
    assert_eq!(reply["distance"], far);
    assert_eq!(reply["met"], false);

    let patch = root.tune(&[
        "patch",
        "s",
        "--set",
        "/traits/form/shootMaxM=1.1",
        "--note",
        "longer shoots",
        "--metrics-only",
    ]);
    let reply = patch.ok();
    assert_eq!(reply["iter"], 1);
    assert_eq!(reply["parent"], 0);
    assert_eq!(reply["set"]["/traits/form/shootMaxM"], 1.1);
    assert_eq!(root.text(".tune/s/HEAD").trim(), "1");
    let stepped = number(&reply["metrics"]["height_m"]);
    assert_ne!(stepped, height, "the row moved the tree");
    assert_eq!(reply["moved"]["height_m"], json!([height, stepped]));

    let metrics = root.json(".tune/s/iter/1/metrics.json");
    let seeds = metrics["seeds"].as_object().expect("each seed's metrics");
    assert_eq!(seeds.keys().collect::<Vec<_>>(), ["1", "2"]);
    let each: Vec<f64> = seeds
        .values()
        .map(|m| number(&m["height_m"]["value"]))
        .collect();
    assert_ne!(each[0], each[1], "two seeds are two specimens");
    assert_eq!(stepped, (each[0] + each[1]) / 2.0);
    let lowest = each[0].min(each[1]);
    assert_eq!(metrics["spread"]["height_m"][0], lowest);
    // The crown's profile: ten bands, each a share of the tree's height.
    let bands: Vec<f64> = (0..10)
        .map(|band| number(&reply["metrics"][format!("crown_profile.{band}")]))
        .collect();
    assert!(
        bands.iter().all(|share| (0.0..3.0).contains(share)),
        "{bands:?}"
    );
    assert!(bands.iter().any(|share| *share > 0.1), "{bands:?}");
    assert_eq!(
        root.json(".tune/s/iter/1/patch.json")["note"],
        "longer shoots"
    );
    assert!(root
        .text(".tune/s/iter/1/point.values")
        .contains("/traits/form/shootMaxM = 1.1"));
}

#[test]
fn a_refused_patch_makes_no_iteration() {
    let root = Root::new("patch-refused");
    root.init(
        "s",
        &json!({"seeds": [1], "age": 8, "sourced": {"/traits/wood/moeGpa": "Ross 2010"}}),
    );
    let patch = |more: &[&str]| root.tune(&[&["patch", "s", "--metrics-only"][..], more].concat());
    patch(&["--set", "/skeleton/sead=4"]).refused("unknown-row");
    patch(&["--set", "/element/length=-1"]).refused("out-of-bounds");
    patch(&["--set", "/material/hueRangeLow=0.5"]).refused("relation");
    patch(&["--set", "/traits/wood/rhoDry=600"]).refused("unsourced");
    // One bad row among good ones refuses the whole patch.
    patch(&["--set", "/traits/form/shootMaxM=1", "--set", "/age=9"]).refused("brief-row");
    patch(&["--set", "/traits/form/shootMaxM=1", "--from", "5"]).refused("no-iteration");
    assert!(!root.path(".tune/s/iter/1").exists());
    assert_eq!(root.text(".tune/s/HEAD").trim(), "0");
    assert_eq!(root.text(".tune/s/ledger.jsonl").lines().count(), 1);

    // A physiology row moves under the citation given, or the brief's.
    // An option's value is never the option after it.
    let flag = patch(&[
        "--set",
        "/traits/wood/rhoDry=600",
        "--source",
        "--note",
        "x",
    ]);
    assert_eq!(flag.code, 2, "{}", flag.json);
    assert_eq!(
        root.tune(&[
            "patch",
            "s",
            "--set",
            "/traits/wood/rhoDry=600",
            "--source",
            "--metrics-only"
        ])
        .code,
        2
    );
    assert!(!root.path(".tune/s/iter/1").exists());
    let cited = patch(&["--set", "/traits/wood/rhoDry=600", "--source", "Zanne 2009"]).ok();
    assert_eq!(cited["iter"], 1);
    let sources = &root.json(".tune/s/iter/1/patch.json")["sources"];
    assert_eq!(sources["/traits/wood/rhoDry"], "Zanne 2009");
    patch(&["--set", "/traits/wood/moeGpa=9"]).ok();
    let sources = &root.json(".tune/s/iter/2/patch.json")["sources"];
    assert_eq!(sources["/traits/wood/moeGpa"], "Ross 2010");
}

#[test]
fn a_build_the_generator_refuses_is_recorded_and_head_stays() {
    let root = Root::new("build-refused");
    root.init("s", &brief());
    // One foliage instance is a budget no tree of this family fits.
    let refuse = [
        "patch",
        "s",
        "--set",
        "/canopy/maxInstances=1",
        "--metrics-only",
    ];
    let reply = root.tune(&refuse);
    assert_eq!(reply.json["iter"], 1);
    let error = reply.refused("build-refused");
    assert!(error["message"]
        .as_str()
        .unwrap()
        .contains("foliage instance budget"));

    assert_eq!(root.text(".tune/s/HEAD").trim(), "0");
    let metrics = root.json(".tune/s/iter/1/metrics.json");
    assert_eq!(metrics["status"], "refused");
    assert!(metrics["refusal"].as_str().unwrap().contains("seed 1"));
    let log = root.tune(&["log", "s"]).ok();
    assert_eq!(log["head"], 0);
    assert_eq!(log["entries"][1]["status"], "refused");
    assert_eq!(log["entries"][1]["set"]["/canopy/maxInstances"], 1);

    // Asked again, the iteration answers with the refusal it was kept
    // with; measured again by another generator, its ledger entry carries
    // the refusal and no distance.
    let again = root.tune(&["eval", "s", "--iter", "1"]);
    assert_eq!(again.json["iter"], 1);
    assert!(again.refused("build-refused")["message"]
        .as_str()
        .unwrap()
        .contains("foliage instance budget"));
    let mut old = metrics.clone();
    old["generator"] = json!("0000000000000000");
    root.write(".tune/s/iter/1/metrics.json", &old.to_string());
    root.tune(&["eval", "s", "--iter", "1"])
        .refused("build-refused");
    let log = root.tune(&["log", "s"]).ok();
    let last = log["entries"].as_array().unwrap().last().unwrap();
    let said: Vec<&String> = last.as_object().unwrap().keys().collect();
    assert_eq!(
        said,
        [
            "at",
            "event",
            "generator",
            "iter",
            "refusal",
            "status",
            "was"
        ]
    );
    assert_eq!(
        root.json(".tune/s/iter/1/metrics.json")["generator"],
        metrics["generator"]
    );

    // It is no tree to stand on or step from, and the next step takes the next number.
    root.tune(&["checkout", "s", "1"])
        .refused("refused-iteration");
    let from = [
        "patch",
        "s",
        "--from",
        "1",
        "--set",
        "/traits/form/shootMaxM=1",
        "--metrics-only",
    ];
    root.tune(&from).refused("refused-iteration");
    let next = root.tune(&[
        "patch",
        "s",
        "--set",
        "/traits/form/shootMaxM=1",
        "--metrics-only",
    ]);
    let next = next.ok();
    assert_eq!(
        (next["iter"].as_u64(), next["parent"].as_u64()),
        (Some(2), Some(0))
    );
}

#[test]
fn log_checkout_and_diff_go_back_through_a_session() {
    let root = Root::new("history");
    root.init("s", &brief());
    let patch = |more: &[&str]| {
        root.tune(&[&["patch", "s", "--metrics-only"][..], more].concat())
            .ok()
    };
    patch(&["--set", "/traits/form/shootMaxM=1.1"]);
    patch(&[
        "--set",
        "/traits/form/apicalControl=0.7",
        "--set",
        "/element/length=0.1",
    ]);

    let was = root.tune(&["checkout", "s", "1"]).ok();
    assert_eq!(
        (was["head"].as_u64(), was["was"].as_u64()),
        (Some(1), Some(2))
    );
    assert_eq!(root.text(".tune/s/HEAD").trim(), "1");
    let branch = patch(&["--set", "/traits/form/shootMaxM=0.8"]);
    assert_eq!(
        (branch["iter"].as_u64(), branch["parent"].as_u64()),
        (Some(3), Some(1))
    );
    let from = patch(&["--set", "/element/width=0.05", "--from", "0"]);
    assert_eq!(
        (from["iter"].as_u64(), from["parent"].as_u64()),
        (Some(4), Some(0))
    );
    root.tune(&["checkout", "s", "9"]).refused("no-iteration");

    let log = root.tune(&["log", "s"]).ok();
    assert_eq!(log["head"], 4);
    let events: Vec<(&str, u64)> = (log["entries"].as_array().unwrap().iter())
        .map(|e| (e["event"].as_str().unwrap(), e["iter"].as_u64().unwrap()))
        .collect();
    let told = [
        ("iter", 0),
        ("iter", 1),
        ("iter", 2),
        ("checkout", 1),
        ("iter", 3),
        ("iter", 4),
    ];
    assert_eq!(events, told);

    // Iteration 2 stands two patches off the base; 3 took one of them back.
    let diff = root.tune(&["diff", "s", "0", "2", "--metrics-only"]).ok();
    let rows = diff["rows"].as_object().expect("the rows that differ");
    let moved = [
        "/element/length",
        "/traits/form/apicalControl",
        "/traits/form/shootMaxM",
    ];
    assert_eq!(rows.keys().collect::<Vec<_>>(), moved);
    assert_eq!(rows["/traits/form/shootMaxM"][1], 1.1);
    assert_eq!(rows["/element/length"][1], 0.1);
    let height = &diff["metrics"]["height_m"];
    assert_eq!(
        height[0],
        root.json(".tune/s/iter/0/metrics.json")["mean"]["height_m"]
    );
    assert_eq!(
        height[1],
        root.json(".tune/s/iter/2/metrics.json")["mean"]["height_m"]
    );
    assert!(diff.get("image").is_none());
    let same = root.tune(&["diff", "s", "2", "2", "--metrics-only"]).ok();
    assert_eq!(same["rows"], json!({}));
    assert_eq!(same["metrics"], json!({}));
    root.tune(&["diff", "s", "0", "7", "--metrics-only"])
        .refused("no-iteration");
    root.tune(&["log", "t"]).refused("no-session");
}
