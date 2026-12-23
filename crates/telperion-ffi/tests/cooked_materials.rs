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

/// The plugin's own functions: no function of HLSL or Unreal is named so.
fn is_ours(name: &str) -> bool {
    let snake = name.contains('_')
        && name.starts_with(|c: char| c.is_ascii_lowercase())
        && !name.contains(|c: char| c.is_ascii_uppercase());
    snake || name.starts_with("Telperion") || ["vary", "cork"].contains(&name)
}

/// How many calls into the shaders the cooked text holds, and those that fit no longer.
fn check(text: &str, signatures: &BTreeMap<String, BTreeSet<usize>>) -> (usize, BTreeSet<String>) {
    let (mut fit, mut stale) = (0, BTreeSet::new());
    for (name, count, _) in calls(text) {
        match signatures.get(name) {
            Some(counts) if counts.contains(&count) => fit += 1,
            Some(counts) => {
                stale.insert(format!("{name} with {count} arguments, now {counts:?}"));
            }
            None if is_ours(name) => {
                stale.insert(format!("{name}, which is gone"));
            }
            None => {}
        }
    }
    (fit, stale)
}

#[test]
fn cooked_materials_call_the_shaders_as_they_are() {
    let signatures = signatures();
    let (mut fit, mut stale) = (0, BTreeSet::new());
    for file in files("Content/Materials", "uasset") {
        // Unreal stores a text with a character beyond ASCII two bytes wide.
        let text: String = file
            .iter()
            .filter(|b| **b != 0)
            .map(|b| *b as char)
            .collect();
        let (more, bad) = check(&text, &signatures);
        fit += more;
        stale.extend(bad);
    }
    assert!(
        stale.is_empty(),
        "recook with scripts/ue-visual-qa.sh --recook-defaults; the cooked materials call {stale:#?}"
    );
    assert!(fit > 50, "found only {fit} calls in the cooked materials");
}

/// Each function a cooked material calls is missed once it is gone or takes one more argument.
#[test]
fn every_called_function_is_watched() {
    let signatures = signatures();
    for name in ["TelperionGrowthScale", "leaf_surface_curl", "vary", "cork"] {
        let counts = &signatures[name];
        let count = *counts.first().unwrap();
        let text = format!("x = {name}({});", vec!["f(a, b)"; count].join(", "));
        assert_eq!(check(&text, &signatures), (1, BTreeSet::new()));
        let mut gone = signatures.clone();
        gone.remove(name);
        assert_eq!(check(&text, &gone).1.len(), 1, "{name} is gone");
        let mut longer = signatures.clone();
        longer.insert(name.to_owned(), counts.iter().map(|n| n + 1).collect());
        assert_eq!(check(&text, &longer).1.len(), 1, "{name} takes one more");
    }
}
