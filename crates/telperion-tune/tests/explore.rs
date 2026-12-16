//! Looking round a point without stepping from it: `eval` measuring again,
//! `probe` and `sweep`.
mod common;

use common::Root;
use serde_json::{json, Value};

fn number(value: &Value) -> f64 {
    value
        .as_f64()
        .unwrap_or_else(|| panic!("{value} is not a number"))
}

/// A session at one seed and a young age, and its ledger's length.
fn session(root: &Root, targets: Value) -> usize {
    root.init("s", &json!({"seeds": [1], "age": 8, "targets": targets}));
    root.text(".tune/s/ledger.jsonl").lines().count()
}

#[test]
fn eval_measures_again_what_another_generator_measured() {
    let root = Root::new("eval-stale");
    session(&root, json!({"height_m": [0.5, 30]}));
    let fresh = root.tune(&["eval", "s"]).ok();
    assert_eq!(fresh["remeasured"], false);
    let height = fresh["metrics"]["height_m"].clone();

    // The same iteration as an older build of the generator left it.
    let mut old = root.json(".tune/s/iter/0/metrics.json");
    old["generator"] = json!("0000000000000000");
    old["mean"]["height_m"] = json!(1.0);
    root.write(".tune/s/iter/0/metrics.json", &old.to_string());
    root.tune(&["probe", "s"]).refused("stale");
    let sweep = [
        "sweep",
        "s",
        "--row",
        "/element/length",
        "--steps",
        "2",
        "--metrics-only",
    ];
    root.tune(&sweep).refused("stale");

    let again = root.tune(&["eval", "s"]).ok();
    assert_eq!(again["remeasured"], true);
    assert_eq!(again["metrics"]["height_m"], height);
    assert_eq!(again["generator"], fresh["generator"]);
    assert_eq!(
        root.json(".tune/s/iter/0/metrics.json")["mean"]["height_m"],
        height
    );
    let log = root.tune(&["log", "s"]).ok();
    let last = log["entries"].as_array().unwrap().last().unwrap();
    assert_eq!(last["event"], "measured");
    assert_eq!(last["was"], "0000000000000000");
    assert_eq!(last["generator"], fresh["generator"]);
    assert_eq!(root.tune(&["eval", "s"]).ok()["remeasured"], false);
    root.tune(&["probe", "s", "--rows", "/element/length"]).ok();
}

#[test]
fn probe_steps_each_row_both_ways_and_makes_no_iteration() {
    let root = Root::new("probe");
    let entries = session(&root, json!({"height_m": [0.5, 30]}));
    let height = root.json(".tune/s/iter/0/metrics.json")["mean"]["height_m"].clone();

    let one = root
        .tune(&["probe", "s", "--rows", "/traits/form/shootMaxM"])
        .ok();
    assert_eq!(one["probed"], 1);
    let row = &one["rows"][0];
    assert_eq!(row["path"], "/traits/form/shootMaxM");
    let (at, down, up) = (number(&row["value"]), &row["down"], &row["up"]);
    assert!(
        number(&down["value"]) < at && at < number(&up["value"]),
        "{row}"
    );
    for step in [down, up] {
        assert!(step["moved"].as_u64().unwrap() > 0, "{step}");
        assert!(step["largest"].as_array().unwrap().len() <= 3);
        assert_eq!(step["targets"]["height_m"][0], height);
        assert_ne!(step["targets"]["height_m"][1], height);
    }

    // The probe's own step is what a patch of that value measures.
    let stepped = format!("/traits/form/shootMaxM={}", up["value"]);
    let patched = root
        .tune(&["patch", "s", "--set", &stepped, "--metrics-only"])
        .ok();
    assert_eq!(patched["metrics"]["height_m"], up["targets"]["height_m"][1]);
    root.tune(&["checkout", "s", "0"]).ok();
    let entries = entries + 2;

    // A rosette's rows shape nothing while the tree has no rosette; the row
    // that gives it one answers.
    let rosette = root
        .tune(&["probe", "s", "--rows", "/canopy/rosette*"])
        .ok();
    let dormant: Vec<&str> = (rosette["dormant"].as_array().unwrap().iter())
        .map(|p| p.as_str().unwrap())
        .collect();
    assert!(dormant.contains(&"/canopy/rosettePitch"), "{dormant:?}");
    let answered: Vec<&str> = (rosette["rows"].as_array().unwrap().iter())
        .map(|r| r["path"].as_str().unwrap())
        .collect();
    assert_eq!(answered, ["/canopy/rosetteFronds"]);
    let pitch = [
        "patch",
        "s",
        "--set",
        "/canopy/rosettePitch=30",
        "--metrics-only",
    ];
    assert_eq!(
        root.tune(&pitch).ok()["moved"],
        json!({}),
        "a dormant row moves no metric"
    );
    root.tune(&["checkout", "s", "0"]).ok();
    let entries = entries + 2;

    // A row only the draw stage reads has no metric to answer with.
    let bark = root.tune(&["probe", "s", "--rows", "/material/bark*"]).ok();
    assert_eq!(bark["rows"], json!([]));
    assert_eq!(
        bark["drawn"].as_array().unwrap().len() as u64,
        bark["probed"].as_u64().unwrap()
    );

    // Every live row but the brief's two is stepped or named as guarded:
    // the physiology rows, which this brief gives no source.
    let all = root.tune(&["probe", "s"]).ok();
    let live = root.tune(&["dials"]).ok()["live"].as_u64().unwrap();
    let count = |kind: &str| all[kind].as_array().unwrap().len() as u64;
    assert_eq!(count("guarded"), 28);
    assert!((all["guarded"].as_array().unwrap().iter())
        .all(|path| path.as_str().unwrap().starts_with("/traits/wood/")));
    assert_eq!(all["probed"].as_u64().unwrap(), live - 2 - 28);
    let sorted: u64 = ["rows", "dormant", "drawn", "unset"]
        .iter()
        .map(|kind| count(kind))
        .sum();
    assert_eq!(sorted, live - 2 - 28);
    // Every step names every target, moved or not.
    let steps: Vec<&Value> = (all["rows"].as_array().unwrap().iter())
        .flat_map(|row| [&row["down"], &row["up"]])
        .filter(|step| step["moved"].is_number())
        .collect();
    assert!(steps
        .iter()
        .all(|step| step["targets"]["height_m"][0] == height));
    assert!(steps
        .iter()
        .any(|step| step["targets"]["height_m"][1] == height));
    assert!(steps
        .iter()
        .any(|step| step["targets"]["height_m"][1] != height));

    // A physiology row is stepped where the brief gives its source.
    let wood = root.tune(&["probe", "s", "--rows", "/traits/wood/rhoDry"]);
    let wood = wood.ok();
    assert_eq!((&wood["probed"], &wood["rows"]), (&json!(0), &json!([])));
    assert_eq!(wood["guarded"], json!(["/traits/wood/rhoDry"]));
    let sourced = json!({"/traits/wood/rhoDry": "Zanne 2009"});
    root.init(
        "cited",
        &json!({"seeds": [1], "age": 8, "sourced": sourced}),
    );
    let wood = root.tune(&["probe", "cited", "--rows", "/traits/wood/*"]);
    let wood = wood.ok();
    assert_eq!(wood["probed"], 1);
    assert_eq!(wood["guarded"].as_array().unwrap().len(), 27);

    root.tune(&["probe", "s", "--rows", "/no/such/*"])
        .refused("unknown-row");
    assert_eq!(root.text(".tune/s/ledger.jsonl").lines().count(), entries);
    assert_eq!(root.text(".tune/s/HEAD").trim(), "0");
}

#[test]
fn sweep_measures_a_row_at_each_value_and_makes_no_iteration() {
    let root = Root::new("sweep");
    let entries = session(&root, json!({"height_m": [3.0, 3.5]}));
    let sweep = |more: &[&str]| root.tune(&[&["sweep", "s", "--metrics-only"][..], more].concat());

    let row = ["--row", "/traits/form/shootMaxM"];
    let stated = sweep(&[&row[..], &["--steps", "4", "--range", "0.6:1.2"]].concat()).ok();
    let values = stated["values"].as_array().expect("a measurement a value");
    let visited: Vec<f64> = values.iter().map(|v| number(&v["value"])).collect();
    for (at, wanted) in visited.iter().zip([0.6, 0.8, 1.0, 1.2]) {
        assert!((at - wanted).abs() < 1e-9, "{visited:?}");
    }
    let heights: Vec<f64> = values
        .iter()
        .map(|v| number(&v["metrics"]["height_m"]))
        .collect();
    assert_ne!(heights[0], heights[3]);
    for (value, height) in values.iter().zip(&heights) {
        let inside = (3.0..=3.5).contains(height);
        assert_eq!(value["met"], inside, "{value}");
        assert_eq!(value["targets"]["height_m"]["value"], *height);
    }
    assert!(stated.get("image").is_none());

    // Unstated, the range is where the shipped presets stand on the row.
    let dials = root.tune(&["dials", "--group", "/traits/form"]).ok();
    let span = (dials["rows"].as_array().unwrap().iter())
        .find(|r| r["path"] == row[1])
        .map(|r| r["span"].clone())
        .expect("the row");
    let shipped = sweep(&[&row[..], &["--steps", "3"]].concat()).ok();
    assert_eq!(shipped["values"][0]["value"], span[0]);
    assert_eq!(shipped["values"][2]["value"], span[1]);

    // A switch has two sides, whatever the steps asked for.
    let card = sweep(&["--row", "/element/card", "--steps", "5"]).ok();
    let sides: Vec<f64> = (card["values"].as_array().unwrap().iter())
        .map(|v| number(&v["value"]))
        .collect();
    assert_eq!(sides, [0.0, 1.0]);

    // A value the generator refuses is told beside the ones it built.
    let budget = [
        "--row",
        "/canopy/maxInstances",
        "--steps",
        "2",
        "--range",
        "1:400000",
    ];
    let refused = sweep(&budget).ok();
    assert!(refused["values"][0]["refused"]
        .as_str()
        .unwrap()
        .contains("foliage instance budget"));
    assert!(refused["values"][1]["metrics"]["height_m"].is_number());

    // A physiology row is walked under a citation, as it is patched.
    let density = ["--row", "/traits/wood/rhoDry", "--steps", "2"];
    sweep(&density).refused("unsourced");
    let cited = sweep(&[&density[..], &["--source", "Zanne 2009"]].concat()).ok();
    assert_eq!(cited["values"].as_array().unwrap().len(), 2);

    assert_eq!(sweep(&[&row[..], &["--steps", "1"]].concat()).code, 2);
    assert_eq!(sweep(&["--steps", "3"]).code, 2);
    sweep(&["--row", "/skeleton/sead", "--steps", "3"]).refused("unknown-row");
    sweep(&["--row", "/age", "--steps", "3"]).refused("brief-row");
    assert_eq!(root.text(".tune/s/ledger.jsonl").lines().count(), entries);
    assert!(!root.path(".tune/s/iter/1").exists());
}
