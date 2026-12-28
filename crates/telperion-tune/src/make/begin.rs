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

impl Maker<'_> {
    /// The species `args` names, where its making has begun.
    pub fn making(&self, args: &Value) -> Result<Arc<Mutex<Making>>, Stop> {
        let slug = text(args, "species")?;
        let makings = self.makings.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(held) = makings.get(slug) {
            return Ok(held.clone());
        }
        drop(makings);
        // Its agent may have lost the server on the way.
        record::plain(slug)?;
        let last = keep::made(&self.shop.species.join(slug));
        let last = last.first().filter(|at| keep::open(at));
        let place = last.and_then(|at| keep::take(at, false));
        let place =
            place.ok_or_else(|| refuse("not-begun", format!("call begin for {slug} first")))?;
        self.taken_up(slug, place)
    }

    /// What `finish` answered before, where its answer was lost on the way and
    /// it is asked for again.
    pub fn answered(&self, args: &Value) -> Result<Option<Answer>, Stop> {
        let slug = text(args, "species")?;
        record::plain(slug)?;
        let makings = self.makings.lock().unwrap_or_else(PoisonError::into_inner);
        let held = makings.get(slug).cloned();
        drop(makings);
        let at = match held {
            Some(held) => {
                let held = held.lock().unwrap_or_else(PoisonError::into_inner);
                Some(held.place.at.clone())
            }
            // Of another agent's tree the newest answers nothing.
            None => keep::made(&self.shop.species.join(slug)).into_iter().next(),
        };
        let text = at.and_then(|at| keep::answered(&at, args));
        Ok(text.map(|text| Answer {
            text,
            pictures: Vec::new(),
        }))
    }

    /// Leaves every tree to whoever takes it up next; a call still at work
    /// keeps its own to its end.
    pub fn leave(&self) {
        let mut makings = self.makings.lock().unwrap_or_else(PoisonError::into_inner);
        makings.clear();
    }

    pub(super) fn hold(&self, making: Making) -> Arc<Mutex<Making>> {
        let slug = making.slug.clone();
        let making = Arc::new(Mutex::new(making));
        let mut makings = self.makings.lock().unwrap_or_else(PoisonError::into_inner);
        makings.insert(slug, making.clone());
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
        makings.remove(slug);
        drop(makings);
        let Some(place) = keep::left(&self.shop.species.join(slug)) else {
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
