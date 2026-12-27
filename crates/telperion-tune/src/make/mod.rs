//! `serve`: the tree of a named species made by an agent that only looks. The
//! server holds the target sheet, solves everything a number answers for and
//! draws; the agent reads photographs, names causes and says which rows to
//! move by degree. `docs/tree-maker.md` is how it works.
mod aims;
mod causes;
mod mcp;
mod moves;
mod record;
mod solve;
mod starts;
mod views;

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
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
    begun: Instant,
    /// Seconds spent in each kind of work.
    spent: BTreeMap<&'static str, f64>,
}

struct Maker {
    species: PathBuf,
    threads: usize,
    stage: Stage,
    starts: Vec<Start>,
    rows: Vec<Row>,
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
        Some((w / total, start.sweep.as_ref()?))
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

impl Maker {
    fn making(&mut self, args: &Value) -> Result<&mut Making, Stop> {
        let slug = text(args, "species")?;
        let held = self.making.as_mut().filter(|m| m.slug == slug);
        held.ok_or_else(|| refuse("not-begun", format!("call begin for {slug} first")))
    }

    fn begin(&mut self, args: &Value) -> Result<Answer, Stop> {
        let begun = Instant::now();
        let slug = text(args, "species")?.to_string();
        let folder = self.species.join(&slug);
        let target = read_json(&folder.join("target.json"))?;
        let photographs = views::photographs(&folder, &target);
        if photographs.is_empty() {
            return Err(refuse(
                "no-photograph",
                format!("{slug} has none to look at"),
            ));
        }
        let made = record::fresh(&folder)?;
        let gallery = starts::gallery(&self.species.join(starts::FOLDER), &self.starts);
        let image = views::first(
            &mut self.stage,
            &photographs,
            &self.starts,
            &gallery,
            self.threads,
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
            begun,
            spent: BTreeMap::new(),
        };
        let facts = record::opening(
            &making.target,
            &making.aims,
            &making.photographs,
            &self.starts,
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
        let threads = self.threads;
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
        let mut family = starts::between(&self.starts, &from, age)?;
        let season = args["season"].as_f64().unwrap_or(starts::SUMMER);
        family.bloom.display_phase = season.rem_euclid(1.0);
        let mut aims = aims::of_sheet(&making.target);
        aims::lay(&mut aims, &args["seen"])?;
        let folder = self.species.join(starts::FOLDER);
        let read = making.timed("learn", |_| -> Result<(), Stop> {
            let named = |s: &&mut Start| from.iter().any(|(id, _)| *id == s.id);
            for start in self.starts.iter_mut().filter(named) {
                start.learn(&self.rows, &folder, threads, false)?;
            }
            Ok(())
        });
        read?;
        making.aims = aims;
        making.from = from;
        let said = json!({"from": args["from"], "season": season, "seen": args["seen"]});
        self.solve_and_look(family, BTreeSet::new(), said, FIRST)
    }

    fn improve(&mut self, args: &Value) -> Result<Answer, Stop> {
        let rows = self.rows.clone();
        let making = self.making(args)?;
        if making.steps.len() >= LOOKS {
            let why = format!("{LOOKS} looks are used; call finish, with `look` to name the best");
            return Err(refuse("no-look-left", why));
        }
        let from = making.step(args["back_to"].as_u64())?;
        let moves = Move::all(&args["moves"])?;
        let (family, moved) = moves::made(&from.family, &rows, &moves)?;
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
        let threads = self.threads;
        let making = self.making.as_mut().expect("a species is being made");
        let known = known(&self.starts, &making.from);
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
                &self.rows,
                &known,
                &held,
                &SEEDS[..2],
                threads,
                time,
            )
        });
        let solved = solved.map_err(|why| refuse("build-refused", why))?;
        let stage = &mut self.stage;
        let seeds = [SEEDS[0], SEEDS[1]];
        let image = making.timed("draw", |m| {
            let (family, metrics) = (&solved.family, &solved.metrics);
            views::look(stage, &m.photographs, family, metrics, seeds, threads)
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
            family: solved.family,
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
        let making = self.making(args)?;
        let family = making.step(None)?.family.clone();
        let from = making.from.clone();
        let known = known(&self.starts, &from);
        // The start with the largest share answers for a blend.
        let most = known.iter().max_by(|a, b| a.0.total_cmp(&b.0));
        let (_, sweep) = most.expect("a species starts from a tree");
        let faults = texts(args, "faults");
        if faults.is_empty() {
            return Err(Stop::Usage("faults names none".into()));
        }
        Ok(Answer {
            text: causes::answer(&faults, &self.rows, &family, sweep),
            picture: None,
        })
    }

    fn finish(&mut self, args: &Value) -> Result<Answer, Stop> {
        let threads = self.threads;
        let making = self.making(args)?;
        let text = record::finish(making, args, threads)?;
        Ok(Answer {
            text,
            picture: None,
        })
    }
}

impl Tools for Maker {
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
                    "season": number("The time of year to show, as a share of it: 0.5 midsummer in full leaf, where left out; flowers open at /bloom/opens"),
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

/// The threads a server grows on unless told otherwise: four servers fill a
/// machine of thirty-two.
const THREADS: u64 = 8;

/// `tune serve --species DIR [--threads N]`, until the client leaves; with
/// `--learn` it only reads what each parameter does to every start and ends.
pub fn serve(args: &Args) -> Done {
    args.only(&["--species", "--threads", "--learn"])?;
    let species = args.value("--species").map(Path::new);
    let species = species.ok_or_else(|| Stop::Usage("serve needs --species DIR".into()))?;
    let threads = args.number("--threads")?.unwrap_or(THREADS).max(1) as usize;
    let mut starts = starts::all(species);
    let families: Vec<Family> = starts.iter().map(|s| s.family.clone()).collect();
    let rows = solve::rows_of(&families);
    if args.has("--learn") {
        let folder = species.join(starts::FOLDER);
        for start in &mut starts {
            start.learn(&rows, &folder, threads, true)?;
        }
        return Ok(json!({"learnt": starts.len()}));
    }
    let mut maker = Maker {
        species: species.to_path_buf(),
        threads,
        stage: Stage::open()?,
        starts,
        rows,
        making: None,
    };
    let served = mcp::serve(&mut maker, INSTRUCTIONS);
    served.map_err(|e| refuse("io", e.to_string()))?;
    Ok(Value::Null)
}
