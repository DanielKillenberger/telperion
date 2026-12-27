//! From a cause in plain words to the rows that act on it: the catalogue's own
//! names and meanings are searched, so a row added or renamed is found without
//! a change here, and each row found says what moving it did in the sweep.
use std::collections::{BTreeMap, BTreeSet};

use telperion_core::{
    catalogue::{Dial, Stage},
    Family,
};

use super::aims::{read, round};
use super::moves::CHANNELS;
use super::solve::{End, Row, Sweep};

/// The rows one cause is answered with.
const SHOWN: usize = 7;
/// Words that tell nothing about a tree.
const EMPTY: &str =
    "a an and are as at be but by for from has have in is it its less more much not \
    of on or so than that the there they this to too very we with where while should real ours \
    tree trees row value";
/// General words of a plant's form that mean one thing to a maker, not names
/// of rows.
const SAME: [&[&str]; 14] = [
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
    let mut found: Vec<(f64, &Row)> = (rows.iter().zip(&texts))
        .filter(|(row, _)| first(row))
        .map(|(row, text)| {
            let held = |(word, w): &(String, f64)| w * text.get(word).copied().unwrap_or(0.0);
            // A long meaning holds more words by chance.
            let score = weights.iter().map(held).sum::<f64>() / (8.0 + text.len() as f64).sqrt();
            (if asleep(row) { 0.5 * score } else { score }, row)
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
    ("crown_open_share", "gaps", 0.03),
    ("leaf_cover", "leaf cover", 0.0),
    ("leaf_length_m", "leaf length", 0.0),
    ("width_at_90", "width at top", 0.05),
];
/// The least share a size moves by to be told.
const SHARE: f64 = 0.06;
/// The changes told of one step.
const CHANGES: usize = 4;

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
    const ROOM: usize = 170;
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
        let [r, g, b] = CHANNELS.map(|c| {
            let channel = telperion_core::catalogue::entry(&format!("{colour}{c}"));
            channel
                .and_then(|e| e.get(today).number())
                .map_or(0.0, round)
        });
        let meaning = brief(row.entry.info().meaning);
        return format!("{colour} (a colour: +7 doubles it, -7 halves it; now {r} {g} {b}; its hue by {colour}Red, Green, Blue) | {meaning}");
    }
    let at = 10.0 * row.place(today);
    let seen = match told(row, sweep) {
        Some(none) if none.is_empty() => "moved no measure".into(),
        Some(some) => some,
        None if row.entry.info().reads == [Stage::Draw] => "seen in a picture only".into(),
        None => "not swept, look".into(),
    };
    let meaning = brief(row.entry.info().meaning);
    format!("{} at {at:.1}/10 | {meaning} | {seen}", row.entry.path())
}

/// The answer to every cause asked, a row told once.
pub fn answer(causes: &[String], rows: &[Row], today: &Family, sweep: &Sweep) -> String {
    let mut out = String::new();
    let mut said = BTreeSet::new();
    for cause in causes {
        out += &format!("# {cause}\n");
        for row in find(cause, rows, sweep) {
            match said.insert(row.entry.path()) {
                true => out += &format!("{}\n", line(row, today, sweep)),
                false => out += &format!("{} (above)\n", row.entry.path()),
            }
        }
    }
    out
}
