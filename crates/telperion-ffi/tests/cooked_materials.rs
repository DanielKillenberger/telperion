//! Unreal's cooked materials hold their shader text, with its calls into the
//! plugin's `.ush` files. A signature that changes without a recook
//! (`scripts/ue-visual-qa.sh --recook-defaults`) breaks them in the engine
//! only, so this holds every call in the cooked text to today's signature.
//! It counts arguments; a changed type alone passes.
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};

const PLUGIN: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../plugins/unreal/Telperion"
);

fn files(folder: &str, extension: &str) -> Vec<Vec<u8>> {
    fs::read_dir(Path::new(PLUGIN).join(folder))
        .expect("the plugin's folder")
        .map(|entry| entry.expect("a file").path())
        .filter(|path| path.extension().is_some_and(|e| e == extension))
        .map(|path| fs::read(path).expect("a readable file"))
        .collect()
}

/// How many arguments stand between the bracket at the start of `text` and its
/// partner, and what follows it.
fn arguments(text: &str) -> Option<(usize, &str)> {
    let (mut depth, mut commas) = (0, 0);
    for (at, c) in text.char_indices() {
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            ',' if depth == 1 => commas += 1,
            _ => {}
        }
        if depth == 0 {
            let empty = text[1..at].trim().is_empty();
            return Some((if empty { 0 } else { commas + 1 }, &text[at + 1..]));
        }
    }
    None
}

/// Every `name(...)`: the name, its argument count and what follows.
fn calls(text: &str) -> impl Iterator<Item = (&str, usize, &str)> {
    text.match_indices('(').filter_map(|(at, _)| {
        let before = &text[..at];
        let start = before
            .rfind(|c: char| !c.is_ascii_alphanumeric() && c != '_')
            .map_or(0, |i| i + before[i..].chars().next().unwrap().len_utf8());
        let (count, rest) = arguments(&text[at..])?;
        (start < at).then_some((&before[start..], count, rest))
    })
}

fn signatures() -> BTreeMap<String, BTreeSet<usize>> {
    let mut out = BTreeMap::<String, BTreeSet<usize>>::new();
    for file in files("Shaders/Private", "ush") {
        let text = String::from_utf8(file).expect("a .ush is text");
        let code: String = text
            .lines()
            .map(|line| line.split("//").next().unwrap().to_owned() + "\n")
            .collect();
        for (name, count, rest) in calls(&code) {
            if rest.trim_start().starts_with('{') {
                out.entry(name.to_owned()).or_default().insert(count);
            }
        }
    }
    out
}

/// The plugin's own functions are the only lower-case names with an underscore.
fn is_ours(name: &str) -> bool {
    let plain = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_';
    name.starts_with(|c: char| c.is_ascii_lowercase())
        && name.contains('_')
        && name.chars().all(plain)
}

#[test]
fn cooked_materials_call_the_shaders_as_they_are() {
    let signatures = signatures();
    let (mut seen, mut stale) = (0, BTreeSet::new());
    for file in files("Content/Materials", "uasset") {
        // Unreal stores a text with a character beyond ASCII two bytes wide.
        let text: String = file
            .iter()
            .filter(|b| **b != 0)
            .map(|b| *b as char)
            .collect();
        for (name, count, _) in calls(&text) {
            match signatures.get(name) {
                Some(counts) => {
                    seen += 1;
                    if !counts.contains(&count) {
                        stale.insert(format!("{name} with {count} arguments, now {counts:?}"));
                    }
                }
                None if is_ours(name) => {
                    stale.insert(format!("{name}, which is gone"));
                }
                None => {}
            }
        }
    }
    assert!(seen > 50, "found only {seen} calls in the cooked materials");
    assert!(
        stale.is_empty(),
        "recook with scripts/ue-visual-qa.sh --recook-defaults; the cooked materials call {stale:#?}"
    );
}
