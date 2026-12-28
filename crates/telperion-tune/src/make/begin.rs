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
}
