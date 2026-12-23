//! Where a session's HEAD leaves the session: `look`, the file the Studio
//! opens, and `promote`, the preset value file and its registration.
mod common;

use std::path::Path;

use common::Root;
use serde_json::{json, Value};
use telperion_core::{catalogue, params, presets::values, Family};

const REGISTRY: &str = "crates/telperion-core/src/presets.rs";
const BIRCH: &str = "crates/telperion-core/presets/silver-birch.values";
const REACH: &str = "/traits/form/shootMaxM";

/// A root holding core's preset registry and the birch's value file, as
/// the repository does.
fn repository(test: &str) -> Root {
    let root = Root::new(test);
    let core = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    for file in [REGISTRY, BIRCH] {
        let text = std::fs::read_to_string(core.join(file)).expect("core's own file");
        root.write(file, &text);
    }
    root
}

fn row(family: &Family, path: &str) -> Option<f64> {
    catalogue::entry(path)
        .expect("a catalogue row")
        .get(family)
        .number()
}

fn patch(root: &Root, session: &str, set: &str) {
    root.tune(&["patch", session, "--set", set, "--metrics-only"])
        .ok();
}

#[test]
fn look_writes_head_as_the_overlay_the_studio_lays_over_its_preset() {
    let root = Root::new("look");
    let brief = json!({"base": {"silver-birch": 2.0, "ordinary": 1.0}, "seeds": [7, 8], "age": 8});
    root.init("s", &brief);
    patch(&root, "s", &format!("{REACH}=0.9"));
    let reply = root.tune(&["look", "s"]).ok();
    assert_eq!(reply["iter"], 1);
    assert_eq!(reply["url"], "http://localhost:5173/?look=s&seed=7");
    assert!(reply["path"]
        .as_str()
        .unwrap()
        .ends_with("apps/studio/looks/s.json"));

    let look = root.json("apps/studio/looks/s.json");
    assert_eq!(look["schema"], "harness-look");
    assert_eq!(
        look["preset"], "silver-birch",
        "the base the session leans on most"
    );
    assert_eq!(look["seed"], 7);
    assert_eq!(look["source"]["round"], 1);
    assert_eq!(look["overrides"]["traits"]["form"]["shootMaxM"], 0.9);
    assert_eq!(look["overrides"]["age"], 8.0);
    assert_eq!(look["family"]["traits"]["form"]["shootMaxM"], 0.9);
    // What the Studio does on opening it: the overrides laid over the
    // preset's family are the family the look carries.
    let preset = params::parse(&look["preset_family"]).expect("the preset's family");
    let laid = params::overlay(&preset, &look["overrides"]).expect("the overlay lays");
    common::assert_json_eq(&params::metadata(&laid), &look["family"]);
    let birch = params::by_identity("silver-birch").expect("the birch");
    assert_eq!(row(&preset, REACH), row(&birch, REACH));
}

#[test]
fn promote_writes_a_shipped_preset_over_its_file_and_keeps_its_comments() {
    let root = repository("promote-shipped");
    root.write(
        "crates/telperion-core/tests/birch.rs",
        "// builds \"silver-birch\"\n",
    );
    root.write("crates/telperion-core/tests/pins/silver-birch.json", "{}\n");
    root.write(
        "crates/telperion-core/tests/oak.rs",
        "// builds another tree\n",
    );
    let brief =
        json!({"id": "silver-birch", "base": {"silver-birch": 1.0}, "seeds": [1], "age": 8});
    root.init("birch", &brief);
    patch(&root, "birch", &format!("{REACH}=1.0"));
    let (before, registry) = (root.text(BIRCH), root.text(REGISTRY));
    let was = row(&values::read(&before).expect("the shipped file"), REACH);

    let dry = root.tune(&["promote", "birch", "--dry-run"]).ok();
    assert_eq!(dry["dry_run"], true);
    assert_eq!(dry["registered"], false);
    assert_eq!(dry["format"], Value::Null);
    assert_eq!(dry["file"], BIRCH);
    assert_eq!(dry["rows"], json!({"/age": [40.0, 8.0], REACH: [was, 1.0]}));
    assert_eq!(dry["sources"], json!({}), "no physiology row moved");
    let pins: Vec<&str> = (dry["pins"].as_array().unwrap().iter())
        .map(|pin| pin["path"].as_str().unwrap())
        .collect();
    let expected = [
        "crates/telperion-core/tests/catalogue_identity.rs",
        "crates/telperion-core/tests/pins/silver-birch.json",
        "crates/telperion-core/tests/birch.rs",
    ];
    assert_eq!(pins, expected);
    assert_eq!(root.text(BIRCH), before, "a dry run writes nothing");
    assert_eq!(root.text(".tune/birch/ledger.jsonl").lines().count(), 2);

    let done = root.tune(&["promote", "birch"]).ok();
    assert_eq!(done["rows"], dry["rows"]);
    assert_eq!(done["pins"], dry["pins"]);
    let after = root.text(BIRCH);
    let head = values::read(&root.text(".tune/birch/iter/1/point.values")).expect("HEAD");
    let written = values::read(&after).expect("the file promote wrote");
    common::assert_json_eq(&params::metadata(&written), &params::metadata(&head));
    assert_eq!(row(&written, REACH), Some(1.0));
    // Two lines took their new value; every other line is the one it was.
    let (old, new): (Vec<&str>, Vec<&str>) = (before.lines().collect(), after.lines().collect());
    assert_eq!(old.len(), new.len());
    let moved: Vec<&str> = (old.iter().zip(&new))
        .filter(|(was, now)| was != now)
        .map(|(_, now)| *now)
        .collect();
    assert_eq!(moved, ["/age = 8.0", "/traits/form/shootMaxM = 1.0"]);
    assert!(old.iter().filter(|line| line.starts_with('#')).count() > 50);
    assert_eq!(
        root.text(REGISTRY),
        registry,
        "a shipped id is registered already"
    );

    // The ledger says what was done and holds no verdict on the tree.
    let ledger = root.text(".tune/birch/ledger.jsonl");
    let last: Value = serde_json::from_str(ledger.lines().last().unwrap()).unwrap();
    let said: Vec<&String> = last.as_object().unwrap().keys().collect();
    assert_eq!(said, ["at", "event", "file", "id", "iter"]);
    assert_eq!(last["event"], "promote");
}

#[test]
fn promote_registers_a_new_preset_as_a_table_in_work() {
    let root = repository("promote-new");
    root.init("grey-alder", &json!({"seeds": [1], "age": 8}));
    patch(&root, "grey-alder", &format!("{REACH}=0.75"));
    let unnamed = root.tune(&["promote", "grey-alder"]).refused("unnamed");
    assert_eq!(unnamed["path"], "names");

    let names = json!({"common": "Grey alder", "scientific": "Alnus incana"});
    let brief = json!({"id": "grey-alder", "names": names, "seeds": [1], "age": 8});
    root.init("alder", &brief);
    patch(&root, "alder", &format!("{REACH}=0.75"));
    let registry = root.text(REGISTRY);
    let file = "crates/telperion-core/presets/grey-alder.values";

    let dry = root.tune(&["promote", "alder", "--dry-run"]).ok();
    assert_eq!(dry["registered"], true);
    assert_eq!(root.text(REGISTRY), registry);
    assert!(!root.path(file).exists(), "a dry run writes nothing");

    let done = root.tune(&["promote", "alder"]).ok();
    assert_eq!(done["file"], file);
    assert_eq!(done["format"], "cargo fmt -p telperion-core");
    assert_eq!(done["rows"][REACH][1], 0.75);
    let text = root.text(file);
    assert!(text.starts_with("# Grey alder, Alnus incana.\n"), "{text}");
    let head = values::read(&root.text(".tune/alder/iter/1/point.values")).expect("HEAD");
    let written = values::read(&text).expect("the new value file");
    common::assert_json_eq(&params::metadata(&written), &params::metadata(&head));

    // The registry gained the variant, its ids and an entry in work at the
    // next free ABI id, and the shipped catalogue is as it was.
    let registered = root.text(REGISTRY);
    let free = params::CATALOGUE.iter().map(|p| p.0).max().unwrap() + 1;
    let entry = format!("    ({free}, \"grey-alder\", \"Grey alder\", \"Alnus incana\"),\n");
    let in_work = registered
        .split("pub const IN_WORK")
        .nth(1)
        .expect("the table in work");
    assert!(in_work.starts_with(&format!(": &[(u32, &str, &str, &str)] = &[\n{entry}];")));
    let shipped = |source: &str| {
        let from = source.find("pub const CATALOGUE").unwrap();
        source[from..source.find("/// Tables still being judged").unwrap()].to_string()
    };
    assert_eq!(shipped(&registered), shipped(&registry));
    assert!(registered.contains("    Laurelin,\n    GreyAlder,\n}"));
    assert!(registered.contains("            Self::GreyAlder => Some(\"grey-alder\"),\n"));
    assert!(registered.contains("            \"grey-alder\" => Some(Self::GreyAlder),\n"));
    assert_eq!(registered.lines().count(), registry.lines().count() + 5);

    // A second new preset takes the id after it, in the table as rustfmt
    // leaves one short entry: on one line, with no comma after it.
    let folded = format!("= &[{}];", entry.trim().trim_end_matches(','));
    root.write(
        REGISTRY,
        &registered.replace(&format!("= &[\n{entry}];"), &folded),
    );
    let promote = |session: &str, id: &str, common: &str, scientific: &str| {
        let names = json!({"common": common, "scientific": scientific});
        root.init(
            session,
            &json!({"id": id, "names": names, "seeds": [1], "age": 8}),
        );
        root.tune(&["promote", session])
    };
    promote("elm", "wych-elm", "Wych elm", "Ulmus glabra").ok();
    let elm = format!(
        "    ({}, \"wych-elm\", \"Wych elm\", \"Ulmus glabra\"),\n",
        free + 1
    );
    let two = format!("{},\n{elm}];", folded.trim_end_matches("];"));
    assert!(
        root.text(REGISTRY).contains(&two),
        "{}",
        root.text(REGISTRY)
    );
    // And a third, in the table as rustfmt lays out two: an entry a line.
    let laid = format!("= &[\n{entry}{elm}];");
    root.write(REGISTRY, &root.text(REGISTRY).replace(&two, &laid));
    promote("maple", "field-maple-2", "Field maple", "Acer campestre").ok();
    let maple = format!(
        "    ({}, \"field-maple-2\", \"Field maple\", \"Acer campestre\"),\n",
        free + 2
    );
    let three = format!("= &[\n{entry}{elm}{maple}];");
    assert!(
        root.text(REGISTRY).contains(&three),
        "{}",
        root.text(REGISTRY)
    );

    // An id whose variant a preset already is cannot be registered.
    let taken = promote("clash", "field-maple2", "Field maple", "Acer").refused("unregistered");
    assert!(
        taken["message"].as_str().unwrap().contains("FieldMaple2"),
        "{taken}"
    );
}

#[test]
fn promote_moves_a_presets_physiology_only_under_a_source() {
    let root = repository("promote-physiology");
    // The birch's id on the baseline's wood: promoting it would overwrite
    // sixteen sourced rows with the baseline's.
    root.init(
        "bare",
        &json!({"id": "silver-birch", "seeds": [1], "age": 8}),
    );
    let before = root.text(BIRCH);
    let refused = root
        .tune(&["promote", "bare", "--dry-run"])
        .refused("unsourced");
    let bare = refused["admits"]["rows"].as_array().expect("the rows");
    assert!(bare.len() >= 16, "{refused}");
    assert_eq!(refused["path"], bare[0]);
    root.tune(&["promote", "bare"]).refused("unsourced");
    assert_eq!(root.text(BIRCH), before);

    // A row a patch moved under a citation reaches the preset with it,
    // through a later patch that cites nothing.
    let brief =
        json!({"id": "silver-birch", "base": {"silver-birch": 1.0}, "seeds": [1], "age": 8});
    root.init("birch", &brief);
    let cite = ["--set", "/traits/wood/rhoDry=520", "--source", "Zanne 2009"];
    root.tune(&[&["patch", "birch", "--metrics-only"][..], &cite].concat())
        .ok();
    patch(&root, "birch", &format!("{REACH}=1.0"));
    let done = root.tune(&["promote", "birch"]).ok();
    assert_eq!(
        done["sources"],
        json!({"/traits/wood/rhoDry": "Zanne 2009"})
    );
    assert_eq!(done["rows"]["/traits/wood/rhoDry"][1], 520.0);
}
