//! What each of the maker's tools does with a species.
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Instant;

use serde_json::{json, Value};
use telperion_core::{mesh::TreeMesh, Family};

use super::aims::{self, Aim};
use super::fit::{self, Fit};
use super::keep::{self, Place};
use super::mcp::Answer;
use super::moves::{self, Move};
use super::parts::{self, Part};
use super::starts::{self, Start};
use super::sweep;
use super::tint::Wanted;
use super::{alike, belief, causes, numbers, record, tint, views};
use super::{Maker, Making, Setting, Step, AGAIN, LATE, LOOKS, SEEDS, STEPS};
use crate::pictures::seeded;
use crate::reply::{refuse, Stop};
use crate::session::read_json;

/// A month, as a share of the year.
const MONTH: f64 = 1.0 / 12.0;
/// The most times colours are corrected for one look.
const TINTS: usize = 2;

/// `args[name]` as a text.
fn text<'a>(args: &'a Value, name: &str) -> Result<&'a str, Stop> {
    let held = args[name].as_str().filter(|t| !t.trim().is_empty());
    held.ok_or_else(|| Stop::Usage(format!("{name} is missing")))
}

/// The texts of the list `args[name]`, blank ones left out.
pub fn texts(args: &Value, name: &str) -> Vec<String> {
    let listed = args[name].as_array().into_iter().flatten();
    listed
        .filter_map(|t| t.as_str().filter(|t| !t.trim().is_empty()))
        .map(String::from)
        .collect()
}

/// `id` to its weight, as the object states it.
fn weights(stated: &Value) -> Option<Vec<(String, f64)>> {
    let object = stated.as_object().filter(|o| !o.is_empty())?;
    let each = object.iter().map(|(id, w)| Some((id.clone(), w.as_f64()?)));
    each.collect()
}

/// A tree in its bark, leaves and flowers.
struct Dressed {
    family: Family,
    /// When it flowers and when its fruit is ripe, as shares of the year.
    flowers: Option<f64>,
    fruit: Option<f64>,
    /// What of the fruit no row reaches.
    short: Vec<String>,
}

impl Making {
    /// Does `work` and books its seconds under `name`.
    pub fn timed<T>(&mut self, name: &'static str, work: impl FnOnce(&mut Self) -> T) -> T {
        let at = Instant::now();
        let done = work(self);
        let seconds = at.elapsed().as_secs_f64();
        eprintln!("tune: {} {name} {seconds:.1} s", self.slug);
        *self.spent.entry(name.into()).or_default() += seconds;
        done
    }

    /// The seconds since `begin`, without those it waited for the card.
    fn own(&self) -> f64 {
        let waited = self.spent.get("wait for the card").unwrap_or(&0.0);
        self.begun.elapsed().as_secs_f64() - waited
    }

    /// The look `args[name]` counts, from 1; the last where it is left out.
    pub fn step(&self, args: &Value, name: &str) -> Result<(usize, &Step), Stop> {
        let at = match &args[name] {
            Value::Null => self.steps.len(),
            n => {
                let n = n.as_u64().filter(|n| *n > 0);
                n.ok_or_else(|| Stop::Usage(format!("{name} is a look's number")))? as usize
            }
        };
        at.checked_sub(1)
            .and_then(|i| Some((at, self.steps.get(i)?)))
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
        if let Some(held) = makings.get(slug) {
            return Ok(held.clone());
        }
        drop(makings);
        // Its agent may have lost the server on the way, `finish` said or not.
        let last = record::plain(slug)
            .ok()
            .and_then(|()| keep::last(&self.shop.species.join(slug)))
            .and_then(|at| self.shop.places.take(at));
        let last =
            last.ok_or_else(|| refuse("not-begun", format!("call begin for {slug} first")))?;
        self.taken_up(slug, last)
    }

    fn hold(&self, making: Making) -> Arc<Mutex<Making>> {
        let slug = making.slug.clone();
        let making = Arc::new(Mutex::new(making));
        let mut makings = self.makings.lock().unwrap_or_else(PoisonError::into_inner);
        makings.insert(slug, making.clone());
        making
    }

    /// The making kept in `place`, held for this agent.
    fn taken_up(&self, slug: &str, place: Place) -> Result<Arc<Mutex<Making>>, Stop> {
        let mut making = keep::read(slug, &self.shop.species.join(slug), place)?;
        self.learnt(&mut making)?;
        Ok(self.hold(making))
    }

    /// The unfinished tree of `slug` another agent left, told so the next one
    /// goes on from its last look; none where there is none.
    fn left(&self, slug: &str) -> Result<Option<Answer>, Stop> {
        // One this client's own agent left is on the disk as well.
        let mut makings = self.makings.lock().unwrap_or_else(PoisonError::into_inner);
        makings.remove(slug);
        drop(makings);
        let last = keep::last(&self.shop.species.join(slug));
        let Some(at) = last.filter(|at| !keep::finished(at)) else {
            return Ok(None);
        };
        let Some(place) = self.shop.places.wait(&at) else {
            return Ok(None);
        };
        // A look that ended meanwhile, or a `finish`, is read as it now stands.
        if keep::finished(&at) {
            return Ok(None);
        }
        let making = self.taken_up(slug, place)?;
        let making = making.lock().unwrap_or_else(PoisonError::into_inner);
        let n = making.steps.len();
        let step = &making.steps[n - 1];
        let facts = record::opening(
            &making.target,
            &making.aims,
            &making.photographs,
            &self.shop.starts,
        );
        let sheet = at.join(format!("look-{n}.jpg"));
        let picture = std::fs::read(&sheet);
        let picture = picture.map_err(|e| refuse("io", format!("{}: {e}", sheet.display())))?;
        Ok(Some(Answer {
            text: format!(
                "{STEPS}\n{facts}\nThis tree was begun before and stands at look {n} of {LOOKS}, shown below, {:.0} of {LATE} s used. Go on from it with step 3, or `finish`; `begin` with `anew` starts over. It was last told {}.\n{}",
                making.own(),
                step.said,
                aims::table(&making.aims, &step.metrics)
            ),
            picture: Some(picture),
        }))
    }

    pub fn begin(&self, args: &Value) -> Result<Answer, Stop> {
        let begun = Instant::now();
        let slug = text(args, "species")?.to_string();
        record::plain(&slug)?;
        if args["anew"] != true {
            if let Some(left) = self.left(&slug)? {
                return Ok(left);
            }
        }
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
        let place = record::fresh(&folder, &self.shop.places)?;
        let gallery = starts::gallery(&self.shop.species.join(starts::FOLDER), &self.shop.starts);
        let waited = self.shop.card.waited();
        let image = views::first(
            &self.shop.card,
            &photographs,
            &self.shop.starts,
            &gallery,
            &self.shop.room,
        )?;
        let picture = views::save(&image, &place.at.join("begin.jpg"))?;
        let aims = numbers::of_sheet(&target);
        let mut making = Making {
            slug: slug.clone(),
            place,
            target,
            photographs,
            aims,
            set: Setting {
                from: Vec::new(),
                flowers: None,
                fruit: None,
                wanted: Wanted::default(),
                age: 0.0,
                heavy: false,
                barren: false,
            },
            girth: None,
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
        making
            .spent
            .insert("begin".into(), begun.elapsed().as_secs_f64());
        making
            .spent
            .insert("wait for the card".into(), self.shop.card.waited() - waited);
        self.hold(making);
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
            let named = |s: &&Start| m.set.from.iter().any(|(id, _)| *id == s.id);
            let mut each = shop.starts.iter().filter(named);
            each.try_for_each(|start| start.learn(&shop.rows, &folder, &shop.room, false))
        })
    }

    /// The start `named` says a part of the tree comes from, else the first.
    fn part(&self, args: &Value, name: &str, first: &str) -> Result<&Start, Stop> {
        starts::named(&self.shop.starts, args[name].as_str().unwrap_or(first))
    }

    /// The tree of the build `from` tells with the parts `args` name, those
    /// not named from `first`.
    fn dressed(
        &self,
        target: &Value,
        from: &[(String, f64)],
        first: &str,
        args: &Value,
    ) -> Result<Dressed, Stop> {
        let fruits = starts::fruits(&args["fruit"])?;
        for name in ["flowers", "leaflets"] {
            if !args[name].is_null() && !args[name].is_object() {
                return Err(Stop::Usage(format!("{name} is an object, see start")));
            }
        }
        if args["flowers"].is_object() && !args["flowers"]["at"].is_number() {
            return Err(Stop::Usage("flowers.at is a share of the year".into()));
        }
        let age = target["age_asked"].as_f64().unwrap_or(40.0);
        let mut family = starts::between(&self.shop.starts, from, age)?;
        // Halfway between two barks or two flower heads stands neither.
        let bloom = &args["flowers"];
        for (named, name, of) in [
            (args, "bark", Part::Bark),
            (args, "leaves", Part::Leaves),
            (bloom, "like", Part::Flowers),
        ] {
            family = parts::taken(&family, &self.part(named, name, first)?.family, of)?;
        }
        if args["leaflets"].is_object() {
            numbers::compound(&mut family, &args["leaflets"])?;
        }
        let seen = args["leaf_breadth"].as_f64().filter(|b| *b > 0.0);
        if let Some(breadth) = numbers::breadth(target).or(seen) {
            numbers::broad(&mut family, breadth);
        }
        let flowers = bloom["at"].as_f64();
        let (mut fruit, mut short) = (None, Vec::new());
        if fruits {
            let ripe;
            (ripe, short) = starts::fruiting(&mut family, &args["fruit"])?;
            fruit = Some(ripe);
        } else {
            starts::flowering(&mut family, flowers);
        }
        if bloom.is_object() {
            let ripened = family.bloom.opens;
            starts::flowering(&mut family, flowers);
            starts::petals(&mut family, text(bloom, "colour")?)?;
            // Fruit takes the engine's time from the flower on.
            let late = (family.bloom.opens - ripened + 0.5).rem_euclid(1.0) - 0.5;
            fruit = fruit.map(|ripe| (ripe + late).rem_euclid(1.0));
            if fruits && late.abs() > MONTH {
                short.push(format!(
                    "it ripens {:.0} months off, after these flowers",
                    12.0 * late
                ));
            }
        }
        Ok(Dressed {
            family,
            flowers,
            fruit,
            short,
        })
    }

    pub fn start(&self, making: &mut Making, args: &Value) -> Result<Answer, Stop> {
        if making.steps.len() >= LOOKS {
            return Err(refuse("no-look-left", "call finish"));
        }
        let alone = |id: &str| vec![(id.to_string(), 1.0)];
        let from = weights(&args["from"]).or(making.target["start"].as_str().map(alone));
        let from = from.ok_or_else(|| Stop::Usage("from names no start".into()))?;
        let first = starts::first(&from);
        let dressed = self.dressed(&making.target, &from, first, args)?;
        let mut entries = vec![(from.clone(), dressed.family)];
        for (id, _) in from.iter().filter(|_| from.len() > 1) {
            let one = alone(id);
            // A part that cannot stand alone at this age is no choice.
            if let Ok(alone) = self.dressed(&making.target, &one, first, args) {
                entries.push((one, alone.family));
            }
        }
        let mut aims = numbers::of_sheet(&making.target);
        aims::lay(&mut aims, &args["seen"])?;
        making.aims = aims;
        making.girth = self.part(args, "bark", first)?.trunk(&self.shop.room);
        making.set.from.clone_from(&from);
        self.learnt(making)?;
        (making.set.flowers, making.set.fruit) = (dressed.flowers, dressed.fruit);
        let mut said = args.clone();
        said.as_object_mut().map(|said| said.remove("species"));
        let fit = self.best(making, entries)?;
        let mut look = self.look(making, fit, BTreeSet::new(), true, said)?;
        if !dressed.short.is_empty() {
            let short = dressed.short.join("; ");
            look.text += &format!("The fruit is not as told, a gap: {short}.\n");
        }
        Ok(look)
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
        let (_, from) = making.step(args, "back_to")?;
        let moves = Move::all(&args["moves"])?;
        let (family, moved) = moves::made(&from.family, rows, &moves)?;
        let set = from.set.clone();
        let looks = moves::looks(&moves);
        let (mut held, kept) = (from.held.clone(), from.kept.clone());
        held.extend(moved);
        making.set = set;
        aims::lay(&mut making.aims, &args["seen"])?;
        making.set.wanted.bark = looks.bark.or(making.set.wanted.bark);
        making.set.wanted.leaves = looks.leaves.or(making.set.wanted.leaves);
        let said = json!({"why": args["why"], "moves": args["moves"],
            "back_to": args["back_to"], "seen": args["seen"]});
        self.solve_and_look(making, family, held, kept, said)
    }

    /// Fits `family`, holding what is `kept` of its start, and looks.
    pub fn solve_and_look(
        &self,
        making: &mut Making,
        family: Family,
        held: BTreeSet<String>,
        kept: Vec<Aim>,
        said: Value,
    ) -> Result<Answer, Stop> {
        let fit = self.fitted(making, family, &held, Some(kept), AGAIN)?;
        self.look(making, fit, held, false, said)
    }

    /// Draws what was solved and keeps it as the next step. A tree `fresh` from
    /// its start is coloured by the photographs first.
    fn look(
        &self,
        making: &mut Making,
        (solved, kept): Fit,
        held: BTreeSet<String>,
        fresh: bool,
        said: Value,
    ) -> Result<Answer, Stop> {
        let room = &self.shop.room;
        let (family, image) = making.timed("draw", |m| -> Result<_, Stop> {
            let (mut family, metrics) = (solved.family, &solved.metrics);
            let trunk = aims::read(metrics, "trunk_m").filter(|t| *t > 0.0);
            if let Some((was, is)) = m.girth.take().filter(|w| *w > 0.0).zip(trunk) {
                family = parts::girthed(&family, is / was)?;
            }
            let when = m.set.flowers.or(m.set.fruit);
            let two = |family: &Family| {
                let at = |seed: u32, when| starts::shown(&seeded(family, seed), when);
                [at(SEEDS[0], None), at(SEEDS[1], when)]
            };
            // Where it both flowers and fruits, the spray is of its fruit.
            let ripe = |family: &Family| {
                let when = m.set.fruit.or(m.set.flowers)?;
                Some(starts::shown(&seeded(family, SEEDS[1]), Some(when)))
            };
            let mut trees = two(&family).to_vec();
            trees
                .extend(ripe(&family).filter(|_| m.set.fruit.is_some() && m.set.flowers.is_some()));
            let meshes = views::trees(&trees, sweep::nodes(metrics), room)?;
            let last = &meshes[meshes.len() - 1];
            let bears = |m: &TreeMesh| m.organ.as_ref().is_some_and(|o| !o.instances.is_empty());
            m.set.barren = when.is_some() && !bears(last);
            let mut card = self.shop.card.turn()?;
            *m.spent.entry("wait for the card".into()).or_default() += card.waited;
            let mut near = views::near(&mut card, &meshes[0], &two(&family)[0], metrics)?;
            if fresh {
                m.set.wanted = Wanted::of(&m.photographs, &near.bark, &near.spray);
            }
            for _ in 0..TINTS {
                let made = tint::matched(&family, &m.set.wanted, &near.bark, &near.spray)?;
                let Some(made) = made else { break };
                family = made;
                near = views::near(&mut card, &meshes[0], &two(&family)[0], metrics)?;
            }
            if let Some(ripe) = ripe(&family) {
                near.spray = views::near(&mut card, last, &ripe, metrics)?.spray;
            }
            let whole = views::whole(&mut card, &meshes, &two(&family))?;
            drop(card);
            Ok((family, views::look(&m.photographs, whole, near)))
        })?;
        let n = making.steps.len() + 1;
        let picture = views::save(&image, &making.place.at.join(format!("look-{n}.jpg")))?;
        let asked = making.target["age_asked"].as_f64();
        let younger = match asked.filter(|asked| making.set.age < *asked) {
            Some(asked) => format!(
                "At {asked} years this start stands bare, so it is grown to {:.0}: a gap.\n",
                making.set.age
            ),
            None => String::new(),
        };
        let bare = match making.set.barren {
            true => format!(
                "{}. Look for no parameter; `finish` tells the gap.\n",
                belief::BARREN
            ),
            false => String::new(),
        };
        let mix = said["from"].as_object().map_or(0, |from| from.len());
        let alone = match mix > making.set.from.len() {
            true => format!(
                "{} alone fits better than the mix, so the tree starts from it.\n",
                starts::first(&making.set.from)
            ),
            false => String::new(),
        };
        let apart = aims::table(&[alike::aim()], &solved.metrics);
        let text = format!(
            "Look {n} of {LOOKS}, {:.0} of {LATE} s used. The solver grew {} trees in {} rounds.\n{alone}{younger}{bare}{}{apart}",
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
            set: making.set.clone(),
        });
        keep::write(making)?;
        Ok(Answer {
            text,
            picture: Some(picture),
        })
    }

    pub fn causes(&self, making: &mut Making, args: &Value) -> Result<Answer, Stop> {
        let shop = self.shop;
        let family = making.step(&Value::Null, "look")?.1.family.clone();
        let known = fit::known(&shop.starts, &making.set.from);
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
        let mut args = args.clone();
        if making.step(&args, "look")?.1.set.barren {
            belief::barren(&mut args);
        }
        let stands = belief::read(&args, &texts(&args, "gaps"))?;
        let text = record::finish(making, &args, Some(&stands), &self.shop.room)?;
        Ok(Answer {
            text,
            picture: None,
        })
    }
}
