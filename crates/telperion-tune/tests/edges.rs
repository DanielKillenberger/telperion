//! The edges of a session: two patches at once, and a target at zero.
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
fn two_patches_at_once_keep_two_iterations() {
    let root = Root::new("patch-twice");
    root.init("s", &brief());
    let patch = |value: &str| {
        let set = format!("/traits/form/shootMaxM={value}");
        root.tune(&["patch", "s", "--set", &set, "--metrics-only"])
            .ok()
    };
    let (a, b) = std::thread::scope(|scope| {
        let a = scope.spawn(|| patch("0.9"));
        let b = scope.spawn(|| patch("1.1"));
        (a.join().unwrap(), b.join().unwrap())
    });
    let mut numbers = [a["iter"].as_u64().unwrap(), b["iter"].as_u64().unwrap()];
    numbers.sort();
    assert_eq!(numbers, [1, 2]);
    for reply in [&a, &b] {
        let kept = root.json(&format!(".tune/s/iter/{}/patch.json", reply["iter"]));
        assert_eq!(kept["set"], reply["set"], "each iteration is its own patch");
    }
    // The ledger reads back whole: the base and both patches, each once.
    let log = root.tune(&["log", "s"]).ok();
    let mut listed: Vec<u64> = (log["entries"].as_array().unwrap().iter())
        .map(|entry| entry["iter"].as_u64().unwrap())
        .collect();
    listed.sort();
    assert_eq!(listed, [0, 1, 2]);
}

#[test]
fn a_target_at_zero_has_a_distance() {
    let root = Root::new("target-zero");
    let reply = root.init(
        "s",
        &json!({"seeds": [1], "age": 8, "targets": {"branch_count": [0, 0]}}),
    );
    let count = number(&reply["metrics"]["branch_count"]);
    assert!(count > 4.0, "{count}");
    assert_eq!(reply["met"], false);
    assert_eq!(number(&reply["distance"]), count);
    assert_eq!(number(&reply["targets"]["branch_count"]["distance"]), count);
}
