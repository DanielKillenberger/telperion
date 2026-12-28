//! How a making begins, or is taken up where another agent left it.
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Instant;

use serde_json::Value;

use super::keep::{self, Place};
use super::mcp::Answer;
use super::tint::Wanted;
use super::work::text;
use super::{aims, numbers, record, starts, views};
use super::{Maker, Making, Setting, LATE, LOOKS, STEPS};
use crate::reply::{refuse, Stop};
use crate::session::read_json;

fn unbegun(slug: &str) -> Stop {
    refuse("not-begun", format!("call begin for {slug} first"))
}

fn said(text: String) -> Answer {
    Answer {
        text,
        pictures: Vec::new(),
    }
}

impl Maker<'_> {
    /// What a client holds before it has begun a tree.
    pub fn nothing() -> Mutex<Option<BTreeMap<String, Arc<Mutex<Making>>>>> {
        Mutex::new(Some(BTreeMap::new()))
    }

    /// The species `args` names, where its making has begun.
    pub fn making(&self, args: &Value) -> Result<Arc<Mutex<Making>>, Stop> {
        let slug = text(args, "species")?;
        if let Some(held) = self.held(slug) {
            return Ok(held);
        }
        // Its agent may have lost the server on the way.
        record::plain(slug)?;
        let last = keep::made(&self.shop.species.join(slug));
        let place = match last.first().filter(|at| keep::open(at)) {
            Some(at) => keep::take(at, false)?,
            None => None,
        };
        self.taken_up(slug, place.ok_or_else(|| unbegun(slug))?)
    }

    /// The making of `slug` this client works on.
    fn held(&self, slug: &str) -> Option<Arc<Mutex<Making>>> {
        let makings = self.makings.lock().unwrap_or_else(PoisonError::into_inner);
        makings.as_ref()?.get(slug).cloned()
    }

    /// Finishes the tree this client holds. Asked again just the same, also by a
    /// client that lost the first answer on the way, it answers what it answered
    /// and writes nothing; a client that holds no tree judges none.
    pub fn finishing(&self, args: &Value) -> Result<Answer, Stop> {
        let slug = text(args, "species")?;
        record::plain(slug)?;
        if let Some(held) = self.held(slug) {
            let mut making = held.lock().unwrap_or_else(PoisonError::into_inner);
            return match keep::answered(&making.place.at, args) {
                Some(text) => Ok(said(text)),
                None => self.finish(&mut making, args),
            };
        }
        for at in keep::made(&self.shop.species.join(slug)) {
            if keep::open(&at) {
                // The judgement may be of this one, which nobody has shown it.
                break;
            }
            if let Some(text) = keep::answered(&at, args) {
                return Ok(said(text));
            }
        }
        Err(unbegun(slug))
    }

    /// Leaves every tree to whoever takes it up next; a call still at work
    /// keeps its own to its end.
    pub fn leave(&self) {
        let mut makings = self.makings.lock().unwrap_or_else(PoisonError::into_inner);
        *makings = None;
    }

    pub(super) fn hold(&self, making: Making) -> Arc<Mutex<Making>> {
        let slug = making.slug.clone();
        let making = Arc::new(Mutex::new(making));
        let mut makings = self.makings.lock().unwrap_or_else(PoisonError::into_inner);
        // A client that has left holds nothing any more.
        if let Some(makings) = makings.as_mut() {
            makings.insert(slug, making.clone());
        }
        making
    }

    /// The making kept in `place`, held for this agent.
    pub(super) fn taken_up(&self, slug: &str, place: Place) -> Result<Arc<Mutex<Making>>, Stop> {
        let mut making = keep::read(slug, &self.shop.species.join(slug), place)?;
        self.learnt(&mut making)?;
        Ok(self.hold(making))
    }

    /// The unfinished tree of `slug` another agent left, told so the next one
    /// goes on from its last look; none where there is none.
    fn left(&self, slug: &str) -> Result<Option<Answer>, Stop> {
        // One this client's own agent left is on the disk as well.
        let mut makings = self.makings.lock().unwrap_or_else(PoisonError::into_inner);
        makings.as_mut().and_then(|makings| makings.remove(slug));
        drop(makings);
        let Some(place) = keep::left(&self.shop.species.join(slug))? else {
            return Ok(None);
        };
        let at = place.at.clone();
        let making = self.taken_up(slug, place)?;
        let making = making.lock().unwrap_or_else(PoisonError::into_inner);
        let n = making.steps.len();
        let facts = record::opening(
            &making.target,
            &making.aims,
            &making.photographs,
            &self.shop.starts,
        );
        let (mut told, mut pictures) = (String::new(), Vec::new());
        for (k, step) in (1..).zip(&making.steps) {
            let sheet = at.join(format!("look-{k}.jpg"));
            let picture = std::fs::read(&sheet);
            pictures.push(picture.map_err(|e| refuse("io", format!("{}: {e}", sheet.display())))?);
            told += &format!("Look {k} was told {}.\n", step.said);
        }
        Ok(Some(Answer {
            text: format!(
                "{STEPS}\n{facts}\nThis tree was begun before and stands at look {n} of {LOOKS}, {:.0} of {LATE} s used; its looks are shown below in their order. Go on from it with step 3, or `finish`; `begin` with `anew` starts over.\n{told}{}Look {n}:\n{}",
                making.own(),
                making.bareness(),
                aims::table(&making.aims, &making.steps[n - 1].metrics)
            ),
            pictures,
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
        let place = record::fresh(&folder)?;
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
            pictures: vec![picture],
        })
    }
}
