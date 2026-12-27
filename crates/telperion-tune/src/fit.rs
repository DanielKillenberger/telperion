//! A live brief and a portable specimen, independent of its starting presets.
use std::{fs, path::Path};

use serde_json::{json, Value};
use telperion_core::{
    catalogue::{self, Entry},
    params, Family,
};

use crate::args::Args;
use crate::brief::Brief;
use crate::reply::{refuse, Done, Refusal, Stop};
use crate::session::{self, Session};
use crate::{measure, pictures, sheet};

pub fn wire(s: &Session, family: &Family) -> Value {
    encoded(pictures::seeded(family, s.brief.seeds[0]))
}

/// `specimen` as every reader of a family file takes it.
pub fn encoded(mut specimen: Family) -> Value {
    // The unlimited budget is usize::MAX on both targets. The native
    // sentinel rounds in JavaScript and cannot be decoded by wasm32.
    if specimen.canopy.max_instances == usize::MAX {
        specimen.canopy.max_instances = u32::MAX as usize;
    }
    params::metadata(&specimen)
}

/// `family` with the wire's word for no limit read as none.
pub fn unlimited(mut family: Family) -> Family {
    if family.canopy.max_instances == u32::MAX as usize {
        family.canopy.max_instances = usize::MAX;
    }
    family
}

/// The family in the wire file at `path`, as `wire` writes it. A row the
/// file does not state is refused by name: the parser would take the
/// baseline's value for it, and the session would start from another tree.
pub fn unwire(path: &Path) -> Result<Family, Refusal> {
    let at = path.display().to_string();
    let bad = |why: String| Refusal::new("bad-family", format!("{at}: {why}")).at(at.as_str());
    let text = fs::read_to_string(path).map_err(|e| bad(e.to_string()))?;
    let value: Value = serde_json::from_str(&text).map_err(|e| bad(format!("is not JSON: {e}")))?;
    let mut family = params::parse(&value).map_err(|e| bad(e.to_string()))?;
    let unstated: Vec<&str> = (catalogue::entries().map(Entry::path))
        .filter(|row| value.pointer(row).is_none())
        .collect();
    if let Some(first) = unstated.first() {
        let why = format!("states no {first}, one of {} rows missing", unstated.len());
        return Err(bad(why).admits(json!({"rows": unstated})));
    }
    family = unlimited(family);
    // A specimen's seed is not its species': the brief states the seeds.
    family.skeleton.seed = Family::default().skeleton.seed;
    Ok(family)
}

pub fn amend(root: &Path, args: &Args) -> Done {
    args.only(&["--brief", "--note", "--reply"])?;
    let name = args.at(0, "<session>")?;
    let dir = session::place(root, name)?;
    let file = dir.join("brief.json");
    let io = |e: std::io::Error| refuse("io", e.to_string());
    // The directory survives atomic replacement of brief.json.
    let lock = fs::File::open(&dir).map_err(io)?;
    lock.lock().map_err(io)?;
    let s = Session::open(root, name)?;
    let head = s.head()?;
    let mut kept = session::read_json(&file)?;
    let mut event = json!({"event":"brief","iter":head});
    let note = args.value("--note");
    let reply = args.value("--reply");
    let mut images = Vec::new();
    if let Some(from) = args.value("--brief") {
        let path = Path::new(from);
        let changes = session::read_json(path)?;
        let fields = changes
            .as_object()
            .ok_or_else(|| refuse("bad-brief", "expected an object"))?;
        for key in fields.keys() {
            if !matches!(
                key.as_str(),
                "targets" | "references" | "sourced" | "seen" | "faults"
            ) {
                return Err(Refusal::new(
                    "bad-brief",
                    "only targets, references, sourced, seen and faults may change",
                )
                .at(key)
                .into());
            }
        }
        // Read beside the targets the brief has, so `seen` may name one.
        let mut whole = changes.clone();
        if whole.get("targets").is_none() {
            whole["targets"] = json!({});
        }
        if let Some(targets) = whole["targets"].as_object_mut() {
            for (key, range) in kept["targets"].as_object().into_iter().flatten() {
                targets.entry(key).or_insert_with(|| range.clone());
            }
        }
        let delta = Brief::read(name, &whole)?;
        let known = measure::names(&s.metrics(head)?);
        for (key, range) in delta.targets {
            if !known.contains(&key) {
                return Err(Refusal::new("unknown-metric", "not a measured metric")
                    .at(key)
                    .into());
            }
            kept["targets"][key] = json!(range);
        }
        for (key, source) in delta.sourced {
            kept["sourced"][key] = json!(source);
        }
        for (key, from) in delta.seen {
            kept["seen"][key] = json!(from);
        }
        if !changes["faults"].is_null() {
            kept["faults"] = json!(delta.faults);
        }
        let refs = kept["references"].as_array_mut().expect("kept references");
        for reference in delta.references {
            let image = sheet::read(&path.with_file_name(reference))
                .map_err(|e| refuse("bad-reference", e))?;
            let to = format!("refs/{}.png", refs.len());
            refs.push(json!(to));
            images.push((to, image));
        }
        event["references"] = json!(images.iter().map(|(to, _)| to).collect::<Vec<_>>());
        event["targets"] = changes["targets"].clone();
        event["sourced"] = changes["sourced"].clone();
        event["faults"] = changes["faults"].clone();
    } else if note.is_none() && reply.is_none() {
        return Err(Stop::Usage("brief needs --brief, --note or --reply".into()));
    }
    fs::create_dir_all(dir.join("refs")).map_err(io)?;
    for (to, image) in images {
        image.write(&dir.join(to)).map_err(|e| refuse("io", e))?;
    }
    if let Some(text) = note {
        let to = format!("refs/note-{}.txt", s.ledger()?.len());
        session::write(&dir.join(&to), text)?;
        event["note"] = json!(text);
        event["file"] = json!(to);
    }
    if let Some(text) = reply {
        event["reply"] = json!(text);
    }
    let tmp = dir.join("brief.tmp");
    session::write_json(&tmp, &kept)?;
    fs::rename(tmp, file).map_err(io)?;
    s.record(event.clone())?;
    Ok(event)
}

pub fn export(root: &Path, args: &Args) -> Done {
    args.only(&["--iter"])?;
    let s = Session::open(root, args.at(0, "<session>")?)?;
    let n = s.named(args.number("--iter")?)?;
    let family = s.built(n)?;
    let seed = s.brief.seeds[0];
    let m = s.metrics(n)?;
    if m["generator"] != measure::GENERATOR {
        return Err(refuse(
            "stale",
            format!("run tune eval {} --iter {n} before export", s.name),
        ));
    }
    let flat = measure::flat(&m["seeds"][seed.to_string()]);
    let mut metrics = json!({});
    for (name, key) in [
        ("height", "height_m"),
        ("crown_width", "crown_width_m"),
        ("dbh", "dbh_m"),
        ("leaf_area", "leaf_area_m2"),
    ] {
        if let Some(Some(value)) = flat.get(key) {
            metrics[name] = json!(value);
        }
    }
    let version = include_str!("../../telperion-core/Cargo.toml")
        .lines()
        .find_map(|line| line.strip_prefix("version = "))
        .expect("core version")
        .trim_matches('"');
    Ok(
        json!({"schema_revision":1,"core_version":version,"family":wire(&s,&family),
        "seed":seed,"age":family.age,"metrics":metrics,"provenance":{"rows":s.cited(n)?}}),
    )
}
