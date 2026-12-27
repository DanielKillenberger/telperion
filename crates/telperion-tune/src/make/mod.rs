//! `serve`: the tree of a named species made by an agent that only looks. The
//! server holds the target sheet, solves everything a number answers for and
//! draws; the agent reads photographs, names causes and says which rows to
//! move by degree. `docs/tree-maker.md` is how it works.
mod aims;
mod causes;
mod host;
mod mcp;
mod moves;
mod parts;
mod record;
mod room;
mod solve;
mod starts;
mod tint;
mod views;

use std::collections::{BTreeMap, BTreeSet};
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use serde_json::{json, Value};
use telperion_core::Family;

use crate::args::Args;
use crate::measure::Flat;
use crate::pictures::{seeded, Tile};
use crate::reply::{refuse, Done, Stop};
use crate::session::read_json;
use crate::stage::Stage;
use aims::{Aim, SEEN};
use mcp::{Answer, Tools};
use moves::Move;
use parts::Part;
use room::Room;
use solve::{Row, Sweep};
use starts::Start;

/// How to make a tree, told by `begin` so any client's agent reads it once.
const STEPS: &str = include_str!("instructions.md");
const INSTRUCTIONS: &str = "Makes the tree of a named species. Call begin; it tells the steps.";
/// The most looks a tree gets, the first included.
const LOOKS: usize = 6;
/// The seeds a tree is judged at: the first two are looked at and solved, the
/// others are only checked at the end.
const SEEDS: [u32; 4] = [1, 2, 3, 4];
/// How long the solver may take at first and after a move.
const FIRST: Duration = Duration::from_secs(12);
const AGAIN: Duration = Duration::from_secs(6);

/// A tree after a look: what `improve` steps from and `finish` writes.
struct Step {
    family: Family,
    metrics: Flat,
    /// The rows moved by hand, which the solver leaves alone.
    held: BTreeSet<String>,
    /// What it keeps of the start where no aim says otherwise.
    kept: Vec<Aim>,
    said: Value,
}

/// One species being made.
struct Making {
    slug: String,
    /// The folder this making writes into.
    made: PathBuf,
    target: Value,
    photographs: Vec<Tile>,
    aims: Vec<Aim>,
    from: Vec<(String, f64)>,
    steps: Vec<Step>,
    /// The rows `causes` has told of.
    told: BTreeSet<String>,
    begun: Instant,
    /// Seconds spent in each kind of work.
    spent: BTreeMap<&'static str, f64>,
}

/// What every agent of one server shares.
struct Shop {
    species: PathBuf,
    room: Room,
    stage: Mutex<Stage>,
    starts: Vec<Start>,
    rows: Vec<Row>,
}

/// One agent at work.
struct Maker<'a> {
    shop: &'a Shop,
    making: Option<Making>,
}

/// `args[name]` as a text.
fn text<'a>(args: &'a Value, name: &str) -> Result<&'a str, Stop> {
    let held = args[name].as_str().filter(|t| !t.trim().is_empty());
    held.ok_or_else(|| Stop::Usage(format!("{name} is missing")))
}

fn texts(args: &Value, name: &str) -> Vec<String> {
    let listed = args[name].as_array().into_iter().flatten();
    listed
        .filter_map(|t| t.as_str().map(String::from))
        .collect()
}

/// `id` to its weight, as the object states it.
fn weights(stated: &Value) -> Option<Vec<(String, f64)>> {
    let object = stated.as_object().filter(|o| !o.is_empty())?;
    let each = object.iter().map(|(id, w)| Some((id.clone(), w.as_f64()?)));
    each.collect()
}

/// The sweeps of the starts named, each with its share.
fn known<'a>(starts: &'a [Start], from: &[(String, f64)]) -> Vec<(f64, &'a Sweep)> {
    let total: f64 = from.iter().map(|(_, w)| w).sum();
    let of = |(id, w): &(String, f64)| {
        let start = starts.iter().find(|s| s.id == *id)?;
        Some((w / total, start.sweep.get()?))
    };
    from.iter().filter_map(of).collect()
}

impl Making {
    /// Does `work` and books its seconds under `name`.
    fn timed<T>(&mut self, name: &'static str, work: impl FnOnce(&mut Self) -> T) -> T {
        let at = Instant::now();
        let done = work(self);
        let seconds = at.elapsed().as_secs_f64();
        eprintln!("tune: {} {name} {seconds:.1} s", self.slug);
        *self.spent.entry(name).or_default() += seconds;
        done
    }

    fn step(&self, n: Option<u64>) -> Result<&Step, Stop> {
        let at = n.map_or(self.steps.len(), |n| n as usize);
        at.checked_sub(1)
            .and_then(|at| self.steps.get(at))
            .ok_or_else(|| {
                refuse(
                    "no-look",
                    format!("there is no look {at}; call start first"),
                )
            })
    }
}

impl Maker<'_> {
    fn making(&mut self, args: &Value) -> Result<&mut Making, Stop> {
        let slug = text(args, "species")?;
        let held = self.making.as_mut().filter(|m| m.slug == slug);
        held.ok_or_else(|| refuse("not-begun", format!("call begin for {slug} first")))
    }

    fn begin(&mut self, args: &Value) -> Result<Answer, Stop> {
        let begun = Instant::now();
        let slug = text(args, "species")?.to_string();
        let folder = self.shop.species.join(&slug);
        let target = read_json(&folder.join("target.json"))?;
        let photographs = views::photographs(&folder, &target);
        if photographs.is_empty() {
            return Err(refuse(
                "no-photograph",
                format!("{slug} has none to look at"),
            ));
        }
        let made = record::fresh(&folder)?;
        let gallery = starts::gallery(&self.shop.species.join(starts::FOLDER), &self.shop.starts);
        let image = views::first(
            &self.shop.stage,
            &photographs,
            &self.shop.starts,
            &gallery,
            &self.shop.room,
        )?;
        let picture = views::save(&image, &made.join("begin.jpg"))?;
        let aims = aims::of_sheet(&target);
        let mut making = Making {
            slug,
            made,
            target,
            photographs,
            aims,
            from: Vec::new(),
            steps: Vec::new(),
            told: BTreeSet::new(),
            begun,
            spent: BTreeMap::new(),
        };
        let facts = record::opening(
            &making.target,
            &making.aims,
            &making.photographs,
            &self.shop.starts,
        );
        let text = format!("{STEPS}\n{facts}");
        making.spent.insert("begin", begun.elapsed().as_secs_f64());
        self.making = Some(making);
        Ok(Answer {
            text,
            picture: Some(picture),
        })
    }

    fn start(&mut self, args: &Value) -> Result<Answer, Stop> {
        let room = &self.shop.room;
        let slug = text(args, "species")?;
        let making = self.making.as_mut().filter(|m| m.slug == slug);
        let making = making.ok_or_else(|| refuse("not-begun", "call begin first"))?;
        if making.steps.len() >= LOOKS {
            return Err(refuse("no-look-left", "call finish"));
        }
        let sheet = making.target["start"]
            .as_str()
            .map(|s| vec![(s.to_string(), 1.0)]);
        let from = weights(&args["from"]).or(sheet);
        let from = from.ok_or_else(|| Stop::Usage("from names no start".into()))?;
        let age = making.target["age_asked"].as_f64().unwrap_or(40.0);
        let mut family = starts::between(&self.shop.starts, &from, age)?;
        for (name, part) in [("bark", Part::Bark), ("leaves", Part::Leaves)] {
            if let Some(id) = args[name].as_str() {
                let other = starts::named(&self.shop.starts, id)?;
                family = parts::taken(&family, &other.family, part)?;
            }
        }
        starts::flowering(&mut family, args["flowers"].as_f64());
        if let Some(colour) = args["flower_colour"].as_str() {
            starts::petals(&mut family, colour)?;
        }
        let mut aims = aims::of_sheet(&making.target);
        aims::lay(&mut aims, &args["seen"])?;
        let folder = self.shop.species.join(starts::FOLDER);
        let read = making.timed("learn", |_| -> Result<(), Stop> {
            let named = |s: &&Start| from.iter().any(|(id, _)| *id == s.id);
            for start in self.shop.starts.iter().filter(named) {
                start.learn(&self.shop.rows, &folder, room, false)?;
            }
            Ok(())
        });
        read?;
        making.aims = aims;
        making.from = from;
        let mut said = args.clone();
        said.as_object_mut().map(|said| said.remove("species"));
        self.solve_and_look(family, BTreeSet::new(), said, FIRST)
    }

    fn improve(&mut self, args: &Value) -> Result<Answer, Stop> {
        let rows = &self.shop.rows;
        let making = self.making(args)?;
        if making.steps.len() >= LOOKS {
            let why = format!("{LOOKS} looks are used; call finish, with `look` to name the best");
            return Err(refuse("no-look-left", why));
        }
        let from = making.step(args["back_to"].as_u64())?;
        let moves = Move::all(&args["moves"])?;
        let (family, moved) = moves::made(&from.family, rows, &moves)?;
        let mut held = from.held.clone();
        held.extend(moved);
        aims::lay(&mut making.aims, &args["seen"])?;
        let said = json!({"why": args["why"], "moves": args["moves"],
            "back_to": args["back_to"], "seen": args["seen"]});
        self.solve_and_look(family, held, said, AGAIN)
    }

    /// Solves the measures from `family`, draws what came of it and keeps it
    /// as the next step.
    fn solve_and_look(
        &mut self,
        family: Family,
        held: BTreeSet<String>,
        said: Value,
        time: Duration,
    ) -> Result<Answer, Stop> {
        let room = &self.shop.room;
        let making = self.making.as_mut().expect("a species is being made");
        let known = known(&self.shop.starts, &making.from);
        let mut aims = making.aims.clone();
        // What the start holds is what it measures at this age, unsolved.
        let base = match making.steps.first() {
            Some(first) => first.kept.clone(),
            None => {
                let grown = solve::grown(&seeded(&family, SEEDS[0]));
                aims::kept(&grown.unwrap_or_default(), &aims)
            }
        };
        aims.extend(
            base.iter()
                .filter(|k| !making.aims.iter().any(|a| a.name == k.name))
                .cloned(),
        );
        let solved = making.timed("solve", |_| {
            solve::solve(
                &family,
                &aims,
                &self.shop.rows,
                &known,
                &held,
                &SEEDS[..2],
                room,
                time,
            )
        });
        let solved = solved.map_err(|why| refuse("build-refused", why))?;
        let stage = &self.shop.stage;
        let seeds = [SEEDS[0], SEEDS[1]];
        let first = making.steps.is_empty();
        let (family, image) = making.timed("draw", |m| -> Result<_, Stop> {
            let (mut family, metrics) = (solved.family, &solved.metrics);
            let mut drawn = views::ours(stage, &family, metrics, seeds, room)?;
            if first {
                family = tint::matched(&family, &m.photographs, &drawn.bark, &drawn.spray)?;
                drawn = views::ours(stage, &family, metrics, seeds, room)?;
            }
            Ok((family, views::look(&m.photographs, drawn)))
        })?;
        let n = making.steps.len() + 1;
        let picture = views::save(&image, &making.made.join(format!("look-{n}.jpg")))?;
        let text = format!(
            "Look {n} of {LOOKS}. The solver grew {} trees in {} rounds.\n{}",
            solved.grown,
            solved.rounds,
            aims::table(&making.aims, &solved.metrics)
        );
        making.steps.push(Step {
            family,
            metrics: solved.metrics,
            held,
            kept: base,
            said,
        });
        Ok(Answer {
            text,
            picture: Some(picture),
        })
    }

    fn causes(&mut self, args: &Value) -> Result<Answer, Stop> {
        let shop = self.shop;
        let making = self.making(args)?;
        let family = making.step(None)?.family.clone();
        let known = known(&shop.starts, &making.from);
        // The start with the largest share answers for a blend.
        let most = known.iter().max_by(|a, b| a.0.total_cmp(&b.0));
        let (_, sweep) = most.expect("a species starts from a tree");
        let faults = texts(args, "faults");
        if faults.is_empty() {
            return Err(Stop::Usage("faults names none".into()));
        }
        Ok(Answer {
            text: causes::answer(&faults, &shop.rows, &family, sweep, &mut making.told),
            picture: None,
        })
    }

    fn finish(&mut self, args: &Value) -> Result<Answer, Stop> {
        let room = &self.shop.room;
        let making = self.making(args)?;
        let text = record::finish(making, args, room)?;
        Ok(Answer {
            text,
            picture: None,
        })
    }
}

impl Tools for Maker<'_> {
    fn list(&self) -> Value {
        let species = json!({"type": "string", "description": "The species' slug"});
        let number = |about: &str| json!({"type": "number", "description": about});
        let seen: serde_json::Map<String, Value> = SEEN
            .iter()
            .map(|(name, _, about)| (name.to_string(), number(about)))
            .collect();
        let seen = json!({"type": "object", "additionalProperties": false, "properties": seen,
            "description": "What the photographs of whole trees show; only what you can read"});
        let tool = |name: &str, about: &str, properties: Value, required: &[&str]| {
            json!({"name": name, "description": about, "inputSchema":
                {"type": "object", "properties": properties, "required": required}})
        };
        let list = |about: &str| json!({"type": "array", "items": {"type": "string"}, "description": about});
        json!([
            tool(
                "begin",
                "Photographs, facts and the trees to start from.",
                json!({"species": species}),
                &["species"]
            ),
            tool(
                "start",
                "Starts from one known tree or a blend, fits every measure and returns look 1.",
                json!({"species": species, "seen": seen,
                    "flowers": number("Only for showy flowers: when they stand open, as a share of the year (May 0.38). The tree is then shown in flower"),
                    "flower_colour": {"type": "string", "description": "#rrggbb, from the photograph"},
                    "bark": {"type": "string", "description": "The start whose bark is nearest"},
                    "leaves": {"type": "string", "description": "The start whose leaves are nearest in shape"},
                    "from": {"type": "object",
                    "additionalProperties": {"type": "number"},
                    "description": "Names of starts with their weights; the sheet's own where left out"}}),
                &["species", "seen"]
            ),
            tool(
                "causes",
                "Parameters that act on each fault, with what moving them did.",
                json!({"species": species, "faults": list("One cause each, in plain words")}),
                &["species", "faults"]
            ),
            tool(
                "improve",
                "Moves parameters by degree, fits the measures again, returns the next look.",
                json!({"species": species, "why": {"type": "string"}, "seen": seen,
                    "back_to": {"type": "integer", "description": "Step from this look, not the last"},
                    "moves": {"type": "array", "items": {"type": "object",
                        "required": ["parameter", "by"], "properties": {
                            "parameter": {"type": "string"},
                            "by": number("Tenths of its scale, -10 to 10; a colour: tenths lighter")}}}}),
                &["species", "why", "moves"]
            ),
            tool(
                "finish",
                "Checks for severe faults, writes the recipe and the record.",
                json!({"species": species,
                    "look": {"type": "integer", "description": "The best look; the last where left out"},
                    "gaps": list("What no parameter reached: what the plant has, what was tried"),
                    "left": list("Faults that remain and were not worked on")}),
                &["species", "gaps", "left"]
            ),
        ])
    }

    fn call(&mut self, name: &str, args: &Value) -> Result<Answer, Stop> {
        match name {
            "begin" => self.begin(args),
            "start" => self.start(args),
            "causes" => self.causes(args),
            "improve" => self.improve(args),
            "finish" => self.finish(args),
            unknown => Err(Stop::Usage(format!("there is no tool {unknown}"))),
        }
    }
}

/// The threads a server grows on unless told otherwise.
const THREADS: u64 = 8;

/// `tune serve --species DIR [--threads N]`: joins the computer's one server
/// for these species, which it starts where there is none, until the agent
/// leaves. `--host` is that server; `--learn` only reads what each parameter
/// does to every start and ends.
pub fn serve(args: &Args) -> Done {
    args.only(&["--species", "--threads", "--learn", "--host"])?;
    let io = |e: std::io::Error| refuse("io", e.to_string());
    let species = args.value("--species").map(Path::new);
    let species = species.ok_or_else(|| Stop::Usage("serve needs --species DIR".into()))?;
    let species = species.canonicalize().map_err(io)?;
    let threads = args.number("--threads")?.unwrap_or(THREADS).max(1);
    // Another build of `tune` is another host.
    let build = std::env::current_exe().and_then(|exe| exe.metadata()?.modified());
    let key = format!("{:?} {}", build.map_err(io)?, species.display());
    let socket = host::socket(&starts::digest(&key));
    if !args.has("--host") && !args.has("--learn") {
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
    let rows = solve::rows_of(&families);
    if args.has("--learn") {
        let folder = species.join(starts::FOLDER);
        // The small trees first, so most starts are known soon.
        let mut starts: Vec<(f64, &Start)> = (starts.iter())
            .map(|s| (solve::grown(&s.family).map_or(0.0, |t| solve::nodes(&t)), s))
            .collect();
        starts.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, start) in &starts {
            start.learn(&rows, &folder, &room, true)?;
        }
        return Ok(json!({"learnt": starts.len()}));
    }
    let stage = Mutex::new(Stage::open()?);
    let shop = Shop {
        species,
        room,
        stage,
        starts,
        rows,
    };
    std::thread::scope(|scope| {
        // The first picture readies the renderer; nobody waits for it.
        scope.spawn(|| views::warm(&shop.stage, &shop.starts));
        host::host(&socket, |stream| {
            let mut maker = Maker {
                shop: &shop,
                making: None,
            };
            let served = stream.try_clone().and_then(|from| {
                mcp::serve(&mut maker, INSTRUCTIONS, BufReader::new(from), stream)
            });
            if let Err(why) = served {
                eprintln!("tune: an agent left: {why}");
            }
        })
    })
    .map_err(io)?;
    Ok(Value::Null)
}
