//! `probe`: what each row does at this point, without making an iteration.
//! Every live row is stepped once each way at the first seed; a row whose
//! steps move no metric is dormant here, and a row that answers says how
//! many metrics moved, which moved most and what its targets did. A
//! physiology row the brief gives no source is not stepped: it is listed as
//! guarded.
use std::collections::BTreeMap;
use std::path::Path;

use serde_json::{json, Map, Value};
use telperion_core::{
    catalogue::{Dial, Entry, Kind, Stage as Reads},
    Family,
};

use crate::args::Args;
use crate::dials;
use crate::explore::{each, head};
use crate::measure::{self, Flat};
use crate::pictures;
use crate::reply::{Done, Refusal};
use crate::rows::{self, Change};
use crate::session::Session;

/// The metrics a step names as having moved most.
const LARGEST: usize = 3;

/// Whether `path` matches `glob`, where `*` stands for any run of letters.
fn matches(glob: &str, path: &str) -> bool {
    match glob.split_once('*') {
        None => glob == path,
        Some((head, rest)) => path.strip_prefix(head).is_some_and(|tail| {
            (0..=tail.len()).any(|at| tail.is_char_boundary(at) && matches(rest, &tail[at..]))
        }),
    }
}

/// How far one step moves a row: its dial's small step where the catalogue
/// gives one, a twentieth of the shipped presets' span or of its bounds
/// otherwise.
fn stride(entry: Entry, shipped: &[Family]) -> f64 {
    let info = entry.info();
    if let Dial::Tuned(tuning) = info.dial {
        return tuning.small;
    }
    let span = dials::span(entry, shipped).map(|[low, high]| high - low);
    let bounds = rows::end(info.bounds.low).zip(rows::end(info.bounds.high));
    [span, bounds.map(|(low, high)| high - low)]
        .into_iter()
        .flatten()
        .find(|width| *width > 0.0)
        .map_or(0.05, |width| width / 20.0)
}

/// The values one step below and above `at` on a row; none where the row
/// does not admit the step. A switch has one step, to its other side, and
/// a count steps by one.
fn steps(entry: Entry, kind: Kind, at: f64, shipped: &[Family]) -> [Option<f64>; 2] {
    let admitted = |v: f64| entry.info().bounds.admits(v).then_some(v);
    match kind {
        Kind::Switch => [None, Some(1.0 - at)],
        kind if kind.whole() => [admitted(at - 1.0), admitted(at + 1.0)],
        _ => {
            let stride = stride(entry, shipped);
            [admitted(at - stride), admitted(at + stride)]
        }
    }
}

/// How much a metric moved, as a share of where it stood; its plain change
/// from zero, and past every share where it appeared or vanished.
fn share(before: Option<f64>, after: Option<f64>) -> f64 {
    match (before, after) {
        (Some(b), Some(a)) if b != 0.0 => ((a - b) / b).abs(),
        (Some(b), Some(a)) => (a - b).abs(),
        _ => f64::MAX,
    }
}

/// What a step did to the metrics: how many moved, the few that moved
/// most, and every target metric as `[before, after]`.
fn answer(base: &Flat, now: &Flat, targets: &BTreeMap<String, [f64; 2]>) -> Value {
    let mut moved: Vec<(&String, Option<f64>, Option<f64>)> = now
        .iter()
        .map(|(name, after)| (name, base.get(name).copied().flatten(), *after))
        .filter(|(_, before, after)| before != after)
        .collect();
    moved.sort_by(|a, b| share(b.1, b.2).total_cmp(&share(a.1, a.2)));
    let largest: Vec<Value> = moved
        .iter()
        .take(LARGEST)
        .map(|(name, before, after)| json!({"metric": name, "from": before, "to": after}))
        .collect();
    let at = |metrics: &Flat, name: &String| metrics.get(name).copied().flatten();
    let aimed: Map<String, Value> = targets
        .keys()
        .map(|name| (name.clone(), json!([at(base, name), at(now, name)])))
        .collect();
    json!({"moved": moved.len(), "largest": largest, "targets": aimed})
}

/// What probing one row found.
enum Probed {
    /// Only the draw stage reads it: no metric can answer.
    Drawn,
    /// It holds no value at this point.
    Unset,
    /// Its steps moved no metric.
    Dormant,
    /// A step moved a metric, or none could be taken: the row's detail.
    Answered(Value),
}

/// The point this probe steps from and what it is measured against.
struct Point<'a> {
    family: &'a Family,
    base: &'a Flat,
    targets: &'a BTreeMap<String, [f64; 2]>,
    shipped: &'a [Family],
}

impl Point<'_> {
    /// One row at `value`, built and measured against the base.
    fn stepped(&self, entry: Entry, kind: Kind, value: f64) -> Value {
        let change = Change {
            path: entry.path().to_string(),
            kind,
            value: Some(value),
        };
        let outcome = rows::lay(self.family, &[change])
            .map_err(|refusal| refusal.message)
            .and_then(|point| measure::specimen(&point));
        let mut step = match outcome {
            Ok(metrics) => answer(self.base, &measure::flat(&metrics), self.targets),
            Err(why) => json!({"refused": why}),
        };
        step["value"] = json!(value);
        step
    }

    fn probed(&self, entry: Entry) -> Probed {
        let scalar = entry.get(self.family);
        if entry.info().reads == [Reads::Draw] {
            return Probed::Drawn;
        }
        let Some(at) = scalar.number() else {
            return Probed::Unset;
        };
        let [down, up] = steps(entry, scalar.kind(), at, self.shipped)
            .map(|step| step.map(|value| self.stepped(entry, scalar.kind(), value)));
        let moved = |step: &Option<Value>| step.as_ref().and_then(|s| s["moved"].as_u64());
        match (moved(&down), moved(&up)) {
            (Some(0), Some(0) | None) | (None, Some(0)) => Probed::Dormant,
            _ => {
                Probed::Answered(json!({"path": entry.path(), "value": at, "down": down, "up": up}))
            }
        }
    }
}

pub fn probe(root: &Path, args: &Args) -> Done {
    args.only(&["--rows"])?;
    let s = Session::open(root, args.at(0, "<session>")?)?;
    let (n, family, metrics) = head(&s)?;
    let seed = s.brief.seeds[0];
    let family = pictures::seeded(&family, seed);
    let base = measure::flat(&metrics["seeds"][seed.to_string()]);
    let glob = args.value("--rows").unwrap_or("*");
    let stated =
        |path: &str| rows::settable(path).is_err_and(|refusal| refusal.code == "brief-row");
    let open =
        |e: &Entry| !e.path().starts_with(rows::GUARDED) || s.brief.sourced.contains_key(e.path());
    let (entries, guarded): (Vec<Entry>, Vec<Entry>) = rows::live()
        .filter(|e| matches(glob, e.path()) && !stated(e.path()))
        .partition(open);
    if entries.is_empty() && guarded.is_empty() {
        let why = format!("no live row matches {glob}");
        return Err(Refusal::new("unknown-row", why).at(glob).into());
    }
    eprintln!("tune: probing {} rows at seed {seed}", entries.len());
    let shipped = dials::shipped();
    let point = Point {
        family: &family,
        base: &base,
        targets: &s.brief.targets,
        shipped: &shipped,
    };
    let found = each(&entries, |entry| point.probed(*entry));
    let (mut rows, mut dormant, mut drawn, mut unset) = (vec![], vec![], vec![], vec![]);
    for (entry, found) in entries.iter().zip(found) {
        match found {
            Probed::Answered(row) => rows.push(row),
            Probed::Dormant => dormant.push(entry.path()),
            Probed::Drawn => drawn.push(entry.path()),
            Probed::Unset => unset.push(entry.path()),
        }
    }
    let guarded: Vec<&str> = guarded.iter().map(|e| e.path()).collect();
    Ok(json!({
        "session": s.name, "iter": n, "seed": seed, "probed": entries.len(),
        "rows": rows, "dormant": dormant, "drawn": drawn, "unset": unset, "guarded": guarded,
    }))
}
