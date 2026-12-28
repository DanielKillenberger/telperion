//! The starts as files: the accepted trees kept as saved documents beside the
//! target sheets, and what was read of each start once.
use std::path::{Path, PathBuf};
use std::sync::PoisonError;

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

fn saved(folder: &Path) -> Vec<Start> {
    let mut out = Vec::new();
    for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        let Some(id) = name.strip_suffix(ENDING) else {
            continue;
        };
        let bytes = std::fs::read(entry.path()).unwrap_or_default();
        match params::saved::read(&bytes) {
            Ok(family) => out.push(Start::new(id, family)),
            Err(why) => eprintln!("tune: {name} is no start: {why}"),
        }
    }
    out
}

/// Every start of `species`, an accepted tree in place of a preset of its
/// name, and the rows on the scale they give.
pub fn of(species: &Path) -> Shelf {
    let starts = starts::all(saved(&species.join(FOLDER)));
    let families: Vec<_> = starts.iter().map(|s| s.family.clone()).collect();
    let rows = sweep::rows_of(&families);
    Shelf { starts, rows }
}

/// Where the picture of every start is kept, by what they are.
pub fn gallery(folder: &Path, starts: &[Start]) -> PathBuf {
    let points: Vec<_> = starts.iter().map(|s| params::metadata(&s.family)).collect();
    let key = digest(&json!(points).to_string());
    folder.join(format!("begin-{GENERATOR}-{key}.jpg"))
}

/// Reads what each row does to `start`, from `folder` where it was read
/// before; an older generator's reading still tells the solver where to begin,
/// and it corrects itself as it goes. `anew` reads it for this one.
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
    let older = || (!anew).then(|| newest(folder, &start.id)).flatten();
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
    for old in std::fs::read_dir(to).map_err(io)?.flatten() {
        let name = old.file_name().to_string_lossy().into_owned();
        if name.ends_with(".tree.json") || name.ends_with(".reading.json") {
            std::fs::remove_file(old.path()).map_err(io)?;
        }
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
