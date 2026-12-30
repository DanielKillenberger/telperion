//! The starts as files: the accepted trees kept as saved documents beside the
//! target sheets, and what was read of each start once.
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

use pollster::block_on;
use serde_json::{json, Value};
use telperion_core::params;
use telperion_maker::readings;
use telperion_maker::starts::{self, digest, Start};
use telperion_maker::sweep::{self, Row, Sweep};
use telperion_maker::{Grower, Shelf, SEEDS};

use crate::measure::GENERATOR;
use crate::reply::{refuse, Stop};
use crate::session::{read_json, write_json};

const SWEEP: &str = ".sweep.json";
/// The folder of accepted trees beside the species' own.
pub const FOLDER: &str = "_starts";
const ENDING: &str = ".family.json";

/// The accepted trees in `folder`: each one's name and the bytes of its file.
fn files(folder: &Path) -> Vec<(String, Vec<u8>)> {
    let mut out = Vec::new();
    for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if let Some(id) = name.strip_suffix(ENDING) {
            out.push((
                id.to_string(),
                std::fs::read(entry.path()).unwrap_or_default(),
            ));
        }
    }
    out.sort();
    out
}

fn saved(files: &[(String, Vec<u8>)]) -> Vec<Start> {
    let read = |(id, bytes): &(String, Vec<u8>)| match params::saved::read(bytes) {
        Ok(family) => Some(Start::new(id, family)),
        Err(why) => {
            eprintln!("tune: {id}{ENDING} is no start: {why}");
            None
        }
    };
    files.iter().filter_map(read).collect()
}

fn shelf(files: &[(String, Vec<u8>)]) -> Shelf {
    let starts = starts::all(saved(files));
    let families: Vec<_> = starts.iter().map(|s| s.family.clone()).collect();
    let rows = sweep::rows_of(&families);
    Shelf { starts, rows }
}

/// Every start of `species`, an accepted tree in place of a preset of its
/// name, and the rows on the scale they give.
pub fn of(species: &Path) -> Shelf {
    shelf(&files(&species.join(FOLDER)))
}

/// The starts of a server that outlives a change to them.
pub struct Live {
    folder: PathBuf,
    /// The files last read, and the starts they gave.
    read: Mutex<(Vec<(String, Vec<u8>)>, Arc<Shelf>)>,
}

impl Live {
    pub fn new(species: &Path) -> Self {
        let folder = species.join(FOLDER);
        let files = files(&folder);
        let shelf = Arc::new(shelf(&files));
        Self {
            folder,
            read: Mutex::new((files, shelf)),
        }
    }

    /// The starts as their files stand now. They are read again only where a
    /// file has changed; a tree already begun keeps those it began with.
    pub fn now(&self) -> Arc<Shelf> {
        let mut read = self.read.lock().unwrap_or_else(PoisonError::into_inner);
        let files = files(&self.folder);
        if files != read.0 {
            eprintln!("tune: the starts have changed and are read again");
            let shelf = Arc::new(shelf(&files));
            *read = (files, shelf);
        }
        read.1.clone()
    }
}

/// Where the picture of every start is kept, by what they are.
pub fn gallery(folder: &Path, starts: &[Start]) -> PathBuf {
    let points: Vec<_> = starts.iter().map(|s| params::metadata(&s.family)).collect();
    let key = digest(&json!(points).to_string());
    folder.join(format!("begin-{GENERATOR}-{key}.jpg"))
}

/// Reads what each row does to `start`, from `folder` where it was read
/// before; an older generator's reading of the same tree still tells the solver
/// where to begin, and it corrects itself as it goes. `anew` reads it for this one.
pub fn learn(
    start: &Start,
    rows: &[Row],
    folder: &Path,
    grower: &impl Grower,
    anew: bool,
) -> Result<(), Stop> {
    let reading = start.reading.lock();
    let _reading = reading.unwrap_or_else(PoisonError::into_inner);
    if start.sweep.get().is_some() {
        return Ok(());
    }
    let at = place(start, rows, folder);
    let same = |told: &Value| readings::same_tree(told, start);
    let older = || newest(folder, &start.id).filter(|told| !anew && same(told));
    // One kept before readings said what they were taken of is taken again.
    let whole = |told: &Value| !anew || readings::fitting(told, start, rows).is_ok();
    let kept = read_json(&at).ok().filter(whole).or_else(older);
    let kept = kept.and_then(|v| Sweep::unwire(&v));
    let swept = match kept {
        Some(kept) => kept,
        None => {
            eprintln!("tune: reading what each parameter does to {}", start.id);
            let swept = block_on(sweep::sweep(&start.family, rows, SEEDS[0], grower));
            let swept = swept.map_err(|why| refuse("build-refused", why))?;
            write_json(&at, &readings::kept(&swept, GENERATOR, start, rows))?;
            swept
        }
    };
    start.sweep.get_or_init(|| swept);
    Ok(())
}

/// Where this generator's reading of `start` is kept.
fn place(start: &Start, rows: &[Row], folder: &Path) -> PathBuf {
    let point = json!([params::metadata(&start.family), sweep::scale(rows)]);
    let key = digest(&point.to_string());
    folder.join(format!("{}-{GENERATOR}-{key}{SWEEP}", start.id))
}

/// The last sweep of the start `id`, by whichever generator.
fn newest(folder: &Path, id: &str) -> Option<Value> {
    let ours = |name: &str| {
        let rest = name.strip_prefix(id).and_then(|n| n.strip_prefix('-'));
        // The generator's name and the digest are both sixteen letters.
        rest.is_some_and(|r| r.len() == 33 + SWEEP.len() && r.ends_with(SWEEP))
    };
    let files = std::fs::read_dir(folder).into_iter().flatten().flatten();
    let last = files
        .filter(|f| ours(&f.file_name().to_string_lossy()))
        .max_by_key(|f| f.metadata().and_then(|m| m.modified()).ok())?;
    read_json(&last.path()).ok()
}

/// Writes the accepted trees, this generator's reading of every start and the
/// picture of them all to `to`, from where the website ships them. One that is
/// no start any more leaves, for the picture numbers those that are.
pub fn ship(shelf: &Shelf, folder: &Path, to: &Path) -> Result<usize, Stop> {
    let io = |e: std::io::Error| refuse("io", e.to_string());
    let mut read = Vec::new();
    for start in &shelf.starts {
        let told = read_json(&place(start, &shelf.rows, folder)).unwrap_or_default();
        readings::fitting(&told, start, &shelf.rows)?;
        read.push(told);
    }
    std::fs::create_dir_all(to).map_err(io)?;
    for old in shipped(to)? {
        std::fs::remove_file(old).map_err(io)?;
    }
    for (start, read) in shelf.starts.iter().zip(read) {
        let reading = to.join(format!("{}.reading.json", start.id));
        std::fs::write(reading, read.to_string()).map_err(io)?;
        let accepted = folder.join(format!("{}{ENDING}", start.id));
        if accepted.exists() {
            std::fs::copy(accepted, to.join(format!("{}.tree.json", start.id))).map_err(io)?;
        }
    }
    let picture = gallery(folder, &shelf.starts);
    std::fs::copy(picture, to.join("starts.jpg")).map_err(io)?;
    Ok(shelf.starts.len())
}

/// What an earlier shipment left in `to`. It wrote each tree beside its
/// reading, so a tree without one is somebody else's and stops the shipment.
fn shipped(to: &Path) -> Result<Vec<PathBuf>, Stop> {
    let files = std::fs::read_dir(to).map_err(|e| refuse("io", e.to_string()))?;
    let mut ours = Vec::new();
    for file in files.flatten().map(|f| f.path()) {
        let name = file.file_name().unwrap_or_default().to_string_lossy();
        if let Some(id) = name.strip_suffix(".tree.json") {
            if !to.join(format!("{id}.reading.json")).exists() {
                let why = format!("{} is no start this wrote", file.display());
                return Err(refuse("not-a-shipment", why));
            }
        } else if !name.ends_with(".reading.json") {
            continue;
        }
        ours.push(file);
    }
    Ok(ours)
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use telperion_core::params;
    use telperion_maker::encoded;

    use super::{shipped, Live, ENDING, FOLDER};

    #[test]
    fn a_changed_start_is_read_again_and_a_begun_tree_keeps_its_own() {
        let species = std::env::temp_dir().join(format!("telperion-live-{}", std::process::id()));
        let folder = species.join(FOLDER);
        std::fs::create_dir_all(&folder).unwrap();
        let mut tree = params::by_identity(params::CATALOGUE[0].1).unwrap();
        let mut write = |age: f64| {
            tree.age = age;
            let at = folder.join(format!("a-tree{ENDING}"));
            std::fs::write(at, encoded(tree.clone()).to_string()).unwrap();
        };
        write(20.0);
        let live = Live::new(&species);
        let age = |shelf: &telperion_maker::Shelf| {
            let found = shelf.starts.iter().find(|s| s.id == "a-tree");
            found.map(|s| s.family.age)
        };
        let begun = live.now();
        let same = Arc::ptr_eq(&begun, &live.now());
        write(30.0);
        let changed = live.now();
        std::fs::remove_dir_all(&species).unwrap();
        let gone = live.now();
        assert!(same, "starts nobody touched are not read again");
        let ages = [&begun, &changed, &gone].map(|shelf| age(shelf));
        assert_eq!(ages, [Some(20.0), Some(30.0), None]);
    }

    #[test]
    fn only_an_earlier_shipment_is_cleared_away() {
        let to = std::env::temp_dir().join(format!("telperion-shipped-{}", std::process::id()));
        std::fs::create_dir_all(&to).unwrap();
        for name in ["oak.tree.json", "oak.reading.json", "starts.jpg"] {
            std::fs::write(to.join(name), "{}").unwrap();
        }
        let mut ours = shipped(&to).unwrap_or_default();
        ours.sort();
        std::fs::write(to.join("experiment.tree.json"), "{}").unwrap();
        let refused = shipped(&to).is_err();
        std::fs::remove_dir_all(&to).unwrap();
        assert_eq!(
            ours,
            [to.join("oak.reading.json"), to.join("oak.tree.json")]
        );
        assert!(
            refused,
            "a tree somebody else kept there stops the shipment"
        );
    }
}
