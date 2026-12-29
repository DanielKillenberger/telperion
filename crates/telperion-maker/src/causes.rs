//! From a cause in plain words to the rows that act on it: the catalogue's own
//! names and meanings are searched, so a row added or renamed is found without
//! a change here, and each row found says what moving it did in the sweep.
use std::collections::{BTreeMap, BTreeSet};

use telperion_core::{catalogue::Dial, Family};

use super::aims::{read, round};
use super::free::absent;
use super::moves::CHANNELS;
use super::parts::{self, Part};
use super::sweep::{End, Row, Sweep};
use super::tint;
use super::words::{holds, measured, stem, words, EVERY, FLOWER, LOOKS, SAME, WOOD};

/// The group of root rows, and the words that ask for them.
const ROOT: &str = "/traits/roots/";
const ROOTS: [&str; 5] = ["root", "foot", "buttress", "flare", "collar"];
/// The rows one cause is answered with.
const SHOWN: usize = 5;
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
        1.0 - (-most / least.max(1e-9) / 4.0).exp()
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
fn find<'a>(cause: &str, rows: &'a [Row], today: &Family, sweep: &Sweep) -> Vec<&'a Row> {
    let texts: Vec<_> = rows.iter().map(text).collect();
    let rare = |word: &str| {
        let n = texts.iter().filter(|t| t.contains_key(word)).count();
        ((1.0 + texts.len() as f64) / (1.0 + n as f64)).ln()
    };
    let mut asked = BTreeMap::<String, f64>::new();
    let every: Vec<String> = FLOWER[..EVERY].iter().map(|w| stem(w)).collect();
    for word in words(cause).into_iter().filter(|w| !every.contains(w)) {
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
    let holds = |cues: &[&str]| holds(&said, cues);
    let measures = measured(&said);
    let flowers = holds(&FLOWER);
    // Bark is answered with bark's rows, a leaf with those of leaves, and how
    // the tree is built with neither, nor with how a surface looks.
    let (bark, leaf) = (holds(&["bark"]), holds(&["leaf", "leaves", "foliage"]));
    let (looks, wood) = (holds(&LOOKS), holds(&WOOD));
    let built = !(leaf || looks) && (wood || !measures.is_empty());
    let surface = |row: &Row| built && row.entry.path().starts_with("/material/");
    let apt = |row: &Row| match parts::of(&row.entry) {
        Some(Part::Bark) => bark || !(leaf || built),
        Some(Part::Leaves) => leaf || !(bark || wood || surface(row)),
        Some(Part::Flowers) => true,
        None => (!bark || leaf) && !surface(row),
    };
    let flower = |row: &Row| parts::of(&row.entry) == Some(Part::Flowers);
    // Flowers before the leaves are a matter of both.
    let leaves = |row: &Row| parts::of(&row.entry) == Some(Part::Leaves);
    let year = |row: &Row| leaf && leaves(row) && row.entry.path().starts_with("/bloom/");
    let mut found: Vec<(f64, &Row)> = (rows.iter().zip(&texts))
        .filter(|(row, _)| first(row) && apt(row) && (flowers == flower(row) || year(row)))
        .map(|(row, text)| {
            let held = |(word, w): &(String, f64)| w * text.get(word).copied().unwrap_or(0.0);
            // A long meaning holds more words by chance.
            let score = weights.iter().map(held).sum::<f64>() / (8.0 + text.len() as f64).sqrt();
            let score = if asleep(row) { 0.5 * score } else { score };
            // The strongest mover weighs about as much as a good name, but what
            // makes another kind of tree is found by its name alone.
            let moved = match absent(row, today, &[(1.0, sweep)]) {
                true => 0.0,
                false => moves(row, sweep, &measures),
            };
            (score + 2.0 * moved, row)
        })
        .filter(|(score, _)| *score > 0.0)
        .collect();
    found.sort_by(|a, b| b.0.total_cmp(&a.0));
    found.into_iter().take(SHOWN).map(|(_, r)| r).collect()
}

/// The measures an effect is told in: the word for it, and the least change
/// that counts; zero for a size, whose change is told as a share.
const TOLD: [(&str, &str, f64); 16] = [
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
    ("twig_hang_deg", "twigs hang", 4.0),
    ("sky", "sky through crown", 0.015),
    ("shoots", "lone shoots", 0.02),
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
    const ROOM: usize = 180;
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
        for row in find(cause, rows, today, sweep) {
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
    // The roots are few, and which of them makes a foot thick no name tells.
    if causes.iter().any(|c| holds(&words(c), &ROOTS)) && said.insert("roots".into()) {
        out += "# all else on roots\n";
        for row in rows.iter().filter(|r| r.entry.path().starts_with(ROOT)) {
            if said.insert(row.entry.path().to_string()) {
                out += &format!("{}\n", line(row, today, sweep));
            }
        }
    }
    // Every row of a part is named once: a fault's own words may miss it.
    for (part, cue, word) in [
        (Part::Bark, &["bark"][..], "bark"),
        (Part::Leaves, &["leaf", "leaves"], "leaves"),
        (Part::Flowers, &FLOWER, "flowers"),
    ] {
        if causes.iter().any(|c| holds(&words(c), cue)) && said.insert(word.into()) {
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
    fn a_panicle_is_answered_with_the_axis_it_stands_on() {
        let told = asked(
            "flower heads are round, not long panicles",
            &mut BTreeSet::new(),
        );
        assert!(told.contains("/bloom/rachis"), "{told}");
        assert!(!told.contains("/traits/"), "{told}");
    }

    #[test]
    fn autumn_leaves_are_answered_with_what_reddens_them() {
        for cause in [
            "autumn leaves are golden, not red or coppery",
            "leaves lack red autumn pigment",
        ] {
            let told = asked(cause, &mut BTreeSet::new());
            assert!(told.contains("/bloom/anthocyanin"), "{cause}: {told}");
            assert!(!told.contains("/bloom/petal"), "{cause}: {told}");
        }
        let told = asked("flowers open before the leaves", &mut BTreeSet::new());
        assert!(told.contains("/bloom/budburst"), "{told}");
    }

    #[test]
    fn needles_round_a_twig_and_scars_round_a_palm_are_found() {
        for (cause, row) in [
            (
                "needles radiate all round the twig, ours lie in feather rows",
                "/canopy/leafSplay",
            ),
            (
                "old leaf scars run as rings round the palm trunk",
                "/canopy/leafBases",
            ),
            (
                "dead old fronds hang below the crown",
                "/canopy/skirtFronds",
            ),
            (
                "thick surface roots stand out at the foot of the trunk",
                "/traits/roots/plate",
            ),
        ] {
            let told = asked(cause, &mut BTreeSet::new());
            assert!(told.contains(row), "{cause}: {told}");
        }
        // Which way a row works is said, or fronds that hang are arched up.
        let told = asked("the fronds should arch and droop", &mut BTreeSet::new());
        assert!(told.contains("negative droops"), "{told}");
    }

    #[test]
    fn plain_leaves_that_look_lobed_are_answered_with_those_at_their_foot() {
        let told = asked(
            "plain leaves look lobed like a maple's",
            &mut BTreeSet::new(),
        );
        let found = told.split("# all else").next().unwrap();
        assert!(found.contains("/canopy/axillaryFlush"), "{told}");
    }

    #[test]
    fn wood_is_answered_with_what_builds_it_and_never_with_a_surface() {
        let told = asked("too few limbs", &mut BTreeSet::new());
        assert!(told.contains("/traits/form/branchReadiness"), "{told}");
        let told = asked("the trunk is too thick", &mut BTreeSet::new());
        assert!(!told.contains("/material/"), "{told}");
        let of = |cause: &str| measured(&words(cause));
        assert_eq!(of("the trunk is too thick"), ["trunk_m"]);
        assert!(!of("the trunk leans").contains(&"trunk_m"));
        assert!(of("branches hang too little").contains(&"limb_middle_deg"));
        assert!(!of("branches hang too little").contains(&"leaf_hang_deg"));
        let told = asked("the trunk is too pale", &mut BTreeSet::new());
        assert!(told.contains("/material/"), "{told}");
        for (cause, row) in [
            ("too much cuticle gloss", "/material/cuticleGloss"),
            ("too much weathering", "/material/weatheringStrength"),
        ] {
            let told = asked(cause, &mut BTreeSet::new());
            assert!(told.contains(row), "{told}");
        }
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
