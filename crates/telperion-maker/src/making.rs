//! One tree being made: how it begins, what it has cost and what it bore.
use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

use super::tint::Wanted;
use super::{belief, numbers, Making, Setting, Step};
use crate::reply::{refuse, Stop};
use crate::sheet::Tile;

/// What the seconds are booked under that others kept the card.
const WAIT: &str = "wait for the card";

impl Making {
    /// The making of `slug`, of which nothing is known yet but its sheet.
    pub fn new(slug: &str, target: Value, photographs: Vec<Tile>, begun: f64) -> Self {
        Self {
            slug: slug.to_string(),
            aims: numbers::of_sheet(&target),
            target,
            photographs,
            set: Setting {
                from: Vec::new(),
                flowers: None,
                fruit: None,
                wanted: Wanted::default(),
                bark_kept: false,
                twigs_kept: false,
                age: 0.0,
                heavy: false,
                barren: false,
                bare: false,
            },
            girth: None,
            steps: Vec::new(),
            told: BTreeSet::new(),
            begun,
            spent: BTreeMap::new(),
        }
    }

    /// Books `seconds` of work under `name`.
    pub fn book(&mut self, name: &str, seconds: f64) {
        *self.spent.entry(name.into()).or_default() += seconds;
    }

    /// Books `seconds` others kept the card, which are not its own.
    pub fn waited(&mut self, seconds: f64) {
        *self.spent.entry(WAIT.into()).or_default() += seconds;
    }

    /// Whether the engine has no part to bear what `step` was asked for: its
    /// parameters ask for it, and neither this look nor another shows any.
    pub fn barren(&self, step: &Step) -> bool {
        let asked = |s: &&Step| s.set.flowers.or(s.set.fruit).is_some();
        let never = self.steps.iter().filter(asked).all(|s| s.set.bare);
        let bloom = &step.family.bloom;
        let grows = bloom.fruit_set > 0.0 && bloom.fruit_load() > 0.0 && bloom.lasts > 0.0;
        let fruits = step.set.fruit.is_none() || grows;
        step.set.bare && never && bloom.flowers().is_some() && fruits
    }

    /// What is told of a last look that bore nothing; empty where it did.
    pub fn bareness(&self) -> String {
        match self.steps.last().filter(|last| last.set.barren) {
            Some(last) if self.barren(last) => format!(
                "{}. Look for no parameter; `finish` tells the gap.\n",
                belief::BARREN
            ),
            Some(_) => "It bears nothing here: a move took its flowers or fruit.\n".into(),
            None => String::new(),
        }
    }

    /// The seconds from `begin` to `now`, without those it waited for the card.
    pub fn own(&self, now: f64) -> f64 {
        now - self.begun - self.spent.get(WAIT).unwrap_or(&0.0)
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
