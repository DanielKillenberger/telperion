//! A making as it stands after its last look, kept beside its sheets: an agent
//! whose connection drops loses no look, and the next one goes on from there.
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use serde_json::{json, Value};
use telperion_core::params;

use super::refit::aims_in;
use super::tint::Wanted;
use super::work::texts;
use super::{aims, record, views, Making, Setting, Step};
use crate::measure::GENERATOR;
use crate::reply::{refuse, Stop};
use crate::session::{read_json, write_json};

const STATE: &str = "state.json";
/// How long a new agent waits for a look the last one left half done.
const PATIENCE: Duration = Duration::from_secs(30);
const NAP: Duration = Duration::from_millis(100);

/// The folders some agent of this server works in.
#[derive(Default, Clone)]
pub struct Places(Arc<Mutex<BTreeSet<PathBuf>>>);

/// One of them, until the agent leaves it.
pub struct Place {
    pub at: PathBuf,
    all: Places,
}

impl Places {
    /// The folder `at`, where nobody else works in it.
    pub fn take(&self, at: PathBuf) -> Option<Place> {
        let mut all = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let all = all.insert(at.clone()).then(|| self.clone())?;
        Some(Place { at, all })
    }

    /// The same, once the one who works there is done, if that is soon.
    pub fn wait(&self, at: &Path) -> Option<Place> {
        let begun = Instant::now();
        loop {
            let place = self.take(at.to_path_buf());
            if place.is_some() || begun.elapsed() > PATIENCE {
                return place;
            }
            std::thread::sleep(NAP);
        }
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        let mut all = self.all.0.lock().unwrap_or_else(PoisonError::into_inner);
        all.remove(&self.at);
    }
}

/// The last making of the species in `folder`, where it got to a look by this
/// very engine.
pub fn last(folder: &Path) -> Option<PathBuf> {
    let made = std::fs::read_dir(folder.join("made")).ok()?.flatten();
    let number = |at: &PathBuf| at.file_name()?.to_str()?.parse::<u32>().ok();
    let last = made
        .map(|entry| entry.path())
        .filter(|at| at.join(STATE).exists())
        .max_by_key(number)?;
    let kept = read_json(&last.join(STATE)).ok()?;
    (kept["generator"] == GENERATOR).then_some(last)
}

/// Whether the making in `at` was finished.
pub fn finished(at: &Path) -> bool {
    at.join("record.json").exists()
}

impl Setting {
    fn wire(&self) -> Value {
        json!({"from": self.from, "flowers": self.flowers, "fruit": self.fruit,
            "bark": self.wanted.bark, "leaves": self.wanted.leaves, "age": self.age,
            "heavy": self.heavy, "barren": self.barren})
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
            age: told["age"].as_f64()?,
            heavy: told["heavy"] == true,
            barren: told["barren"] == true,
        })
    }
}

impl Step {
    fn wire(&self) -> Value {
        json!({"family": crate::fit::encoded(self.family.clone()), "metrics": self.metrics,
            "held": self.held, "kept": aims::wire(&self.kept), "said": self.said,
            "set": self.set.wire()})
    }

    fn unwire(told: &Value) -> Option<Self> {
        let family = params::saved::read(told["family"].to_string().as_bytes()).ok()?;
        Some(Self {
            family: crate::fit::unlimited(family),
            metrics: serde_json::from_value(told["metrics"].clone()).ok()?,
            held: texts(told, "held").into_iter().collect(),
            kept: aims_in(&told["kept"]),
            said: told["said"].clone(),
            set: Setting::unwire(&told["set"])?,
        })
    }
}

/// Keeps `making`, whole or not at all.
pub fn write(making: &Making) -> Result<(), Stop> {
    let steps: Vec<Value> = making.steps.iter().map(Step::wire).collect();
    let state = json!({"generator": GENERATOR, "aims": aims::wire(&making.aims),
        "steps": steps, "told": making.told, "spent": making.spent,
        "seconds": making.begun.elapsed().as_secs_f64()});
    let at = making.place.at.join(STATE);
    let new = at.with_extension("new");
    write_json(&new, &state)?;
    let moved = std::fs::rename(&new, &at);
    moved.map_err(|e| refuse("io", format!("{}: {e}", at.display())))
}

/// The making of `slug` kept in `place`, as it stood after its last look.
pub fn read(slug: &str, folder: &Path, place: Place) -> Result<Making, Stop> {
    let told = read_json(&place.at.join(STATE))?;
    let bad = || refuse("bad-state", format!("{}", place.at.join(STATE).display()));
    let steps = told["steps"].as_array().into_iter().flatten();
    let steps: Option<Vec<Step>> = steps.map(Step::unwire).collect();
    let steps = steps.filter(|s| !s.is_empty()).ok_or_else(bad)?;
    let spent: BTreeMap<String, f64> =
        serde_json::from_value(told["spent"].clone()).map_err(|_| bad())?;
    let before = told["seconds"].as_f64().filter(|s| *s >= 0.0);
    let before = Duration::from_secs_f64(before.ok_or_else(bad)?);
    record::plain(slug)?;
    let target = read_json(&folder.join("target.json"))?;
    Ok(Making {
        slug: slug.to_string(),
        photographs: views::photographs(folder, &target),
        target,
        aims: aims_in(&told["aims"]),
        set: steps[steps.len() - 1].set.clone(),
        // Its bark was fitted to the trunk at the first look.
        girth: None,
        steps,
        told: texts(&told, "told").into_iter().collect(),
        begun: Instant::now().checked_sub(before).ok_or_else(bad)?,
        spent,
        place,
    })
}

#[cfg(test)]
mod tests {
    use super::super::{card::Card, room::Room, starts, sweep, Maker, Shop, SEEDS};
    use super::*;
    use crate::pictures::seeded;

    fn step(age: f64) -> Step {
        let mut family = params::by_identity("silver-birch").unwrap();
        family.age = age;
        let metrics = sweep::grown(&seeded(&family, SEEDS[0]), false).unwrap();
        let mut aim = super::super::alike::aim();
        aim.weight = 0.4;
        Step {
            family,
            metrics,
            held: BTreeSet::from(["/canopy/leafLength".to_string()]),
            kept: vec![aim],
            said: json!({"why": "a nudge"}),
            set: Setting {
                from: vec![("silver-birch".into(), 1.0)],
                flowers: Some(0.3),
                fruit: None,
                wanted: Wanted {
                    bark: Some([0.5, 0.25, 0.1]),
                    leaves: None,
                },
                age,
                heavy: false,
                barren: false,
            },
        }
    }

    #[test]
    fn an_agent_that_is_gone_after_look_2_leaves_a_tree_the_next_one_finishes() {
        let species = std::env::temp_dir().join(format!("tune-keep-{}", std::process::id()));
        let folder = species.join("elm");
        std::fs::create_dir_all(&folder).unwrap();
        write_json(&folder.join("target.json"), &json!({"age_asked": 6})).unwrap();
        let shop = Shop {
            species: species.clone(),
            room: Room::new(2),
            card: Card::new(),
            starts: starts::all(&species),
            rows: Vec::new(),
            places: Places::default(),
        };
        let agent = || Maker {
            shop: &shop,
            makings: Mutex::default(),
        };
        let making = Making {
            slug: "elm".into(),
            place: record::fresh(&folder, &shop.places).unwrap(),
            target: Value::Null,
            photographs: Vec::new(),
            aims: Vec::new(),
            set: step(5.0).set,
            girth: None,
            steps: vec![step(5.0), step(6.0)],
            told: BTreeSet::new(),
            begun: Instant::now() - Duration::from_secs(70),
            spent: BTreeMap::from([("solve".to_string(), 20.5)]),
        };
        write(&making).unwrap();
        let at = making.place.at.clone();
        let args = json!({"species": "elm", "gaps": [], "left": []});
        // While the first agent works on it, nobody else does.
        assert!(shop.places.take(at.clone()).is_none());
        assert!(agent().making(&args).is_err());
        let was: Vec<Value> = making.steps.iter().map(Step::wire).collect();
        drop(making);

        let second = agent();
        let making = second.making(&args).unwrap();
        {
            let mut making = making.lock().unwrap();
            let is: Vec<Value> = making.steps.iter().map(Step::wire).collect();
            assert_eq!(is, was);
            assert_eq!(making.spent["solve"], 20.5);
            assert!((70.0..75.0).contains(&making.begun.elapsed().as_secs_f64()));
            assert!(!finished(&at));
            let said = |m: &mut Making| record::finish(m, &args, None, &shop.room).unwrap();
            said(&mut making);
            assert!(finished(&at));
            let family = std::fs::read(at.join("family.json")).unwrap();
            // The answer was lost on the way, so it is asked for again.
            said(&mut making);
            assert_eq!(std::fs::read(at.join("family.json")).unwrap(), family);
        }
        drop((making, second));
        assert!(shop.places.take(at).is_some());
        std::fs::remove_dir_all(&species).unwrap();
    }
}
