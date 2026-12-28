//! `eval`: an iteration already made, drawn in the views asked for, and
//! measured again when another generator measured it.
use std::path::Path;

use serde_json::{json, Value};
use telperion_core::Family;

use crate::args::Args;
use crate::iterate::{device, measured, outcome, references, save, summary, unbuilt};
use crate::measure::GENERATOR;
use crate::pictures;
use crate::reply::{Done, Refusal, Stop};
use crate::session::{self, Session};
use crate::stage::{self, Stage};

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
        single => crate::sheet::image(stage.view(&stage::grown(&first)?, &first, single)?),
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
