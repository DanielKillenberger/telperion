//! What a target sheet's numbers ask of a tree: each a range about the size of
//! a tree that stands alone at the age asked.
use serde_json::Value;

use telperion_core::Family;

use super::aims::Aim;
use crate::reply::Stop;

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
/// Words that say an angle is a frond's, a leaf stalk's or an inner cane's,
/// which no measure reads: it is judged by eye. Limbs are told apart by the
/// height they leave the trunk at, and canes all leave the ground.
const NO_LIMB: [&str; 3] = ["not limbs", "middle canes", "inner upright canes"];
/// The narrowest range, as a share of its middle: one plant beside another.
const NARROWEST: f64 = 0.15;
/// How far from zero a plant may stand where its sheet says zero, as a trunk
/// clear for no metre or an upright limb. No size is zero.
const AT_ZERO: [(&str, f64); 5] = [
    ("clear_share", 0.03),
    ("clear_trunk_m", 0.3),
    ("limb_low_deg", 5.0),
    ("limb_middle_deg", 5.0),
    ("limb_high_deg", 5.0),
];
/// The narrowest range of a count, which one of two seeds may miss by one.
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
/// How much a share read off one photograph counts beside a number, and a size
/// of the grown plant beside one near the age asked. The height counts whole:
/// the others are measured against it.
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
    let least = match field["unit"].as_str() {
        Some("count") => HALF_A_STEM,
        _ if middle == 0.0 => AT_ZERO.iter().find(|(n, _)| *n == name)?.1,
        _ => NARROWEST * middle.abs(),
    };
    let half = half.max(least);
    (high >= 0.0).then_some([middle - half, middle + half])
}

/// How broad a blade is beside its length, where the sheet has both of one
/// blade: a start's leaves keep their own proportion, and are another kind's.
pub fn breadth(sheet: &Value) -> Option<f64> {
    let middle = |name: &str| {
        let field = &sheet["numbers"][name];
        let context = field["context"].as_str().unwrap_or_default();
        let whole = NO_BLADE.iter().chain(&["fan"]).any(|w| context.contains(w));
        let ends = field["low"].as_f64().zip(field["high"].as_f64());
        let told = field["aim"].as_f64().or(ends.map(|(l, h)| (l + h) / 2.0));
        told.filter(|m| *m > 0.0 && !whole)
    };
    Some(middle("leaf_width_m")? / middle("leaf_length_m")?)
}

/// `family` with blades `breadth` times as broad as long. A needle made
/// slimmer stands closer to the next, so the shoot is clothed as before.
pub fn broad(family: &mut Family, breadth: f64) {
    let blade = &mut family.element;
    let to = breadth.clamp(NARROW, WIDE) * blade.length;
    if blade.section_roundness >= NEEDLE {
        let apart = &mut family.skeleton.twigs.twig.internode_length;
        *apart *= (to / blade.width).clamp(NARROW, 1.0);
    }
    blade.width = to;
}

/// `family` with compound leaves as `told` off a photograph: how many leaflets,
/// how long each is, whether they leave one point as a hand's fingers, and
/// how long the stalk and axis are that bear them, without
/// which a leaf stays one blade.
pub fn compound(family: &mut Family, told: &Value) -> Result<(), Stop> {
    let number = |name: &str| told[name].as_f64().filter(|v| *v > 0.0);
    let all = number("count").zip(number("axis_m").zip(number("long_m")));
    let Some((count, (axis, long))) = all else {
        return Err(Stop::Usage(
            "leaflets wants count, axis_m and long_m".into(),
        ));
    };
    let blade = &mut family.element;
    blade.width *= long / blade.length;
    blade.length = long;
    let hand = told["hand"] == true;
    let leaf = &mut family.canopy;
    if leaf.leaflet_count < 2.0 {
        (leaf.leaflet_pitch, leaf.leaflet_taper) = (LEANING, NARROWING);
    }
    (leaf.leaflet_count, leaf.rachis_length) = (count.round(), axis);
    leaf.leaflet_fan_spread = if hand { 1.0 } else { 0.0 };
    if hand {
        // Fingers as broad at the foot as one leaf close to a single lobed blade.
        let foot = &mut family.element.base_fullness;
        *foot = foot.max(WEDGE);
    }
    leaf.leaflet_fan_arc = (FINGER * count).min(ROUND);
    leaf.terminal_leaflet = count.round() % 2.0;
    leaf.pinna_continuation = 0.0;
    Ok(())
}

/// How far a leaflet leans off the axis, in degrees, and by what share the
/// lowest are smaller, where the leaf before had none; the degrees one finger
/// of a hand takes, and the most all do.
const LEANING: f64 = 60.0;
/// How far the foot of a finger is drawn in at least.
const WEDGE: f64 = 1.5;
const NARROWING: f64 = 0.2;
const FINGER: f64 = 36.0;
const ROUND: f64 = 270.0;

/// The breadths a blade is drawn with, as shares of its length, and the
/// roundness of section from which one is a needle.
const NARROW: f64 = 0.01;
const WIDE: f64 = 3.0;
pub(super) const NEEDLE: f64 = 0.5;

/// The aims a target sheet's `numbers` support.
pub fn of_sheet(sheet: &Value) -> Vec<Aim> {
    let numbers = &sheet["numbers"];
    let mut aims: Vec<Aim> = Vec::new();
    for (number, name) in SHEET {
        let field = &numbers[number];
        let context = field["context"].as_str().unwrap_or_default();
        let blade = name != "leaf_length_m" || !NO_BLADE.iter().any(|w| context.contains(w));
        let limb = !NO_LIMB.iter().any(|w| context.contains(w));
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
        // How the limbs stand counts as much as the outline they carry.
        let whole = field["unit"] == "count" || name.starts_with("limb_");
        let read = field["basis"] == "photograph" && !whole;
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

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use serde_json::json;

    use super::super::aims::{record, table};
    use super::*;
    use crate::measure::Flat;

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
            "limb_angle_low_deg": {"low": 40, "high": 70, "basis": "photograph"}}));
        assert!(near(held["limb_low_deg"], [40.0, 70.0, 1.0]), "{held:?}");
        assert!(near(held["height_m"], [25.5, 34.5, 1.0]), "{held:?}");
        assert!(near(held["crown_width_m"], [10.0, 20.0, 0.5]), "{held:?}");
        assert!(near(held["trunk_m"], [0.075, 0.5, 1.0]), "{held:?}");
        assert!(near(held["stems"], [0.5, 1.5, 1.0]), "{held:?}");
        assert_eq!(held.len(), 5);
    }

    #[test]
    fn a_trunk_clear_for_nothing_is_asked_for_and_a_tree_of_no_height_is_not() {
        let zero = |unit: &str| json!({"low": 0, "high": 0, "unit": unit});
        let held = aims(
            json!({"height_m": zero("m"), "clear_trunk_open_m": zero("m"),
            "limb_angle_low_deg": zero("degrees")}),
        );
        assert_eq!(
            held.keys().collect::<Vec<_>>(),
            ["clear_trunk_m", "limb_low_deg"]
        );
        assert!(near(held["clear_trunk_m"], [-0.3, 0.3, 1.0]), "{held:?}");
    }

    #[test]
    fn a_share_stands_for_the_metres_and_a_frond_is_no_blade_and_no_limb() {
        let held = aims(json!({
            "clear_trunk_open_m": {"low": 1., "high": 20., "aim": 4., "unit": "m"},
            "clear_trunk_open_share": {"low": 0.05, "high": 0.2, "unit": "share"},
            "limb_angle_low_deg": {"low": 90, "high": 125, "context": "fronds, not limbs"},
            "limb_angle_high_deg": {"low": 0, "high": 25, "context": "inner upright canes"},
            "leaf_length_m": {"low": 0.3, "high": 0.6, "unit": "m", "context": "whole leaf"}}));
        assert_eq!(held.keys().collect::<Vec<_>>(), ["clear_share"]);
    }

    #[test]
    fn a_blade_is_as_broad_as_the_sheet_says_and_a_fan_is_no_blade() {
        let sheet = |context: &str| {
            json!({"numbers": {
            "leaf_length_m": {"low": 0.1, "high": 0.12, "context": context},
            "leaf_width_m": {"low": 0.07, "high": 0.08, "context": context}}})
        };
        assert!((breadth(&sheet("one blade")).unwrap() - 0.075 / 0.11).abs() < 1e-9);
        assert_eq!(breadth(&sheet("fan blade")), None);
        assert_eq!(breadth(&json!({"numbers": {"leaf_width_m": null}})), None);
    }

    #[test]
    fn a_slimmer_needle_stands_closer_and_a_slimmer_leaf_does_not() {
        let slimmed = |id: &str| {
            let was = telperion_core::params::by_identity(id).unwrap();
            let mut is = was.clone();
            let breadth = was.element.width / was.element.length;
            broad(&mut is, 0.5 * breadth);
            let apart = |f: &Family| f.skeleton.twigs.twig.internode_length;
            assert!((is.element.width / was.element.width - 0.5).abs() < 1e-9);
            apart(&is) / apart(&was)
        };
        assert!((slimmed("norway-spruce") - 0.5).abs() < 1e-9);
        assert_eq!(slimmed("european-beech"), 1.0);
    }

    #[test]
    fn a_compound_leaf_is_made_whole_and_a_count_without_an_axis_is_refused() {
        let mut oak = telperion_core::params::by_identity("oregon-white-oak").unwrap();
        let hand = json!({"count": 5, "axis_m": 0.12, "long_m": 0.09, "hand": true});
        compound(&mut oak, &hand).ok().unwrap();
        let leaf = &oak.canopy;
        assert_eq!((leaf.leaflet_count, leaf.rachis_length), (5.0, 0.12));
        assert_eq!(
            (leaf.leaflet_fan_spread, leaf.leaflet_fan_arc),
            (1.0, 180.0)
        );
        assert!(oak.validate().is_ok());
        assert_eq!((oak.element.length, leaf.pinna_continuation), (0.09, 0.0));
        assert!(compound(&mut oak, &json!({"count": 5, "axis_m": 0.1})).is_err());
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
}
