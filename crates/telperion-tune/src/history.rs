//! `log`, `checkout` and `diff`: what a session did, which iteration it
//! stands on, and what separates two of them.
use std::path::Path;

use serde_json::{json, Value};
use telperion_core::catalogue;

use crate::args::Args;
use crate::iterate::moved;
use crate::measure::GENERATOR;
use crate::pictures;
use crate::reply::{refuse, Done, Stop};
use crate::session::Session;
use crate::stage::Stage;

pub fn log(root: &Path, args: &Args) -> Done {
    args.only(&[])?;
    let s = Session::open(root, args.at(0, "<session>")?)?;
    Ok(json!({
        "session": s.name, "head": s.head()?, "generator": GENERATOR, "entries": s.ledger()?,
    }))
}

/// The iteration number at positional `index`.
fn number(args: &Args, index: usize, what: &str) -> Result<u64, Stop> {
    let text = args.at(index, what)?;
    text.parse()
        .map_err(|_| Stop::Usage(format!("{what} is an iteration number, not {text}")))
}

pub fn checkout(root: &Path, args: &Args) -> Done {
    args.only(&[])?;
    let s = Session::open(root, args.at(0, "<session>")?)?;
    let n = s.named(Some(number(args, 1, "<N>")?))?;
    s.built(n)?;
    let was = s.head()?;
    s.set_head(n)?;
    s.record(json!({"event": "checkout", "iter": n, "was": was}))?;
    Ok(json!({"session": s.name, "head": n, "was": was}))
}

pub fn diff(root: &Path, args: &Args) -> Done {
    args.only(&["--metrics-only"])?;
    let s = Session::open(root, args.at(0, "<session>")?)?;
    let a = s.named(Some(number(args, 1, "<A>")?))?;
    let b = s.named(Some(number(args, 2, "<B>")?))?;
    let mut stage = match args.has("--metrics-only") {
        true => None,
        false => Some(Stage::open()?),
    };
    let (from, to) = (s.point(a)?, s.point(b)?);
    let mut rows = json!({});
    for entry in catalogue::entries() {
        let (was, now) = (entry.get(&from).number(), entry.get(&to).number());
        if was != now {
            rows[entry.path()] = json!([was, now]);
        }
    }
    let mut reply = json!({
        "session": s.name, "a": a, "b": b, "rows": rows,
        "metrics": moved(&s.metrics(a)?, &s.metrics(b)?),
    });
    if let Some(stage) = &mut stage {
        let seed = s.brief.seeds[0];
        let pair = [
            (
                format!("iteration {a}"),
                pictures::seeded(&s.built(a)?, seed),
            ),
            (
                format!("iteration {b}"),
                pictures::seeded(&s.built(b)?, seed),
            ),
        ];
        let path = s.iter(b).join(format!("diff-{a}.png"));
        let image = pictures::row(pictures::lineup(stage, &pair)?);
        crate::sheet::write(&image, &path).map_err(|why| refuse("io", why))?;
        reply["image"] = json!(path.display().to_string());
    }
    Ok(reply)
}

/// The rows by which `to` differs from `from`, as the partial wire object
/// that lays one over the other.
pub fn overlay(from: &telperion_core::Family, to: &telperion_core::Family) -> Value {
    let mut wire = json!({});
    for entry in catalogue::entries() {
        let now = entry.get(to).encode();
        if entry.get(from).encode() != now {
            let mut slot = &mut wire;
            for key in entry.path()[1..].split('/') {
                slot = &mut slot[key];
            }
            *slot = now;
        }
    }
    wire
}
