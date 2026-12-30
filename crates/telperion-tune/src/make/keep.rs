//! A making as it stands after its last look, kept beside its sheets: an agent
//! whose connection drops loses no look, and the next one goes on from there.
use std::fs::{File, TryLockError};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::Value;
use telperion_maker::{record, Making, Shelf};

use super::hands::now;
use super::{views, Held};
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

/// The folder a new making of the species writes into: `made/<n>`.
pub fn fresh(folder: &Path) -> Result<Place, Stop> {
    let made = folder.join("made");
    let io = |e: std::io::Error| refuse("io", format!("{}: {e}", made.display()));
    std::fs::create_dir_all(&made).map_err(io)?;
    for n in 1.. {
        let at = made.join(n.to_string());
        match std::fs::create_dir(&at) {
            Ok(()) => {
                // Whoever looks for a tree left behind may have it this moment.
                if let Some(place) = take(&at, true)? {
                    return Ok(place);
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(io(e)),
        }
    }
    unreachable!("a free number")
}

/// Keeps `held`, whole or not at all.
pub fn write(held: &Held) -> Result<(), Stop> {
    let at = held.place.at.join(STATE);
    let new = at.with_extension("new");
    write_json(&new, &held.making.wire(now()))?;
    let moved = std::fs::rename(&new, &at);
    moved.map_err(|e| refuse("io", format!("{}: {e}", at.display())))
}

/// The making of `slug` kept in `place`, as it stood after its last look, to go
/// on with the starts of `shelf`.
pub fn read(slug: &str, folder: &Path, place: Place, shelf: Arc<Shelf>) -> Result<Held, Stop> {
    let at = place.at.join(STATE);
    let told = read_json(&at)?;
    record::slug(slug)?;
    let target = read_json(&folder.join("target.json"))?;
    let photographs = views::photographs(folder, &target);
    let making = Making::unwire(&told, slug, target, photographs, now());
    let making = making.ok_or_else(|| refuse("bad-state", at.display().to_string()))?;
    Ok(Held {
        making,
        place,
        shelf,
    })
}

#[cfg(test)]
mod tests {
    use serde_json::json;
    use std::collections::{BTreeMap, BTreeSet};
    use telperion_core::params;
    use telperion_maker::{seeded, tint::Wanted, Setting, Step, SEEDS};

    use super::super::mcp::Tools;
    use super::super::{card::Card, hands::Shop, room::Room, shelf, Client};
    use super::*;

    fn step(age: f64) -> Step {
        let mut family = params::by_identity("silver-birch").unwrap();
        family.age = age;
        let metrics = crate::measure::tree(&seeded(&family, SEEDS[0]), false).unwrap();
        Step {
            family,
            metrics,
            held: BTreeSet::from(["/canopy/leafLength".to_string()]),
            kept: telperion_maker::aims::unwire(
                &json!({"seeds_apart": {"range": [1.0, 9.0], "weight": 0.4}}),
            ),
            said: json!({"why": "a nudge"}),
            set: Setting {
                from: vec![("silver-birch".into(), 1.0)],
                flowers: Some(0.3),
                fruit: None,
                wanted: Wanted {
                    bark: Some([0.5, 0.25, 0.1]),
                    leaves: None,
                },
                bark_kept: true,
                twigs_kept: true,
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
            starts: shelf::Live::new(&species),
        };
        let agent = || Client {
            shop: &shop,
            makings: Client::nothing(),
        };
        let mut making = Making::new("elm", Value::Null, Vec::new(), now() - 70.0);
        making.steps = vec![step(5.0), step(6.0)];
        making.spent = BTreeMap::from([("solve".to_string(), 20.5)]);
        let state = |making: &Making| making.wire(0.0)["steps"].clone();
        let was = state(&making);
        let place = fresh(&folder).unwrap();
        let shelf = shop.starts.now();
        let held = Held {
            making,
            place,
            shelf: shelf.clone(),
        };
        write(&held).unwrap();
        let at = held.place.at.clone();
        let args = json!({"species": "elm", "gaps": [], "left": []});
        // While the first agent works on it, nobody else does.
        assert!(take(&at, false).unwrap().is_none());
        assert!(agent().making(&args, None).is_err());
        let first = agent();
        first.hold(held);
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
            let newer = fresh(&folder).unwrap().at;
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
            let mut held = making.lock().unwrap();
            let making = &held.making;
            assert_eq!(state(making), was);
            assert_eq!(making.spent["solve"], 20.5);
            assert!((70.0..75.0).contains(&(now() - making.begun)));
            assert!(!finished(&at));
            let said = held.finish(&shop, &args, false).unwrap();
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
        let newer = fresh(&folder).unwrap();
        write_json(&newer.at.join(STATE), &json!({"generator": GENERATOR})).unwrap();
        assert!(third.finishing(&args, None).is_err());
        assert_eq!(files(), before);
        // What a client that has left still begins is held by nobody.
        let place = take(&at, false).unwrap().unwrap();
        second.hold(read("elm", &folder, place, shelf).unwrap());
        assert!(take(&at, false).unwrap().is_some());
        std::fs::remove_dir_all(&species).unwrap();
    }

    #[test]
    fn a_first_look_still_being_drawn_is_waited_for() {
        let folder = std::env::temp_dir().join(format!("tune-look-{}", std::process::id()));
        let state = json!({"generator": GENERATOR});
        // An older one lies open, but this is the one somebody works on.
        let older = fresh(&folder).unwrap().at;
        write_json(&older.join(STATE), &state).unwrap();
        let place = fresh(&folder).unwrap();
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
