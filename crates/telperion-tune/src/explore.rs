//! `sweep`: one row walked from this point, measured at every value and
//! drawn as a strip, without making an iteration; and what `probe` shares
//! with it.
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

use serde_json::{json, Value};
use telperion_core::{
    catalogue::{Entry, Kind},
    Family,
};

use crate::args::Args;
use crate::dials;
use crate::measure::{self, GENERATOR};
use crate::pictures;
use crate::reply::{refuse, Done, Refusal, Stop};
use crate::rows::{self, Change};
use crate::seeds;
use crate::session::Session;
use crate::stage::Stage;

/// `work` over every item on as many threads as the machine offers, the
/// answers in the items' order.
pub fn each<T: Sync, R: Send>(items: &[T], work: impl Fn(&T) -> R + Sync) -> Vec<R> {
    each_on(
        std::thread::available_parallelism().map_or(1, |n| n.get()),
        items,
        work,
    )
}

/// `each` on `threads` threads.
pub fn each_on<T: Sync, R: Send>(
    threads: usize,
    items: &[T],
    work: impl Fn(&T) -> R + Sync,
) -> Vec<R> {
    let (next, done) = (AtomicUsize::new(0), Mutex::new(Vec::new()));
    std::thread::scope(|scope| {
        for _ in 0..threads.min(items.len()) {
            scope.spawn(|| loop {
                let index = next.fetch_add(1, Ordering::Relaxed);
                let Some(item) = items.get(index) else { break };
                let answer = work(item);
                done.lock()
                    .expect("no worker panics holding it")
                    .push((index, answer));
            });
        }
    });
    let mut done = done.into_inner().expect("no worker panics holding it");
    done.sort_by_key(|(index, _)| *index);
    done.into_iter().map(|(_, answer)| answer).collect()
}

/// A session's HEAD as a tree to explore from; its metrics must be this
/// generator's, or a step would be compared against another build's tree.
pub fn head(s: &Session) -> Result<(u64, Family, Value), Stop> {
    let n = s.head()?;
    let family = s.built(n)?;
    let metrics = s.metrics(n)?;
    if metrics["generator"] != GENERATOR {
        let why = format!(
            "iteration {n} was measured by another generator; `tune eval {}` measures it again",
            s.name
        );
        return Err(refuse("stale", why));
    }
    Ok((n, family, metrics))
}

/// `LOW:HIGH` as a range.
pub fn range(text: &str) -> Result<[f64; 2], Stop> {
    let ends = text
        .split_once(':')
        .and_then(|(l, h)| l.parse().ok().zip(h.parse().ok()));
    match ends {
        Some((low, high)) if low < high => Ok([low, high]),
        _ => Err(Stop::Usage(format!("--range wants LOW:HIGH, not {text}"))),
    }
}

/// Where a row is walked: across the stated range, else the shipped
/// presets' span, else the row's bounds; a switch over its two sides.
pub fn reach(entry: Entry, kind: Kind, stated: Option<[f64; 2]>) -> Result<[f64; 2], Stop> {
    if kind == Kind::Switch {
        return Ok([0.0, 1.0]);
    }
    let b = entry.info().bounds;
    let span = dials::span(entry, &dials::shipped()).filter(|[low, high]| low < high);
    let bounded = rows::end(b.low)
        .zip(rows::end(b.high))
        .map(|(low, high)| [low, high]);
    stated.or(span).or(bounded).ok_or_else(|| {
        let why = format!(
            "{} has no span among the shipped presets and no finite bounds",
            entry.path()
        );
        Stop::from(
            Refusal::new("no-range", why)
                .at(entry.path())
                .admits("a stated LOW:HIGH"),
        )
    })
}

/// The values a sweep of `steps` visits on a row.
fn visited(
    entry: Entry,
    kind: Kind,
    steps: u64,
    stated: Option<[f64; 2]>,
) -> Result<Vec<f64>, Stop> {
    let [low, high] = reach(entry, kind, stated)?;
    if kind == Kind::Switch {
        return Ok(vec![low, high]);
    }
    let mut values: Vec<f64> = (0..steps)
        .map(|i| i as f64 / (steps - 1) as f64)
        // Written so that it ends on the range's own two ends.
        .map(|t| low * (1.0 - t) + high * t)
        .map(|v| if kind.whole() { v.round() } else { v })
        .collect();
    values.dedup();
    Ok(values)
}

pub fn sweep(root: &Path, args: &Args) -> Done {
    args.only(&["--row", "--steps", "--range", "--source", "--metrics-only"])?;
    let s = Session::open(root, args.at(0, "<session>")?)?;
    let path = args
        .value("--row")
        .ok_or_else(|| Stop::Usage("sweep needs --row PATH".into()))?;
    let steps = args.number("--steps")?.filter(|k| *k >= 2);
    let steps = steps.ok_or_else(|| Stop::Usage("sweep needs --steps K, two or more".into()))?;
    let stated = args.value("--range").map(range).transpose()?;
    let (n, family, _) = head(&s)?;
    let (entry, _, kind) = rows::settable(path)?;
    let cited = args.value("--source").is_some_and(|s| !s.trim().is_empty())
        || s.brief.sourced.contains_key(path);
    if path.starts_with(rows::GUARDED) && !cited {
        return Err(rows::unsourced(path).into());
    }
    let values = visited(entry, kind, steps, stated)?;
    let mut stage = match args.has("--metrics-only") {
        true => None,
        false => Some(Stage::open()?),
    };
    eprintln!("tune: sweeping {path} over {} values", values.len());
    let points: Vec<(f64, Result<Family, Refusal>)> = values
        .iter()
        .map(|&value| {
            (
                value,
                rows::lay(
                    &family,
                    &[Change {
                        path: path.to_string(),
                        kind,
                        value: Some(value),
                    }],
                ),
            )
        })
        .collect();
    let measured = each(&points, |(value, point)| {
        let seeds = point.as_ref().map_err(|r| r.message.clone());
        match seeds.and_then(|p| seeds::measured(p, &s.brief.seeds)) {
            Ok(seeds) => {
                let m = measure::measured(&seeds, family.age, &s.brief.targets);
                json!({"value": value, "metrics": m["mean"], "targets": m["targets"],
                    "distance": m["distance"], "met": m["met"]})
            }
            Err(why) => json!({"value": value, "refused": why}),
        }
    });
    let mut reply = json!({"session": s.name, "iter": n, "row": path, "values": measured});
    if let Some(stage) = &mut stage {
        let seed = s.brief.seeds[0];
        // A value that was refused, as a point or as a build, is no tree.
        let built = |at: usize| reply["values"][at]["refused"].is_null();
        let trees: Vec<(String, Family)> = (points.into_iter().enumerate())
            .filter(|(at, _)| built(*at))
            .filter_map(|(_, (value, point))| {
                Some((
                    format!("{path} = {value}"),
                    pictures::seeded(&point.ok()?, seed),
                ))
            })
            .collect();
        if !trees.is_empty() {
            let file = s
                .dir
                .join("sweep")
                .join(format!("{}.png", path[1..].replace('/', "-")));
            let image = pictures::row(pictures::lineup(stage, &trees)?);
            crate::sheet::write(&image, &file).map_err(|why| refuse("io", why))?;
            reply["image"] = json!(file.display().to_string());
        }
    }
    Ok(reply)
}
