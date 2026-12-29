//! The protocol and what needs no session: the exit codes, the schemas, the
//! rows `dials` lists and every way `check` refuses a change before a tree
//! grows.
mod common;

use common::Root;
use serde_json::Value;
use telperion_core::{catalogue, params};

fn strings(list: &Value) -> Vec<&str> {
    list.as_array()
        .expect("a list")
        .iter()
        .map(|v| v.as_str().expect("a string"))
        .collect()
}

/// A row no stage reads, as the catalogue declares it.
fn dead_row() -> &'static str {
    catalogue::entries()
        .find(|e| e.info().reads.is_empty())
        .expect("the catalogue holds a row no stage reads")
        .path()
}

#[test]
fn a_command_line_that_is_not_understood_exits_2_with_the_usage() {
    let root = Root::new("usage");
    for line in [
        &[][..],
        &["plant"],
        &["dials", "--colour", "green"],
        &["check"],
        &["patch", "s", "--set"],
        &["checkout"],
    ] {
        let reply = root.tune(line);
        assert_eq!(reply.code, 2, "{line:?}: {}", reply.json);
        assert_eq!(reply.json["ok"], false);
        assert_eq!(reply.json["error"]["code"], "usage");
        let usage = reply.json["error"]["admits"].as_str().expect("the usage");
        assert!(usage.starts_with("tune [--root DIR] <command>"), "{usage}");
    }
}

#[test]
fn schema_describes_the_brief_the_refusal_the_ledger_and_the_metrics() {
    let root = Root::new("schema");
    let reply = root.tune(&["schema"]).ok();
    for name in ["brief", "refusal", "ledger", "metrics"] {
        let schema = &reply["schemas"][name];
        assert_eq!(schema["type"], "object", "{name}");
        assert!(schema["properties"].is_object(), "{name}");
    }
    // The refusal a command really prints carries what its schema requires.
    let refused = root.tune(&["check", "--set", "/no/such=1"]);
    let error = &refused.json["error"];
    for field in strings(&reply["schemas"]["refusal"]["properties"]["error"]["required"]) {
        assert!(error.get(field).is_some(), "a refusal states {field}");
    }
    // A brief of every field the schema names is one `init` reads.
    let fields = reply["schemas"]["brief"]["properties"]
        .as_object()
        .expect("the brief's fields");
    assert_eq!(fields.keys().map(String::as_str).collect::<Vec<_>>(), {
        let mut named = strings(&reply["brief_fields"]);
        named.sort_unstable();
        named
    });
}

#[test]
fn dials_lists_every_row_a_stage_reads_and_no_other() {
    let root = Root::new("dials");
    let reply = root.tune(&["dials"]).ok();
    let live: Vec<&str> = catalogue::entries()
        .filter(|e| !e.info().reads.is_empty())
        .map(|e| e.path())
        .collect();
    let rows = reply["rows"].as_array().expect("the rows");
    let listed: Vec<&str> = rows.iter().map(|r| r["path"].as_str().unwrap()).collect();
    assert_eq!(listed, live);
    assert_eq!(reply["live"], live.len());
    assert_eq!(reply["dead"], catalogue::entries().count() - live.len());
    assert!(!listed.contains(&dead_row()));
    assert_eq!(reply["at"]["preset"], params::CATALOGUE[0].1);
    for row in rows {
        for field in ["kind", "unit", "bounds", "meaning", "dormant", "reads"] {
            assert!(
                row.get(field).is_some(),
                "{} states its {field}",
                row["path"]
            );
        }
        assert!(!strings(&row["reads"]).is_empty());
    }
    // The baseline's own value, and where the shipped presets stand.
    let baseline = params::by_identity(params::CATALOGUE[0].1).expect("the baseline");
    let density = rows
        .iter()
        .find(|r| r["path"] == "/traits/wood/rhoDry")
        .expect("the wood density row");
    let held = catalogue::entry("/traits/wood/rhoDry").expect("the row");
    assert_eq!(density["current"].as_f64(), held.get(&baseline).number());
    assert_eq!(density["unit"], "kg/m3");
    let span = density["span"].as_array().expect("its span");
    assert!(span[0].as_f64() < span[1].as_f64());
    assert!(span[0].as_f64() <= density["current"].as_f64());
}

#[test]
fn dials_narrows_to_a_group_and_refuses_one_that_holds_no_row() {
    let root = Root::new("dials-group");
    let wood = root.tune(&["dials", "--group", "/traits/wood"]).ok();
    let rows = wood["rows"].as_array().expect("the rows");
    assert_eq!(rows.len(), 31);
    for row in rows {
        assert!(row["path"].as_str().unwrap().starts_with("/traits/wood/"));
        assert_eq!(row["guarded"], true);
    }
    let form = root.tune(&["dials", "--group", "traits/form"]).ok();
    assert!(form["rows"]
        .as_array()
        .unwrap()
        .iter()
        .all(|r| r["guarded"] == false));
    let error = root
        .tune(&["dials", "--group", "/roots"])
        .refused("unknown-group");
    assert!(strings(&error["admits"]).contains(&"/traits/wood"));
}

#[test]
fn check_refuses_each_bad_change_by_name() {
    let root = Root::new("check");
    let check = |set: &str| root.tune(&["check", "--set", set]);

    let unknown = check("/skeleton/sead=4").refused("unknown-row");
    assert_eq!(unknown["path"], "/skeleton/sead");
    assert!(strings(&unknown["admits"]).contains(&"/skeleton/seed"));

    let retired = check("/skeleton/habit/stemDivergence=10").refused("retired-row");
    let replaced = retired["message"].as_str().unwrap();
    assert!(replaced.contains("/traits/form/*"), "{replaced}");

    let kind = check("/traits/form/shootMaxM=tall").refused("wrong-kind");
    assert_eq!(kind["path"], "/traits/form/shootMaxM");
    assert_eq!(kind["admits"], "real");
    check("/traits/form/shootMaxM").refused("wrong-kind");

    let bounds = check("/element/length=-1").refused("out-of-bounds");
    assert_eq!(bounds["path"], "/element/length");
    let low = bounds["admits"]["low"].as_f64().expect("the low bound");
    assert!(low >= 0.0, "the bounds are stated: {bounds}");

    // Each end of the hue range is inside its own bounds; together they
    // make a range that runs backwards.
    let relation = check("/material/hueRangeLow=0.5").refused("relation");
    assert!(relation["message"]
        .as_str()
        .unwrap()
        .contains("leaf hue range"));
    assert_eq!(relation["admits"]["set"][0], "/material/hueRangeLow");

    let dead = check(&format!("{}=1", dead_row())).refused("dead-row");
    assert_eq!(dead["path"], dead_row());

    let brief = check("/age=30").refused("brief-row");
    assert_eq!(brief["path"], "/age");
}

#[test]
fn a_physiology_row_moves_only_with_a_source() {
    let root = Root::new("check-source");
    let set = ["check", "--set", "/traits/wood/rhoDry=600"];
    let unsourced = root.tune(&set).refused("unsourced");
    assert_eq!(unsourced["path"], "/traits/wood/rhoDry");
    root.tune(&[&set[..], &["--source", " "]].concat())
        .refused("unsourced");
    let cited = root
        .tune(&[&set[..], &["--source", "Zanne et al. 2009"]].concat())
        .ok();
    assert_eq!(cited["admitted"][0]["path"], "/traits/wood/rhoDry");
    assert_eq!(cited["admitted"][0]["value"], 600.0);
    // A form row and a leaf row need none.
    let open = root
        .tune(&[
            "check",
            "--set",
            "/traits/form/shootMaxM=0.9",
            "--set",
            "/element/length=0.1",
        ])
        .ok();
    assert_eq!(open["admitted"].as_array().unwrap().len(), 2);
    assert_eq!(open["admitted"][0]["value"], 0.9);
}

/// The source files under `dir`, each with its text.
fn sources(dir: &std::path::Path) -> Vec<(String, String)> {
    let entries = std::fs::read_dir(dir).expect("the source folder");
    let paths = entries.map(|entry| entry.expect("a readable entry").path());
    // A module's own tests may grow a species by name.
    let paths = paths.filter(|path| !path.to_string_lossy().ends_with("_tests.rs"));
    let read = |path: std::path::PathBuf| match path.is_dir() {
        true => sources(&path),
        false => {
            let text = std::fs::read_to_string(&path).expect("a source file");
            let own = text.split("#[cfg(test)]").next().unwrap_or_default();
            vec![(path.display().to_string(), own.to_string())]
        }
    };
    paths.flat_map(read).collect()
}

/// Whether `text` holds `id` as a word of its own, not as part of a longer
/// name such as a crate's.
fn names(text: &str, id: &str) -> bool {
    let joins = |c: char| c.is_alphanumeric() || c == '_' || c == '-';
    text.match_indices(id).any(|(at, _)| {
        let before = text[..at].chars().next_back();
        let after = text[at + id.len()..].chars().next();
        !before.is_some_and(joins) && !after.is_some_and(joins)
    })
}

#[test]
fn the_harness_names_no_species_and_nothing_under_it_depends_on_it() {
    let here = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut all = sources(&here.join("src"));
    all.extend(sources(&here.join("../telperion-maker/src")));
    let ids = params::CATALOGUE.iter().chain(params::IN_WORK).map(|p| p.1);
    for id in ids {
        for (file, text) in &all {
            assert!(!names(text, id), "{file} names the preset {id}");
        }
    }
    // The one process it may start is itself, as the server its agents share.
    // Its trees grow each in a process of its own, of the very same build.
    let itself = [
        "Command::new(std::env::current_exe()?)",
        "Command::new(this_build()?)",
    ];
    for (file, text) in &all {
        let text = itself
            .iter()
            .fold(text.clone(), |t, own| t.replace(own, ""));
        for reach in ["Command::new", "TcpStream", "TcpListener", "UdpSocket"] {
            assert!(!text.contains(reach), "{file} reaches outside with {reach}");
        }
    }
    for below in [
        "telperion-core",
        "telperion-maker",
        "telperion-render",
        "telperion-wasm",
    ] {
        let manifest = here.join("..").join(below).join("Cargo.toml");
        let text = std::fs::read_to_string(manifest).expect("a manifest");
        assert!(
            !text.contains("telperion-tune"),
            "{below} depends on the harness"
        );
    }
    let dependencies = |of: &str| -> Vec<String> {
        let manifest = std::fs::read_to_string(here.join(of).join("Cargo.toml")).expect(of);
        let after = manifest
            .split("[dependencies]")
            .nth(1)
            .expect("dependencies");
        let own = after
            .split(
                "
[",
            )
            .next()
            .unwrap_or_default()
            .lines();
        own.filter(|line| !line.starts_with('#'))
            .filter_map(|line| line.split_once('=').map(|(name, _)| name.trim().to_owned()))
            .collect()
    };
    let allowed = [
        "telperion-core",
        "telperion-maker",
        "telperion-render",
        "serde_json",
        "pollster",
        "png",
        // Photographs are read as JPEG.
        "zune-jpeg",
    ];
    assert_eq!(dependencies("."), allowed);
    // The maker has no card, no files and no threads: it is given hands.
    let maker = ["telperion-core", "serde_json", "jpeg-encoder"];
    assert_eq!(dependencies("../telperion-maker"), maker);
    for (file, text) in sources(&here.join("../telperion-maker/src")) {
        let shipped = text.split("#[cfg(test)]").next().unwrap_or_default();
        for own in ["std::thread", "std::fs", "std::process", "println!"] {
            assert!(!shipped.contains(own), "{file} uses {own} by itself");
        }
    }
}
