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
    /// Whether no source says it for the age asked, so the grown plant's
    /// stands for it.
    pub estimate: bool,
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

    /// What a stand costs: the square of its miss, and beyond the largest one
    /// evenly more, so a crown is never given up for a measure and a far size
    /// still shows which way is nearer.
    pub fn cost(&self, stand: Option<f64>) -> f64 {
        let beyond = stand.map_or(0.0, |at| (at.abs() - THERE - FAR).max(0.0));
        self.weight * (self.miss(stand).powi(2) + 2.0 * FAR * beyond)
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
        "stems" => at("equal_stems.canes").or(at("equal_stems.foot")),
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
/// each with the width it may drift by and how much it counts. A crown thinned
/// to reach a size is no crown of its kind.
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
                estimate: false,
            })
        })
        .collect()
}

/// The aim a number of a target sheet makes, the first of each aim counting.
/// A share of the height stands before metres where the trees measured were
/// pruned from below.
const SHEET: [(&str, &str); 11] = [
    ("height_m", "height_m"),
    ("crown_width_m", "crown_width_m"),
    ("crown_width_share", "crown_width_height_ratio"),
    ("trunk_diameter_m", "trunk_m"),
    ("clear_trunk_open_share", "clear_share"),
    ("clear_trunk_open_m", "clear_trunk_m"),
    ("stem_count", "stems"),
    ("limb_angle_low_deg", "limb_low_deg"),
    ("limb_angle_middle_deg", "limb_middle_deg"),
    ("limb_angle_high_deg", "limb_high_deg"),
    ("leaf_length_m", "leaf_length_m"),
];
/// Words of a context that say a leaf's length is not one blade's.
const NO_BLADE: [&str; 4] = ["whole", "frond", "bipinnate", "rachis"];
/// Words that say an angle is a frond's or a leaf stalk's, which no measure
/// reads: it is judged by eye.
const NO_LIMB: &str = "not limbs";
/// The narrowest range, as a share of its middle: one plant beside another.
const NARROWEST: f64 = 0.15;
/// The same of a count, which one of two seeds may miss by one.
const HALF_A_STEM: f64 = 0.5;
/// What is open of a range that states one end: a share of the most it says,
/// or a multiple of the least.
const FROM_MOST: f64 = 0.4;
/// The same of a trunk or a crown: such a figure is told of the greatest old
/// ones and only bounds a common tree's.
const FROM_GREATEST: f64 = 0.15;
const FROM_LEAST: f64 = 2.5;
/// What no tree of a forest tells of one that stands alone, as the maker's
/// does: at one height a trunk in the open is 3.2 times as thick (median of 10
/// species whose sheets hold both) and its crown 2.5 times as wide (of 16).
const ALONE: [&str; 2] = ["trunk_m", "crown_width_m"];
/// How much a share or an angle read off one photograph counts beside a
/// number, and a size of the grown plant beside one near the age asked. The
/// height counts whole: the others are measured against it.
const WEAK: f64 = 0.5;

/// The range of one number: about the middle of the trees measured where the
/// sheet has it, wide enough for two plants of a kind. A size known only of the
/// grown plant stands for the age asked as it is: for the 34 species whose
/// sheets hold both, trees measured near that age are 0.98 times as high as the
/// middle of the grown range, and for 8 others 0.66 times a source's maximum
/// (medians, 27 Dec 2026).
fn range(name: &str, field: &Value) -> Option<[f64; 2]> {
    let end = |name: &str| field[name].as_f64();
    let (low, high) = match (end("low"), end("high")) {
        (Some(low), Some(high)) => (low, high),
        (None, Some(high)) if ALONE.contains(&name) => (FROM_GREATEST * high, high),
        (None, Some(high)) => (FROM_MOST * high, high),
        (Some(low), None) => (low, FROM_LEAST * low),
        (None, None) => return None,
    };
    let (middle, half) = match end("aim") {
        Some(aim) => (aim, (aim - low).min(high - aim)),
        None => ((low + high) / 2.0, (high - low) / 2.0),
    };
    let least = match field["unit"] == "count" {
        true => HALF_A_STEM,
        false => NARROWEST * middle.abs(),
    };
    let half = half.max(least);
    (high > 0.0).then_some([middle - half, middle + half])
}

/// The aims a target sheet's `numbers` support.
pub fn of_sheet(sheet: &Value) -> Vec<Aim> {
    let numbers = &sheet["numbers"];
    let mut aims: Vec<Aim> = Vec::new();
    for (number, name) in SHEET {
        let field = &numbers[number];
        let context = field["context"].as_str().unwrap_or_default();
        let blade = name != "leaf_length_m" || !NO_BLADE.iter().any(|w| context.contains(w));
        let limb = !context.contains(NO_LIMB);
        let clear = name == "clear_trunk_m" && aims.iter().any(|a| a.name == "clear_share");
        let other = field["at_age"] == false && field["unit"] == "m";
        let crowded = field["grown"] == "forest" && ALONE.contains(&name);
        // Their width says less than this one's proportions.
        let wide = other && name == "crown_width_m" && numbers["crown_width_share"].is_object();
        let Some([low, high]) =
            range(name, field).filter(|_| blade && limb && !clear && !wide && !crowded)
        else {
            continue;
        };
        let read = field["basis"] == "photograph" && field["unit"] != "count";
        aims.push(Aim {
            name: name.into(),
            low,
            high,
            weight: match read || (other && name != "height_m") {
                true => WEAK,
                false => 1.0,
            },
            from: field["source"].as_str().unwrap_or("the sheet").into(),
            estimate: field["at_age"] == false && field["unit"] == "m" && name != "leaf_length_m",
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
    ("stems", 0.6, "stems from the ground, thin canes counted"),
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
            estimate: false,
        });
    }
    Ok(())
}

/// `v` to three digits.
pub fn round(v: f64) -> f64 {
    format!("{v:.2e}").parse().unwrap_or(v)
}

/// What a reply says of an estimated aim.
const ESTIMATE: &str = " (an estimate: the grown plant's, its size at this age is not known)";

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
        let guess = if aim.estimate { ESTIMATE } else { "" };
        out += &format!("{} {is}, wants {low}..{high}{guess}{off}\n", aim.name);
    }
    out
}

/// The aims alone, as `record` tells them.
pub fn wire(aims: &[Aim]) -> Value {
    let each = aims.iter().map(|a| {
        let told = json!({"range": [a.low, a.high], "weight": a.weight, "from": a.from,
            "estimate": a.estimate});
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
                json!({"is": is, "range": [a.low, a.high], "met": met, "from": a.from,
                    "estimate": a.estimate}),
            )
        })
        .collect();
    json!(told)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn aims(numbers: Value) -> BTreeMap<String, [f64; 3]> {
        let all = of_sheet(&json!({"numbers": numbers}));
        let each = all.into_iter().map(|a| (a.name, [a.low, a.high, a.weight]));
        each.collect()
    }

    fn near(held: [f64; 3], wanted: [f64; 3]) -> bool {
        held.iter().zip(wanted).all(|(h, w)| (h - w).abs() < 1e-9)
    }

    #[test]
    fn a_number_is_fitted_about_the_middle_of_the_trees_measured() {
        let held = aims(json!({
            "height_m": {"low": 27., "high": 36., "aim": 30., "unit": "m", "at_age": true},
            "crown_width_m": {"low": 10., "high": 20., "unit": "m", "at_age": false},
            "trunk_diameter_m": {"low": null, "high": 0.5, "unit": "m", "at_age": true},
            "stem_count": {"low": 1, "high": 1, "unit": "count", "basis": "photograph"},
            "limb_angle_low_deg": null}));
        assert!(near(held["height_m"], [25.5, 34.5, 1.0]), "{held:?}");
        assert!(near(held["crown_width_m"], [10.0, 20.0, 0.5]), "{held:?}");
        assert!(near(held["trunk_m"], [0.075, 0.5, 1.0]), "{held:?}");
        assert!(near(held["stems"], [0.5, 1.5, 1.0]), "{held:?}");
        assert_eq!(held.len(), 4);
    }

    #[test]
    fn a_share_stands_for_the_metres_and_a_frond_is_no_blade_and_no_limb() {
        let held = aims(json!({
            "clear_trunk_open_m": {"low": 1., "high": 20., "aim": 4., "unit": "m"},
            "clear_trunk_open_share": {"low": 0.05, "high": 0.2, "unit": "share"},
            "limb_angle_low_deg": {"low": 90, "high": 125, "context": "fronds, not limbs"},
            "leaf_length_m": {"low": 0.3, "high": 0.6, "unit": "m", "context": "whole leaf"}}));
        assert_eq!(held.keys().collect::<Vec<_>>(), ["clear_share"]);
    }

    #[test]
    fn a_width_of_some_grown_plant_gives_way_to_the_photographs_proportions() {
        let share = json!({"low": 0.4, "high": 0.6, "unit": "share", "basis": "photograph"});
        let mut width = json!({"low": 2.0, "high": 4.0, "unit": "m", "at_age": false});
        let numbers = |w: &Value| json!({"crown_width_m": w, "crown_width_share": share});
        assert_eq!(aims(numbers(&width)).len(), 1);
        width["at_age"] = json!(true);
        assert_eq!(aims(numbers(&width)).len(), 2);
    }

    #[test]
    fn a_height_known_of_the_grown_plant_alone_is_told_as_an_estimate() {
        let mut height = json!({"low": 5., "high": 8., "unit": "m", "at_age": false});
        let told = |height: &Value| {
            let aims = of_sheet(&json!({"numbers": {"height_m": height}}));
            let is = Flat::from([("height_m".to_string(), Some(6.0))]);
            assert_eq!([aims[0].low, aims[0].high], [5.0, 8.0]);
            (
                table(&aims, &is),
                record(&aims, &is)["height_m"]["estimate"] == true,
            )
        };
        let (text, kept) = told(&height);
        assert!(text.contains("estimate") && kept, "{text}");
        height["at_age"] = json!(true);
        let (text, kept) = told(&height);
        assert!(!text.contains("estimate") && !kept, "{text}");
    }

    #[test]
    fn a_tree_that_stands_alone_takes_no_width_from_a_forest() {
        let size = json!({"low": 0.2, "high": 0.5, "unit": "m", "at_age": true, "grown": "forest"});
        let held = aims(json!({"height_m": size, "crown_width_m": size, "trunk_diameter_m": size}));
        assert_eq!(held.keys().collect::<Vec<_>>(), ["height_m"]);
    }

    #[test]
    fn what_is_farther_off_always_costs_more() {
        let sky = &of_sheet(&json!({"numbers": {
            "height_m": {"low": 5., "high": 7., "unit": "m"}}}))[0];
        let costs = [0.0, 1.0, 4.0, 8.0, 20.0].map(|at| sky.cost(Some(at)));
        assert!(costs.is_sorted_by(|a, b| a < b), "{costs:?}");
    }

    #[test]
    fn what_is_seen_takes_the_place_of_the_sheets_number() {
        let mut held = of_sheet(&json!({"numbers": {
            "clear_trunk_open_m": {"low": 1., "high": 3., "unit": "m"}}}));
        lay(&mut held, &json!({"clear_share": 0.3, "sky": 0.1}))
            .ok()
            .unwrap();
        let names: Vec<&str> = held.iter().map(|a| a.name.as_str()).collect();
        assert_eq!(names, ["clear_share", "sky"]);
        assert!(lay(&mut held, &json!({"beauty": 1})).is_err());
    }
}
