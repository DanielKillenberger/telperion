//! The starts and readings the website's tree maker ships
//! (`apps/studio/maker/starts`): each reading is of the start as it stands.
use std::path::{Path, PathBuf};

use serde_json::Value;
use telperion_core::params::saved;
use telperion_maker::measure::GENERATOR;
use telperion_maker::starts::{self, Start};
use telperion_maker::{readings, sweep};

const RENEW: &str =
    "take and ship them again: bash scripts/tree-maker.sh --learn --ship apps/studio/maker/starts";

fn folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../apps/studio/maker/starts")
}

fn reading(id: &str) -> Value {
    let at = folder().join(format!("{id}.reading.json"));
    let told = std::fs::read(&at).unwrap_or_else(|why| panic!("{id}: {why}; {RENEW}"));
    serde_json::from_slice(&told).unwrap()
}

fn shipped() -> Vec<Start> {
    let mut trees = Vec::new();
    for entry in std::fs::read_dir(folder()).unwrap() {
        let entry = entry.unwrap();
        let name = entry.file_name().into_string().unwrap();
        if let Some(id) = name.strip_suffix(".tree.json") {
            let tree = std::fs::read(entry.path()).unwrap();
            trees.push(Start::new(id, saved::read(&tree).unwrap()));
        }
    }
    starts::all(trees)
}

#[test]
fn every_shipped_reading_fits_its_start() {
    let starts = shipped();
    let families: Vec<_> = starts.iter().map(|s| s.family.clone()).collect();
    let rows = sweep::rows_of(&families);
    for start in &starts {
        if let Err(why) = readings::fitting(&reading(&start.id), start, &rows) {
            panic!("{why:?}; {RENEW}");
        }
    }
}

/// An older engine's reading still tells the solver where to begin, so this is
/// asked before a release and not of every change (`npm run release:check`).
#[test]
#[ignore = "asked before a release"]
fn every_shipped_reading_is_of_this_engine() {
    let older: Vec<_> = (shipped().iter())
        .filter(|s| reading(&s.id)["engine"] != GENERATOR)
        .map(|s| s.id.clone())
        .collect();
    assert!(
        older.is_empty(),
        "read by an older engine: {older:?}; {RENEW}"
    );
}
