//! `serve`: the tree of a named species made by an agent that only looks. The
//! server holds the target sheet, solves everything a number answers for and
//! draws; the agent reads photographs, names causes and says which rows to
//! move by degree. `docs/tree-maker.md` is how it works.
mod aims;
mod alike;
mod apart;
mod begin;
mod belief;
mod card;
mod causes;
mod fit;
mod free;
mod host;
mod keep;
mod mcp;
mod moves;
mod numbers;
mod parts;
mod record;
mod refit;
mod room;
mod solve;
mod starts;
mod sweep;
mod tint;
mod tools;
mod views;
mod words;
mod work;

use std::collections::{BTreeMap, BTreeSet};
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde_json::{json, Value};
use telperion_core::Family;

use crate::args::Args;
use crate::measure::Flat;
use crate::pictures::Tile;
use crate::reply::{refuse, Done, Stop};
use aims::Aim;
use card::Card;
use keep::Place;
use room::Room;
use starts::Start;
use sweep::Row;
use tint::Wanted;

/// How to make a tree, told by `begin` so any client's agent reads it once.
const STEPS: &str = include_str!("instructions.md");
const INSTRUCTIONS: &str = "Makes the tree of a named species. Call begin; it tells the steps.";
/// The most looks a tree gets, the first included.
const LOOKS: usize = 6;
/// The seconds after which no further look is begun, waits for the card not
/// counted: a look and `finish` still fit into five minutes.
const LATE: f64 = 190.0;
/// The seeds a tree is judged at: the first two are looked at and solved, the
/// others are only checked at the end.
const SEEDS: [u32; 4] = [1, 2, 3, 4];
/// How long the solver may take at first and after a move.
const FIRST: Duration = Duration::from_secs(16);
const AGAIN: Duration = Duration::from_secs(8);

/// A tree after a look: what `improve` steps from and `finish` writes.
struct Step {
    family: Family,
    metrics: Flat,
    /// The rows moved by hand, which the solver hardly moves.
    held: BTreeSet<String>,
    /// What it keeps of the start where no aim says otherwise.
    kept: Vec<Aim>,
    said: Value,
    set: Setting,
}

/// What a tree is grown and shown by besides its rows. Each look keeps its own,
/// so a step back to one takes all of it back.
#[derive(Clone)]
struct Setting {
    from: Vec<(String, f64)>,
    /// When it is shown in flower, a share of the year.
    flowers: Option<f64>,
    /// When its fruit hangs ripe, a share of the year.
    fruit: Option<f64>,
    /// How its bark and leaves shall look.
    wanted: Wanted,
    /// The years it is grown to.
    age: f64,
    /// Whether its trees are read without their finest twigs.
    heavy: bool,
    /// Whether the last asked for of its flowers and fruit does not show.
    barren: bool,
    /// Whether it bore nothing at all though it was asked to.
    bare: bool,
}

/// One species being made.
struct Making {
    slug: String,
    /// The folder this making writes into.
    place: Place,
    target: Value,
    photographs: Vec<Tile>,
    aims: Vec<Aim>,
    set: Setting,
    /// How thick the trunk was that its bark comes from, until the bark is
    /// fitted to its own.
    girth: Option<f64>,
    steps: Vec<Step>,
    /// The rows `causes` has told of.
    told: BTreeSet<String>,
    begun: Instant,
    /// Seconds spent in each kind of work.
    spent: BTreeMap<String, f64>,
}

/// What every agent of one server shares.
struct Shop {
    species: PathBuf,
    room: Room,
    card: Card,
    starts: Vec<Start>,
    rows: Vec<Row>,
}

/// One client: agents that share a connection each make their own species.
struct Maker<'a> {
    shop: &'a Shop,
    makings: Mutex<Option<BTreeMap<String, Arc<Mutex<Making>>>>>,
}

/// The threads a server grows on unless told otherwise.
const THREADS: u64 = 8;

/// `tune serve --species DIR [--threads N]`: joins the computer's one server
/// for these species, which it starts where there is none, until the agent
/// leaves. `--host` is that server; `--learn` only reads what each parameter
/// does to every start, draws them all and ends; `--refit SLUG|all` fits finished trees to
/// their measures again. `--tree` is one tree of a server's, in its own process.
pub fn serve(args: &Args) -> Done {
    if args.has("--tree") {
        args.only(&["--tree", "--sparing"])?;
        return apart::alone(args.has("--sparing"));
    }
    args.only(&["--species", "--threads", "--learn", "--host", "--refit"])?;
    let io = |e: std::io::Error| refuse("io", e.to_string());
    let species = args.value("--species").map(Path::new);
    let species = species.ok_or_else(|| Stop::Usage("serve needs --species DIR".into()))?;
    let species = species.canonicalize().map_err(io)?;
    let threads = args.number("--threads")?.unwrap_or(THREADS).max(1);
    // Another build of `tune` is another host.
    let build = std::env::current_exe().and_then(|exe| exe.metadata()?.modified());
    let key = format!("{:?} {}", build.map_err(io)?, species.display());
    let socket = host::socket(&starts::digest(&key));
    if !args.has("--host") && !args.has("--learn") && args.value("--refit").is_none() {
        let species = species.display().to_string();
        let all = ["serve", "--host", "--species", &species, "--threads"];
        let mut all: Vec<String> = all.map(String::from).to_vec();
        all.push(threads.to_string());
        host::carry(&socket, &all).map_err(io)?;
        return Ok(Value::Null);
    }
    let room = Room::new(threads as usize);
    let starts = starts::all(&species);
    let families: Vec<Family> = starts.iter().map(|s| s.family.clone()).collect();
    let rows = sweep::rows_of(&families);
    if args.has("--learn") {
        let folder = species.join(starts::FOLDER);
        // The small trees first, so most starts are known soon.
        let mut by_size: Vec<(f64, &Start)> = (starts.iter())
            .map(|s| {
                (
                    sweep::grown(&s.family, true).map_or(0.0, |t| sweep::nodes(&t)),
                    s,
                )
            })
            .collect();
        by_size.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, start) in &by_size {
            start.learn(&rows, &folder, &room, true)?;
        }
        // Their picture would take the first agent half a minute and much memory.
        let picture = starts::gallery(&folder, &starts);
        if let Err(why) = views::kept(&Card::new(), &starts, &picture, &room) {
            eprintln!("tune: the starts are not drawn yet: {why:?}");
        }
        return Ok(json!({"learnt": starts.len()}));
    }
    let shop = Shop {
        species,
        room,
        card: Card::new(),
        starts,
        rows,
    };
    if let Some(name) = args.value("--refit") {
        let (mut done, mut failed) = (BTreeMap::new(), BTreeMap::new());
        for slug in refit::named(&shop.species, name) {
            let told = refit::refit(&shop, &slug);
            eprintln!("tune: {slug}: {told:?}");
            match told {
                Ok(told) => done.insert(slug, told),
                Err(why) => failed.insert(slug, mcp::why(why)),
            };
        }
        return match failed.is_empty() {
            true => Ok(json!(done)),
            false => Err(refuse("refit-refused", json!(failed).to_string())),
        };
    }
    host::host(&socket, |stream| {
        let maker = Maker {
            shop: &shop,
            makings: Maker::nothing(),
        };
        let served = stream
            .try_clone()
            .and_then(|from| mcp::serve(&maker, INSTRUCTIONS, BufReader::new(from), stream));
        if let Err(why) = served {
            eprintln!("tune: an agent left: {why}");
        }
    })
    .map_err(io)?;
    Ok(Value::Null)
}
