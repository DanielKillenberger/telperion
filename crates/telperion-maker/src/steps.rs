//! What each of the maker's tools does with a species.
use std::collections::BTreeSet;

use serde_json::{json, Value};
use telperion_core::Family;

use super::aims::{self, Aim};
use super::fit::{self, Fit};
use super::moves::{self, Move};
use super::parts::{self, Part};
use super::starts::{self, Start};
use super::sweep;
use super::tint::Wanted;
use super::{alike, causes, numbers, seeded, tint};
use super::{Hands, Maker, Making, Near, Scene, Setting, Step, AGAIN, LATE, LOOKS, SEEDS};
use crate::measure::Flat;
use crate::reply::{refuse, Stop};
use crate::sheet::{look, Image, Tile};

/// A month, as a share of the year.
/// The most times colours are corrected for one look.
const TINTS: usize = 2;

/// What a tool answers: a text and the JPEGs it drew.
pub struct Answer {
    pub text: String,
    pub pictures: Vec<Vec<u8>>,
}

/// `args[name]` as a text.
pub fn text<'a>(args: &'a Value, name: &str) -> Result<&'a str, Stop> {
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

/// The builds a tree starts from: those `args` name, else the sheet's own.
pub fn builds(target: &Value, args: &Value) -> Option<Vec<(String, f64)>> {
    let alone = |id: &str| vec![(id.to_string(), 1.0)];
    weights(&args["from"]).or(target["start"].as_str().map(alone))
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

/// The two trees of a look: the first in summer leaf, the second in flower or,
/// with none, in fruit.
fn pair(family: &Family, set: &Setting) -> [Family; 2] {
    let at = |seed: u32, when| starts::shown(&seeded(family, seed), when);
    [at(SEEDS[0], None), at(SEEDS[1], set.flowers.or(set.fruit))]
}

/// The tree whose spray is drawn: where it both flowers and fruits, in fruit.
fn bearing(family: &Family, set: &Setting) -> Option<Family> {
    let when = set.fruit.or(set.flowers)?;
    Some(starts::shown(&seeded(family, SEEDS[1]), Some(when)))
}

/// The pictures of `family` as it stands in `scene`, its colours fitted to the
/// photographs.
async fn pictured(
    m: &mut Making,
    scene: &mut impl Scene,
    mut family: Family,
    metrics: &Flat,
    fresh: bool,
) -> Result<(Family, Vec<Tile>, Near), Stop> {
    let (bears, asked) = (scene.bears(), m.set.flowers.or(m.set.fruit).is_some());
    m.set.barren = asked && bears.last() != Some(&true);
    m.set.bare = asked && !bears.contains(&true);
    let mut near = scene.near(0, &pair(&family, &m.set)[0], metrics).await?;
    if fresh {
        let seen = Wanted::of(&m.photographs, &near.bark, &near.spray);
        m.set.wanted = seen.or(m.set.wanted);
    }
    if m.set.bark_kept {
        m.set.wanted.bark = None;
    }
    for _ in 0..TINTS {
        let made = tint::matched(&family, &m.set.wanted, &near.bark, &near.spray)?;
        let Some(made) = made else { break };
        family = made;
        near = scene.near(0, &pair(&family, &m.set)[0], metrics).await?;
    }
    if let Some(ripe) = bearing(&family, &m.set) {
        near.spray = scene.near(bears.len() - 1, &ripe, metrics).await?.spray;
    }
    let whole = scene.whole(&pair(&family, &m.set)).await?;
    Ok((family, whole, near))
}

impl<H: Hands> Maker<'_, H> {
    /// Reads what each parameter does to the trees this one starts from.
    pub async fn learnt(&self, making: &mut Making) -> Result<(), Stop> {
        let (at, from) = (self.hands.now(), making.set.from.clone());
        let named = |s: &&Start| from.iter().any(|(id, _)| *id == s.id);
        // A tree taken up again may come from starts that have all gone since.
        if !self.shelf.starts.iter().any(|s| named(&s)) {
            starts::named(&self.shelf.starts, starts::first(&from))?;
        }
        let mut learnt = Ok(());
        for start in self.shelf.starts.iter().filter(named) {
            learnt = self.hands.learn(start, &self.shelf.rows).await;
            if learnt.is_err() {
                break;
            }
        }
        making.book("learn", self.hands.now() - at);
        learnt
    }

    /// The start `named` says a part of the tree comes from, else the first.
    fn part(&self, args: &Value, name: &str, first: &str) -> Result<&Start, Stop> {
        starts::named(&self.shelf.starts, args[name].as_str().unwrap_or(first))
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
        let wood = args["wood"].as_str().ok_or_else(|| {
            let why = "name under `wood` the start whose timber is nearest the species': its kin, or one as hard and heavy";
            refuse("no-wood", why)
        })?;
        let mut family = starts::between(&self.shelf.starts, from, wood, age)?;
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
            (ripe, short) = starts::fruiting(&mut family, &args["fruit"], flowers)?;
            fruit = Some(ripe);
        } else {
            starts::flowering(&mut family, flowers);
        }
        if bloom.is_object() {
            starts::petals(&mut family, text(bloom, "colour")?)?;
        }
        Ok(Dressed {
            family,
            flowers,
            fruit,
            short,
        })
    }

    pub async fn start(&self, making: &mut Making, args: &Value) -> Result<Answer, Stop> {
        if making.steps.len() >= LOOKS {
            return Err(refuse("no-look-left", "call finish"));
        }
        let from = builds(&making.target, args);
        let from = from.ok_or_else(|| Stop::Usage("from names no start".into()))?;
        let first = starts::first(&from);
        let dressed = self.dressed(&making.target, &from, first, args)?;
        let mut entries = vec![(from.clone(), dressed.family)];
        for (id, _) in from.iter().filter(|_| from.len() > 1) {
            let one = vec![(id.clone(), 1.0)];
            // A part that cannot stand alone at this age is no choice.
            if let Ok(alone) = self.dressed(&making.target, &one, first, args) {
                entries.push((one, alone.family));
            }
        }
        let mut aims = numbers::of_sheet(&making.target);
        aims::lay(&mut aims, &args["seen"])?;
        making.aims = aims;
        making.set.bark_kept = args["keep_bark"] == true;
        making.set.twigs_kept = args["keep_twigs"] == true;
        making.girth = self.part(args, "bark", first)?.trunk(self.hands).await;
        making.set.from.clone_from(&from);
        self.learnt(making).await?;
        (making.set.flowers, making.set.fruit) = (dressed.flowers, dressed.fruit);
        making.set.wanted = Wanted::told(args);
        let mut said = args.clone();
        said.as_object_mut().map(|said| said.remove("species"));
        let fit = self.best(making, entries).await?;
        let look = self.look(making, fit, BTreeSet::new(), true, said);
        let mut look = look.await?;
        if !dressed.short.is_empty() {
            let short = dressed.short.join("; ");
            look.text += &format!("The fruit is not as told, a gap: {short}.\n");
        }
        if dressed.fruit.is_some()
            && dressed
                .flowers
                .or(args["fruit"]["flowers"].as_f64())
                .is_none()
        {
            look.text += "When it flowers is a guess, set back from the harvest: say `flowers` of the fruit where you know it.\n";
        }
        Ok(look)
    }

    pub async fn improve(&self, making: &mut Making, args: &Value) -> Result<Answer, Stop> {
        let rows = &self.shelf.rows;
        if making.steps.len() >= LOOKS {
            let why = format!("{LOOKS} looks are used; call finish, with `look` to name the best");
            return Err(refuse("no-look-left", why));
        }
        if making.own(self.hands.now()) > LATE {
            let why = "the time is used; call finish, with `look` to name the best";
            return Err(refuse("no-time-left", why));
        }
        let (_, from) = making.step(args, "back_to")?;
        let moves = Move::all(&args["moves"])?;
        let set = from.set.clone();
        let touched = moves::touching(&moves, rows, Part::Bark);
        if let Some(row) = touched.filter(|_| set.bark_kept) {
            let why = format!("the bark is kept as its start has it, so {row} stays");
            return Err(refuse("bark-kept", why));
        }
        if let Some(row) = moves::twig(&moves).filter(|_| set.twigs_kept) {
            let why = format!("the twigs are kept as their start has them, so {row} stays");
            return Err(refuse("twigs-kept", why));
        }
        let (family, moved) = moves::made(&from.family, rows, &moves)?;
        let looks = moves::looks(&moves);
        let (mut held, kept) = (from.held.clone(), from.kept.clone());
        held.extend(moved);
        making.set = set;
        aims::lay(&mut making.aims, &args["seen"])?;
        making.set.wanted.bark = looks.bark.or(making.set.wanted.bark);
        making.set.wanted.leaves = looks.leaves.or(making.set.wanted.leaves);
        let said = json!({"why": args["why"], "moves": args["moves"],
            "back_to": args["back_to"], "seen": args["seen"]});
        self.solve_and_look(making, family, held, kept, said).await
    }

    /// Fits `family`, holding what is `kept` of its start, and looks.
    pub async fn solve_and_look(
        &self,
        making: &mut Making,
        family: Family,
        held: BTreeSet<String>,
        kept: Vec<Aim>,
        said: Value,
    ) -> Result<Answer, Stop> {
        let fit = self.fitted(making, family, &held, Some(kept), AGAIN);
        let fit = fit.await?;
        self.look(making, fit, held, false, said).await
    }

    /// Draws `family` as the next look, its bark fitted to its trunk and the
    /// colours to the photographs.
    async fn drawn(
        &self,
        m: &mut Making,
        mut family: Family,
        metrics: &Flat,
        fresh: bool,
    ) -> Result<(Family, Image), Stop> {
        let trunk = aims::read(metrics, "trunk_m").filter(|t| *t > 0.0);
        let girth = m.girth.take().filter(|w| *w > 0.0 && !m.set.bark_kept);
        if let Some((was, is)) = girth.zip(trunk) {
            family = parts::girthed(&family, is / was)?;
        }
        let mut trees = pair(&family, &m.set).to_vec();
        let both = m.set.fruit.is_some() && m.set.flowers.is_some();
        trees.extend(bearing(&family, &m.set).filter(|_| both));
        let mut scene = self.hands.stand(trees, sweep::nodes(metrics)).await?;
        let drawn = pictured(m, &mut scene, family, metrics, fresh).await;
        // What others kept the card is not its own, though the look failed.
        m.waited(scene.waited());
        drop(scene);
        let (family, whole, Near { bark, spray }) = drawn?;
        Ok((family, look(&m.photographs, whole, bark, spray)))
    }

    /// Draws what was solved and keeps it as the next step. A tree `fresh` from
    /// its start is coloured by the photographs first.
    async fn look(
        &self,
        making: &mut Making,
        (solved, kept): Fit,
        held: BTreeSet<String>,
        fresh: bool,
        said: Value,
    ) -> Result<Answer, Stop> {
        let at = self.hands.now();
        let drawn = self.drawn(making, solved.family, &solved.metrics, fresh);
        let drawn = drawn.await;
        making.book("draw", self.hands.now() - at);
        let (family, image) = drawn?;
        let n = making.steps.len() + 1;
        let picture = image.jpeg()?;
        let asked = making.target["age_asked"].as_f64();
        let younger = match asked.filter(|asked| making.set.age < *asked) {
            Some(asked) => format!(
                "At {asked} years this start stands bare, so it is grown to {:.0}: a gap.\n",
                making.set.age
            ),
            None => String::new(),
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
        making.steps.push(Step {
            family,
            metrics: solved.metrics,
            held,
            kept,
            said,
            set: making.set.clone(),
        });
        let bare = making.bareness();
        let metrics = &making.steps[n - 1].metrics;
        let text = format!(
            "Look {n} of {LOOKS}, {:.0} of {LATE} s used. The solver grew {} trees in {} rounds.\n{alone}{younger}{bare}{}{}{apart}",
            making.own(self.hands.now()),
            solved.grown,
            solved.rounds,
            aims::table(&making.aims, metrics),
            aims::boughs(metrics)
        );
        Ok(Answer {
            text,
            pictures: vec![picture],
        })
    }

    pub fn causes(&self, making: &mut Making, args: &Value) -> Result<Answer, Stop> {
        let family = making.step(&Value::Null, "look")?.1.family.clone();
        let known = fit::known(&self.shelf.starts, &making.set.from);
        // The start with the largest share answers for a blend.
        let most = known.iter().max_by(|a, b| a.0.total_cmp(&b.0));
        let (_, sweep) = most.expect("a species starts from a tree");
        let faults = texts(args, "faults");
        if faults.is_empty() {
            return Err(Stop::Usage("faults names none".into()));
        }
        Ok(Answer {
            text: causes::answer(&faults, &self.shelf.rows, &family, sweep, &mut making.told),
            pictures: Vec::new(),
        })
    }
}

#[cfg(test)]
#[path = "steps_tests.rs"]
mod tests;
