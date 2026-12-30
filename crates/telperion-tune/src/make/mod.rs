//! `serve`: the tree of a named species made by an agent that only looks. The
//! server holds the target sheet, solves everything a number answers for and
//! draws; the agent reads photographs, names causes and says which rows to
//! move by degree. `docs/tree-maker.md` is how it works.
mod apart;
mod begin;
mod card;
mod hands;
mod host;
mod keep;
mod mcp;
mod refit;
mod room;
mod shelf;
mod views;

use std::collections::BTreeMap;
use std::io::BufReader;
use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};

use pollster::block_on;
use serde_json::{json, Value};
use telperion_maker::starts::{self, Start};
use telperion_maker::{builds, sweep, tools, Answer, Maker, Making, Shelf};

use crate::args::Args;
use crate::reply::{refuse, Done, Stop};
use crate::session::write_json;
use card::Card;
use hands::Shop;
use keep::Place;
use room::Room;

const INSTRUCTIONS: &str = "Makes the tree of a named species. Call begin; it tells the steps.";

/// One species being made, the folder it is written into, and the starts as
/// they stood when it was begun.
struct Held {
    making: Making,
    place: Place,
    shelf: Arc<Shelf>,
}

/// One client: agents that share a connection each make their own species.
struct Client<'a> {
    shop: &'a Shop,
    makings: Mutex<Option<BTreeMap<String, Arc<Mutex<Held>>>>>,
}

impl Shop {
    fn maker<'a>(&'a self, shelf: &'a Shelf) -> Maker<'a, Shop> {
        Maker { shelf, hands: self }
    }
}

impl Held {
    /// Logs the seconds each kind of work took since `before`.
    fn log(&self, before: &BTreeMap<String, f64>) {
        for (work, all) in &self.making.spent {
            let took = all - before.get(work).unwrap_or(&0.0);
            if took > 0.0 {
                eprintln!("tune: {} {work} {took:.1} s", self.making.slug);
            }
        }
    }

    /// Writes the sheet of the last look.
    fn drawn(&self, look: &Answer) -> Result<(), Stop> {
        let name = format!("look-{}.jpg", self.making.steps.len());
        let at = self.place.at.join(name);
        let sheet = look.pictures.last().expect("a look is drawn");
        std::fs::write(&at, sheet).map_err(|e| refuse("io", format!("{}: {e}", at.display())))
    }

    /// Writes the recipe and the record, and says what was found.
    fn finish(&mut self, shop: &Shop, args: &Value, looked: bool) -> Result<String, Stop> {
        let recipe = self.place.at.join("family.json");
        let written = recipe.display().to_string();
        let (maker, before) = (shop.maker(&self.shelf), self.making.spent.clone());
        let done = maker.finish(&mut self.making, args, looked, &written);
        let done = block_on(done);
        self.log(&before);
        let done = done?;
        write_json(&recipe, &done.recipe)?;
        write_json(&self.place.at.join(keep::RECORD), &done.record)?;
        Ok(done.answer)
    }
}

/// Refuses the build of the species' own earlier tree: each is made new from
/// its sheet and photographs. Its bark, leaves or flowers may be taken.
fn anew(making: &Making, args: &Value) -> Result<(), Stop> {
    let own = &making.slug;
    let from = builds(&making.target, args).unwrap_or_default();
    if from.iter().any(|(id, _)| id == own) {
        let why = format!("{own} is made new, so name another build in `from`");
        return Err(refuse("own-tree", why));
    }
    Ok(())
}

impl mcp::Tools for Client<'_> {
    fn list(&self) -> Value {
        tools::list()
    }

    fn gone(&self) {
        self.leave();
    }

    type Held = Arc<Mutex<Held>>;

    fn held(&self, args: &Value) -> Option<Self::Held> {
        self.held(args)
    }

    fn call(&self, name: &str, args: &Value, held: Option<Self::Held>) -> Result<Answer, Stop> {
        if name == "begin" {
            // It takes the tree up from where it is kept, once nobody holds it.
            drop(held);
            return self.begin(args);
        }
        if name == "finish" {
            return self.finishing(args, held);
        }
        let held = self.making(args, held)?;
        let held = &mut held.lock().unwrap_or_else(PoisonError::into_inner);
        let (shelf, before) = (held.shelf.clone(), held.making.spent.clone());
        let maker = self.shop.maker(&shelf);
        let look = match name {
            "start" => {
                anew(&held.making, args)?;
                block_on(maker.start(&mut held.making, args))
            }
            "improve" => block_on(maker.improve(&mut held.making, args)),
            "causes" => return maker.causes(&mut held.making, args),
            unknown => return Err(Stop::Usage(format!("there is no tool {unknown}"))),
        };
        held.log(&before);
        let look = look?;
        if let Err(why) = held.drawn(&look) {
            // A look nobody can be shown is none.
            held.making.steps.pop();
            return Err(why);
        }
        keep::write(held)?;
        Ok(look)
    }
}

/// The threads a server grows on unless told otherwise.
const THREADS: u64 = 8;

/// `tune serve --species DIR [--threads N]`: joins the computer's one server
/// for these species, which it starts where there is none, until the agent
/// leaves. `--host` is that server; `--learn` only reads what each parameter
/// does to every start, draws them all and ends; `--refit SLUG|all` fits finished trees to
/// their measures again; `--ship DIR` writes the starts for the website to `DIR`,
/// with `--learn` once they are read anew.
/// `--tree` is one tree of a server's, in its own process.
pub fn serve(args: &Args) -> Done {
    if args.has("--tree") {
        args.only(&["--tree", "--sparing"])?;
        return apart::alone(args.has("--sparing"));
    }
    args.only(&[
        "--species",
        "--threads",
        "--learn",
        "--host",
        "--refit",
        "--ship",
    ])?;
    let io = |e: std::io::Error| refuse("io", e.to_string());
    let species = args.value("--species").map(Path::new);
    let species = species.ok_or_else(|| Stop::Usage("serve needs --species DIR".into()))?;
    let species = species.canonicalize().map_err(io)?;
    let ship = |shelf: &Shelf| match args.value("--ship") {
        Some(to) => shelf::ship(shelf, &species.join(shelf::FOLDER), Path::new(to)),
        None => Ok(0),
    };
    if args.value("--ship").is_some() && !args.has("--learn") {
        return Ok(json!({"shipped": ship(&shelf::of(&species))?}));
    }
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
    if args.has("--learn") {
        let shelf = shelf::of(&species);
        let (folder, starts) = (species.join(shelf::FOLDER), &shelf.starts);
        // The small trees first, so most starts are known soon.
        let size = |s: &Start| apart::grown(&s.family, true).map_or(0.0, |t| sweep::nodes(&t));
        let mut by_size: Vec<(f64, &Start)> = starts.iter().map(|s| (size(s), s)).collect();
        by_size.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, start) in &by_size {
            shelf::learn(start, &shelf.rows, &folder, &room, true)?;
        }
        // Their picture would take the first agent half a minute and much memory.
        let picture = shelf::gallery(&folder, starts);
        if let Err(why) = views::kept(&Card::new(), starts, &picture, &room) {
            eprintln!("tune: the starts are not drawn yet: {why:?}");
        }
        let mut told = json!({"learnt": starts.len()});
        if args.has("--ship") {
            told["shipped"] = json!(ship(&shelf)?);
        }
        return Ok(told);
    }
    let shop = Shop {
        starts: shelf::Live::new(&species),
        species,
        room,
        card: Card::new(),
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
        let client = Client {
            shop: &shop,
            makings: Client::nothing(),
        };
        let served = stream
            .try_clone()
            .and_then(|from| mcp::serve(&client, INSTRUCTIONS, BufReader::new(from), stream));
        if let Err(why) = served {
            eprintln!("tune: an agent left: {why}");
        }
    })
    .map_err(io)?;
    Ok(Value::Null)
}

#[cfg(test)]
mod tests {
    use super::{anew, Making};
    use serde_json::json;

    #[test]
    fn a_species_takes_no_build_from_its_own_earlier_tree() {
        let sheet = json!({"start": "english-yew"});
        let yew = Making::new("english-yew", sheet, Vec::new(), 0.0);
        let refused = |args| anew(&yew, &args).is_err();
        assert!(refused(json!({"from": {"english-yew": 1.0}})));
        assert!(refused(
            json!({"from": {"norway-spruce": 0.7, "english-yew": 0.3}})
        ));
        for nothing in [
            json!({}),
            json!({"from": {}}),
            json!({"from": {"norway-spruce": "all"}}),
        ] {
            assert!(refused(nothing), "the sheet suggests it");
        }
        let other = json!({"from": {"norway-spruce": 1.0}, "bark": "english-yew"});
        assert!(!refused(other), "its bark may be taken");
    }
}
