//! A making as it stands after its last look, kept beside its sheets: an agent
//! whose connection drops loses no look, and the next one goes on from there.
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{File, TryLockError};
use std::path::{Path, PathBuf};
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
const TAKEN: &str = "taken";
/// What `finish` leaves, last of all.
pub const RECORD: &str = "record.json";
/// How long a new agent waits for a look the last one left half done.
const PATIENCE: Duration = Duration::from_secs(30);
const NAP: Duration = Duration::from_millis(100);

/// A making's folder while one agent works in it; no other does, in this
/// process or another, and the system frees it with whoever held it.
pub struct Place {
    pub at: PathBuf,
    _taken: File,
}

/// The folder `at`, `new` or known, where nobody else works in it.
pub fn take(at: &Path, new: bool) -> Result<Option<Place>, Stop> {
    let io = |e: std::io::Error| refuse("io", format!("{}: {e}", at.display()));
    let mut how = File::options();
    let file = how.write(true).create(new).truncate(false);
    let taken = file.open(at.join(TAKEN)).map_err(io)?;
    match taken.try_lock() {
        Ok(()) => Ok(Some(Place {
            at: at.to_path_buf(),
            _taken: taken,
        })),
        Err(TryLockError::WouldBlock) => Ok(None),
        Err(TryLockError::Error(e)) => Err(io(e)),
    }
}

/// Every making of the species in `folder`, the newest first.
pub fn made(folder: &Path) -> Vec<PathBuf> {
    let made = std::fs::read_dir(folder.join("made"));
    let number = |at: &Path| at.file_name()?.to_str()?.parse::<u32>().ok();
    let mut all: Vec<(u32, PathBuf)> = (made.into_iter().flatten().flatten())
        .filter_map(|entry| Some((number(&entry.path())?, entry.path())))
        .collect();
    all.sort_by(|a, b| b.cmp(a));
    all.into_iter().map(|(_, at)| at).collect()
}

/// Whether the making in `at` was finished.
fn finished(at: &Path) -> bool {
    at.join(RECORD).exists()
}

/// Whether the making in `at` got to a look by this very engine and no
/// further.
pub fn open(at: &Path) -> bool {
    let kept = || read_json(&at.join(STATE)).is_ok_and(|kept| kept["generator"] == GENERATOR);
    !finished(at) && kept()
}

/// The newest unfinished making in `folder`. While somebody works on it, be it
/// at its first look, it is waited for; an older one is no answer then.
pub fn left(folder: &Path) -> Result<Option<Place>, Stop> {
    let begun = Instant::now();
    loop {
        let mut busy = false;
        for at in made(folder) {
            if finished(&at) || !at.join(TAKEN).exists() {
                continue;
            }
            match take(&at, false)? {
                Some(place) if open(&at) => return Ok(Some(place)),
                Some(_) => {}
                None => {
                    busy = true;
                    break;
                }
            }
        }
        if !busy || begun.elapsed() > PATIENCE {
            return Ok(None);
        }
        std::thread::sleep(NAP);
    }
}

/// What `finish` answered in `at` where it was asked just this before.
pub fn answered(at: &Path, asked: &Value) -> Option<String> {
    let record = read_json(&at.join(RECORD)).ok()?;
    let same = record["asked"] == *asked;
    same.then(|| record["answer"].as_str().map(String::from))?
}

/// The last answer to a `finish` asked just so of a making in `folder`. A tree
/// left open since may be what the judgement is of, and then there is none.
pub fn told(folder: &Path, asked: &Value) -> Option<String> {
    let done = |at: &PathBuf| at.join(RECORD).metadata()?.modified();
    let closed = made(folder).into_iter().take_while(|at| !open(at));
    let all = closed.filter_map(|at| Some((done(&at).ok()?, answered(&at, asked)?)));
    all.max_by_key(|(done, _)| *done).map(|(_, answer)| answer)
}

impl Setting {
    fn wire(&self) -> Value {
        json!({"from": self.from, "flowers": self.flowers, "fruit": self.fruit,
            "bark": self.wanted.bark, "leaves": self.wanted.leaves, "age": self.age,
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
            age: told["age"].as_f64()?,
            heavy: told["heavy"] == true,
            barren: told["barren"] == true,
            bare: told["bare"] == true,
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
        "steps": steps, "spent": making.spent,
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
        // Another agent has not read what `causes` told the first.
        told: BTreeSet::new(),
        begun: Instant::now().checked_sub(before).ok_or_else(bad)?,
        spent,
        place,
    })
}

#[cfg(test)]
mod tests {
    use super::super::mcp::Tools;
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
                bare: false,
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
        };
        let agent = || Maker {
            shop: &shop,
            makings: Maker::nothing(),
        };
        let making = Making {
            slug: "elm".into(),
            place: record::fresh(&folder).unwrap(),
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
        assert!(take(&at, false).unwrap().is_none());
        assert!(agent().making(&args, None).is_err());
        let was: Vec<Value> = making.steps.iter().map(Step::wire).collect();
        let first = agent();
        first.hold(making);
        // Begun again over the same connection, it is shown as it stands.
        for look in ["look-1.jpg", "look-2.jpg"] {
            std::fs::write(at.join(look), look).unwrap();
        }
        let again = first.call("begin", &args, Tools::held(&first, &args));
        assert_eq!(again.unwrap().pictures.len(), 2);
        // It is freed as its client leaves, though the client's object stays.
        first.leave();
        // A newer tree somebody finished does not hide it, nor an empty one, and
        // of two asked alike the last answer counts.
        for n in 1..3 {
            let newer = record::fresh(&folder).unwrap().at;
            let other = json!({"asked": args, "answer": "another"});
            if n == 1 {
                write_json(&newer.join(RECORD), &other).unwrap();
            }
        }
        let found = left(&folder).unwrap().unwrap();
        assert_eq!(found.at, at);
        let second = agent();
        assert!(second.making(&args, None).is_err());
        assert_ne!(agent().finishing(&args, None).map(|a| a.text).ok(), None);
        let making = second.taken_up("elm", found).unwrap();
        {
            let mut making = making.lock().unwrap();
            let is: Vec<Value> = making.steps.iter().map(Step::wire).collect();
            assert_eq!(is, was);
            assert_eq!(making.spent["solve"], 20.5);
            assert!((70.0..75.0).contains(&making.begun.elapsed().as_secs_f64()));
            assert!(!finished(&at));
            let said = record::finish(&mut making, &args, false, &shop.room).unwrap();
            assert_eq!(answered(&at, &args), Some(said));
        }
        // The answer was lost on the way, so it is asked for again.
        let files = || [RECORD, "family.json"].map(|name| std::fs::read(at.join(name)).unwrap());
        let before = files();
        assert!(second.finishing(&args, second.held(&args)).is_ok());
        drop(making);
        second.leave();
        // Over a new connection too, though newer trees stand beside it.
        let third = agent();
        let again = third.finishing(&args, None).unwrap().text;
        assert_eq!(Some(again), answered(&at, &args));
        let other = json!({"species": "elm", "gaps": ["bark"], "left": []});
        assert!(third.finishing(&other, None).is_err());
        assert!(left(&folder).unwrap().is_none());
        // A tree somebody has open since is not judged by words about another.
        let newer = record::fresh(&folder).unwrap();
        write_json(&newer.at.join(STATE), &json!({"generator": GENERATOR})).unwrap();
        assert!(third.finishing(&args, None).is_err());
        assert_eq!(files(), before);
        // What a client that has left still begins is held by nobody.
        let place = take(&at, false).unwrap().unwrap();
        second.hold(read("elm", &folder, place).unwrap());
        assert!(take(&at, false).unwrap().is_some());
        std::fs::remove_dir_all(&species).unwrap();
    }

    #[test]
    fn a_first_look_still_being_drawn_is_waited_for() {
        let folder = std::env::temp_dir().join(format!("tune-look-{}", std::process::id()));
        let state = json!({"generator": GENERATOR});
        // An older one lies open, but this is the one somebody works on.
        let older = record::fresh(&folder).unwrap().at;
        write_json(&older.join(STATE), &state).unwrap();
        let place = record::fresh(&folder).unwrap();
        let at = place.at.clone();
        std::thread::scope(|scope| {
            scope.spawn(move || {
                std::thread::sleep(3 * NAP);
                write_json(&place.at.join(STATE), &state).unwrap();
                drop(place);
            });
            assert_eq!(left(&folder).unwrap().unwrap().at, at);
        });
        std::fs::remove_dir_all(&folder).unwrap();
    }
}
