//! The trees a species may start from: the shipped presets of real species and
//! the accepted trees kept as saved documents beside the target sheets.
use std::path::{Path, PathBuf};

use serde_json::{json, Value};
use telperion_core::{blend, params, Family};

use super::solve::{self, Row, Sweep};
use super::SEEDS;
use crate::measure::GENERATOR;
use crate::reply::{refuse, Refusal, Stop};
use crate::session::{read_json, write_json};

pub struct Start {
    pub id: String,
    pub family: Family,
    /// What each row does to it, once read.
    pub sweep: Option<Sweep>,
}

impl Start {
    /// A start stands in midsummer, in full leaf, whatever season it was
    /// accepted in.
    fn new(id: &str, mut family: Family) -> Self {
        family.bloom.display_phase = SUMMER;
        let id = id.to_string();
        Self {
            id,
            family,
            sweep: None,
        }
    }

    /// Reads what each row does to the start, from `folder` where it was read
    /// before; an older generator's reading still tells the solver where to
    /// begin, and it corrects itself as it goes. `anew` reads it for this one.
    pub fn learn(
        &mut self,
        rows: &[Row],
        folder: &Path,
        threads: usize,
        anew: bool,
    ) -> Result<(), Stop> {
        if self.sweep.is_some() {
            return Ok(());
        }
        let point = json!([params::metadata(&self.family), solve::scale(rows)]);
        let key = digest(&point.to_string());
        let at = folder.join(format!("{}-{GENERATOR}-{key}{SWEEP}", self.id));
        let older = || (!anew).then(|| newest(folder, &self.id)).flatten();
        let kept = read_json(&at).ok().or_else(older);
        let kept = kept.and_then(|v| Sweep::unwire(&v));
        if kept.is_none() {
            eprintln!("tune: reading what each parameter does to {}", self.id);
            let swept = solve::sweep(&self.family, rows, SEEDS[0], threads);
            let swept = swept.map_err(|why| refuse("build-refused", why))?;
            write_json(&at, &swept.wire())?;
            self.sweep = Some(swept);
        } else {
            self.sweep = kept;
        }
        Ok(())
    }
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

/// Midsummer, as a share of the year.
pub const SUMMER: f64 = 0.5;
const SWEEP: &str = ".sweep.json";

/// FNV-1a of a text.
fn digest(text: &str) -> String {
    let mix = |h: u64, b: u8| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3);
    format!("{:016x}", text.bytes().fold(0xcbf2_9ce4_8422_2325, mix))
}

/// The folder of accepted trees beside the species' own.
pub const FOLDER: &str = "_starts";
const ENDING: &str = ".family.json";
/// The catalogue's trees that are no species.
const NO_SPECIES: [&str; 3] = ["ordinary", "telperion", "laurelin"];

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

/// Every start, an accepted tree in place of a preset of its name.
pub fn all(species: &Path) -> Vec<Start> {
    let mut out = saved(&species.join(FOLDER));
    for (_, id, ..) in params::CATALOGUE {
        if NO_SPECIES.contains(id) || out.iter().any(|s| s.id == *id) {
            continue;
        }
        if let Ok(family) = params::by_identity(id) {
            out.push(Start::new(id, family));
        }
    }
    out.sort_by(|a, b| a.id.cmp(&b.id));
    out
}

/// Where the picture of every start is kept, by what they are.
pub fn gallery(folder: &Path, starts: &[Start]) -> PathBuf {
    let points: Vec<_> = starts.iter().map(|s| params::metadata(&s.family)).collect();
    let key = digest(&json!(points).to_string());
    folder.join(format!("gallery-{GENERATOR}-{key}.jpg"))
}

/// The point between the starts `named`, each with its weight, at `age`.
pub fn between(starts: &[Start], named: &[(String, f64)], age: f64) -> Result<Family, Stop> {
    let mut points = Vec::new();
    for (id, weight) in named {
        let start = starts.iter().find(|s| s.id == *id).ok_or_else(|| {
            let known: Vec<&str> = starts.iter().map(|s| s.id.as_str()).collect();
            Refusal::new("unknown-start", format!("{id} is none of {known:?}"))
        })?;
        points.push((&start.family, *weight));
    }
    let bad = |why: String| refuse("bad-start", why);
    let mut family = blend::centroid(&points).map_err(|e| bad(e.to_string()))?;
    family.age = age;
    let judged = family.validate();
    judged.map_err(|e| bad(format!("at age {age}: {e}")))?;
    Ok(family)
}
