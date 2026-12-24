//! `init`, `patch` and `eval`: an iteration made, measured and drawn. Every
//! check that can refuse runs before anything is written, so a refused
//! `init` leaves no session and a refused `patch` no iteration, except the
//! build the generator itself refuses, which is recorded as what happened.
use std::path::Path;

use serde_json::{json, Value};
use telperion_core::Family;

use crate::args::Args;
use crate::brief::Brief;
use crate::measure::{self, GENERATOR};
use crate::pictures::{self, Drawn};
use crate::reply::{refuse, Done, Refusal, Stop};
use crate::rows;
use crate::session::{self, Session};
use crate::sheet::{self, Image};
use crate::stage::{self, Stage};
use crate::{brief, fit, search};

/// The device, asked for before any tree grows, unless nothing is drawn.
pub fn device(metrics_only: bool) -> Result<Option<Stage>, Stop> {
    match metrics_only {
        true => Ok(None),
        false => Ok(Some(Stage::open()?)),
    }
}

pub fn save(image: &Image, path: &Path) -> Result<String, Stop> {
    image.write(path).map_err(|why| refuse("io", why))?;
    Ok(path.display().to_string())
}

/// The session's reference images, as it keeps them.
pub fn references(s: &Session) -> Result<Vec<Image>, Stop> {
    let read = |name: &std::path::PathBuf| {
        let path = s.dir.join(name);
        sheet::read(&path).map_err(|why| refuse("io", format!("{}: {why}", path.display())))
    };
    s.brief.references.iter().map(read).collect()
}

/// What an iteration measured, as a reply carries it.
fn summary(metrics: &Value) -> Value {
    json!({
        "status": metrics["status"], "generator": metrics["generator"], "age": metrics["age"],
        "metrics": metrics["mean"], "spread": metrics["spread"], "targets": metrics["targets"],
        "distance": metrics["distance"], "met": metrics["met"],
    })
}

/// The metrics whose mean differs between two measurements, each as
/// `[before, after]`.
pub fn moved(before: &Value, after: &Value) -> Value {
    let mut out = json!({});
    for (name, now) in after["mean"].as_object().into_iter().flatten() {
        if before["mean"][name] != *now {
            out[name] = json!([before["mean"][name], now]);
        }
    }
    out
}

/// A ledger entry with what a measurement came to: the fields it has, so a
/// refused build carries its refusal and no distance.
fn outcome(mut entry: Value, metrics: &Value) -> Value {
    for field in ["status", "generator", "distance", "met", "refusal"] {
        if !metrics[field].is_null() {
            entry[field] = metrics[field].clone();
        }
    }
    entry
}

/// The refusal of a build the generator refused, kept as iteration `n`.
fn unbuilt(metrics: &Value, n: u64) -> Stop {
    let why = metrics["refusal"].as_str().unwrap_or_default();
    Refusal::new("build-refused", why).recorded(n).into()
}

/// Writes iteration `n`: its point, its patch, its metrics and its
/// pictures, and its line in the ledger.
fn keep(
    s: &Session,
    n: u64,
    point: &str,
    patch: &Value,
    metrics: &Value,
    drawn: Option<Drawn>,
) -> Done {
    let dir = s.iter(n);
    session::write(&dir.join("point.values"), point)?;
    session::write_json(&dir.join("family.json"), &fit::wire(s, &s.point(n)?))?;
    session::write_json(&dir.join("patch.json"), patch)?;
    session::write_json(&dir.join("metrics.json"), metrics)?;
    let mut reply = summary(metrics);
    if let Some(drawn) = drawn {
        reply["images"] = json!({
            "sheet": save(&drawn.sheet, &dir.join("sheet.png"))?,
            "whole": save(&drawn.whole, &dir.join("whole.png"))?,
            "strip": save(&drawn.strip, &dir.join("strip.png"))?,
        });
        reply["tiles"] = drawn.tiles;
    }
    let mut entry = patch.clone();
    entry["event"] = json!("iter");
    s.record(outcome(entry, metrics))?;
    reply["session"] = json!(s.name);
    reply["iter"] = json!(n);
    reply["parent"] = patch["parent"].clone();
    reply["set"] = patch["set"].clone();
    Ok(reply)
}

/// `family` measured at the brief's seeds: its metrics, or the generator's
/// refusal as `metrics.json` keeps it.
fn measured(family: &Family, s: &Brief) -> Result<Value, Value> {
    eprintln!(
        "tune: growing {} seeds at age {}",
        s.seeds.len(),
        family.age
    );
    match measure::seeds(family, &s.seeds) {
        Ok(seeds) => Ok(measure::measured(&seeds, family.age, &s.targets)),
        Err(why) => Err(measure::refused(&why, family.age)),
    }
}

pub fn init(root: &Path, args: &Args) -> Done {
    args.only(&["--brief", "--family", "--metrics-only", "--short"])?;
    let name = args.at(0, "<session>")?;
    let dir = session::place(root, name)?;
    let (from, file) = (args.value("--brief"), args.value("--family"));
    let mut brief = match from {
        Some(from) => brief::load(name, Path::new(from))?,
        None if file.is_some() => Brief::read(name, &json!({}))?,
        None => {
            return Err(Stop::Usage(
                "init needs --brief FILE or --family FILE".into(),
            ))
        }
    };
    if dir.exists() {
        let why = format!("the session {name} exists at {}", dir.display());
        return Err(Refusal::new("session-exists", why).at(name).into());
    }
    let (family, note) = match file {
        Some(file) => {
            let family = brief.start_at(fit::unwire(Path::new(file))?)?;
            (family, format!("the family file {file}"))
        }
        None => {
            brief.base = Some(brief.base());
            (brief.start()?, "the brief's base".into())
        }
    };
    family
        .validate()
        .map_err(|e| Refusal::new("relation", format!("{note} is refused: {e}")))?;
    let beside = Path::new(from.unwrap_or_default());
    let beside = beside.parent().unwrap_or(Path::new("."));
    let mut images = Vec::new();
    for reference in &brief.references {
        let path = beside.join(reference);
        let at = path.display().to_string();
        let image = sheet::read(&path).map_err(|why| {
            Refusal::new("bad-reference", format!("{at}: {why}"))
                .at(at.as_str())
                .admits("png")
        })?;
        images.push(image);
    }
    let point = session::point_text(&family)?;
    let mut stage = device(args.has("--metrics-only"))?;
    let metrics = measured(&family, &brief)
        .map_err(|m| Refusal::new("build-refused", m["refusal"].as_str().unwrap_or_default()))?;
    let known = measure::names(&metrics);
    if let Some(unknown) = brief.targets.keys().find(|t| !known.contains(t)) {
        let why = format!("{unknown} is not a metric a tree is measured by");
        return Err(Refusal::new("unknown-metric", why)
            .at(unknown.as_str())
            .admits(json!(known))
            .into());
    }
    let drawn = match &mut stage {
        Some(stage) => Some(pictures::contact(
            stage,
            &images,
            &family,
            None,
            &brief.seeds,
        )?),
        None => None,
    };
    let kept: Vec<String> = (0..images.len()).map(|i| format!("refs/{i}.png")).collect();
    for (image, name) in images.iter().zip(&kept) {
        save(image, &dir.join(name))?;
    }
    session::write_json(&dir.join("brief.json"), &brief.kept(&kept))?;
    let s = Session {
        name: name.to_string(),
        dir,
        brief,
    };
    let patch = json!({"iter": 0, "parent": null, "set": {}, "note": note, "sources": {}});
    let reply = keep(&s, 0, &point, &patch, &metrics, drawn)?;
    s.set_head(0)?;
    Ok(match args.has("--short") {
        true => search::brief_of(&s, &reply),
        false => reply,
    })
}

/// The citation each physiology row among `changes` moves under.
fn sources(changes: &[rows::Change], given: Option<&str>, s: &Session) -> Value {
    let mut out = json!({});
    for change in changes.iter().filter(|c| c.path.starts_with(rows::GUARDED)) {
        let cited = given.or(s.brief.sourced.get(&change.path).map(String::as_str));
        out[&change.path] = json!(cited);
    }
    out
}

pub fn patch(root: &Path, args: &Args) -> Done {
    args.only(&["--set", "--from", "--note", "--source", "--metrics-only"])?;
    let s = Session::open(root, args.at(0, "<session>")?)?;
    let parent = s.named(args.number("--from")?)?;
    let from = s.built(parent)?;
    let source = args.value("--source").filter(|s| !s.trim().is_empty());
    let sourced = |path: &str| source.is_some() || s.brief.sourced.contains_key(path);
    let sets = args.all("--set");
    if sets.is_empty() {
        return Err(Stop::Usage("patch needs --set PATH=VALUE".into()));
    }
    let changes: Vec<rows::Change> = sets
        .iter()
        .map(|set| rows::admit(set, &sourced))
        .collect::<Result<_, _>>()?;
    rows::lay(&from, &changes)?;
    let mut stage = device(args.has("--metrics-only"))?;
    step(
        &s,
        parent,
        &changes,
        args.value("--note"),
        source,
        &mut stage,
    )
}

/// The iteration `changes` make of `parent`, measured, drawn on `stage` and
/// made HEAD.
pub fn step(
    s: &Session,
    parent: u64,
    changes: &[rows::Change],
    note: Option<&str>,
    source: Option<&str>,
    stage: &mut Option<Stage>,
) -> Done {
    let from = s.built(parent)?;
    let family = rows::lay(&from, changes)?;
    let point = session::point_text(&family)?;
    let n = s.claim()?;
    let set: serde_json::Map<String, Value> =
        changes.iter().map(|c| (c.path.clone(), c.wire())).collect();
    let record = json!({
        "iter": n, "parent": parent, "set": set, "note": note,
        "sources": sources(changes, source, s),
    });
    let made = (|| {
        let metrics = match measured(&family, &s.brief) {
            Ok(metrics) => metrics,
            Err(refused) => {
                keep(s, n, &point, &record, &refused, None)?;
                return Err(unbuilt(&refused, n));
            }
        };
        let drawn = match stage {
            Some(stage) => Some(pictures::contact(
                stage,
                &references(s)?,
                &family,
                Some(&from),
                &s.brief.seeds,
            )?),
            None => None,
        };
        let mut reply = keep(s, n, &point, &record, &metrics, drawn)?;
        s.set_head(n)?;
        reply["moved"] = moved(&s.metrics(parent)?, &metrics);
        Ok(reply)
    })();
    if made.is_err() {
        // A number nothing was kept under is free again; a refused build,
        // which was kept, holds its own.
        let _ = std::fs::remove_dir(s.iter(n));
    }
    made
}

/// Keeps a tree a search has measured as an iteration beside HEAD, drawn
/// where a stage is given; its number.
pub fn record(
    s: &Session,
    parent: u64,
    from: &Family,
    changes: &[rows::Change],
    metrics: &Value,
    stage: Option<&mut Stage>,
) -> Result<u64, Stop> {
    let family = rows::lay(from, changes)?;
    let point = session::point_text(&family)?;
    let drawn = match stage.filter(|_| metrics["status"] == "ok") {
        Some(stage) => Some(pictures::contact(
            stage,
            &references(s)?,
            &family,
            Some(from),
            &s.brief.seeds,
        )?),
        None => None,
    };
    let n = s.claim()?;
    let set: serde_json::Map<String, Value> =
        changes.iter().map(|c| (c.path.clone(), c.wire())).collect();
    let patch = json!({"iter": n, "parent": parent, "set": set,
        "note": "one row alone, by a search", "sources": {}});
    keep(s, n, &point, &patch, metrics, drawn)?;
    Ok(n)
}

/// The views `eval` was asked for, each one it has.
fn views(args: &Args) -> Result<Vec<&str>, Stop> {
    let asked: Vec<&str> = (args.all("--views").into_iter())
        .flat_map(|list| list.split(','))
        .filter(|view| !view.is_empty())
        .collect();
    let known = |view: &&str| stage::SINGLE.contains(view) || stage::COMPOSED.contains(view);
    match asked.iter().find(|view| !known(view)) {
        None => Ok(asked),
        Some(unknown) => {
            let all: Vec<&str> = stage::SINGLE
                .iter()
                .chain(&stage::COMPOSED)
                .copied()
                .collect();
            Err(
                Refusal::new("unknown-view", format!("there is no view {unknown}"))
                    .admits(json!(all))
                    .into(),
            )
        }
    }
}

/// The ages the `ages` view draws: the brief's, or a quarter, a half and
/// the whole of the point's age.
fn ages(s: &Session, family: &Family) -> Vec<(String, Family)> {
    let ages = match s.brief.ages.is_empty() {
        true => vec![
            (family.age / 4.0).ceil(),
            (family.age / 2.0).ceil(),
            family.age,
        ],
        false => s.brief.ages.clone(),
    };
    let first = pictures::seeded(family, s.brief.seeds[0]);
    ages.iter()
        .map(|&age| {
            (
                format!("age {age}"),
                Family {
                    age,
                    ..first.clone()
                },
            )
        })
        .collect()
}

/// Draws `view` of iteration `n` into its directory; the file, and a
/// sheet's tiles.
fn draw(
    stage: &mut Stage,
    s: &Session,
    n: u64,
    family: &Family,
    view: &str,
) -> Result<(String, Value), Stop> {
    let path = s.iter(n).join(format!("{view}.png"));
    let first = pictures::seeded(family, s.brief.seeds[0]);
    let mut tiles = Value::Null;
    let image = match view {
        "strip" => pictures::row(pictures::lineup(
            stage,
            &pictures::seeds(family, &s.brief.seeds),
        )?),
        "ages" => pictures::row(pictures::lineup(stage, &ages(s, family))?),
        "sheet" => {
            let parent = match s.patch(n)?["parent"].as_u64() {
                Some(parent) => Some(s.built(parent)?),
                None => None,
            };
            let drawn = pictures::contact(
                stage,
                &references(s)?,
                family,
                parent.as_ref(),
                &s.brief.seeds,
            )?;
            tiles = drawn.tiles;
            drawn.sheet
        }
        single => stage.view(&stage::grown(&first)?, &first, single)?.into(),
    };
    Ok((save(&image, &path)?, tiles))
}

pub fn eval(root: &Path, args: &Args) -> Done {
    args.only(&["--iter", "--views"])?;
    let s = Session::open(root, args.at(0, "<session>")?)?;
    let n = s.named(args.number("--iter")?)?;
    let views = views(args)?;
    let mut stage = device(views.is_empty())?;
    let mut metrics = s.metrics(n)?;
    let stale = metrics["generator"] != GENERATOR;
    if stale {
        let was = metrics["generator"].clone();
        metrics = measured(&s.point(n)?, &s.brief).unwrap_or_else(|refused| refused);
        session::write_json(&s.iter(n).join("metrics.json"), &metrics)?;
        let entry = json!({"event": "measured", "iter": n, "was": was});
        s.record(outcome(entry, &metrics))?;
    }
    if metrics["status"] != "ok" {
        return Err(unbuilt(&metrics, n));
    }
    let mut reply = summary(&metrics);
    reply["session"] = json!(s.name);
    reply["iter"] = json!(n);
    reply["remeasured"] = json!(stale);
    if let Some(stage) = &mut stage {
        let family = s.built(n)?;
        let mut images = json!({});
        for view in views {
            eprintln!("tune: drawing {view}");
            let (path, tiles) = draw(stage, &s, n, &family, view)?;
            images[view] = json!(path);
            if !tiles.is_null() {
                reply["tiles"] = tiles;
            }
        }
        reply["images"] = images;
    }
    Ok(reply)
}
