//! What a session draws, and what it answers where nothing can be drawn.
//! The drawing tests need a hardware adapter; on a machine without one they
//! check the refusal every drawing command gives, which the first test
//! checks on any machine by asking for a backend this platform has not.
mod common;

use common::{size, Root};
use serde_json::{json, Value};
use std::path::Path;

/// A backend no Linux adapter offers, so the platform answers with none.
const NO_ADAPTER: [(&str, &str); 1] = [("WGPU_BACKEND", "dx12")];

fn brief() -> Value {
    json!({"seeds": [1, 2, 3], "age": 8, "ages": [2, 5, 8]})
}

#[test]
fn without_an_adapter_drawing_is_refused_and_measuring_completes() {
    let root = Root::new("no-adapter");
    let brief_file = root.brief(&brief());
    let blind = |args: &[&str]| root.tune_under(&NO_ADAPTER, args);

    let init = blind(&["init", "s", "--brief", &brief_file]).refused("no-adapter");
    assert!(init["message"].as_str().unwrap().contains("--metrics-only"));
    assert!(
        !root.path(".tune").exists(),
        "a refused init leaves nothing"
    );
    blind(&["init", "s", "--brief", &brief_file, "--metrics-only"]).ok();

    let set = ["--set", "/traits/form/shootMaxM=1.1"];
    blind(&[&["patch", "s"][..], &set].concat()).refused("no-adapter");
    assert!(
        !root.path(".tune/s/iter/1").exists(),
        "a refused patch leaves nothing"
    );
    let patched = blind(&[&["patch", "s", "--metrics-only"][..], &set].concat()).ok();
    assert!(patched["metrics"]["height_m"].is_number());
    assert!(patched.get("images").is_none());

    blind(&["eval", "s", "--views", "whole"]).refused("no-adapter");
    assert!(blind(&["eval", "s"]).ok()["metrics"]["height_m"].is_number());
    blind(&["diff", "s", "0", "1"]).refused("no-adapter");
    assert!(blind(&["diff", "s", "0", "1", "--metrics-only"]).ok()["rows"].is_object());
    let sweep = ["sweep", "s", "--row", "/element/length", "--steps", "2"];
    blind(&sweep).refused("no-adapter");
    blind(&[&sweep[..], &["--metrics-only"]].concat()).ok();
    // What draws nothing never asks for a device.
    for line in [
        &["dials"][..],
        &["log", "s"],
        &["probe", "s", "--rows", "/element/*"],
    ] {
        blind(line).ok();
    }
    blind(&["checkout", "s", "0"]).ok();
    blind(&["look", "s"]).ok();
}

/// A reference photograph's stand-in: a plain PNG, wider than it is tall.
fn reference(root: &Root) {
    let file = std::fs::File::create(root.path("photo.png")).expect("the reference file");
    let mut encoder = png::Encoder::new(file, 300, 200);
    encoder.set_color(png::ColorType::Rgb);
    let mut writer = encoder.write_header().expect("a PNG header");
    writer
        .write_image_data(&[90; 300 * 200 * 3])
        .expect("the pixels");
}

fn tile<'a>(tiles: &'a Value, label: &str) -> &'a Value {
    (tiles.as_array().expect("the tiles").iter())
        .find(|tile| tile["label"] == label)
        .unwrap_or_else(|| panic!("the sheet has no tile {label}: {tiles}"))
}

#[test]
fn a_patch_draws_its_contact_sheet() {
    let root = Root::new("sheet");
    reference(&root);
    let mut stated = brief();
    stated["references"] = json!(["photo.png"]);
    let brief_file = root.brief(&stated);
    let init = root.tune(&["init", "s", "--brief", &brief_file]);
    if init.no_adapter() {
        return eprintln!("no hardware adapter: the contact sheet is not drawn here");
    }
    let init = init.ok();
    let labels = |reply: &Value| -> Vec<String> {
        (reply["tiles"].as_array().unwrap().iter())
            .map(|t| t["label"].as_str().unwrap().to_string())
            .collect()
    };
    assert_eq!(
        labels(&init),
        ["reference 1", "current", "seed 1", "seed 2", "seed 3"]
    );
    assert_eq!(size(init["images"]["whole"].as_str().unwrap()), (480, 600));
    assert_eq!(
        root.json(".tune/s/brief.json")["references"],
        json!(["refs/0.png"])
    );
    assert_eq!(
        size(&root.path(".tune/s/refs/0.png").display().to_string()),
        (300, 200)
    );

    let reply = root
        .tune(&["patch", "s", "--set", "/traits/form/shootMaxM=1.1"])
        .ok();
    let seeds = ["seed 1", "seed 2", "seed 3"];
    assert_eq!(
        labels(&reply),
        [&["reference 1", "current", "parent"][..], &seeds].concat()
    );
    let sheet = reply["images"]["sheet"].as_str().unwrap();
    assert!(Path::new(sheet).ends_with(".tune/s/iter/1/sheet.png"));
    let (width, height) = size(sheet);
    assert!(width.max(height) <= 1568, "{width} by {height}");
    // Every tile lies inside the sheet as written, a tree's upright, the
    // reference in its own shape at a tree's height.
    for label in labels(&reply) {
        let t = tile(&reply["tiles"], &label);
        let edge = |a: &str, b: &str| t[a].as_u64().unwrap() + t[b].as_u64().unwrap();
        assert!(edge("x", "width") <= u64::from(width) && edge("y", "height") <= u64::from(height));
    }
    let (current, photo) = (
        tile(&reply["tiles"], "current"),
        tile(&reply["tiles"], "reference 1"),
    );
    assert_eq!(current["height"], photo["height"]);
    assert!(current["width"].as_u64() < current["height"].as_u64());
    assert!(photo["width"].as_u64() > photo["height"].as_u64());
    let strip = size(reply["images"]["strip"].as_str().unwrap());
    assert!(
        strip.0 > 3 * 480 && strip.0 <= 1568,
        "three trees side by side: {strip:?}"
    );
}

#[test]
fn eval_diff_and_sweep_draw_what_they_are_asked_for() {
    let root = Root::new("views");
    let brief_file = root.brief(&brief());
    let init = root.tune(&["init", "s", "--brief", &brief_file]);
    if init.no_adapter() {
        return eprintln!("no hardware adapter: the views are not drawn here");
    }
    init.ok();
    root.tune(&["patch", "s", "--set", "/traits/form/shootMaxM=1.1"])
        .ok();

    let views = "whole,bare,leaf,clay,bark,crown,strip,ages,sheet";
    let reply = root.tune(&["eval", "s", "--views", views]).ok();
    assert_eq!(reply["remeasured"], false);
    let mut pixels = Vec::new();
    for view in ["whole", "bare", "leaf", "clay", "bark", "crown"] {
        let path = reply["images"][view].as_str().expect("the view's file");
        assert!(Path::new(path).ends_with(format!(".tune/s/iter/1/{view}.png")));
        assert_eq!(size(path), (480, 600), "{view}");
        pixels.push(std::fs::read(path).expect("the picture"));
    }
    // Six views are six pictures.
    for (i, a) in pixels.iter().enumerate() {
        assert!(
            pixels[i + 1..].iter().all(|b| a != b),
            "view {i} repeats another"
        );
    }
    let ages = size(reply["images"]["ages"].as_str().unwrap());
    let strip = size(reply["images"]["strip"].as_str().unwrap());
    assert_eq!(
        ages, strip,
        "three ages and three seeds are three tiles each"
    );
    assert_eq!(
        reply["tiles"].as_array().unwrap().len(),
        5,
        "current, parent and three seeds"
    );

    // An earlier iteration is drawn into its own folder; HEAD stays.
    let base = root
        .tune(&["eval", "s", "--iter", "0", "--views", "clay"])
        .ok();
    let clay = base["images"]["clay"].as_str().unwrap();
    assert!(Path::new(clay).ends_with(".tune/s/iter/0/clay.png"));
    assert_eq!(root.text(".tune/s/HEAD").trim(), "1");
    let unknown = root
        .tune(&["eval", "s", "--views", "whole,xray"])
        .refused("unknown-view");
    assert!(unknown["admits"]
        .as_array()
        .unwrap()
        .contains(&json!("crown")));

    let diff = root.tune(&["diff", "s", "0", "1"]).ok();
    let pair = diff["image"].as_str().expect("the side-by-side image");
    assert!(Path::new(pair).ends_with(".tune/s/iter/1/diff-0.png"));
    assert_eq!(
        size(pair),
        (2 * 480 + 3 * 8, 600 + 2 * 8),
        "two tiles under one camera"
    );
    assert_eq!(diff["rows"]["/traits/form/shootMaxM"][1], 1.1);

    let sweep = [
        "sweep",
        "s",
        "--row",
        "/traits/form/shootMaxM",
        "--steps",
        "3",
    ];
    let swept = root.tune(&sweep).ok();
    let image = swept["image"].as_str().expect("the strip of the sweep");
    assert!(Path::new(image).ends_with(".tune/s/sweep/traits-form-shootMaxM.png"));
    assert_eq!(size(image), strip, "three values are three tiles");

    // A value the generator refuses is told and left out of the strip.
    let budget = [
        "sweep",
        "s",
        "--row",
        "/canopy/maxInstances",
        "--steps",
        "2",
        "--range",
        "1:400000",
    ];
    let swept = root.tune(&budget).ok();
    assert!(swept["values"][0]["refused"].is_string());
    assert!(swept["values"][1]["metrics"]["height_m"].is_number());
    let (width, height) = size(swept["image"].as_str().expect("the tree that built"));
    assert_eq!((width, height), (480 + 2 * 8, strip.1), "one tile");
}
