mod common;
use common::Root;
use serde_json::json;

/// A digest moves with the wood and with the leaf, and stays where a row
/// only colours the tree or nothing changed.
#[test]
fn one_shape_has_one_digest() {
    let r = Root::new("geometry");
    r.init("g", &json!({"seeds":[1],"age":8}));
    let digest = |n: usize| {
        let m = r.json(&format!(".tune/g/iter/{n}/metrics.json"));
        m["seeds"]["1"]["geometry"].as_str().unwrap().to_owned()
    };
    let base = digest(0);
    for (n, set, same) in [
        (1, "/material/leafFrontRed=0.5", true),
        (2, "/element/width=0.02", false),
        (3, "/surface/flareRadius=3", false),
    ] {
        r.tune(&["patch", "g", "--from", "0", "--set", set, "--metrics-only"])
            .ok();
        assert_eq!(digest(n) == base, same, "{set}");
    }
}
