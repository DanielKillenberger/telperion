//! A session on disk: `.tune/<name>/` under the repository root, holding
//! the brief, the iterations, which of them is HEAD, and the ledger of what
//! was done. An iteration is its point (a preset value file), the patch
//! that made it and what it measured.
use std::collections::BTreeMap;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{json, Value};
use telperion_core::{params, presets::values, Family};

use crate::brief::{self, Brief};
use crate::reply::{refuse, Refusal, Stop};

pub struct Session {
    pub name: String,
    pub dir: PathBuf,
    pub brief: Brief,
}

/// Where the session `name` lives under `root`; a name that is not one is
/// a usage error.
pub fn place(root: &Path, name: &str) -> Result<PathBuf, Stop> {
    match brief::named(name) {
        true => Ok(root.join(".tune").join(name)),
        false => Err(Stop::Usage(format!(
            "a session is named in lowercase words joined by dashes, a letter first, not `{name}`"
        ))),
    }
}

fn io(path: &Path, error: std::io::Error) -> Stop {
    refuse("io", format!("{}: {error}", path.display()))
}

pub fn write(path: &Path, text: &str) -> Result<(), Stop> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| io(parent, e))?;
    }
    std::fs::write(path, text).map_err(|e| io(path, e))
}

pub fn write_json(path: &Path, value: &Value) -> Result<(), Stop> {
    let text = serde_json::to_string_pretty(value).expect("a JSON value is written");
    write(path, &(text + "\n"))
}

pub fn read_json(path: &Path) -> Result<Value, Stop> {
    let text = std::fs::read_to_string(path).map_err(|e| io(path, e))?;
    serde_json::from_str(&text).map_err(|e| refuse("io", format!("{}: {e}", path.display())))
}

/// A family as its point's value file, checked to read back as the same
/// family, so what a session keeps is what `promote` will write.
pub fn point_text(family: &Family) -> Result<String, Stop> {
    let unwritable = |why: String| refuse("unwritable-point", why);
    let text = values::write(family, "", "").map_err(unwritable)?;
    let back = values::read(&text).map_err(unwritable)?;
    match params::metadata(&back) == params::metadata(family) {
        true => Ok(text),
        false => Err(unwritable(
            "the point does not read back as the family it was written from".into(),
        )),
    }
}

impl Session {
    pub fn open(root: &Path, name: &str) -> Result<Self, Stop> {
        let dir = place(root, name)?;
        if !dir.join("brief.json").is_file() {
            let why =
                format!("there is no session {name}; `tune init {name} --brief FILE` starts one");
            return Err(Refusal::new("no-session", why).at(name).into());
        }
        let brief = Brief::read(name, &read_json(&dir.join("brief.json"))?)?;
        Ok(Self {
            name: name.to_string(),
            dir,
            brief,
        })
    }

    pub fn iter(&self, n: u64) -> PathBuf {
        self.dir.join("iter").join(n.to_string())
    }

    pub fn head(&self) -> Result<u64, Stop> {
        let path = self.dir.join("HEAD");
        let text = std::fs::read_to_string(&path).map_err(|e| io(&path, e))?;
        text.trim()
            .parse()
            .map_err(|_| refuse("io", format!("{} names no iteration", path.display())))
    }

    pub fn set_head(&self, n: u64) -> Result<(), Stop> {
        write(&self.dir.join("HEAD"), &format!("{n}\n"))
    }

    /// The number the next iteration takes.
    pub fn next(&self) -> u64 {
        (0..)
            .find(|n| !self.iter(*n).exists())
            .expect("a free number")
    }

    /// The number the next entry of the session's folder `kind` takes.
    pub fn next_in(&self, kind: &str) -> u64 {
        (0..)
            .find(|n| !self.dir.join(kind).join(n.to_string()).exists())
            .expect("a free number")
    }

    /// Takes the next iteration's number for one command alone.
    pub fn claim(&self) -> Result<u64, Stop> {
        self.claim_in("iter")
    }

    /// Takes the next number of the folder `kind` for one command alone by
    /// making its directory: a number another command took meanwhile is
    /// passed over, so two patches at once keep two iterations.
    pub fn claim_in(&self, kind: &str) -> Result<u64, Stop> {
        let folder = self.dir.join(kind);
        std::fs::create_dir_all(&folder).map_err(|error| io(&folder, error))?;
        loop {
            let n = self.next_in(kind);
            let dir = folder.join(n.to_string());
            match std::fs::create_dir(&dir) {
                Ok(()) => return Ok(n),
                Err(taken) if taken.kind() == ErrorKind::AlreadyExists => {}
                Err(error) => return Err(io(&dir, error)),
            }
        }
    }

    /// The iteration a command names, HEAD where it names none; one that
    /// does not exist is refused by its number.
    pub fn named(&self, n: Option<u64>) -> Result<u64, Stop> {
        let n = match n {
            Some(n) => n,
            None => self.head()?,
        };
        match self.iter(n).join("point.values").is_file() {
            true => Ok(n),
            false => {
                let why = format!("the session {} has no iteration {n}", self.name);
                Err(Refusal::new("no-iteration", why)
                    .admits(json!({"next": self.next()}))
                    .into())
            }
        }
    }

    pub fn point(&self, n: u64) -> Result<Family, Stop> {
        let path = self.iter(n).join("point.values");
        let text = std::fs::read_to_string(&path).map_err(|e| io(&path, e))?;
        values::read(&text).map_err(|why| refuse("io", format!("{}:{why}", path.display())))
    }

    pub fn metrics(&self, n: u64) -> Result<Value, Stop> {
        let mut m = read_json(&self.iter(n).join("metrics.json"))?;
        if m["status"] == "ok" {
            let mean = serde_json::from_value(m["mean"].clone())
                .map_err(|e| refuse("io", e.to_string()))?;
            let judged = crate::measure::judge(&mean, &self.brief.targets);
            for key in ["targets", "distance", "met"] {
                m[key] = judged[key].clone();
            }
        }
        Ok(m)
    }

    pub fn patch(&self, n: u64) -> Result<Value, Stop> {
        read_json(&self.iter(n).join("patch.json"))
    }

    /// The point of an iteration that built; one the generator refused is
    /// no tree to step from or draw.
    pub fn built(&self, n: u64) -> Result<Family, Stop> {
        if self.metrics(n)?["status"] != "ok" {
            let why = format!("iteration {n} is a build the generator refused; it is no tree");
            return Err(refuse("refused-iteration", why));
        }
        self.point(n)
    }

    /// The citation each physiology row carries at iteration `n`: the one
    /// the nearest patch on the way to `n` moved it under, else the brief's.
    pub fn cited(&self, n: u64) -> Result<BTreeMap<String, String>, Stop> {
        let mut cited = BTreeMap::new();
        let mut at = Some(n);
        while let Some(n) = at {
            let patch = self.patch(n)?;
            for (row, source) in patch["sources"].as_object().into_iter().flatten() {
                if let Some(source) = source.as_str() {
                    cited.entry(row.clone()).or_insert(source.to_string());
                }
            }
            at = patch["parent"].as_u64();
        }
        for (row, source) in &self.brief.sourced {
            cited.entry(row.clone()).or_insert(source.clone());
        }
        Ok(cited)
    }

    /// Appends one entry to the ledger, stamped with the time, as one line
    /// written whole.
    pub fn record(&self, mut entry: Value) -> Result<(), Stop> {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());
        entry["at"] = json!(now);
        let path = self.dir.join("ledger.jsonl");
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
            .map_err(|e| io(&path, e))?;
        // One write a line, so two commands' entries never run together.
        file.write_all(format!("{entry}\n").as_bytes())
            .map_err(|e| io(&path, e))
    }

    pub fn ledger(&self) -> Result<Vec<Value>, Stop> {
        let path = self.dir.join("ledger.jsonl");
        let text = std::fs::read_to_string(&path).map_err(|e| io(&path, e))?;
        text.lines()
            .map(|line| {
                serde_json::from_str(line)
                    .map_err(|e| refuse("io", format!("{}: {e}", path.display())))
            })
            .collect()
    }
}
