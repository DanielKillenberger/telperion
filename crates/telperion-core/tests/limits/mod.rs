//! Where the rules that read a row change, found in the rules themselves. A
//! rule that turns at a number states it beside the row: three years of
//! needles is `((traits.leaf_years - 1.0) / 2.0).clamp(0.0, 1.0)`. So every
//! number in a statement that reads a row's field may be such a limit, and so
//! may two of them put together, as one and two make three here. That is more
//! than there are, which costs trees and hides nothing.
//!
//! What it does not see: a limit on a value a rule first gave another name,
//! one that depends on a second row, and one that depends on the tree, such as
//! a length that only falls short on a thin branch.
use std::{collections::BTreeMap, fs, path::Path};

/// The words and marks of `source` from its start to its tests, without what
/// is said about them. A number is one word.
fn words(source: &str) -> Vec<String> {
    let source = source.split("#[cfg(test)]\nmod ").next().unwrap();
    let mut out: Vec<String> = Vec::new();
    for line in source.lines() {
        let line = line.split("//").next().unwrap();
        let mut last = ' ';
        for c in line.chars() {
            let word = |c: char| c.is_ascii_alphanumeric() || c == '_';
            let number = |w: &String| w.starts_with(|c: char| c.is_ascii_digit());
            let on = match out.last() {
                Some(w) if word(c) => word(last) || last == '.' && number(w),
                Some(w) if c == '.' => number(w) && last.is_ascii_digit() && !w.contains('.'),
                Some(w) if c == '-' => number(w) && last == 'e',
                _ => false,
            };
            if c.is_whitespace() {
            } else if on {
                out.last_mut().unwrap().push(c);
            } else {
                out.push(c.into());
            }
            last = c;
        }
    }
    out
}

fn number(word: &str) -> Option<f64> {
    let plain = word.replace('_', "");
    let plain = plain.trim_end_matches("f64").trim_end_matches("u32");
    plain
        .starts_with(|c: char| c.is_ascii_digit())
        .then(|| plain.parse().ok())?
}

fn sources(at: &Path, out: &mut Vec<String>) {
    let mut files: Vec<_> = fs::read_dir(at)
        .unwrap()
        .map(|f| f.unwrap().path())
        .collect();
    files.sort();
    for file in files {
        let name = file.file_name().unwrap().to_str().unwrap();
        if file.is_dir() {
            sources(&file, out);
        } else if name.ends_with(".rs") && !name.contains("test") {
            out.push(fs::read_to_string(&file).unwrap());
        }
    }
}

/// The numbers stated beside each field the pipeline reads, by the field's
/// name, with the named numbers among them looked up.
pub fn beside_fields() -> BTreeMap<String, Vec<f64>> {
    let mut files = Vec::new();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/pipeline");
    sources(&root, &mut files);
    let files: Vec<_> = files.iter().map(|f| words(f)).collect();
    let mut named = BTreeMap::new();
    for w in files.iter().flat_map(|f| f.windows(6)) {
        if let ("const", ":", "=", Some(value)) = (&*w[0], &*w[2], &*w[4], number(&w[5])) {
            named.insert(w[1].clone(), value);
        }
    }
    let ends = |w: &String| [";", "{", "}"].contains(&w.as_str());
    let mut out: BTreeMap<String, Vec<f64>> = BTreeMap::new();
    for file in &files {
        for statement in file.split(ends) {
            let stated: Vec<f64> = statement
                .iter()
                .filter_map(|w| number(w).or_else(|| named.get(w).copied()))
                .collect();
            for pair in statement.windows(2).filter(|w| w[0] == ".") {
                out.entry(pair[1].clone()).or_default().extend(&stated);
            }
        }
    }
    out
}

/// The values of a row within `low` and `high` at which a rule may change:
/// its ends, the numbers `stated` beside it, and the sums of two of them.
pub fn limits(stated: &[f64], [low, high]: [f64; 2]) -> Vec<f64> {
    let mut own = stated.to_vec();
    own.sort_by(f64::total_cmp);
    own.dedup();
    let sums = own.iter().flat_map(|a| own.iter().map(move |b| a + b));
    let mut all: Vec<f64> = sums.chain(own.iter().copied()).chain([low, high]).collect();
    all.retain(|v| v.is_finite() && (low..=high).contains(v));
    all.sort_by(f64::total_cmp);
    all.dedup_by(|a, b| (*a - *b).abs() < 1e-4 * b.abs().max(1e-4));
    all
}

#[test]
fn three_years_of_needles_are_found_in_the_rule() {
    let stated = &beside_fields()["leaf_years"];
    assert!(limits(stated, [0.0, 20.0]).contains(&3.0), "{stated:?}");
}
