//! `promote`: a session's HEAD written into core as its species' preset
//! value file by core's own writer, a new id registered as a table still
//! being judged (`IN_WORK`), and the pins the change is expected to move
//! named. It records no verdict: accepting a tree is the owner's.
use std::path::Path;

use serde_json::{json, Value};
use telperion_core::{catalogue, params, presets::values, Family};

use crate::args::Args;
use crate::reply::{refuse, Done, Refusal, Stop};
use crate::rows::GUARDED;
use crate::session::{self, Session};

/// The preset registry and the value files, under the repository root.
const PRESETS: &str = "crates/telperion-core/src/presets.rs";
const VALUES: &str = "crates/telperion-core/presets";
/// What lays the registry out again after it gained a preset.
const FORMAT: &str = "cargo fmt -p telperion-core";
/// The digest every preset's family is pinned under.
const IDENTITY: &str = "crates/telperion-core/tests/catalogue_identity.rs";

/// A preset id as its variant: `some-tree` is `SomeTree`.
fn variant(id: &str) -> String {
    id.split('-')
        .map(|word| {
            let mut letters = word.chars();
            letters.next().map_or(String::new(), |first| {
                first.to_ascii_uppercase().to_string() + letters.as_str()
            })
        })
        .collect()
}

/// `source` with `text` put in before the first `anchor` after `after`.
fn inserted(source: &str, after: &str, anchor: &str, text: &str) -> Result<String, String> {
    let missing = |what: &str| format!("{PRESETS} has no `{}`", what.trim());
    let from = source.find(after).ok_or_else(|| missing(after))?;
    let at = from + source[from..].find(anchor).ok_or_else(|| missing(anchor))?;
    Ok(format!("{}{text}{}", &source[..at], &source[at..]))
}

/// The highest ABI id an entry `(<id>, "` of either table reserves.
fn reserved(source: &str) -> u32 {
    source
        .split('(')
        .filter_map(|rest| {
            let (digits, tail) = rest.split_once(',')?;
            tail.trim_start()
                .starts_with('"')
                .then(|| digits.trim().parse::<u32>().ok())?
        })
        .max()
        .unwrap_or(0)
}

/// `source` with `entry` as the last of its `IN_WORK` table, whether the
/// table is empty, one entry a line, or as rustfmt folds a short one: on
/// one line with no comma after its last entry.
fn listed(source: &str, entry: &str) -> Result<String, String> {
    let missing = || format!("{PRESETS} has no `IN_WORK` table");
    let from = source.find("pub const IN_WORK").ok_or_else(missing)?;
    let open = from + source[from..].find("= &[").ok_or_else(missing)? + "= &[".len();
    let close = open + source[open..].find("];").ok_or_else(missing)?;
    let held = source[open..close].trim_end();
    let comma = match held.is_empty() || held.ends_with(',') {
        true => "",
        false => ",",
    };
    Ok(format!(
        "{}{held}{comma}\n    {entry},\n{}",
        &source[..open],
        &source[close..]
    ))
}

/// `presets.rs` with `id` registered as a table in work: its variant, its
/// entry in `IN_WORK` at the next free ABI id, its profile and its id.
pub fn register(
    source: &str,
    id: &str,
    [common, scientific]: &[String; 2],
) -> Result<String, String> {
    let name = variant(id);
    let variants = source.split_once("pub enum Preset {").map(|(_, rest)| rest);
    let variants = variants
        .and_then(|rest| rest.split_once('}'))
        .map(|(v, _)| v);
    if (variants.into_iter().flat_map(str::lines)).any(|line| line.trim() == format!("{name},")) {
        return Err(format!(
            "{id} would be the variant {name}, which a preset already is"
        ));
    }
    let entry = format!(
        "({}, \"{id}\", \"{common}\", \"{scientific}\")",
        reserved(source) + 1
    );
    let fallback = "            _ => None,";
    let s = inserted(source, "pub enum Preset {", "}", &format!("    {name},\n"))?;
    let s = listed(&s, &entry)?;
    let s = inserted(
        &s,
        "pub fn profile_id",
        fallback,
        &format!("            Self::{name} => Some(\"{id}\"),\n"),
    )?;
    inserted(
        &s,
        "pub fn from_id",
        fallback,
        &format!("            \"{id}\" => Some(Self::{name}),\n"),
    )
}

/// Every Rust file at or under `dir`.
fn sources(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        match path.is_dir() {
            true => sources(&path, out),
            false if path.extension().is_some_and(|e| e == "rs") => out.push(path),
            false => {}
        }
    }
}

/// The pins a change to `id`'s preset is expected to move: the family
/// digest, the species' identity pins where it has them, and every test
/// source that names the preset.
fn pins(root: &Path, id: &str) -> Vec<Value> {
    let mut out = vec![json!({"path": IDENTITY, "why": "the digest over every preset's family"})];
    let identity = format!("crates/telperion-core/tests/pins/{id}.json");
    if root.join(&identity).is_file() {
        out.push(json!({"path": identity, "why": "the species' pinned specimen"}));
    }
    let mut tests = Vec::new();
    for crate_dir in std::fs::read_dir(root.join("crates"))
        .into_iter()
        .flatten()
        .flatten()
    {
        sources(&crate_dir.path().join("tests"), &mut tests);
    }
    sources(&root.join("crates/telperion-core/src/suite"), &mut tests);
    tests.sort();
    let named = [format!("\"{id}\""), format!("Preset::{}", variant(id))];
    for test in tests {
        let text = std::fs::read_to_string(&test).unwrap_or_default();
        let path = test
            .strip_prefix(root)
            .unwrap_or(&test)
            .display()
            .to_string();
        if path != IDENTITY && named.iter().any(|name| text.contains(name)) {
            out.push(json!({"path": path, "why": "a test that names the preset"}));
        }
    }
    out
}

/// The rows by which `now` differs from `was`, each as `[was, now]`.
fn changed(was: &Family, now: &Family) -> Value {
    let mut rows = json!({});
    for entry in catalogue::entries() {
        let (before, after) = (entry.get(was).number(), entry.get(now).number());
        if before != after {
            rows[entry.path()] = json!([before, after]);
        }
    }
    rows
}

/// The citation each physiology row among `moved` reaches the preset
/// under. One that carries none is refused: a preset's physiology moves
/// only with a source, whichever base the session started from.
fn cited(s: &Session, n: u64, id: &str, moved: &Value) -> Result<Value, Stop> {
    let known = s.cited(n)?;
    let guarded = (moved.as_object().into_iter().flatten())
        .map(|(row, _)| row)
        .filter(|row| row.starts_with(GUARDED));
    let (mut sources, mut bare) = (json!({}), Vec::new());
    for row in guarded {
        match known.get(row) {
            Some(source) => sources[row] = json!(source),
            None => bare.push(row.as_str()),
        }
    }
    let Some(first) = bare.first() else {
        return Ok(sources);
    };
    let why = format!(
        "promoting would move {} physiology rows of {id} that carry no source, {first} among them",
        bare.len()
    );
    let cite = "patch each row under --source, or start from a brief that lists it in `sourced`";
    Err(Refusal::new("unsourced", why)
        .at(*first)
        .admits(json!({"rows": bare, "cite": cite}))
        .into())
}

pub fn promote(root: &Path, args: &Args) -> Done {
    args.only(&["--dry-run"])?;
    let s = Session::open(root, args.at(0, "<session>")?)?;
    let n = s.head()?;
    let family = s.built(n)?;
    let id = &s.brief.id;
    let file = format!("{VALUES}/{id}.values");
    let read = |path: &str| {
        std::fs::read_to_string(root.join(path)).map_err(|e| refuse("io", format!("{path}: {e}")))
    };
    let registry = read(PRESETS)?;
    let known = registry.contains(&format!("\"{id}\" => Some(Self::"));
    let (source, registered) = match known {
        true => (read(&file)?, None),
        false => {
            let names = s.brief.names.as_ref().ok_or_else(|| {
                let why = format!("{id} is a new preset: the brief's `names` state its common and scientific name");
                Stop::from(Refusal::new("unnamed", why).at("names"))
            })?;
            let registry =
                register(&registry, id, names).map_err(|why| refuse("unregistered", why))?;
            (format!("# {}, {}.\n", names[0], names[1]), Some(registry))
        }
    };
    let unwritable = |why: String| refuse("unwritable-point", format!("{file}: {why}"));
    let was = values::read(&source).map_err(unwritable)?;
    let moved = changed(&was, &family);
    let sources = cited(&s, n, id, &moved)?;
    let note = format!("Tuned with `tune`: session {}, iteration {n}.", s.name);
    let text = values::write(&family, &source, &note).map_err(unwritable)?;
    let back = values::read(&text).map_err(unwritable)?;
    if params::metadata(&back) != params::metadata(&family) {
        return Err(unwritable(
            "the file written does not read back as the session's HEAD".into(),
        ));
    }
    let dry = args.has("--dry-run");
    if !dry {
        session::write(&root.join(&file), &text)?;
        if let Some(registry) = &registered {
            session::write(&root.join(PRESETS), registry)?;
        }
        s.record(json!({"event": "promote", "iter": n, "id": id, "file": file}))?;
    }
    // The registry's new lines are laid out here, not by rustfmt, which
    // folds a table of one short entry onto one line: the caller runs it.
    let format = registered.as_ref().map(|_| FORMAT);
    Ok(json!({
        "session": s.name, "iter": n, "id": id, "file": file, "dry_run": dry,
        "registered": registered.is_some(), "format": format,
        "rows": moved, "sources": sources, "pins": pins(root, id),
    }))
}
