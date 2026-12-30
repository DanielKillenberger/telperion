//! A making as it stands after its last look, told so it can be kept and taken
//! up again.
use std::collections::BTreeSet;

use serde_json::{json, Value};
use telperion_core::params;

use super::tint::Wanted;
use super::{aims, encoded, texts, unlimited, Making, Setting, Step};
use crate::measure::GENERATOR;
use crate::sheet::Tile;

impl Setting {
    fn wire(&self) -> Value {
        json!({"from": self.from, "flowers": self.flowers, "fruit": self.fruit,
            "bark": self.wanted.bark, "leaves": self.wanted.leaves,
            "bark_kept": self.bark_kept, "twigs_kept": self.twigs_kept, "age": self.age,
            "heavy": self.heavy, "barren": self.barren, "bare": self.bare})
    }

    fn unwire(told: &Value) -> Option<Self> {
        let held = |name: &str| serde_json::from_value(told[name].clone()).ok();
        Some(Self {
            from: serde_json::from_value(told["from"].clone()).ok()?,
            flowers: told["flowers"].as_f64(),
            fruit: told["fruit"].as_f64(),
            wanted: Wanted {
                bark: held("bark"),
                leaves: held("leaves"),
            },
            bark_kept: told["bark_kept"] == true,
            twigs_kept: told["twigs_kept"] == true,
            age: told["age"].as_f64()?,
            heavy: told["heavy"] == true,
            barren: told["barren"] == true,
            bare: told["bare"] == true,
        })
    }
}

impl Step {
    fn wire(&self) -> Value {
        json!({"family": encoded(self.family.clone()), "metrics": self.metrics,
            "held": self.held, "kept": aims::wire(&self.kept), "said": self.said,
            "set": self.set.wire()})
    }

    fn unwire(told: &Value) -> Option<Self> {
        let family = params::saved::read(told["family"].to_string().as_bytes()).ok()?;
        Some(Self {
            family: unlimited(family),
            metrics: serde_json::from_value(told["metrics"].clone()).ok()?,
            held: texts(told, "held").into_iter().collect(),
            kept: aims::unwire(&told["kept"]),
            said: told["said"].clone(),
            set: Setting::unwire(&told["set"])?,
        })
    }
}

impl Making {
    /// The making as it stands `now`.
    pub fn wire(&self, now: f64) -> Value {
        let steps: Vec<Value> = self.steps.iter().map(Step::wire).collect();
        json!({"generator": GENERATOR, "aims": aims::wire(&self.aims),
            "steps": steps, "spent": self.spent, "seconds": now - self.begun})
    }

    /// The making of `slug` as `wire` told it, taken up `now`.
    pub fn unwire(
        told: &Value,
        slug: &str,
        target: Value,
        photographs: Vec<Tile>,
        now: f64,
    ) -> Option<Self> {
        let steps = told["steps"].as_array().into_iter().flatten();
        let steps: Vec<Step> = steps.map(Step::unwire).collect::<Option<_>>()?;
        let before = told["seconds"].as_f64().filter(|s| *s >= 0.0)?;
        Some(Self {
            slug: slug.to_string(),
            photographs,
            target,
            aims: aims::unwire(&told["aims"]),
            set: steps.last()?.set.clone(),
            // Its bark was fitted to the trunk at the first look.
            girth: None,
            steps,
            // Another agent has not read what `causes` told the first.
            told: BTreeSet::new(),
            begun: now - before,
            spent: serde_json::from_value(told["spent"].clone()).ok()?,
        })
    }
}
