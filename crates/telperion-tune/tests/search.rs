//! Several rows searched together: what is tried, what is offered, what is
//! refused, and the pick that becomes an iteration.
mod common;
#[path = "../../telperion-core/examples/species_search/mod.rs"]
mod species_search;

use common::{size, Root};
use serde_json::{json, Value};
use species_search::{nearest, Search, Span};

const REACH: &str = "/traits/form/shootMaxM=0.4:1.4";
const CONTROL: &str = "/traits/form/apicalControl=0.1:0.9";

fn span(low: f64, high: f64, today: f64, whole: bool) -> Span {
    Span {
        low,
        high,
        whole,
        today,
    }
}

#[test]
fn a_search_opens_with_each_row_alone_then_fills_the_ranges() {
    let search = |seed| Search::new(vec![span(0., 1., 0.5, false), span(2., 6., 3., true)], seed);
    let plan = search(1);
    let opening: Vec<Vec<f64>> = (0..plan.alone().len()).map(|n| plan.point(n)).collect();
    // The quarter of a counted row is today's value, tried like the others.
    let row = |a: f64, b: f64| vec![a, b];
    assert_eq!(
        opening,
        [
            row(0., 3.),
            row(1., 3.),
            row(0.25, 3.),
            row(0.75, 3.),
            row(0.5, 2.),
            row(0.5, 6.),
            row(0.5, 3.),
            row(0.5, 5.)
        ]
    );
    let narrow = Search::new(vec![span(0., 1., 0., false), span(4., 6., 9., false)], 1);
    assert_eq!(narrow.point(0), [0., 6.], "no row leaves its range");
    let after = |plan: &Search| -> Vec<Vec<f64>> { (8..108).map(|n| plan.point(n)).collect() };
    let points = after(&plan);
    assert_eq!(points, after(&search(1)), "one seed is one search");
    assert_ne!(points, after(&search(2)));
    for tenth in 0..10 {
        let low = f64::from(tenth) / 10.;
        let held = points.iter().filter(|p| (low..low + 0.1).contains(&p[0]));
        assert!((8..=12).contains(&held.count()), "tenth {tenth}");
    }
    assert!(points
        .iter()
        .all(|p| p[1].fract() == 0. && (2. ..=6.).contains(&p[1])));
}

#[test]
fn chosen_tries_differ_and_the_nearest_leads_where_targets_decide() {
    let plan = Search::new(vec![span(0., 1., 0.5, false)], 1);
    // 0, 1, 0.25 and 0.75; the second was refused.
    let misses = [Some(3.), None, Some(0.), Some(1.)];
    let never = |_: usize, _: &[usize]| Ok::<_, ()>(false);
    let grown = nearest(&misses, 8);
    assert_eq!(grown, [2, 3, 0]);
    let spread = plan.choose(&[vec![0, 2, 3]], false, 8, never).unwrap();
    assert_eq!(spread, (vec![0, 2, 3], 0), "farthest from today first");
    assert_eq!(plan.choose(&[grown], true, 2, never).unwrap().0, [2, 3]);
    // A second pool only fills what the first leaves open.
    let pools = [vec![2], vec![0, 3]];
    assert_eq!(plan.choose(&pools, false, 2, never).unwrap().0, [2, 0]);
    let alike = plan
        .choose(&pools, false, 8, |n, _| Ok::<_, ()>(n == 2))
        .unwrap();
    assert_eq!(alike, (vec![0, 3], 1));
}

/// A session whose brief leaves the habit wide open, beside `targets`.
fn session(root: &Root, targets: Value) {
    let mut all = json!({"equal_stems": [0, 99], "equal_stems.from": [0, 1],
        "equal_stems.lean_deg": [0, 180], "crown_widest_share": [0, 1],
        "crown_width_height_ratio": [0, 9]});
    for (name, range) in targets.as_object().unwrap() {
        all[name] = range.clone();
    }
    root.init("s", &json!({"seeds": [1, 2], "age": 6, "targets": all}));
}

/// The record of search `k`, without which two searches cannot be compared.
fn record(root: &Root, k: u64) -> Value {
    root.json(&format!(".tune/s/search/{k}/search.json"))
}

#[test]
fn a_search_for_targets_finds_them_repeats_itself_and_its_pick_is_an_iteration() {
    let root = Root::new("search-aim");
    session(&root, json!({}));
    let base = root.json(".tune/s/iter/0/metrics.json");
    let height = base["mean"]["height_m"].as_f64().unwrap();
    // A little shorter than today, the rest as it is.
    let aim = json!({"targets": {"height_m": [height * 0.75, height * 0.9]}});
    root.write("aim.json", &aim.to_string());
    let file = root.path("aim.json").display().to_string();
    root.tune(&["brief", "s", "--brief", &file]).ok();
    let line = [
        "search", "s", "--row", REACH, "--row", CONTROL, "--aim", "--tries", "40",
    ];
    let line = [&line[..], &["--show", "3", "--metrics-only"]].concat();
    let found = root.tune(&line).ok();
    let nearest = &found["candidates"][0];
    assert!(nearest["is"][5].is_number(), "inside: {found}");
    assert!(found.get("unmet").is_none());
    assert_eq!(found["candidates"].as_array().unwrap().len(), 3);
    assert!(
        found.to_string().len() < 1500,
        "short enough to read: {found}"
    );
    root.tune(&line).ok();
    assert_eq!(record(&root, 0), record(&root, 1), "repeated, the same");
    assert_eq!(
        root.text(".tune/s/HEAD").trim(),
        "0",
        "a search moves nothing"
    );

    let picked = root.tune(&["pick", "s", "1", "--metrics-only"]).ok();
    assert_eq!(picked["iter"], 1);
    assert_eq!(picked["is"], nearest["is"]);
    let heads = picked["targets"][5].as_str().unwrap();
    assert!(heads.starts_with("height_m "), "{heads}");
    let tried = record(&root, 1);
    let at = tried["candidates"][0].as_u64().unwrap() as usize;
    let patch = root.json(".tune/s/iter/1/patch.json");
    assert_eq!(
        patch["set"], tried["tries"][at]["set"],
        "the values as tried"
    );
    assert_eq!(root.text(".tune/s/HEAD").trim(), "1");
    // Another chooser names the tries, and they are offered in its order.
    let other = root.tune(&[&line[..], &["--offer", "9,2"]].concat()).ok();
    assert_eq!(other["candidates"].as_array().unwrap().len(), 2);
    assert_eq!(record(&root, 2)["candidates"], json!([9, 2]));
    let past = root.tune(&[&line[..], &["--offer", "40"]].concat());
    assert_eq!(past.code, 2, "{}", past.json);
    let none = root
        .tune(&["pick", "s", "9", "--search", "1"])
        .refused("no-candidate");
    assert_eq!(none["admits"], json!([1, 3]));
}

#[test]
fn a_target_out_of_reach_leaves_the_tries_a_gap_needs() {
    let root = Root::new("search-gap");
    session(&root, json!({"height_m": [500.0, 600.0]}));
    let line = [
        "search",
        "s",
        "--row",
        REACH,
        "--aim",
        "--gap",
        "--tries",
        "8",
        "--metrics-only",
    ];
    let found = root.tune(&line).ok();
    assert_eq!(found["unmet"], json!(["height_m"]));
    assert_eq!(found["gap"]["from"], 0);
    let row = &found["gap"]["rows"][0];
    assert_eq!(row["row"], "/traits/form/shootMaxM");
    let mut values = Vec::new();
    for n in row["tries"].as_array().unwrap() {
        let patch = root.json(&format!(".tune/s/iter/{n}/patch.json"));
        let metrics = root.json(&format!(".tune/s/iter/{n}/metrics.json"));
        assert_eq!(patch["parent"], 0);
        assert!(metrics["seeds"]["2"]["geometry"].is_string());
        values.push(patch["set"]["/traits/form/shootMaxM"].as_f64().unwrap());
    }
    assert_eq!(values, [0.4, 1.4, 0.65, 1.15]);
    assert_eq!(root.text(".tune/s/HEAD").trim(), "0");

    // An end that is today's value is proof too, and so is one no family
    // can hold beside the other rows.
    let gap = |row: &str| {
        let line = ["search", "s", "--gap", "--tries", "4", "--metrics-only"];
        let found = root.tune(&[&line[..], &["--row", row]].concat()).ok();
        let tries = found["gap"]["rows"][0]["tries"].as_array().unwrap().clone();
        let of = |n: &Value, file: &str| root.json(&format!(".tune/s/iter/{n}/{file}.json"));
        let told = |n: &Value| {
            let set = of(n, "patch")["set"].as_object().unwrap().clone();
            let value = set.values().next().unwrap().as_f64().unwrap();
            (value, of(n, "metrics")["status"].clone())
        };
        tries.iter().map(told).collect::<Vec<_>>()
    };
    let today = root.json(".tune/s/iter/0/family.json");
    let low = today["material"]["brightnessRangeLow"].as_f64().unwrap();
    let ends = gap(&format!("/material/brightnessRangeLow={low}:1"));
    assert_eq!(ends.len(), 4);
    assert_eq!(ends[0], (low, json!("ok")));
    assert_eq!(ends[1], (1.0, json!("refused")));
    let away = "/traits/form/apicalControl=0.98:0.99";
    root.tune(&["search", "s", "--gap", "--metrics-only", "--row", away])
        .refused("gap-range");
}

#[test]
fn a_refused_build_is_a_miss_and_a_row_that_may_not_move_is_refused() {
    let root = Root::new("search-refused");
    session(&root, json!({}));
    let line = ["search", "s", "--metrics-only", "--tries", "6", "--row"];
    let budget = "/canopy/maxInstances=1:400000";
    let found = root.tune(&[&line[..], &[budget]].concat()).ok();
    assert!(found["refused"].as_u64().unwrap() >= 1, "{found}");
    assert!(record(&root, 0)["tries"][0]["refusal"].is_string());
    for (row, code) in [
        ("/traits/wood/rhoDry", "unsourced"),
        ("/traits/form/nothing", "unknown-row"),
        ("/traits/form/shootMaxM=-9:1", "out-of-bounds"),
        ("/surface/radialSegments=8.2:8.8", "out-of-bounds"),
    ] {
        root.tune(&[&line[..], &[row]].concat()).refused(code);
    }
    // One whole value in the range is a range.
    let one = [&line[..], &["/surface/radialSegments=8.8:9.2"]].concat();
    let one = root.tune(&[&one[..], &["--row", REACH]].concat()).ok();
    assert_eq!(one["candidates"][0]["set"][0], 9.0);
    root.tune(&["pick", "s", "1", "--search", "4"])
        .refused("no-search");
}

#[test]
fn a_colour_moves_from_dark_to_light_in_its_own_hue() {
    let root = Root::new("search-shade");
    session(&root, json!({}));
    let line = ["search", "s", "--metrics-only", "--tries", "6", "--row"];
    let bark = "/material/bark=0.5:1.25";
    root.tune(&[&line[..], &[bark]].concat()).ok();
    let today = root.json(".tune/s/iter/0/family.json")["material"].clone();
    let tried = record(&root, 0);
    let share = |set: &Value, channel: &str| {
        let name = format!("bark{channel}");
        let value = set[format!("/material/{name}")].as_f64().unwrap();
        value / today[&name].as_f64().unwrap()
    };
    let mut reds = Vec::new();
    for t in tried["tries"].as_array().unwrap() {
        let red = share(&t["set"], "Red");
        for other in ["Green", "Blue"] {
            assert!((share(&t["set"], other) - red).abs() < 1e-9, "{t}");
        }
        reds.push(red);
    }
    assert!((reds[0] - 0.5).abs() < 1e-9 && (reds[1] - 1.25).abs() < 1e-9);
    root.tune(&[&line[..], &["/material/bark=0.5:900"]].concat())
        .refused("out-of-bounds");
    let red = "/material/barkRed=0.1:0.2";
    root.tune(&[&line[..], &[bark, "--row", red]].concat())
        .refused("row-twice");
    root.tune(&[&line[..], &[bark, "--gap"]].concat())
        .refused("gap-range");
}

#[test]
fn a_brief_says_the_habit_and_no_pick_loses_what_the_first_tree_had() {
    let root = Root::new("search-habit");
    root.init("s", &json!({"seeds": [1, 2], "age": 6}));
    let line = [
        "search",
        "s",
        "--row",
        REACH,
        "--tries",
        "8",
        "--metrics-only",
    ];
    root.tune(&[&line[..], &["--aim"]].concat())
        .refused("no-targets");
    let open = root.tune(&line).refused("no-habit");
    assert_eq!(open["admits"].as_array().unwrap().len(), 5);

    let root = Root::new("search-habit-lost");
    let mean = |root: &Root| root.json(".tune/s/iter/0/metrics.json")["mean"].clone();
    session(&root, json!({}));
    let ratio = "crown_width_height_ratio";
    let today = mean(&root)[ratio].as_f64().unwrap();
    let near = json!({"targets": {ratio: [today * 0.999, today * 1.001]}});
    root.write("near.json", &near.to_string());
    let file = root.path("near.json").display().to_string();
    root.tune(&["brief", "s", "--brief", &file]).ok();
    let found = root.tune(&line).ok();
    assert!(found["astray"].as_u64().unwrap() > 0, "{found}");
    for candidate in found["candidates"].as_array().unwrap() {
        assert!(candidate.get("leaves").is_none(), "{found}");
    }
    root.tune(&[&line[..], &["--offer", "0"]].concat()).ok();
    let lost = root
        .tune(&["pick", "s", "1", "--metrics-only"])
        .refused("habit-lost");
    assert_eq!(lost["admits"], json!([ratio]));
    assert!(!root.path(".tune/s/iter/1").exists(), "nothing is kept");
    // A search another generator measured says nothing about the tree now.
    let mut old = record(&root, 1);
    old["tries"][0]["generator"] = json!("another");
    root.write(".tune/s/search/1/search.json", &old.to_string());
    root.tune(&["pick", "s", "1", "--metrics-only"])
        .refused("stale");
    // A source may be corrected without its target.
    let source = json!({"seen": {ratio: "the photograph"}});
    root.write("seen.json", &source.to_string());
    let file = root.path("seen.json").display().to_string();
    root.tune(&["brief", "s", "--brief", &file]).ok();
    root.write("seen.json", r#"{"targets": null}"#);
    root.tune(&["brief", "s", "--brief", &file])
        .refused("bad-brief");
}

#[test]
fn a_sheet_carries_the_candidates_that_look_different_and_marks_a_lost_target() {
    let root = Root::new("search-sheet");
    session(&root, json!({}));
    let base = root.json(".tune/s/iter/0/metrics.json");
    let height = base["mean"]["height_m"].as_f64().unwrap();
    // No lower than today's: a tree that keeps its target is shown first, so a
    // lost one is seen only where many of the ten lose it, and a twentieth
    // lower most trees of shorter shoots still keep it.
    let aim = json!({"targets": {"height_m": [height * 0.999, height * 1.05]}});
    root.write("aim.json", &aim.to_string());
    let file = root.path("aim.json").display().to_string();
    root.tune(&["brief", "s", "--brief", &file]).ok();
    let line = [
        "search", "s", "--tries", "10", "--show", "7", "--fault", "too tall", "--row",
    ];
    let found = root.tune(&[&line[..], &[REACH]].concat());
    if found.no_adapter() {
        return eprintln!("no hardware adapter: the sheet is not drawn here");
    }
    let found = found.ok();
    let candidates = found["candidates"].as_array().unwrap();
    let values: Vec<f64> = (candidates.iter())
        .map(|c| c["set"][0].as_f64().unwrap())
        .collect();
    assert!(values.is_sorted(), "numbered along the row: {values:?}");
    let keeps = |c: &&Value| c.get("leaves").is_none();
    assert!(candidates.iter().any(|c| keeps(&c)), "{found}");
    assert_eq!(candidates[0]["leaves"], json!(["height_m"]), "{found}");
    // Today and seven candidates, four across and two down.
    let sheet = size(found["sheet"].as_str().unwrap());
    assert_eq!(sheet.0, 1568);
    assert!((900..1100).contains(&sheet.1), "{sheet:?}");
    // The pick's own sheet sets the first tree's seeds above the new one's.
    let picked = root
        .tune(&["pick", "s", &candidates.len().to_string()])
        .ok();
    let sheet = size(picked["sheet"].as_str().unwrap());
    assert!(
        sheet.1 > sheet.0,
        "two seeds across, two trees down: {sheet:?}"
    );
    root.tune(&["checkout", "s", "0"]).ok();
    // From where a photograph was taken, the pictures are others.
    let shot = r#"{"distance":5,"elevation":-10,"targetHeight":0.5}"#;
    let near = root
        .tune(&[&line[..], &[REACH, "--shot", shot]].concat())
        .ok();
    let read = |of: &Value| std::fs::read(of["sheet"].as_str().unwrap()).unwrap();
    assert_ne!(read(&near), read(&found));
    root.tune(&[&line[..], &[REACH, "--shot", "{\"fov\":500}"]].concat())
        .refused("bad-shot");
    // The seed row of a flower that is not there draws one tree for all.
    let asleep = root
        .tune(&[&line[..], &["/bloom/petalCurl=-1:1"]].concat())
        .ok();
    assert_eq!(asleep["candidates"], json!([]), "{asleep}");
    assert_eq!(asleep["alike"], 10);
}
