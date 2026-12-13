//! `tune dials`: every row a stage reads, as the catalogue declares it, with
//! where the point stands on it and where the shipped presets do.
use serde_json::{json, Value};
use telperion_core::{catalogue::Entry, params, Family};

use crate::reply::{Refusal, Stop};
use crate::rows::{self, GUARDED};

/// The group a row is declared in: its path without its last word.
pub fn group(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(group, _)| group)
}

/// Whether `path` lies in `group`, named with or without its leading slash.
fn within(path: &str, group: &str) -> bool {
    let group = group.trim_matches('/');
    let rest = path[1..].strip_prefix(group);
    rest.is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

/// The shipped presets' families, as their identities serve them.
pub fn shipped() -> Vec<Family> {
    params::CATALOGUE
        .iter()
        .filter_map(|entry| params::by_identity(entry.1).ok())
        .collect()
}

/// The lowest and highest value the shipped presets hold on a row; none
/// where no preset sets it.
pub fn span(entry: Entry, shipped: &[Family]) -> Option<[f64; 2]> {
    let held = shipped.iter().filter_map(|f| entry.get(f).number());
    held.fold(None, |span: Option<[f64; 2]>, v| match span {
        None => Some([v, v]),
        Some([low, high]) => Some([low.min(v), high.max(v)]),
    })
}

fn row(entry: Entry, current: &Family, shipped: &[Family]) -> Value {
    let info = entry.info();
    let words = |text: &str| text.split_whitespace().collect::<Vec<_>>().join(" ");
    let reads: Vec<String> = info
        .reads
        .iter()
        .map(|stage| format!("{stage:?}").to_lowercase())
        .collect();
    json!({
        "path": entry.path(),
        "kind": entry.get(current).kind().name(),
        "unit": info.unit,
        "bounds": rows::bounds(info.bounds),
        "meaning": words(info.meaning),
        "dormant": words(info.applies),
        "reads": reads,
        "current": entry.get(current).number(),
        "span": span(entry, shipped),
        "guarded": entry.path().starts_with(GUARDED),
    })
}

/// The live rows of `group` (all of them where none is named) at `current`.
pub fn list(group_named: Option<&str>, current: &Family) -> Result<Value, Stop> {
    let shipped = shipped();
    let live: Vec<Entry> = rows::live().collect();
    let dead = telperion_core::catalogue::entries().count() - live.len();
    let mut groups: Vec<&str> = live.iter().map(|e| group(e.path())).collect();
    groups.dedup();
    let listed: Vec<Value> = live
        .iter()
        .filter(|e| group_named.is_none_or(|g| within(e.path(), g)))
        .map(|e| row(*e, current, &shipped))
        .collect();
    if let (Some(named), true) = (group_named, listed.is_empty()) {
        let why = format!("no live row lies in the group {named}");
        return Err(Refusal::new("unknown-group", why)
            .admits(json!(groups))
            .into());
    }
    Ok(
        json!({"rows": listed, "count": listed.len(), "live": live.len(), "dead": dead, "groups": groups}),
    )
}
