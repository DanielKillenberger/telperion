//! fn-308 R6: a walk's ends are its ends. `families(a, b, 0)` is `a` and
//! `families(a, b, 1)` is `b`, row for row, on every film walk, so the
//! rule fn-308 applies between the ends never reaches them.
use serde_json::Value;
use telperion_core::blend::families;
use telperion_core::catalogue;
use telperion_core::params;
use telperion_core::presets::{by_identity, Family};

/// The film's walks (fn-272's `release.json`).
const WALKS: [(&str, &str, f64); 6] = [
    ("european-beech", "norway-spruce", 40.0),
    ("norway-spruce", "silver-birch", 40.0),
    ("silver-birch", "oregon-white-oak", 40.0),
    ("oregon-white-oak", "date-palm", 40.0),
    ("date-palm", "laurelin", 1.0),
    ("laurelin", "telperion", 80.0),
];

fn at(id: &str, age: f64, seed: u32) -> Family {
    let mut f = by_identity(id).expect("a shipped preset");
    (f.age, f.skeleton.seed) = (age, seed);
    f
}

fn brief(v: &Value) -> String {
    match v {
        Value::Object(m) => format!("<object ({} keys)>", m.len()),
        Value::Array(a) => format!("<array ({} items)>", a.len()),
        _ => v.to_string(),
    }
}

fn diff_json(left: &Value, right: &Value, path: &str, out: &mut Vec<String>) {
    if out.len() >= 10 || left == right {
        return;
    }
    match (left, right) {
        (Value::Object(a), Value::Object(b)) => {
            for (k, av) in a {
                let next = format!("{path}/{k}");
                match b.get(k) {
                    Some(bv) => diff_json(av, bv, &next, out),
                    None => out.push(format!("{next}: got={}, expected=<missing>", brief(av))),
                }
                if out.len() >= 10 {
                    return;
                }
            }
            for (k, bv) in b {
                if !a.contains_key(k) {
                    out.push(format!("{path}/{k}: got=<missing>, expected={}", brief(bv)));
                    if out.len() >= 10 {
                        return;
                    }
                }
            }
        }
        _ => {
            let at = if path.is_empty() { "/" } else { path };
            out.push(format!(
                "{at}: got={}, expected={}",
                brief(left),
                brief(right)
            ));
        }
    }
}

fn assert_family_eq(got: &Family, expected: &Family, context: &str) {
    if format!("{got:?}") == format!("{expected:?}") {
        return;
    }
    let mut diffs: Vec<String> = catalogue::entries()
        .filter_map(|row| {
            let (a, b) = (row.get(got).number(), row.get(expected).number());
            (a.map(f64::to_bits) != b.map(f64::to_bits))
                .then(|| format!("{}: got={a:?}, expected={b:?}", row.path()))
        })
        .take(10)
        .collect();
    if diffs.len() < 10 {
        diff_json(
            &params::metadata(got)["space"],
            &params::metadata(expected)["space"],
            "/space",
            &mut diffs,
        );
    }
    if diffs.is_empty() {
        diffs.push("non-catalogue fields differ".to_owned());
    }
    panic!("family diverged ({context}):\n  {}", diffs.join("\n  "));
}

#[test]
fn every_film_walk_returns_its_ends_unchanged() {
    for (a, b, age) in WALKS {
        for seed in [1, 7, 42] {
            let (x, y) = (at(a, age, seed), at(b, age, seed));
            for (t, end) in [(0.0, &x), (1.0, &y)] {
                let f = families(&x, &y, t).expect("an end");
                assert_family_eq(&f, end, &format!("{a} > {b} at {age}, seed {seed}, t {t}"));
            }
        }
    }
}
