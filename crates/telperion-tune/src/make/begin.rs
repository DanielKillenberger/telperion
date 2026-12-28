//! How a making begins, or is taken up where another agent left it.
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, PoisonError};

use pollster::block_on;
use serde_json::Value;
use telperion_maker::{aims, record, text, Answer, Making, LATE, LOOKS, STEPS};

use super::hands::now;
use super::keep::{self, Place};
use super::{shelf, views, Client, Held};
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

impl Client<'_> {
    /// What a client holds before it has begun a tree.
    pub fn nothing() -> Mutex<Option<BTreeMap<String, Arc<Mutex<Held>>>>> {
        Mutex::new(Some(BTreeMap::new()))
    }

    /// The making of the species `args` names: the one `held`, or the last that
    /// was left open.
    pub fn making(
        &self,
        args: &Value,
        held: Option<Arc<Mutex<Held>>>,
    ) -> Result<Arc<Mutex<Held>>, Stop> {
        let slug = text(args, "species")?;
        if let Some(held) = held {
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

    /// The making of the species `args` names that this client works on.
    pub fn held(&self, args: &Value) -> Option<Arc<Mutex<Held>>> {
        let makings = self.makings.lock().unwrap_or_else(PoisonError::into_inner);
        makings.as_ref()?.get(args["species"].as_str()?).cloned()
    }

    /// Finishes the tree `held`. Asked again just the same, also by a
    /// client that lost the first answer on the way, it answers what it answered
    /// and writes nothing; a client that holds no tree judges none.
    pub fn finishing(&self, args: &Value, held: Option<Arc<Mutex<Held>>>) -> Result<Answer, Stop> {
        let slug = text(args, "species")?;
        record::plain(slug)?;
        if let Some(held) = held {
            let mut held = held.lock().unwrap_or_else(PoisonError::into_inner);
            return match keep::answered(&held.place.at, args) {
                Some(text) => Ok(said(text)),
                None => held.finish(self.shop, args, true).map(said),
            };
        }
        keep::told(&self.shop.species.join(slug), args)
            .map(said)
            .ok_or_else(|| unbegun(slug))
    }

    /// Leaves every tree to whoever takes it up next; a call still at work
    /// keeps its own to its end.
    pub fn leave(&self) {
        let mut makings = self.makings.lock().unwrap_or_else(PoisonError::into_inner);
        *makings = None;
    }

    pub(super) fn hold(&self, held: Held) -> Arc<Mutex<Held>> {
        let slug = held.making.slug.clone();
        let held = Arc::new(Mutex::new(held));
        let mut makings = self.makings.lock().unwrap_or_else(PoisonError::into_inner);
        // A client that has left holds nothing any more.
        if let Some(makings) = makings.as_mut() {
            makings.insert(slug, held.clone());
        }
        held
    }

    /// The making kept in `place`, held for this agent.
    pub(super) fn taken_up(&self, slug: &str, place: Place) -> Result<Arc<Mutex<Held>>, Stop> {
        let mut held = keep::read(slug, &self.shop.species.join(slug), place)?;
        let before = held.making.spent.clone();
        block_on(self.shop.maker().learnt(&mut held.making))?;
        held.log(&before);
        Ok(self.hold(held))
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
        let held = self.taken_up(slug, place)?;
        let held = held.lock().unwrap_or_else(PoisonError::into_inner);
        let making = &held.making;
        let n = making.steps.len();
        let facts = record::opening(
            &making.target,
            &making.aims,
            &making.photographs,
            &self.shop.shelf.starts,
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
                making.own(now()),
                making.bareness(),
                aims::table(&making.aims, &making.steps[n - 1].metrics)
            ),
            pictures,
        }))
    }

    pub fn begin(&self, args: &Value) -> Result<Answer, Stop> {
        let begun = now();
        let slug = text(args, "species")?.to_string();
        record::plain(&slug)?;
        // A Mac's disk opens the same folder under another case.
        if slug.contains(|c: char| c.is_ascii_uppercase()) {
            return Err(refuse("bad-name", format!("{slug}: in small letters")));
        }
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
        let place = keep::fresh(&folder)?;
        let gallery = shelf::gallery(
            &self.shop.species.join(shelf::FOLDER),
            &self.shop.shelf.starts,
        );
        let waited = self.shop.card.waited();
        let image = views::first(
            &self.shop.card,
            &photographs,
            &self.shop.shelf.starts,
            &gallery,
            &self.shop.room,
        )?;
        let picture = views::save(&image, &place.at.join("begin.jpg"))?;
        let mut making = Making::new(&slug, target, photographs, begun);
        let facts = record::opening(
            &making.target,
            &making.aims,
            &making.photographs,
            &self.shop.shelf.starts,
        );
        let mut text = format!("{STEPS}\n{facts}");
        if self.shop.shelf.starts.iter().any(|s| s.id == slug) {
            text += &format!("{slug} is made new: take no build from the start of its name.\n");
        }
        making.book("begin", now() - begun);
        making.waited(self.shop.card.waited() - waited);
        self.hold(Held { making, place });
        Ok(Answer {
            text,
            pictures: vec![picture],
        })
    }
}
