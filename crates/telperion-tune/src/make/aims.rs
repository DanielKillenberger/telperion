//! What a tree is aimed at: the ranges a species' target sheet supports, and
//! what the maker reads off a photograph. An aim is judged on the seeds' mean,
//! as a target of a brief is.
use std::collections::BTreeMap;

use serde_json::{json, Value};

use crate::measure::Flat;
use crate::reply::{refuse, Stop};

/// A measure the solver brings into a range.
#[derive(Debug, Clone)]
pub struct Aim {
    /// The name a reply tells it by.
    pub name: String,
    pub low: f64,
    pub high: f64,
    /// How much it counts beside the others.
    pub weight: f64,
    /// Where the range was read.
    pub from: String,
}

/// The share of an aim's half width a tree may stand from its middle and
/// still count as there: seeds the solver never grew keep inside the range.
const THERE: f64 = 0.6;
/// The largest miss of one aim that still tells two trees apart.
const FAR: f64 = 4.0;

impl Aim {
    /// Whether the measure is a size, compared by ratio, rather than an angle
    /// or a share.
    fn sized(&self) -> bool {
        self.low > 0.0 && (self.name.ends_with("_m") || self.name == "stems")
    }

    /// `value` in half widths from the middle of the range.
    pub fn stand(&self, value: f64) -> f64 {
        let on = |v: f64| match self.sized() {
            true => v.max(1e-6).ln(),
            false => v,
        };
        let half = (on(self.high) - on(self.low)) / 2.0;
        (on(value) - (on(self.high) + on(self.low)) / 2.0) / half.max(1e-9)
    }

    /// How far a stand misses, zero well inside the range.
    pub fn miss(&self, stand: Option<f64>) -> f64 {
        let Some(at) = stand else { return FAR };
        (at.signum() * (at.abs() - THERE).max(0.0)).clamp(-FAR, FAR)
    }
}

/// Where a crown's width is read, as shares of the tree's height; each is the
/// mean of two of the ten bands `crown_profile` holds.
pub const OUTLINE: [&str; 5] = [
    "width_at_10",
    "width_at_30",
    "width_at_50",
    "width_at_70",
    "width_at_90",
];

/// The measures an aim may name, of one tree's metrics or of a mean.
pub fn read(metrics: &Flat, name: &str) -> Option<f64> {
    let at = |key: &str| metrics.get(key).copied().flatten();
    if let Some(band) = OUTLINE.iter().position(|o| *o == name) {
        let pair = [2 * band, 2 * band + 1].map(|k| at(&format!("crown_profile.{k}")));
        return Some((pair[0]? + pair[1]?) / 2.0);
    }
    match name {
        "trunk_m" => at("dbh_m"),
        "leaf_length_m" => at("foliage_length_m.median"),
        "stems" => at("equal_stems.foot"),
        "fork_at" => at("equal_stems.from"),
        "limb_low_deg" => at("limb_angle_deg.low"),
        "limb_middle_deg" => at("limb_angle_deg.middle"),
        "limb_high_deg" => at("limb_angle_deg.high"),
        "leaf_cover" => Some(at("foliage_area_m2")? / at("crown_width_m")?.powi(2).max(1e-6)),
        "sky" => at("crown_sky_share"),
        "branches" => at("branch_count").map(|n| n.max(1.0).ln()),
        "clear_share" => Some(at("clear_trunk_m")? / at("height_m")?),
        other => at(other),
    }
}

/// What a tree keeps of the one it starts from where nothing says otherwise:
/// each with the width it may drift by and how
/// much it counts. A crown thinned to reach a size is no crown of its kind.
const START: &str = "the start";
const KEPT: [(&str, f64, f64); 6] = [
    ("sky", 0.06, 1.0),
    ("leaf_cover", 0.0, 0.3),
    ("branches", 0.8, 0.15),
    ("leaf_hang_deg", 15.0, 0.15),
    ("fork_at", 0.2, 0.15),
    ("stems", 0.0, 0.15),
];

pub fn kept(metrics: &Flat, aims: &[Aim]) -> Vec<Aim> {
    let told = |name: &str| aims.iter().any(|a| a.name == name);
    (KEPT.iter().filter(|(name, ..)| !told(name)))
        .filter_map(|(name, width, weight)| {
            let at = read(metrics, name)?;
            let width = if *width > 0.0 { *width } else { 0.5 * at };
            (width > 0.0).then(|| Aim {
                name: name.to_string(),
                low: at - width,
                high: at + width,
                weight: *weight,
                from: START.into(),
            })
        })
        .collect()
}

/// A sheet's group, the names its numbers go by, and the aim they make.
const SHEET: [(&str, &[&str], &str); 5] = [
    ("height", &["height_at_age_m", "height_m"], "height_m"),
    (
        "crown_width",
        &["crown_width_m", "spread_m"],
        "crown_width_m",
    ),
    ("trunk", &["trunk_diameter_m"], "trunk_m"),
    ("limbs_open", &["crown_base_m"], "clear_trunk_m"),
    (
        "leaf_size",
        &["leaf_length_m", "leaflet_length_m"],
        "leaf_length_m",
    ),
];
/// Words of a context that make a number no statement about an ordinary tree.
const UNLIKE: [&str; 6] = [
    "record",
    "maximum",
    "largest",
    "exceptional",
    "forest",
    "upper trunk",
];
/// The fewest trees a measured range rests on.
const TREES: f64 = 5.0;
/// The narrowest range, as a share of its middle: one plant beside another.
const NARROWEST: f64 = 0.15;

/// Every sensible range a group of the sheet states under `names`, those
/// measured on open-grown trees first.
fn stated(group: &Value, names: &[&str]) -> Vec<(bool, f64, f64, String)> {
    let mut out = Vec::new();
    for said in group["says"].as_array().into_iter().flatten() {
        let named = |n: &&str| said["what"] == **n;
        let context = said["context"].as_str().unwrap_or_default().to_lowercase();
        let (Some(low), Some(high)) = (said["low"].as_f64(), said["high"].as_f64()) else {
            continue;
        };
        let measured = said["kind"] == "measured";
        let few = measured && said["trees"].as_f64().unwrap_or_default() < TREES;
        let record = low == high && said["what"] != "leaf_length_m";
        if !names.iter().any(|n| named(&n))
            || UNLIKE.iter().any(|w| context.contains(w))
            || high <= 0.0
            || few
            || record
        {
            continue;
        }
        let source = said["source"].as_str().or(said["url"].as_str());
        out.push((measured, low, high, source.unwrap_or("the sheet").into()));
    }
    out.sort_by_key(|s| !s.0);
    out
}

fn median(mut of: Vec<f64>) -> f64 {
    of.sort_by(f64::total_cmp);
    (of[(of.len() - 1) / 2] + of[of.len() / 2]) / 2.0
}

/// `low..high` widened about its middle to what two plants of a kind differ by.
fn fair(low: f64, high: f64) -> [f64; 2] {
    let (middle, half) = ((low + high) / 2.0, (high - low) / 2.0);
    let half = half.max(NARROWEST * middle.abs());
    [middle - half, middle + half]
}

/// The aims a target sheet supports: what was measured on open-grown trees
/// near the age asked, else the middle of what its sources say.
pub fn of_sheet(sheet: &Value) -> Vec<Aim> {
    let mut aims = Vec::new();
    for (group, names, name) in SHEET {
        let target = &sheet["target"];
        let mut all = match group {
            "height" => stated(&target["height_at_age"], names),
            _ => Vec::new(),
        };
        if all.iter().all(|s| !s.0) {
            all.extend(stated(&target[group], names));
        }
        let measured: Vec<_> = all.iter().filter(|s| s.0).cloned().collect();
        let held = if measured.is_empty() { all } else { measured };
        if held.is_empty() {
            continue;
        }
        let end = |k: fn(&(bool, f64, f64, String)) -> f64| median(held.iter().map(k).collect());
        let [low, high] = fair(end(|s| s.1), end(|s| s.2));
        let floor = if name == "clear_trunk_m" {
            0.0
        } else {
            0.3 * high
        };
        aims.push(Aim {
            name: name.into(),
            low: low.max(floor),
            high,
            weight: 1.0,
            from: held[0].3.clone(),
        });
    }
    aims
}

/// What the maker reads off a photograph: the name it is told by, the aim,
/// how far one reading may be off, and what it means.
pub const SEEN: [(&str, f64, &str); 13] = [
    ("width_at_10", 0.08, "crown width at a tenth of the height, as a share of the tree's height"),
    ("width_at_30", 0.08, "the same at three tenths"),
    ("width_at_50", 0.08, "the same at half the height"),
    ("width_at_70", 0.08, "the same at seven tenths"),
    ("width_at_90", 0.08, "the same at nine tenths"),
    ("clear_share", 0.05, "height the leaves begin at, as a share of the tree's height"),
    ("limb_low_deg", 12.0, "how far the lowest limbs stand from upright over most of their length: 0 upright, 90 level, more hangs"),
    ("limb_middle_deg", 12.0, "the same for limbs at mid crown"),
    ("limb_high_deg", 12.0, "the same for limbs near the top"),
    ("sky", 0.06, "share of the leafy crown's outline where sky or background shows through: 0.05 a solid crown, 0.2 airy, 0.4 thin"),
    ("stems", 0.6, "stems of about equal thickness at the ground"),
    ("fork_at", 0.12, "height the trunk divides into equal stems at, as a share of the height; 1 where one leader runs to the top"),
    ("leaf_hang_deg", 15.0, "how far leaves point below level; negative where they stand up"),
];

/// Lays what was `seen` over `aims`: a reading replaces the range of the same
/// measure, and a clear share takes the place of a clear trunk in metres.
pub fn lay(aims: &mut Vec<Aim>, seen: &Value) -> Result<(), Stop> {
    for (name, value) in seen.as_object().into_iter().flatten() {
        let known = SEEN.iter().find(|s| s.0 == name);
        let (Some((_, off, _)), Some(at)) = (known, value.as_f64()) else {
            let names: Vec<&str> = SEEN.iter().map(|s| s.0).collect();
            let why = format!("seen.{name} = {value}: wants a number under one of {names:?}");
            return Err(refuse("bad-seen", why));
        };
        aims.retain(|a| a.name != *name && !(name == "clear_share" && a.name == "clear_trunk_m"));
        let (mut low, mut high) = (at - off, at + off);
        if name == "stems" {
            (low, high) = (at * 0.7, at * 1.3);
        }
        // Nothing stands under the ground or past the top.
        if name.starts_with("clear") || name.starts_with("fork") || name.starts_with("width") {
            low = low.min(at).max(-off);
            high = high.max(at);
        }
        aims.push(Aim {
            name: name.clone(),
            low,
            high,
            weight: 1.0,
            from: "the photograph".into(),
        });
    }
    Ok(())
}

/// `v` to three digits.
pub fn round(v: f64) -> f64 {
    format!("{v:.2e}").parse().unwrap_or(v)
}

/// The aims beside what a tree measures: `name is want low..high`, those it
/// misses marked with how much.
pub fn table(aims: &[Aim], metrics: &Flat) -> String {
    let mut out = String::new();
    for aim in aims.iter().filter(|a| a.from != START) {
        let is = read(metrics, &aim.name);
        let off = match is {
            None => "  NOT MEASURED".into(),
            Some(v) if v < aim.low => format!("  LOW by {}", round(aim.low - v)),
            Some(v) if v > aim.high => format!("  HIGH by {}", round(v - aim.high)),
            Some(_) => String::new(),
        };
        let is = is.map_or("-".into(), |v| round(v).to_string());
        let (low, high) = (round(aim.low), round(aim.high));
        out += &format!("{} {is}, wants {low}..{high}{off}\n", aim.name);
    }
    out
}

/// The aims alone, as `record` tells them.
pub fn wire(aims: &[Aim]) -> Value {
    let each = aims.iter().map(|a| {
        let told = json!({"range": [a.low, a.high], "weight": a.weight, "from": a.from});
        (a.name.clone(), told)
    });
    Value::Object(each.collect())
}

/// The aims as the record keeps them.
pub fn record(aims: &[Aim], metrics: &Flat) -> Value {
    let told: BTreeMap<&str, Value> = (aims.iter().filter(|a| a.from != START))
        .map(|a| {
            let is = read(metrics, &a.name);
            let met = is.is_some_and(|v| (a.low..=a.high).contains(&v));
            (
                a.name.as_str(),
                json!({"is": is, "range": [a.low, a.high], "met": met, "from": a.from}),
            )
        })
        .collect();
    json!(told)
}
