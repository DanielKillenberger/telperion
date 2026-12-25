//! `pick`, which makes one candidate of a search the next iteration, and the
//! habit it may not lose: a search trades away whatever its brief leaves out.
use std::path::Path;

use serde_json::{json, Value};

use crate::args::Args;
use crate::iterate::{self, device};
use crate::measure::{self, GENERATOR};
use crate::reply::{refuse, Done, Refusal, Stop};
use crate::rows::{self, Change};
use crate::search::{brief_of, short};
use crate::session::{self, Session};

/// What a plant's habit is read by: how many stems lead and how they lean,
/// where the first fork is, where the crown is widest, and its shape. A brief
/// says all of them before a search may trade one for another.
const HABIT: [&str; 5] = [
    "equal_stems",
    "equal_stems.from",
    "equal_stems.lean_deg",
    "crown_widest_share",
    "crown_width_height_ratio",
];

/// The targets a tree leaves that today's meets.
pub fn lost(metrics: &Value, today: &Value) -> Vec<String> {
    let inside = |m: &Value, name: &str| m["targets"][name]["status"] == "inside";
    let names = today["targets"].as_object().into_iter().flatten();
    (names.map(|(name, _)| name.clone()))
        .filter(|name| inside(today, name) && !inside(metrics, name))
        .collect()
}

/// The habit targets a tree leaves that the session's first met.
pub fn astray(metrics: &Value, start: &Value) -> Vec<String> {
    let mut gone = lost(metrics, start);
    gone.retain(|name| HABIT.contains(&name.as_str()));
    gone
}

/// Refuses a measurement another generator made: the habit it tells may not
/// be the one the tree has now.
fn current(metrics: &Value, what: &str, remedy: &str) -> Result<(), Stop> {
    if metrics["generator"] == GENERATOR {
        return Ok(());
    }
    let why = format!("{what} was measured by another generator; {remedy}");
    Err(refuse("stale", why))
}

/// The session's first tree as today's generator measures it.
pub fn first(s: &Session) -> Result<Value, Stop> {
    let metrics = s.metrics(0)?;
    let remedy = format!("`tune eval {} --iter 0` measures it again", s.name);
    current(&metrics, "iteration 0", &remedy)?;
    Ok(metrics)
}

/// Refuses a brief that leaves the habit open.
pub fn habit(s: &Session) -> Result<(), Stop> {
    let told = |name: &&&str| s.brief.targets.contains_key(**name);
    let open: Vec<&str> = HABIT.iter().filter(|n| !told(n)).copied().collect();
    if open.is_empty() {
        return Ok(());
    }
    let why = "the brief needs a target for each habit metric before a search";
    Err(Refusal::new("no-habit", why).admits(json!(open)).into())
}

/// The candidate picked by eye becomes the next iteration.
pub fn pick(root: &Path, args: &Args) -> Done {
    args.only(&["--search", "--note", "--metrics-only"])?;
    let s = Session::open(root, args.at(0, "<session>")?)?;
    let k = match args.number("--search")? {
        Some(k) => k,
        None => s.next_in("search").saturating_sub(1),
    };
    let file = s.dir.join("search").join(k.to_string()).join("search.json");
    if !file.exists() {
        return Err(refuse("no-search", format!("{} has no search {k}", s.name)));
    }
    let made = session::read_json(&file)?;
    let text = args.at(1, "<candidate>")?;
    let all = made["candidates"].as_array().map_or(0, Vec::len);
    let chosen = (text.parse::<usize>().ok()).filter(|n| (1..=all).contains(n));
    let Some(n) = chosen else {
        let why = format!("search {k} has no candidate {text}");
        return Err(Refusal::new("no-candidate", why)
            .admits(json!([1, all]))
            .into());
    };
    let i = made["candidates"][n - 1].as_u64().unwrap_or_default() as usize;
    let mut tried = made["tries"][i].clone();
    current(&tried, &format!("search {k}"), "search again")?;
    let mean = serde_json::from_value(tried["mean"].clone()).unwrap_or_default();
    tried["targets"] = measure::judge(&mean, &s.brief.targets)["targets"].clone();
    let gone = astray(&tried, &first(&s)?);
    if !gone.is_empty() {
        let why = format!("candidate {n} loses the start's {}", gone.join(", "));
        return Err(Refusal::new("habit-lost", why).admits(json!(gone)).into());
    }
    let moved = tried["set"].as_object().into_iter().flatten();
    let changes: Vec<Change> = moved
        .map(|(path, value)| rows::admit(&format!("{path}={value}"), &|_| false))
        .collect::<Result<_, _>>()?;
    let from = made["from"].as_u64().unwrap_or_default();
    let mut stage = device(args.has("--metrics-only"))?;
    let start = s.built(0)?;
    let note = args.value("--note").map(str::to_string);
    let note = note.or_else(|| made["fault"].as_str().map(|f| format!("search {k}: {f}")));
    let whole = iterate::step(
        &s,
        from,
        &changes,
        note.as_deref(),
        None,
        &mut stage,
        Some(&start),
    )?;
    let mut reply = brief_of(&s, &whole);
    reply["parent"] = json!(from);
    reply["set"] = short(&whole["set"]);
    let leaves = lost(&whole, &s.metrics(from)?);
    if !leaves.is_empty() {
        reply["leaves"] = json!(leaves);
    }
    Ok(reply)
}
