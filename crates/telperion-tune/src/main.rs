//! `tune`: the species tuning harness. One command validates a row change
//! before anything grows, grows the tree, measures it, draws it and keeps
//! the step; the caller decides what to try next. One JSON object on stdout
//! a command; exit 0 done, 1 refused, 2 usage; progress on stderr.
mod args;
mod brief;
mod dials;
mod eval;
mod explore;
mod fit;
mod history;
mod iterate;
mod look;
mod make;
mod measure;
mod pick;
mod pictures;
mod probe;
mod promote;
mod reply;
mod rows;
mod schema;
mod search;
mod session;
mod sheet;
mod sky;
mod stage;

use std::path::{Path, PathBuf};

use serde_json::{json, Value};
use telperion_core::{params, Family};

use args::Args;
use reply::{Done, Stop};
use session::Session;

pub const USAGE: &str = "tune [--root DIR] <command>
  schema
  dials [--group G] [--session S]
  check --set PATH=V... [--session S] [--source S]
  init <session> [--brief FILE] [--family FILE] [--metrics-only] [--short]
  brief <session> [--brief FILE] [--note T] [--reply T]
  export <session> [--iter N]
  patch <session> --set PATH=V... [--from N] [--note T] [--source S] [--metrics-only]
  eval <session> [--iter N] [--views whole,bare,leaf,clay,bark,crown,strip,ages,sheet]
  log <session>
  checkout <session> N
  diff <session> A B [--metrics-only]
  probe <session> [--rows GLOB]
  sweep <session> --row PATH --steps K [--range LOW:HIGH] [--source S] [--metrics-only]
  search <session> --row PATH[=LOW:HIGH]... [--fault T] [--view V] [--shot JSON] [--photo PNG] [--aim] [--gap] [--tries N] [--show K | --offer N,N...] [--seed N] [--metrics-only]
  pick <session> CANDIDATE [--search K] [--note T] [--metrics-only]
  look <session>
  promote <session> [--dry-run]
  serve --species DIR [--threads N] [--learn]";

/// The point a command reads rows at: a session's HEAD, or the baseline
/// preset where it names no session.
fn standing(root: &Path, args: &Args) -> Result<(Family, Value), Stop> {
    match args.value("--session") {
        Some(name) => {
            let s = Session::open(root, name)?;
            let n = s.head()?;
            Ok((s.built(n)?, json!({"session": name, "iter": n})))
        }
        None => {
            let baseline = brief::baseline();
            let family = params::by_identity(baseline).expect("the baseline is a preset");
            Ok((family, json!({"preset": baseline})))
        }
    }
}

fn dials(root: &Path, args: &Args) -> Done {
    args.only(&["--group", "--session"])?;
    let (current, at) = standing(root, args)?;
    let mut reply = dials::list(args.value("--group"), &current)?;
    reply["at"] = at;
    Ok(reply)
}

fn check(root: &Path, args: &Args) -> Done {
    args.only(&["--set", "--session", "--source"])?;
    let (current, at) = standing(root, args)?;
    let cited = match args.value("--session") {
        Some(name) => Session::open(root, name)?.brief.sourced,
        None => Default::default(),
    };
    let source = args.value("--source").filter(|s| !s.trim().is_empty());
    let sourced = |path: &str| source.is_some() || cited.contains_key(path);
    let sets = args.all("--set");
    if sets.is_empty() {
        return Err(Stop::Usage("check needs --set PATH=VALUE".into()));
    }
    let changes: Vec<rows::Change> = sets
        .iter()
        .map(|set| rows::admit(set, &sourced))
        .collect::<Result<_, _>>()?;
    rows::lay(&current, &changes)?;
    let admitted: Vec<Value> = changes
        .iter()
        .map(|c| {
            let row = telperion_core::catalogue::entry(&c.path);
            let was = row.and_then(|e| e.get(&current).number());
            json!({"path": c.path, "value": c.wire(), "was": was})
        })
        .collect();
    Ok(json!({"admitted": admitted, "at": at}))
}

fn run(words: impl Iterator<Item = String>) -> Done {
    let mut args = Args::parse(words)?;
    let root = match args.take("--root") {
        Some(root) => PathBuf::from(root),
        None => Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."),
    };
    // Every path a reply states is told from the root as the system names it.
    let root = std::fs::canonicalize(&root).unwrap_or(root);
    if args.positional.is_empty() {
        return Err(Stop::Usage("no command".into()));
    }
    let command = args.positional.remove(0);
    match command.as_str() {
        "schema" => args.only(&[]).map(|()| schema::schema()),
        "dials" => dials(&root, &args),
        "check" => check(&root, &args),
        "init" => iterate::init(&root, &args),
        "brief" => fit::amend(&root, &args),
        "export" => fit::export(&root, &args),
        "patch" => iterate::patch(&root, &args),
        "eval" => eval::eval(&root, &args),
        "log" => history::log(&root, &args),
        "checkout" => history::checkout(&root, &args),
        "diff" => history::diff(&root, &args),
        "probe" => probe::probe(&root, &args),
        "sweep" => explore::sweep(&root, &args),
        "search" => search::search(&root, &args),
        "pick" => pick::pick(&root, &args),
        "look" => look::look(&root, &args),
        "promote" => promote::promote(&root, &args),
        "serve" => make::serve(&args),
        unknown => Err(Stop::Usage(format!("there is no command {unknown}"))),
    }
}

fn main() {
    let done = std::panic::catch_unwind(|| run(std::env::args().skip(1))).unwrap_or_else(|_| {
        let why = "tune stopped on a fault of its own; stderr carries it";
        Err(reply::refuse("internal", why))
    });
    // A server has spoken its own protocol, and its client is gone.
    if matches!(done, Ok(Value::Null)) {
        return;
    }
    let (reply, code) = reply::answer(done);
    println!("{reply}");
    std::process::exit(code);
}
