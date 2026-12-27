//! What each of the maker's tools does with a species.
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Instant;

use serde_json::{json, Value};
use telperion_core::{mesh::TreeMesh, Family};

use super::aims::{self, Aim};
use super::mcp::Answer;
use super::moves::{self, Move};
use super::parts::{self, Part};
use super::starts::{self, Start};
use super::sweep::{self, Sweep};
use super::tint::Wanted;
use super::{alike, causes, numbers, record, solve, tint, views};
use super::{Maker, Making, Step, AGAIN, FIRST, LATE, LOOKS, SEEDS, STEPS};
use crate::pictures::seeded;
use crate::reply::{refuse, Stop};
use crate::session::read_json;

/// The most times colours are corrected for one look.
const TINTS: usize = 2;

/// `args[name]` as a text.
fn text<'a>(args: &'a Value, name: &str) -> Result<&'a str, Stop> {
    let held = args[name].as_str().filter(|t| !t.trim().is_empty());
    held.ok_or_else(|| Stop::Usage(format!("{name} is missing")))
}

pub fn texts(args: &Value, name: &str) -> Vec<String> {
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
    pub fn timed<T>(&mut self, name: &'static str, work: impl FnOnce(&mut Self) -> T) -> T {
        let at = Instant::now();
        let done = work(self);
        let seconds = at.elapsed().as_secs_f64();
        eprintln!("tune: {} {name} {seconds:.1} s", self.slug);
        *self.spent.entry(name).or_default() += seconds;
        done
    }

    /// The seconds since `begin`, without those it waited for the card.
    fn own(&self) -> f64 {
        let waited = self.spent.get("wait for the card").unwrap_or(&0.0);
        self.begun.elapsed().as_secs_f64() - waited
    }

    pub fn step(&self, n: Option<u64>) -> Result<&Step, Stop> {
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
    /// The species `args` names, where its making has begun.
    pub fn making(&self, args: &Value) -> Result<Arc<Mutex<Making>>, Stop> {
        let slug = text(args, "species")?;
        let makings = self.makings.lock().unwrap_or_else(PoisonError::into_inner);
        let held = makings.get(slug).cloned();
        held.ok_or_else(|| refuse("not-begun", format!("call begin for {slug} first")))
    }

    pub fn begin(&self, args: &Value) -> Result<Answer, Stop> {
        let begun = Instant::now();
        let slug = text(args, "species")?.to_string();
        let folder = self.shop.species.join(&slug);
        let target = read_json(&folder.join("target.json"))?;
        if !target["numbers"].is_object() {
            let why = format!("the sheet of {slug} has no `numbers` to fit");
            return Err(refuse("no-numbers", why));
        }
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
            &self.shop.card,
            &photographs,
            &self.shop.starts,
            &gallery,
            &self.shop.room,
        )?;
        let picture = views::save(&image, &made.join("begin.jpg"))?;
        let aims = numbers::of_sheet(&target);
        let mut making = Making {
            slug: slug.clone(),
            made,
            target,
            photographs,
            aims,
            from: Vec::new(),
            flowers: None,
            wanted: Wanted::default(),
            girth: None,
            age: 0.0,
            heavy: false,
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
        let mut makings = self.makings.lock().unwrap_or_else(PoisonError::into_inner);
        makings.insert(slug, Arc::new(Mutex::new(making)));
        Ok(Answer {
            text,
            picture: Some(picture),
        })
    }

    /// Reads what each parameter does to the trees this one starts from.
    pub fn learnt(&self, making: &mut Making) -> Result<(), Stop> {
        let shop = self.shop;
        let folder = shop.species.join(starts::FOLDER);
        making.timed("learn", |m| {
            let named = |s: &&Start| m.from.iter().any(|(id, _)| *id == s.id);
            let mut each = shop.starts.iter().filter(named);
            each.try_for_each(|start| start.learn(&shop.rows, &folder, &shop.room, false))
        })
    }

    pub fn start(&self, making: &mut Making, args: &Value) -> Result<Answer, Stop> {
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
        // Halfway between two barks or two flower heads stands neither.
        let part = |name: &str| {
            let id = args[name].as_str().unwrap_or(starts::first(&from));
            starts::named(&self.shop.starts, id)
        };
        for (name, of) in [
            ("bark", Part::Bark),
            ("leaves", Part::Leaves),
            ("flowers_like", Part::Flowers),
        ] {
            family = parts::taken(&family, &part(name)?.family, of)?;
        }
        if args["leaflets"].is_object() {
            numbers::compound(&mut family, &args["leaflets"])?;
        }
        let seen = args["leaf_breadth"].as_f64().filter(|b| *b > 0.0);
        if let Some(breadth) = numbers::breadth(&making.target).or(seen) {
            numbers::broad(&mut family, breadth);
        }
        let girth = part("bark")?.trunk();
        let mut flowers = args["flowers"].as_f64();
        if args["fruit"].is_object() {
            let ripe = starts::fruiting(&mut family, &args["fruit"])?;
            flowers = flowers.or(Some(ripe));
        } else {
            starts::flowering(&mut family, flowers);
        }
        if args["flowers"].is_number() {
            starts::flowering(&mut family, flowers);
            starts::petals(&mut family, text(args, "flower_colour")?)?;
        }
        let mut aims = numbers::of_sheet(&making.target);
        aims::lay(&mut aims, &args["seen"])?;
        making.aims = aims;
        making.from = from;
        making.girth = girth;
        self.learnt(making)?;
        making.flowers = flowers;
        let mut said = args.clone();
        said.as_object_mut().map(|said| said.remove("species"));
        self.solve_and_look(making, family, BTreeSet::new(), None, said)
    }

    pub fn improve(&self, making: &mut Making, args: &Value) -> Result<Answer, Stop> {
        let rows = &self.shop.rows;
        if making.steps.len() >= LOOKS {
            let why = format!("{LOOKS} looks are used; call finish, with `look` to name the best");
            return Err(refuse("no-look-left", why));
        }
        if making.own() > LATE {
            let why = "the time is used; call finish, with `look` to name the best";
            return Err(refuse("no-time-left", why));
        }
        let from = making.step(args["back_to"].as_u64())?;
        let moves = Move::all(&args["moves"])?;
        let (family, moved) = moves::made(&from.family, rows, &moves)?;
        let looks = moves::looks(&moves);
        let (mut held, kept) = (from.held.clone(), from.kept.clone());
        held.extend(moved);
        aims::lay(&mut making.aims, &args["seen"])?;
        making.wanted.bark = looks.bark.or(making.wanted.bark);
        making.wanted.leaves = looks.leaves.or(making.wanted.leaves);
        let said = json!({"why": args["why"], "moves": args["moves"],
            "back_to": args["back_to"], "seen": args["seen"]});
        self.solve_and_look(making, family, held, Some(kept), said)
    }

    /// Solves the measures from `family`, and what it keeps of its start: a
    /// tree fresh from there keeps what it measures at this age, unsolved, or
    /// at the oldest age it still bears leaves at.
    fn fitted(
        &self,
        making: &mut Making,
        mut family: Family,
        held: &BTreeSet<String>,
        kept: Option<Vec<Aim>>,
    ) -> Result<(solve::Solved, Vec<Aim>), Stop> {
        let room = &self.shop.room;
        let time = if kept.is_none() { FIRST } else { AGAIN };
        let known = known(&self.shop.starts, &making.from);
        let (fresh, fronds) = (kept.is_none(), family.canopy.rosette_fronds > 0.0);
        let mut aims = making.aims.clone();
        let kept = kept.unwrap_or_else(|| {
            let heavy = known.iter().any(|(_, s)| s.heavy);
            let (family, mut grown, heavy) = sweep::leafy(family.clone(), heavy);
            // A tree between two may throw whips neither has.
            let of = |s: &Sweep| s.base.get("crown_shoot_share").copied().flatten();
            let most = known.iter().filter_map(|(_, s)| of(s)).reduce(f64::max);
            if let Some(Some(is)) = grown.get_mut("crown_shoot_share") {
                *is = is.min(most.unwrap_or(*is));
            }
            (making.heavy, making.age) = (heavy, family.age);
            let mut kept = aims::kept(&grown, &aims);
            kept.push(alike::aim());
            kept
        });
        family.age = making.age;
        // Where nothing was moved by hand yet, the other starts tell of builds too;
        // a heavy tree's time is better spent on its own rows.
        let others: Vec<&Family> = (self.shop.starts.iter().map(|s| &s.family))
            .filter(|f| fresh && !making.heavy && (f.canopy.rosette_fronds > 0.0) == fronds)
            .collect();
        let untold = |k: &&Aim| !making.aims.iter().any(|a| a.name == k.name);
        aims.extend(kept.iter().filter(untold).cloned());
        let (rows, heavy) = (&self.shop.rows, making.heavy);
        // A heavy tree's rounds take several times as long.
        let time = time * if heavy { 3 } else { 1 };
        let solved = making.timed("solve", |_| {
            let seeds = &SEEDS[..2];
            solve::solve(
                &family, &aims, rows, &known, &others, held, seeds, heavy, room, time,
            )
        });
        let solved = solved.map_err(|why| refuse("build-refused", why))?;
        Ok((solved, kept))
    }

    /// Fits `family`, draws what came of it and keeps it as the next step. A
    /// tree fresh from its start, of which nothing is `kept` yet, is coloured
    /// by the photographs first.
    pub fn solve_and_look(
        &self,
        making: &mut Making,
        family: Family,
        held: BTreeSet<String>,
        kept: Option<Vec<Aim>>,
        said: Value,
    ) -> Result<Answer, Stop> {
        let (room, fresh) = (&self.shop.room, kept.is_none());
        let (solved, kept) = self.fitted(making, family, &held, kept)?;
        let (family, image, bare) = making.timed("draw", |m| -> Result<_, Stop> {
            let (mut family, metrics) = (solved.family, &solved.metrics);
            let trunk = aims::read(metrics, "trunk_m").filter(|t| *t > 0.0);
            if let Some((was, is)) = m.girth.take().filter(|w| *w > 0.0).zip(trunk) {
                family = parts::girthed(&family, is / was)?;
            }
            let two = |family: &Family| {
                let at = |seed: u32, when| starts::shown(&seeded(family, seed), when);
                [at(SEEDS[0], None), at(SEEDS[1], m.flowers)]
            };
            let meshes = views::trees(&two(&family), sweep::nodes(metrics), room)?;
            let bears = |m: &TreeMesh| m.organ.as_ref().is_some_and(|o| !o.instances.is_empty());
            let bare = m.flowers.is_some() && !bears(&meshes[1]);
            let mut card = self.shop.card.turn()?;
            *m.spent.entry("wait for the card").or_default() += card.waited;
            let mut near = views::near(&mut card, &meshes[0], &two(&family)[0], metrics)?;
            if fresh {
                m.wanted = Wanted::of(&m.photographs, &near.bark, &near.spray);
            }
            for _ in 0..TINTS {
                let made = tint::matched(&family, &m.wanted, &near.bark, &near.spray)?;
                let Some(made) = made else { break };
                family = made;
                near = views::near(&mut card, &meshes[0], &two(&family)[0], metrics)?;
            }
            if m.flowers.is_some() {
                near.spray = views::near(&mut card, &meshes[1], &two(&family)[1], metrics)?.spray;
            }
            let whole = views::whole(&mut card, &meshes, &two(&family))?;
            drop(card);
            Ok((family, views::look(&m.photographs, whole, near), bare))
        })?;
        let n = making.steps.len() + 1;
        let picture = views::save(&image, &making.made.join(format!("look-{n}.jpg")))?;
        let asked = making.target["age_asked"].as_f64();
        let younger = match asked.filter(|asked| making.age < *asked) {
            Some(asked) => format!(
                "At {asked} years this start stands bare, so it is grown to {:.0}: a gap.\n",
                making.age
            ),
            None => String::new(),
        };
        let bare = match bare {
            true => "It bears no flower or fruit at that time, though it was asked to: a gap.\n",
            false => "",
        };
        let text = format!(
            "Look {n} of {LOOKS}, {:.0} of {LATE} s used. The solver grew {} trees in {} rounds.\n{younger}{bare}{}",
            making.own(),
            solved.grown,
            solved.rounds,
            aims::table(&making.aims, &solved.metrics)
        );
        making.steps.push(Step {
            family,
            metrics: solved.metrics,
            held,
            kept,
            said,
        });
        Ok(Answer {
            text,
            picture: Some(picture),
        })
    }

    pub fn causes(&self, making: &mut Making, args: &Value) -> Result<Answer, Stop> {
        let shop = self.shop;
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

    pub fn finish(&self, making: &mut Making, args: &Value) -> Result<Answer, Stop> {
        let text = record::finish(making, args, &self.shop.room)?;
        Ok(Answer {
            text,
            picture: None,
        })
    }
}
