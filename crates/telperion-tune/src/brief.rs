//! A session's brief: where it starts, what it is measured at and against,
//! what it is looked at beside, and which physiology rows carry a source. A
//! closed object: a field it does not have is refused by name.
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde_json::{json, Value};
use telperion_core::{blend, catalogue, params, presets::Preset, Family};

use crate::reply::Refusal;

/// The brief's fields, as a refusal offers them.
pub const FIELDS: [&str; 9] = [
    "id",
    "names",
    "base",
    "seeds",
    "age",
    "ages",
    "targets",
    "references",
    "sourced",
];

#[derive(Debug, Clone)]
pub struct Brief {
    /// The preset id `promote` writes; the session's name where unstated.
    pub id: String,
    /// The common and scientific names a new id registers under.
    pub names: Option<[String; 2]>,
    /// The presets the session starts between, each with its weight.
    pub base: Vec<(String, f64)>,
    pub seeds: Vec<u32>,
    /// The age every iteration is measured at; the base's own where unstated.
    pub age: Option<f64>,
    /// The ages the `ages` view draws.
    pub ages: Vec<f64>,
    /// Each target metric's admitted range.
    pub targets: BTreeMap<String, [f64; 2]>,
    /// Reference images, as the brief names them.
    pub references: Vec<PathBuf>,
    /// The physiology rows that carry a source, each with its citation.
    pub sourced: BTreeMap<String, String>,
}

/// The preset a session starts from where its brief names none, and a row
/// is read at where no session is named: the catalogue's first, the natural
/// baseline.
pub fn baseline() -> &'static str {
    params::CATALOGUE[0].1
}

fn bad(field: &str, why: &str) -> Refusal {
    Refusal::new("bad-brief", format!("the brief's {field} {why}")).at(field)
}

/// A name in lowercase letters, digits and dashes: a session, a preset id.
pub fn named(name: &str) -> bool {
    let plain = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-';
    !name.is_empty() && !name.starts_with('-') && name.bytes().all(plain)
}

fn range(name: &str, value: &Value) -> Result<[f64; 2], Refusal> {
    let ends: Vec<f64> = (value.as_array().into_iter().flatten())
        .filter_map(Value::as_f64)
        .collect();
    match ends[..] {
        [low, high] if low <= high && value.as_array().map(Vec::len) == Some(2) => Ok([low, high]),
        _ => Err(bad("targets", "states each metric as [low, high]").at(format!("targets/{name}"))),
    }
}

impl Brief {
    /// The brief `value` states for the session `name`, every field judged.
    pub fn read(name: &str, value: &Value) -> Result<Self, Refusal> {
        let fields = value
            .as_object()
            .ok_or_else(|| Refusal::new("bad-brief", "the brief is not a JSON object"))?;
        if let Some(unknown) = fields.keys().find(|k| !FIELDS.contains(&k.as_str())) {
            return Err(
                Refusal::new("bad-brief", format!("the brief has no field {unknown}"))
                    .at(unknown.as_str())
                    .admits(json!(FIELDS)),
            );
        }
        let id = match &value["id"] {
            Value::Null => name.to_string(),
            v => v
                .as_str()
                .filter(|id| named(id))
                .map(str::to_string)
                .ok_or_else(|| {
                    bad(
                        "id",
                        "is a preset id in lowercase letters, digits and dashes",
                    )
                })?,
        };
        let names = match &value["names"] {
            Value::Null => None,
            v => Some(
                (v["common"].as_str().zip(v["scientific"].as_str()))
                    .map(|(c, s)| [c.to_string(), s.to_string()])
                    .ok_or_else(|| bad("names", "states `common` and `scientific`"))?,
            ),
        };
        let mut base = Vec::new();
        match &value["base"] {
            Value::Null => base.push((baseline().to_string(), 1.0)),
            v => {
                let stated = v.as_object().filter(|o| !o.is_empty());
                for (preset, weight) in
                    stated.ok_or_else(|| bad("base", "maps a preset to its weight"))?
                {
                    let weight = weight
                        .as_f64()
                        .ok_or_else(|| bad("base", "weights are numbers"))?;
                    base.push((preset.clone(), weight));
                }
            }
        }
        let whole = |v: &Value| v.as_u64().and_then(|n| u32::try_from(n).ok());
        let seeds = match &value["seeds"] {
            Value::Null => vec![1, 2, 3],
            v => (v.as_array().filter(|a| !a.is_empty()))
                .and_then(|a| a.iter().map(whole).collect::<Option<Vec<u32>>>())
                .ok_or_else(|| bad("seeds", "is a list of whole numbers"))?,
        };
        let years = |v: &Value| v.as_f64().filter(|a| *a >= 1.0 && a.fract() == 0.0);
        let age = match &value["age"] {
            Value::Null => None,
            v => Some(years(v).ok_or_else(|| bad("age", "is a whole number of years"))?),
        };
        let ages = match &value["ages"] {
            Value::Null => Vec::new(),
            v => (v.as_array())
                .and_then(|a| a.iter().map(years).collect::<Option<Vec<f64>>>())
                .ok_or_else(|| bad("ages", "is a list of whole numbers of years"))?,
        };
        let mut targets = BTreeMap::new();
        for (metric, stated) in value["targets"].as_object().into_iter().flatten() {
            targets.insert(metric.clone(), range(metric, stated)?);
        }
        let references = match &value["references"] {
            Value::Null => Vec::new(),
            v => (v.as_array())
                .and_then(|a| a.iter().map(|p| p.as_str().map(PathBuf::from)).collect())
                .ok_or_else(|| bad("references", "is a list of image paths"))?,
        };
        let mut sourced = BTreeMap::new();
        for (row, source) in value["sourced"].as_object().into_iter().flatten() {
            if catalogue::entry(row).is_none() {
                let why = format!("the brief's sourced row {row} is not a catalogue row");
                return Err(Refusal::new("unknown-row", why).at(row.as_str()));
            }
            let source = source.as_str().filter(|s| !s.trim().is_empty());
            let source = source.ok_or_else(|| bad("sourced", "gives each row its citation"))?;
            sourced.insert(row.clone(), source.to_string());
        }
        let brief = Self {
            id,
            names,
            base,
            seeds,
            age,
            ages,
            targets,
            references,
            sourced,
        };
        brief.start()?;
        Ok(brief)
    }

    /// The family the session starts from: the base presets' weighted
    /// centroid at the brief's age. An unknown preset is refused by name.
    pub fn start(&self) -> Result<Family, Refusal> {
        let mut families = Vec::new();
        for (id, weight) in &self.base {
            let preset = Preset::from_id(id).ok_or_else(|| {
                Refusal::new("unknown-preset", format!("{id} is not a preset")).at(id.as_str())
            })?;
            families.push((preset.parameters(), *weight));
        }
        let points: Vec<(&Family, f64)> = families.iter().map(|(f, w)| (f, *w)).collect();
        let mut family =
            blend::centroid(&points).map_err(|e| bad("base", &format!("is refused: {e}")))?;
        if let Some(age) = self.age {
            family.age = age;
        }
        Ok(family)
    }

    /// The brief as the session keeps it, its references named as `kept`.
    pub fn kept(&self, kept: &[String]) -> Value {
        let base: serde_json::Map<String, Value> = self
            .base
            .iter()
            .map(|(id, w)| (id.clone(), json!(w)))
            .collect();
        json!({
            "id": self.id,
            "names": self.names.as_ref().map(|[c, s]| json!({"common": c, "scientific": s})),
            "base": base, "seeds": self.seeds, "age": self.age, "ages": self.ages,
            "targets": self.targets, "references": kept, "sourced": self.sourced,
        })
    }
}

/// The brief at `path`, read for the session `name`.
pub fn load(name: &str, path: &Path) -> Result<Brief, Refusal> {
    let at = path.display().to_string();
    let text = std::fs::read_to_string(path)
        .map_err(|e| Refusal::new("bad-brief", format!("{at}: {e}")).at(at.as_str()))?;
    let value: Value = serde_json::from_str(&text)
        .map_err(|e| Refusal::new("bad-brief", format!("{at} is not JSON: {e}")).at(at.as_str()))?;
    Brief::read(name, &value)
}
