//! What a tree is aimed at: the ranges a species' target sheet supports, and
//! what the maker reads off a photograph. An aim is judged on the seeds' mean,
//! as a target of a brief is.
use std::collections::BTreeMap;

use serde_json::{json, Value};

use super::alike::APART;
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
        self.low > 0.0 && (self.name.ends_with("_m") || ["stems", APART].contains(&&*self.name))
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
        "trunk_share" => Some(at("dbh_m")? / at("height_m")?),
        "leaf_length_m" => at("foliage_length_m.median"),
        "stems" => at("equal_stems.canes").or(at("equal_stems.foot")),
        "fork_at" => at("equal_stems.from"),
        "limb_low_deg" => at("limb_angle_deg.low"),
        "limb_middle_deg" => at("limb_angle_deg.middle"),
        "limb_high_deg" => at("limb_angle_deg.high"),
        "leaf_cover" => Some(at("foliage_area_m2")? / at("crown_width_m")?.powi(2).max(1e-6)),
        "sky" => at("crown_sky_share"),
        "shoots" => at("crown_shoot_share"),
        "layers" => at("crown_layers"),
        "branches" => at("branch_count").map(|n| n.max(1.0).ln()),
        "clear_share" => Some(at("clear_trunk_m")? / at("height_m")?),
        other => at(other),
    }
}

/// What a tree keeps of the one it starts from where nothing says otherwise:
/// each with how far it may drift, and by what share of itself, and how much it
/// counts. A crown thinned to reach a size is no crown of its kind, and a trunk
/// no measure holds is made as thick as serves the others.
const START: &str = "the start";
const KEPT: [(&str, f64, f64, f64); 10] = [
    ("shoots", 0.03, 0.0, 1.0),
    ("twig_hang_deg", 12.0, 0.0, 0.5),
    ("layers", 0.05, 0.0, 0.5),
    ("sky", 0.04, 0.0, 1.0),
    ("trunk_share", 0.0, 0.25, 0.5),
    ("leaf_cover", 0.0, 0.5, 0.3),
    ("branches", 0.8, 0.0, 0.15),
    ("leaf_hang_deg", 15.0, 0.0, 0.15),
    ("fork_at", 0.2, 0.0, 0.15),
    ("stems", 0.0, 0.5, 0.15),
];

pub fn kept(metrics: &Flat, aims: &[Aim]) -> Vec<Aim> {
    let told = |name: &str| {
        let same = if name == "trunk_share" {
            "trunk_m"
        } else {
            name
        };
        aims.iter().any(|a| a.name == same)
    };
    (KEPT.iter().filter(|(name, ..)| !told(name)))
        .filter_map(|(name, by, share, weight)| {
            let at = read(metrics, name)?;
            let width = by + share * at;
            (width > 0.0).then(|| Aim {
                name: name.to_string(),
                // Nobody misses a shoot that stands out of the crown.
                low: if *name == "shoots" { 0.0 } else { at - width },
                high: at + width,
                weight: *weight,
                from: START.into(),
                estimate: false,
            })
        })
        .collect()
}

/// What the maker reads off a photograph: the name it is told by, the aim,
/// how far one reading may be off, and what it means.
pub const SEEN: [(&str, f64, &str); 17] = [
    ("width_at_10", 0.08, "crown width at a tenth of the height, as a share of the tree's height"),
    ("width_at_30", 0.08, "the same at three tenths"),
    ("width_at_50", 0.08, "the same at half the height"),
    ("width_at_70", 0.08, "the same at seven tenths"),
    ("width_at_90", 0.08, "the same at nine tenths"),
    ("clear_share", 0.05, "height the leaves begin at, as a share of the tree's height"),
    ("limb_low_deg", 12.0, "how far the lowest limbs stand from upright in the picture, over most of their length: 0 upright, 90 level, more hangs"),
    ("limb_middle_deg", 12.0, "the same for limbs at mid crown"),
    ("limb_high_deg", 12.0, "the same for limbs near the top"),
    ("sky", 0.04, "share of the leafy crown's outline that is holes where sky or background shows, notches between limbs not counted: 0.02 a solid crown, 0.1 airy, 0.2 thin"),
    ("shoots", 0.03, "share of the leafy crown's outline that is lone shoots and thin sprays standing out of its masses: 0.04 a closed crown, 0.1 a loose one, 0.2 ragged with whips"),
    ("layers", 0.05, "how the leafy masses lie: 0 in rounded masses, 0.1 in flat layers with gaps between, 0.2 in level shelves as an old cedar's, -0.1 in upright plumes"),
    ("trunk_share", 0.012, "trunk thickness at a man's breast height as a share of the tree's height, where no trunk_m is given: 0.02 slender, 0.04 usual, 0.08 stout"),
    ("stems", 0.6, "stems from the ground, thin canes counted"),
    ("fork_at", 0.12, "height the trunk divides into equal stems at, as a share of the height; 1 where one leader runs to the top"),
    ("leaf_hang_deg", 15.0, "how far leaves point below level; negative where they stand up"),
    ("twig_hang_deg", 12.0, "for a tree that weeps or stands up like a broom: how far its thin twigs point below level, on average: 25 a weeping willow, 10 a silver birch, -20 a cherry, -45 a poplar"),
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
    let weeps = |a: &Aim| a.name == "twig_hang_deg" && a.high > WEEPS;
    if aims.iter().any(weeps) {
        for aim in aims.iter_mut() {
            if weeps(aim) {
                aim.weight = 2.0;
            } else if aim.name.starts_with("limb_") {
                aim.weight = aim.weight.min(0.15);
            }
        }
    }
    Ok(())
}

/// Twigs seen to hang farther than this make the tree a weeping one. That is
/// then the plant, and its limbs say little: half of what leaves its trunk hangs
/// too, and a photograph shows the few that do not.
const WEEPS: f64 = 25.0;

/// `v` to three digits.
pub fn round(v: f64) -> f64 {
    format!("{v:.2e}").parse().unwrap_or(v)
}

/// What a reply says of an estimated aim.
const ESTIMATE: &str = " (an estimate: the grown plant's, its size at this age is not known)";

/// How far the farthest boughs reach past the crown's body, a fact and no aim:
/// real trees have such boughs too.
pub fn boughs(metrics: &Flat) -> String {
    let [body, span] = ["crown_width_m", "crown_span_m"].map(|name| read(metrics, name));
    let Some((body, span)) = body.zip(span) else {
        return String::new();
    };
    let (body, span) = (round(body), round(span));
    format!("crown_span_m {span} from bough to bough, the crown's body {body}\n")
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
                json!({"is": is, "range": [a.low, a.high], "met": met, "weight": a.weight, "from": a.from,
                    "estimate": a.estimate}),
            )
        })
        .collect();
    json!(told)
}

fn aim(name: &str, held: &Value) -> Option<Aim> {
    Some(Aim {
        name: name.to_string(),
        low: held["range"][0].as_f64()?,
        high: held["range"][1].as_f64()?,
        weight: held["weight"].as_f64().unwrap_or(1.0),
        from: held["from"].as_str().unwrap_or_default().to_string(),
        estimate: held["estimate"] == true,
    })
}

/// The aims `wire` or `record` told.
pub fn unwire(held: &Value) -> Vec<Aim> {
    let each = held.as_object().into_iter().flatten();
    each.filter_map(|(name, held)| aim(name, held)).collect()
}

#[cfg(test)]
mod tests {
    use super::super::numbers::of_sheet;
    use super::*;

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

    #[test]
    fn a_tree_that_weeps_is_held_to_that_before_its_limbs() {
        let read = |hang: f64| {
            let mut held = Vec::new();
            lay(
                &mut held,
                &json!({"twig_hang_deg": hang, "limb_low_deg": 45}),
            )
            .ok()
            .unwrap();
            let weight = |name: &str| held.iter().find(|a| a.name == name).unwrap().weight;
            (weight("twig_hang_deg"), weight("limb_low_deg"))
        };
        assert!(read(25.0).0 > 1.0 && read(25.0).1 < 0.5);
        assert_eq!(read(-40.0), (1.0, 1.0));
    }

    #[test]
    fn a_trunk_no_figure_tells_of_keeps_the_starts_build() {
        let all = [("dbh_m", 0.5), ("height_m", 20.0)];
        let start = Flat::from(all.map(|(name, v)| (name.to_string(), Some(v))));
        let held = kept(&start, &[]);
        assert_eq!((held[0].name.as_str(), held.len()), ("trunk_share", 1));
        assert!((held[0].low - 0.01875).abs() < 1e-9 && (held[0].high - 0.03125).abs() < 1e-9);
        let told = of_sheet(&json!({"numbers": {
            "trunk_diameter_m": {"low": 0.4, "high": 0.6, "unit": "m", "at_age": true}}}));
        assert!(kept(&start, &told).is_empty());
    }

    #[test]
    fn an_aim_comes_back_from_the_record_as_it_was() {
        let kept = vec![Aim {
            name: "branches".into(),
            low: 3.0,
            high: 4.6,
            weight: 0.15,
            from: "the start".into(),
            estimate: false,
        }];
        let mut told = kept.clone();
        told[0].from = "the sheet".into();
        for (was, held) in [
            (&kept, wire(&kept)),
            (&told, record(&told, &Default::default())),
        ] {
            assert_eq!(format!("{:?}", unwire(&held)), format!("{was:?}"));
        }
    }
}
