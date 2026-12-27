//! From a cause in plain words to the rows that act on it: the catalogue's own
//! names and meanings are searched, so a row added or renamed is found without
//! a change here, and each row found says what moving it did in the sweep.
use std::collections::{BTreeMap, BTreeSet};

use telperion_core::{catalogue::Dial, Family};

use super::aims::{read, round};
use super::moves::CHANNELS;
use super::parts::{self, Part};
use super::sweep::{End, Row, Sweep};
use super::tint;

/// The rows one cause is answered with.
const SHOWN: usize = 5;
/// Words that tell nothing about a tree.
const EMPTY: &str =
    "a an and are as at be but by for from has have in is it its less more much not \
    of on or so than that the there they this to too very we with where while should real ours \
    tree trees row value";
/// General words of a plant's form that mean one thing to a maker, not names
/// of rows.
const SAME: [&[&str]; 15] = [
    &[
        "round", "narrow", "broad", "width", "slender", "widest", "tip", "oval", "heart", "base",
    ],
    &["leader", "apical", "trunk", "stem"],
    &["limb", "bough", "branch", "lateral", "side"],
    &["fork", "divide", "codominant", "sympodial"],
    &["hang", "droop", "pendulous", "weep", "sag"],
    &[
        "crooked", "wander", "winding", "straight", "wriggle", "bend",
    ],
    &["even", "regular", "uniform", "variation", "irregular"],
    &["dense", "density", "sparse", "thin", "full", "open"],
    &["bark", "furrow", "ridge", "plate", "fissure"],
    &["foot", "flare", "buttress", "root"],
    &[
        "steep",
        "upright",
        "erect",
        "angle",
        "level",
        "pitch",
        "insertion",
    ],
    &["shrub", "stool", "basal", "basitony", "multistem"],
    &["bare", "clear", "shed", "shade"],
    &["tier", "whorl", "layer", "storey"],
    &["dark", "pale", "bright", "colour", "color", "reflectance"],
];

fn stem(word: &str) -> String {
    let word = word.to_lowercase();
    for end in ["ing", "ness", "ies", "es", "ed", "ly", "s"] {
        if let Some(root) = word.strip_suffix(end).filter(|r| r.len() > 3) {
            return root.to_string();
        }
    }
    word
}

/// The telling words of a text, `camelCase` taken apart.
fn words(text: &str) -> Vec<String> {
    let mut apart = String::new();
    for c in text.chars() {
        if c.is_uppercase() {
            apart.push(' ');
        }
        apart.push(if c.is_alphanumeric() { c } else { ' ' });
    }
    let empty = |w: &str| EMPTY.split_whitespace().any(|e| e == w.to_lowercase());
    (apart.split_whitespace())
        .filter(|w| w.len() > 2 && !empty(w))
        .map(stem)
        .collect()
}

/// Words that ask for a measure rather than a row: what the sweep saw answers
/// them better than any name.
const MEASURED: [(&str, &[&str]); 6] = [
    ("sky", &["open", "gap", "dense", "see", "solid", "airy"]),
    (
        "leaf_cover",
        &[
            "dense", "sparse", "leafy", "foliage", "thin", "full", "bare",
        ],
    ),
    ("leaf_hang_deg", &["droop", "hang", "pendulous", "limp"]),
    (
        "limb_middle_deg",
        &["steep", "level", "ascend", "horizontal", "upright"],
    ),
    ("limb_high_deg", &["steep", "ascend", "upright"]),
    ("fork_at", &["fork", "divide", "leader", "excurrent"]),
];

/// How strongly the row moves the measures `asked` for, from 0 to 1.
fn moves(row: &Row, sweep: &Sweep, asked: &[&str]) -> f64 {
    let Some(ends) = sweep.effects.get(row.entry.path()) else {
        return 0.0;
    };
    let off = |name: &str| -> f64 {
        let Some(at) = read(&sweep.base, name) else {
            return 0.0;
        };
        let least = TOLD.iter().find(|t| t.0 == name).map_or(0.0, |t| t.2);
        let least = if least == 0.0 { SHARE * at } else { least };
        let ends = ends.iter().flatten().filter_map(|(_, m)| read(m, name));
        let most = ends.map(|v| (v - at).abs()).fold(0.0, f64::max);
        (most / least.max(1e-9) / 4.0).min(1.0)
    };
    asked.iter().map(|name| off(name)).fold(0.0, f64::max)
}

/// How a row reads, for the search: its words, each with its weight.
fn text(row: &Row) -> BTreeMap<String, f64> {
    let info = row.entry.info();
    let ask = match info.dial {
        Dial::Tuned(tuning) => tuning.ask,
        _ => "",
    };
    let mut held = BTreeMap::<String, f64>::new();
    for (text, weight) in [
        (row.entry.path(), 3.0),
        (info.label, 2.0),
        (ask, 1.5),
        (info.meaning, 1.0),
    ] {
        for word in words(text) {
            let at = held.entry(word).or_default();
            *at = at.max(weight);
        }
    }
    held
}

/// The rows that act on `cause`, the likeliest first.
fn find<'a>(cause: &str, rows: &'a [Row], sweep: &Sweep) -> Vec<&'a Row> {
    let texts: Vec<_> = rows.iter().map(text).collect();
    let rare = |word: &str| {
        let n = texts.iter().filter(|t| t.contains_key(word)).count();
        ((1.0 + texts.len() as f64) / (1.0 + n as f64)).ln()
    };
    let mut asked = BTreeMap::<String, f64>::new();
    for word in words(cause) {
        let same = SAME.iter().filter(|s| s.iter().any(|w| stem(w) == word));
        for near in same.flat_map(|s| s.iter()) {
            asked.entry(stem(near)).or_insert(0.35);
        }
        asked.insert(word, 1.0);
    }
    let weights: Vec<(String, f64)> = (asked.into_iter())
        .map(|(word, w)| (word.clone(), w * rare(&word)))
        .collect();
    let asleep = |row: &Row| told(row, sweep).is_some_and(|t| t.is_empty());
    // A colour is told once, by its red row.
    let first = |row: &Row| {
        !["Green", "Blue"]
            .iter()
            .any(|c| row.entry.path().ends_with(c))
    };
    let said = words(cause);
    let holds = |cues: &[&str]| cues.iter().any(|c| said.contains(&stem(c)));
    let measures: Vec<&str> = (MEASURED.iter())
        .filter(|(_, cues)| holds(cues))
        .map(|(name, _)| *name)
        .collect();
    let flowers = holds(&["flower", "bloom", "petal", "blossom", "panicle", "catkin"]);
    // Bark is answered with bark's rows, a leaf with those of leaves.
    let (bark, leaf) = (holds(&["bark"]), holds(&["leaf", "leaves", "foliage"]));
    let apt = |row: &Row| match parts::of(&row.entry) {
        Some(Part::Bark) => bark || !leaf,
        Some(Part::Leaves) => leaf || !bark,
        None => !bark || leaf,
    };
    let mut found: Vec<(f64, &Row)> = (rows.iter().zip(&texts))
        .filter(|(row, _)| first(row) && apt(row) && flowers == row.entry.path().contains("loom"))
        .map(|(row, text)| {
            let held = |(word, w): &(String, f64)| w * text.get(word).copied().unwrap_or(0.0);
            // A long meaning holds more words by chance.
            let score = weights.iter().map(held).sum::<f64>() / (8.0 + text.len() as f64).sqrt();
            let score = if asleep(row) { 0.5 * score } else { score };
            // The strongest mover weighs about as much as a good name.
            (score + 1.5 * moves(row, sweep, &measures), row)
        })
        .filter(|(score, _)| *score > 0.0)
        .collect();
    found.sort_by(|a, b| b.0.total_cmp(&a.0));
    found.into_iter().take(SHOWN).map(|(_, r)| r).collect()
}

/// The measures an effect is told in: the word for it, and the least change
/// that counts; zero for a size, whose change is told as a share.
const TOLD: [(&str, &str, f64); 14] = [
    ("height_m", "height", 0.0),
    ("crown_width_m", "width", 0.0),
    ("trunk_m", "trunk", 0.0),
    ("clear_share", "clear trunk", 0.03),
    ("fork_at", "fork at", 0.06),
    ("stems", "stems", 0.6),
    ("limb_low_deg", "low limbs", 6.0),
    ("limb_middle_deg", "middle limbs", 6.0),
    ("limb_high_deg", "high limbs", 6.0),
    ("leaf_hang_deg", "leaves hang", 4.0),
    ("sky", "sky through crown", 0.02),
    ("leaf_cover", "leaf cover", 0.0),
    ("leaf_length_m", "leaf length", 0.0),
    ("width_at_90", "width at top", 0.05),
];
/// The least share a size moves by to be told.
const SHARE: f64 = 0.06;
/// The changes told of one step.
const CHANGES: usize = 3;

/// What moving the row did, both ways; empty where no measure moved, none
/// where nobody moved it.
fn told(row: &Row, sweep: &Sweep) -> Option<String> {
    let [down, up] = sweep.effects.get(row.entry.path())?;
    let base = &sweep.base;
    let side = |end: &End, sign: &str| -> Option<String> {
        let (by, metrics) = end.as_ref()?;
        let mut moved: Vec<(f64, String)> = Vec::new();
        for (name, word, least) in TOLD {
            let (Some(a), Some(b)) = (read(base, name), read(metrics, name)) else {
                continue;
            };
            let (off, text) = if least == 0.0 {
                let share = b / a.max(1e-9) - 1.0;
                (
                    share.abs() / SHARE,
                    format!("{word} {:+.0} %", 100.0 * share),
                )
            } else {
                ((b - a).abs() / least, format!("{word} {:+}", round(b - a)))
            };
            if off >= 1.0 {
                moved.push((off, text));
            }
        }
        moved.sort_by(|a, b| b.0.total_cmp(&a.0));
        let most: Vec<String> = moved.into_iter().take(CHANGES).map(|(_, t)| t).collect();
        (!most.is_empty()).then(|| format!("{sign}{:.1}: {}", 10.0 * by.abs(), most.join(", ")))
    };
    let sides = [side(up, "+"), side(down, "-")];
    Some(sides.into_iter().flatten().collect::<Vec<_>>().join("; "))
}

/// A meaning's first sentences, as many as a reply has room for.
fn brief(meaning: &str) -> String {
    const ROOM: usize = 100;
    let whole = meaning.split_whitespace().collect::<Vec<_>>().join(" ");
    if whole.len() <= ROOM {
        return whole;
    }
    let cut = (0..=ROOM).rev().find(|i| whole.is_char_boundary(*i));
    let held = &whole[..cut.unwrap_or(0)];
    match held.rfind(". ") {
        Some(end) => held[..=end].to_string(),
        None => format!("{}...", held.rsplit_once(' ').map_or(held, |(h, _)| h)),
    }
}

/// One row as a reply tells it: where it stands on its scale of ten, what it
/// means, and what the sweep saw.
fn line(row: &Row, today: &Family, sweep: &Sweep) -> String {
    if let Some(colour) = row.entry.path().strip_suffix("Red") {
        let rgb = CHANNELS.map(|c| {
            let channel = telperion_core::catalogue::entry(&format!("{colour}{c}"));
            channel.and_then(|e| e.get(today).number()).unwrap_or(0.0)
        });
        let meaning = brief(row.entry.info().meaning);
        return match row.entry.info().bounds.low < 0.0 {
            true => format!("{colour} (a tint over another) | {meaning}"),
            false => format!("{colour} (colour {}) | {meaning}", tint::hex(rgb)),
        };
    }
    let at = 10.0 * row.place(today);
    let seen = match told(row, sweep) {
        Some(none) if none.is_empty() => " | moved no measure".into(),
        Some(some) => format!(" | {some}"),
        None => String::new(),
    };
    let meaning = brief(row.entry.info().meaning);
    format!("{} {at:.1} | {meaning}{seen}", row.entry.path())
}

/// The answer to every cause asked. A row in `said` was told before, so only
/// where it stands now is told again.
pub fn answer(
    causes: &[String],
    rows: &[Row],
    today: &Family,
    sweep: &Sweep,
    said: &mut BTreeSet<String>,
) -> String {
    let mut out = String::new();
    for cause in causes {
        out += &format!("# {cause}\n");
        for row in find(cause, rows, sweep) {
            match said.insert(row.entry.path().to_string()) {
                true => out += &format!("{}\n", line(row, today, sweep)),
                false => {
                    let again = line(row, today, sweep);
                    let place = again.split(" | ").next().unwrap_or_default();
                    out += &format!("{place} (told)\n");
                }
            }
        }
    }
    let names = |part: Part, said: &BTreeSet<String>| -> Vec<String> {
        let of = rows.iter().filter(|r| parts::of(&r.entry) == Some(part));
        let first = |r: &&Row| {
            !["Green", "Blue"]
                .iter()
                .any(|c| r.entry.path().ends_with(c))
        };
        of.filter(first)
            .filter(|r| !said.contains(r.entry.path()))
            .map(|r| {
                let told = line(r, today, sweep);
                told.split(" | ").next().unwrap_or_default().to_string()
            })
            .collect()
    };
    // Every row of a part is named once: a fault's own words may miss it.
    for (part, cue, word) in [
        (Part::Bark, "bark", "bark"),
        (Part::Leaves, "lea", "leaves"),
    ] {
        if causes.iter().any(|c| c.to_lowercase().contains(cue)) && said.insert(word.into()) {
            out += &format!("# all else on {word}\n{}\n", names(part, said).join(", "));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::super::sweep::rows_of;
    use super::*;
    use telperion_core::params;

    fn asked(cause: &str, said: &mut BTreeSet<String>) -> String {
        let birch = params::by_identity("silver-birch").unwrap();
        let rows = rows_of(std::slice::from_ref(&birch));
        let nothing_moved = Sweep {
            base: Default::default(),
            effects: Default::default(),
            heavy: false,
        };
        answer(&[cause.to_string()], &rows, &birch, &nothing_moved, said)
    }

    #[test]
    fn bark_is_answered_with_every_row_of_bark_and_no_leaf() {
        let told = asked("the bark lacks deep furrows", &mut BTreeSet::new());
        let found = told.split("# all else").next().unwrap();
        assert!(found.to_lowercase().contains("bark"), "{told}");
        assert!(!told.contains("/element/"), "{told}");
        assert!(told.contains("# all else on bark"), "{told}");
    }

    #[test]
    fn a_row_is_explained_once() {
        let mut said = BTreeSet::new();
        let first = asked("limbs stand too steep", &mut said);
        let again = asked("limbs stand too steep", &mut said);
        assert!(!first.contains("(told)") && again.contains("(told)"));
        assert!(again.len() < first.len());
    }
}
