//! The gate a row change passes before anything grows. A row is judged by
//! the catalogue as the build judges a preset's (`presets::table::Value::row`)
//! and the point it makes by `Family::validate`; the harness adds only what
//! a tuner must not do: set a row no stage reads, a row the brief states, or
//! a physiology row without a source.
use serde_json::{json, Map, Value};
use telperion_core::{
    catalogue::{self, Bounds, Entry, Kind},
    params,
    presets::{
        grammar,
        table::{Refused, Value as Row},
    },
    Family,
};

use crate::reply::Refusal;

/// The physiology rows: density, stiffness, leaf mass. Each moves only with
/// a cited source (owner, scout s-499).
pub const GUARDED: &str = "/traits/wood/";
/// Rows the brief states for every iteration of a session.
const BRIEF: [&str; 2] = ["/age", "/skeleton/seed"];

/// One admitted `PATH=V`.
#[derive(Debug, Clone)]
pub struct Change {
    pub path: String,
    pub kind: Kind,
    pub value: Option<f64>,
}

impl Change {
    /// The value as the wire carries it.
    pub fn wire(&self) -> Value {
        let Some(value) = self.value else {
            return Value::Null;
        };
        match self.kind {
            Kind::Switch => json!(value != 0.0),
            Kind::Count | Kind::Size | Kind::OptionalSize => json!(value as u64),
            Kind::Real | Kind::OptionalReal => json!(value),
        }
    }
}

/// Every live row: one a stage of the pipeline reads.
pub fn live() -> impl Iterator<Item = Entry> {
    catalogue::entries().filter(|e| !e.info().reads.is_empty())
}

/// An end of a row's bounds, none where the row is open there: the
/// catalogue writes an open end as an infinity or as the largest double.
pub fn end(v: f64) -> Option<f64> {
    (v.abs() < f64::MAX).then_some(v)
}

/// A row's bounds as a reply carries them; an open end is null.
pub fn bounds(b: Bounds) -> Value {
    json!({"low": end(b.low), "high": end(b.high), "lowOpen": b.low_open, "orZero": b.zero})
}

/// The rows declared beside `path`, for a refusal to offer.
fn siblings(path: &str) -> Value {
    let group = path.rsplit_once('/').map_or("", |(g, _)| g);
    let beside: Vec<&str> = catalogue::entries()
        .map(Entry::path)
        .filter(|p| p.rsplit_once('/').map_or("", |(g, _)| g) == group)
        .collect();
    match beside.is_empty() {
        true => Value::Null,
        false => json!(beside),
    }
}

/// Why the catalogue retired `path` or a group above it.
fn retired(path: &str) -> Option<&'static str> {
    let mut at = path;
    loop {
        if let Some(why) = catalogue::retired(at) {
            return Some(why);
        }
        at = at.rsplit_once('/').filter(|(up, _)| !up.is_empty())?.0;
    }
}

/// The row at `path`, if a patch may set it: a catalogue row a stage reads
/// that the brief does not state. Its bounds and kind come with it.
pub fn settable(path: &str) -> Result<(Entry, Bounds, Kind), Refusal> {
    let Some((entry, limits, kind)) = catalogue::locate(path) else {
        return Err(match retired(path) {
            Some(why) => Refusal::new("retired-row", why).at(path),
            None => Refusal::new("unknown-row", format!("{path} is not a catalogue row"))
                .at(path)
                .admits(siblings(path)),
        });
    };
    if entry.info().reads.is_empty() {
        let why = format!("{path} is read by no stage, so setting it changes no tree");
        return Err(Refusal::new("dead-row", why).at(path));
    }
    if BRIEF.contains(&path) {
        let why = format!("{path} is stated by the session's brief, not by a patch");
        return Err(Refusal::new("brief-row", why).at(path));
    }
    Ok((entry, limits, kind))
}

/// `PATH=V` as an admitted change, or the refusal that names what is wrong
/// with it. `sourced` says whether a physiology row carries a source.
pub fn admit(set: &str, sourced: &dyn Fn(&str) -> bool) -> Result<Change, Refusal> {
    let (path, text) = set
        .split_once('=')
        .map(|(p, v)| (p.trim(), v.trim()))
        .ok_or_else(|| Refusal::new("wrong-kind", format!("`{set}` is not PATH=VALUE")))?;
    let (_, limits, kind) = settable(path)?;
    let wrong = || {
        Refusal::new(
            "wrong-kind",
            format!("{path} holds a {}, not `{text}`", kind.name()),
        )
        .at(path)
        .admits(kind.name())
    };
    if text == "null" && matches!(kind, Kind::OptionalReal | Kind::OptionalSize) {
        if path.starts_with(GUARDED) && !sourced(path) {
            return Err(unsourced(path));
        }
        return Ok(Change {
            path: path.into(),
            kind,
            value: None,
        });
    }
    let line = format!("{path} = {text}");
    let rows = grammar::parse(&line).map_err(|_| wrong())?;
    let row = rows.first().ok_or_else(wrong)?;
    let value = row.number();
    match Row::row(path, row.form, value) {
        Ok(_) => {}
        Err(Refused::Bounds) => {
            return Err(Refusal::new(
                "out-of-bounds",
                format!("{path} = {text} is off its bounds"),
            )
            .at(path)
            .admits(bounds(limits)))
        }
        Err(Refused::Kind | Refused::Unknown) => return Err(wrong()),
    }
    if path.starts_with(GUARDED) && !sourced(path) {
        return Err(unsourced(path));
    }
    Ok(Change {
        path: path.to_string(),
        kind,
        value: Some(value),
    })
}

/// The refusal of a physiology row that carries no source.
pub fn unsourced(path: &str) -> Refusal {
    let why = format!("{path} is a physiology row and moves only with a cited source");
    Refusal::new("unsourced", why)
        .at(path)
        .admits("--source <citation>, or the row listed in the brief's `sourced`")
}

/// The changes as the partial wire object `params::overlay` lays.
pub fn overlay(changes: &[Change]) -> Value {
    let mut wire = Value::Object(Map::new());
    for change in changes {
        let mut slot = &mut wire;
        for key in change.path[1..].split('/') {
            slot = &mut slot[key];
        }
        *slot = change.wire();
    }
    wire
}

/// `parent` with the changes laid over it, judged whole: a relation between
/// rows that `Family::validate` refuses is refused here, before growth.
pub fn lay(parent: &Family, changes: &[Change]) -> Result<Family, Refusal> {
    let related = |error: telperion_core::Error| {
        let rows: Vec<&str> = changes.iter().map(|c| c.path.as_str()).collect();
        Refusal::new(
            "relation",
            format!("the point these rows make is refused: {error}"),
        )
        .admits(json!({"set": rows}))
    };
    let family = params::overlay(parent, &overlay(changes)).map_err(related)?;
    family.validate().map_err(related)?;
    Ok(family)
}
