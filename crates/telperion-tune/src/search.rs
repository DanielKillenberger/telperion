//! `search`: several rows tried together at every seed, without a model; and
//! `pick`, which makes one of its candidates the next iteration. The search
//! itself is the core example's (`species_search`): this file gives it the
//! session, the threads, the pictures and the record. What a caller reads is
//! short; every try is in `search/<k>/search.json`.
use std::path::Path;

use serde_json::{json, Map, Value};
use telperion_core::{catalogue::Entry, Family};
use telperion_render::Shot;

use crate::args::Args;
use crate::explore::{each, head, range, reach};
use crate::iterate::{self, device, references, save};
use crate::measure::{self, species_search};
use crate::pictures::{self, Look, Looks};
use crate::reply::{refuse, Done, Refusal, Stop};
use crate::rows::{self, Change};
use crate::session::{self, Session};
use crate::sheet;
use crate::stage;
use species_search::{nearest, Search, Span};

/// The most candidates a sheet carries, and how many it does unasked.
const MOST: u64 = 8;
const UNASKED: u64 = 6;
/// How many tries for each candidate stand in question when targets decide.
const POOL: usize = 4;

/// One row the search moves.
struct Moved {
    entry: Entry,
    kind: telperion_core::catalogue::Kind,
    span: Span,
}

/// `PATH` or `PATH=LOW:HIGH` as a row the search may move from `today`.
fn row(text: &str, today: &Family) -> Result<Moved, Stop> {
    let (path, stated) = match text.split_once('=') {
        Some((path, ends)) => (path, Some(range(ends)?)),
        None => (text, None),
    };
    if path.starts_with(rows::GUARDED) {
        let why = format!("{path} is a measured fact of the species; a search never moves it");
        return Err(Refusal::new("unsourced", why).at(path).into());
    }
    let (entry, limits, kind) = rows::settable(path)?;
    let Some(at) = entry.get(today).number() else {
        let why = format!("{path} holds no value here; patch it to one first");
        return Err(Refusal::new("unset", why).at(path).into());
    };
    let [low, high] = reach(entry, kind, stated)?;
    if !limits.admits(low) || !limits.admits(high) {
        let why = format!("{low} to {high} leaves the bounds of {path}");
        return Err(Refusal::new("out-of-bounds", why)
            .at(path)
            .admits(rows::bounds(limits))
            .into());
    }
    let span = Span {
        low,
        high,
        whole: kind.whole() || kind == telperion_core::catalogue::Kind::Switch,
        today: at,
    };
    Ok(Moved { entry, kind, span })
}

/// The rows a point moves from today, as changes to lay.
fn changes(rows: &[Moved], at: &[f64]) -> Vec<Change> {
    (rows.iter().zip(at))
        .filter(|(row, value)| row.span.today != **value)
        .map(|(row, value)| Change {
            path: row.entry.path().to_string(),
            kind: row.kind,
            value: Some(*value),
        })
        .collect()
}

fn set(changes: &[Change]) -> Value {
    Value::Object(changes.iter().map(|c| (c.path.clone(), c.wire())).collect())
}

/// `v` to three digits, for a caller to read; the record keeps it whole.
fn short(v: &Value) -> Value {
    match v {
        Value::Number(n) if n.is_f64() => {
            let rounded = format!("{:.2e}", n.as_f64().unwrap_or_default());
            json!(rounded.parse::<f64>().unwrap_or_default())
        }
        Value::Object(m) => Value::Object(m.iter().map(|(k, v)| (k.clone(), short(v))).collect()),
        other => other.clone(),
    }
}

/// The targets a tree leaves that today's meets.
fn lost(metrics: &Value, today: &Value) -> Vec<String> {
    let inside = |m: &Value, name: &str| m["targets"][name]["status"] == "inside";
    let names = today["targets"].as_object().into_iter().flatten();
    (names.map(|(name, _)| name.clone()))
        .filter(|name| inside(today, name) && !inside(metrics, name))
        .collect()
}

/// Each target metric of a tree in the targets' order: its value, and the
/// side of the range it stands on when outside.
fn beside(metrics: &Value) -> Value {
    let targets = metrics["targets"].as_object().into_iter().flatten();
    let told = targets.map(|(_, target)| {
        let value = short(&target["value"]);
        match target["status"].as_str().unwrap_or_default() {
            "inside" => value,
            side => json!(format!("{value} {side}")),
        }
    });
    Value::Array(told.collect())
}

/// The targets as a reply heads its columns with them.
pub fn heads(s: &Session) -> Value {
    let head = |(name, [low, high]): (&String, &[f64; 2])| format!("{name} {low}..{high}");
    json!(s.brief.targets.iter().map(head).collect::<Vec<_>>())
}

/// What a caller has to read of an iteration: where it stands against the
/// brief, and its sheet. The rest is in its folder.
pub fn brief_of(s: &Session, whole: &Value) -> Value {
    json!({"session": s.name, "iter": whole["iter"], "targets": heads(s),
        "is": beside(whole), "sheet": whole["images"]["sheet"]})
}

/// The tries `N,N,...` names, to be shown in that order.
fn offer(text: &str, count: usize) -> Result<Vec<usize>, Stop> {
    let tries: Option<Vec<usize>> = text.split(',').map(|n| n.trim().parse().ok()).collect();
    tries
        .filter(|all| all.len() <= MOST as usize && all.iter().all(|n| *n < count))
        .ok_or_else(|| {
            let why = format!("--offer wants up to {MOST} tries below {count}, as 0,7,12");
            Stop::Usage(why)
        })
}

/// The targets no try came inside of.
fn never(tries: &[Value], s: &Session) -> Vec<String> {
    let reached = |name: &str| (tries.iter()).any(|t| t["targets"][name]["status"] == "inside");
    (s.brief.targets.keys().filter(|name| !reached(name)))
        .cloned()
        .collect()
}

pub fn search(root: &Path, args: &Args) -> Done {
    args.only(&[
        "--row",
        "--shot",
        "--view",
        "--photo",
        "--fault",
        "--tries",
        "--show",
        "--offer",
        "--seed",
        "--aim",
        "--gap",
        "--metrics-only",
    ])?;
    let s = Session::open(root, args.at(0, "<session>")?)?;
    let view = args.value("--view").unwrap_or("whole");
    if !stage::SINGLE.contains(&view) {
        return Err(
            Refusal::new("unknown-view", format!("there is no view {view}"))
                .admits(json!(stage::SINGLE))
                .into(),
        );
    }
    let shot = args.value("--shot").map(Shot::parse).transpose();
    let look = Look {
        view: view.to_string(),
        shot: shot.map_err(|why| Refusal::new("bad-shot", why.to_string()))?,
    };
    let aim = args.has("--aim");
    if aim && s.brief.targets.is_empty() {
        return Err(refuse(
            "no-targets",
            "--aim needs targets in the session's brief",
        ));
    }
    let show = args.number("--show")?.unwrap_or(UNASKED);
    if !(1..=MOST).contains(&show) {
        return Err(Stop::Usage(format!("--show wants 1 to {MOST}")));
    }
    let (n, family, today) = head(&s)?;
    let rows: Vec<Moved> = (args.all("--row").into_iter())
        .map(|text| row(text, &family))
        .collect::<Result<_, _>>()?;
    if rows.is_empty() {
        return Err(Stop::Usage("search needs --row PATH[=LOW:HIGH]".into()));
    }
    let photo = match args.value("--photo") {
        Some(path) => Some(sheet::read(Path::new(path)).map_err(|why| {
            Refusal::new("bad-reference", format!("{path}: {why}")).admits("png")
        })?),
        None => references(&s)?.into_iter().next(),
    };
    let mut stage = device(args.has("--metrics-only"))?;
    let seed = args.number("--seed")?.unwrap_or(1);
    let plan = Search::new(rows.iter().map(|r| r.span.clone()).collect(), seed);
    let asked = args
        .number("--tries")?
        .unwrap_or(if aim { 200 } else { 24 });
    let count = (asked as usize).max(plan.alone().len());
    eprintln!("tune: searching {} rows over {count} tries", rows.len());

    let offered = args.value("--offer").map(|text| offer(text, count));
    let offered = offered.transpose()?;
    let points: Vec<Vec<Change>> = (0..count).map(|i| changes(&rows, &plan.point(i))).collect();
    let grown = |point: &Vec<Change>| -> Result<Value, String> {
        let point = rows::lay(&family, point).map_err(|r| r.message)?;
        let seeds = measure::seeds(&point, &s.brief.seeds)?;
        Ok(measure::measured(&seeds, family.age, &s.brief.targets))
    };
    let mut tries: Vec<Value> = each(&points, |point| {
        grown(point).unwrap_or_else(|why| measure::refused(&why, family.age))
    });
    let misses: Vec<Option<f64>> = tries.iter().map(|t| t["distance"].as_f64()).collect();
    let refused = misses.iter().filter(|m| m.is_none()).count();

    let gone = |i: &&usize| misses[**i].is_none();
    if let Some(i) = offered.iter().flatten().find(gone) {
        return Err(refuse("build-refused", format!("try {i} did not grow")));
    }

    let lead = s.brief.seeds[0];
    let tree = |i: usize| -> Result<Family, Stop> {
        Ok(pictures::seeded(&rows::lay(&family, &points[i])?, lead))
    };
    let first = pictures::seeded(&family, lead);
    let mut looks = match &mut stage {
        Some(stage) => Some(Looks::new(stage, &look, &first)?),
        None => None,
    };
    // Unless targets decide, a tree that loses none it meets today goes first.
    let grew = (0..count).filter(|i| misses[*i].is_some());
    let (keeps, loses) = grew.partition(|i| lost(&tries[*i], &today).is_empty());
    let pools = match aim {
        true => vec![nearest(&misses, show as usize * POOL)],
        false => vec![keeps, loses],
    };
    let shape = |t: &Value| -> Vec<Value> {
        let seeds = t["seeds"].as_object().into_iter().flatten();
        seeds.map(|(_, m)| m["geometry"].clone()).collect()
    };
    // The choice comes in as data where something else has made it.
    let (mut chosen, alike) = match offered {
        Some(offered) => (offered, 0),
        None => plan.choose(&pools, aim, show as usize, |i, taken| {
            match (&mut looks, &mut stage) {
                (Some(looks), Some(stage)) => looks.alike(stage, i, &tree(i)?, taken),
                // With no picture, two trees of one shape are one tree.
                _ => Ok::<bool, Stop>(
                    shape(&tries[i]) == shape(&today)
                        || taken.iter().any(|&t| shape(&tries[t]) == shape(&tries[i])),
                ),
            }
        })?,
    };
    // Numbered along the first row, so a sheet of one row reads in order;
    // where targets decide, the nearest is number 1.
    if !aim && args.value("--offer").is_none() {
        let points: Vec<Vec<f64>> = (0..count).map(|i| plan.point(i)).collect();
        chosen.sort_by(|a, b| points[*a][0].total_cmp(&points[*b][0]));
    }

    let k = s.next_in("search");
    let dir = s.dir.join("search").join(k.to_string());
    let candidates: Vec<Value> = (chosen.iter().enumerate())
        .map(|(at, &i)| {
            let at_rows = plan.point(i);
            let values = at_rows.iter().map(|v| short(&json!(v)));
            let mut told = json!({"n": at + 1, "set": values.collect::<Vec<_>>(),
                "is": beside(&tries[i])});
            let leaves = lost(&tries[i], &today);
            if !leaves.is_empty() {
                told["leaves"] = json!(leaves);
            }
            told
        })
        .collect();
    let mut reply = json!({
        "session": s.name, "search": k, "from": n, "tried": count, "refused": refused,
        "alike": alike, "rows": rows.iter().map(|r| r.entry.path()).collect::<Vec<_>>(), "targets": heads(&s),
        "today": {"set": rows.iter().map(|r| short(&json!(r.span.today))).collect::<Vec<_>>(),
            "is": beside(&today)},
        "candidates": candidates,
    });
    if let Some(stage) = &mut stage {
        let mut trees = vec![("today".to_string(), first)];
        for (at, &i) in chosen.iter().enumerate() {
            trees.push(((at + 1).to_string(), tree(i)?));
        }
        let image = pictures::candidates(stage, photo.as_ref(), &trees, &look)?;
        reply["sheet"] = json!(save(&image, &dir.join("sheet.png"))?);
    }
    for (try_, point) in tries.iter_mut().zip(&points) {
        try_["set"] = set(point);
    }
    if aim && !misses.contains(&Some(0.0)) {
        reply["unmet"] = json!(never(&tries, &s));
    }
    if args.has("--gap") {
        reply["gap"] = gap(&s, n, &family, &plan, &points, &tries, &mut stage)?;
    }
    let ranges: Map<String, Value> = (rows.iter())
        .map(|r| (r.entry.path().to_string(), json!([r.span.low, r.span.high])))
        .collect();
    // The seeds' whole measurements would be megabytes; the mean and the
    // shape are what a reader of the record asks for.
    for try_ in &mut tries {
        try_["geometry"] = json!(shape(try_));
        try_.as_object_mut().map(|t| t.remove("seeds"));
    }
    let record = json!({
        "from": n, "rows": ranges, "seed": seed, "view": view, "aim": aim,
        "fault": args.value("--fault"), "photo": args.value("--photo"),
        "candidates": chosen, "tries": tries,
    });
    session::write_json(&dir.join("search.json"), &record)?;
    s.record(
        json!({"event": "search", "iter": n, "search": k, "rows": ranges,
        "note": args.value("--fault"), "tried": count, "refused": refused}),
    )?;
    Ok(reply)
}

/// The tries that moved one row alone, kept as iterations: the proof
/// `scripts/tree-check/gap.py` reads. The ends are drawn; HEAD stays.
fn gap(
    s: &Session,
    from: u64,
    family: &Family,
    plan: &Search,
    points: &[Vec<Change>],
    tries: &[Value],
    stage: &mut Option<stage::Stage>,
) -> Done {
    let mut rows: Vec<Value> = Vec::new();
    for (i, point) in points.iter().take(plan.alone().len()).enumerate() {
        let path = &point[0].path;
        let drawn = if plan.at_end(i) { stage.as_mut() } else { None };
        let n = iterate::record(s, from, family, point, &tries[i], drawn)?;
        match rows.last_mut().filter(|r| r["row"] == json!(path)) {
            Some(row) => row["tries"]
                .as_array_mut()
                .expect("the row's tries")
                .push(json!(n)),
            None => rows.push(json!({"row": path, "tries": [n]})),
        }
    }
    Ok(json!({"session": s.name, "from": from, "rows": rows}))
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
    let moved = made["tries"][i]["set"].as_object().into_iter().flatten();
    let changes: Vec<Change> = moved
        .map(|(path, value)| rows::admit(&format!("{path}={value}"), &|_| false))
        .collect::<Result<_, _>>()?;
    let from = made["from"].as_u64().unwrap_or_default();
    let mut stage = device(args.has("--metrics-only"))?;
    let note = args.value("--note").map(str::to_string);
    let note = note.or_else(|| made["fault"].as_str().map(|f| format!("search {k}: {f}")));
    let whole = iterate::step(&s, from, &changes, note.as_deref(), None, &mut stage)?;
    let mut reply = brief_of(&s, &whole);
    reply["parent"] = json!(from);
    reply["set"] = short(&whole["set"]);
    let leaves = lost(&whole, &s.metrics(from)?);
    if !leaves.is_empty() {
        reply["leaves"] = json!(leaves);
    }
    Ok(reply)
}
