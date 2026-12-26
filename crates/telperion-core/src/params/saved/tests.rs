//! Trees saved by earlier releases, opened, and the refusal of what cannot be.
use super::*;

/// Families as the Library stored them on 19 Dec 2026.
const DECEMBER: &str = include_str!("../../../../../tests/fixtures/library-50684d316464c391.json");
/// A document 0.6.2 wrote, whole in that release's parameters.
const RELEASE: &str = include_str!("../../../../../tests/fixtures/saved-0.6.2.json");

fn december(species: &str) -> Value {
    let stored: Value = serde_json::from_str(DECEMBER).unwrap();
    stored[species].clone()
}
fn today() -> Value {
    metadata(&super::super::preset(0).unwrap())
}
fn without(mut tree: Value, paths: &[&str]) -> Value {
    for path in paths {
        let (at, key) = path.rsplit_once('/').unwrap();
        let gone = group(&mut tree, at).unwrap().remove(key);
        assert!(gone.is_some(), "{path}");
    }
    tree
}
fn put(mut tree: Value, path: &str, value: Value) -> Value {
    let (at, key) = path.rsplit_once('/').unwrap();
    group(&mut tree, at).unwrap().insert(key.into(), value);
    tree
}
fn opened(tree: &Value) -> Value {
    metadata(&open(tree).unwrap_or_else(|why| panic!("{why}")))
}
fn refusal(tree: &Value) -> String {
    open(tree).err().expect("refused")
}

/// A row the catalogue gains without an answer in `YOUNGER` fails here by
/// name, and so does one it loses without a place in `DROPPED`.
#[test]
fn every_release_saved_a_tree_that_opens() {
    let stored: Value = serde_json::from_str(DECEMBER).unwrap();
    for (species, saved) in stored.as_object().unwrap() {
        let family = open(saved).unwrap_or_else(|why| panic!("{species}: {why}"));
        assert_eq!(Some(family.age), saved["age"].as_f64());
        assert_eq!(family.material.inner_bark_exposure, 0.0);
    }
    let document: Value = serde_json::from_str(RELEASE).unwrap();
    let family = open(&document).unwrap_or_else(|why| panic!("0.6.2: {why}"));
    for entry in catalogue::entries() {
        let saved = document["family"].pointer(entry.path());
        let saved = saved.cloned().unwrap_or(Value::Null);
        assert_eq!(number_or(&entry.get(&family).encode()), number_or(&saved));
    }
}
/// A whole number is written `40` by a browser and `40.0` here.
fn number_or(value: &Value) -> Value {
    value.as_f64().map_or(value.clone(), |n| json!(n))
}

#[test]
fn a_tree_of_today_opens_as_it_stands() {
    let family = super::super::preset(0).unwrap();
    assert_eq!(opened(&today()), today());
    // A browser leaves the optional rows out, and keeps a preset's names.
    let mut named = stated(&family);
    for name in ["id", "name", "note"] {
        named[name] = json!("ordinary");
    }
    assert_eq!(opened(&named), today());
}

#[test]
fn rows_that_drew_nothing_are_dropped() {
    let mut tree = today();
    for name in DROPPED_GROUPS {
        tree["skeleton"][name] = json!({});
    }
    let mut dropped = 0;
    for (at, keys) in DROPPED {
        for key in *keys {
            tree = put(tree, &format!("{at}/{key}"), json!(1));
            dropped += 1;
        }
    }
    assert_eq!(dropped, 76);
    assert_eq!(opened(&tree), today());
}

#[test]
fn every_younger_row_is_answered_and_a_stated_one_kept() {
    for &(path, value) in YOUNGER {
        let older = opened(&without(today(), &[path]));
        assert_eq!(number(&older, path), Some(value), "{path}");
        assert_eq!(opened(&older), older);
        assert!(refusal(&put(today(), path, Value::Null)).contains(path));
    }
}

#[test]
fn an_older_stalk_is_as_thick_as_its_stamens() {
    let older = without(today(), &["/bloom/pedicelWidth"]);
    let older = put(older, "/bloom/stamenWidth", json!(0.0005));
    let older = put(older, "/supernatural/bloom/stamenWidth", json!(0.0018));
    for (glows, width) in [(true, 0.0018), (false, 0.0005)] {
        let tree = put(older.clone(), "/supernatural/enabled", json!(glows));
        assert_eq!(opened(&tree)["bloom"]["pedicelWidth"], json!(width));
    }
}

#[test]
fn an_older_tree_stands_in_full_leaf_at_its_point_of_flowering() {
    for (opens, lasts, advance) in [
        (0.3, 0.1, None),
        (0.8, 0.3, Some(0.55)),
        (0.0, 1.0, Some(1.0)),
    ] {
        let mut older = december("telperion");
        older["bloom"]["opens"] = json!(opens);
        older["bloom"]["lasts"] = json!(lasts);
        if let Some(advance) = advance {
            older["bloom"]["seasonAdvance"] = json!(advance);
        }
        older["supernatural"]["bloom"]["lasts"] = json!(0.4);
        let tree = opened(&older);
        let at = |path| number(&tree, path).unwrap();
        assert_eq!(at("/bloom/displayPhase") + at("/bloom/seasonAdvance"), 0.5);
        let past = |opens: f64| (0.5 - opens + 1.0) % 1.0;
        let was = |lasts: f64| (0.5 * lasts + advance.unwrap_or(0.0)) % 1.0;
        assert!((past(at("/bloom/opens")) - was(lasts)).abs() < 1e-9);
        assert!((past(at("/supernatural/bloom/opens")) - was(0.4)).abs() < 1e-9);
    }
}

#[test]
fn a_document_opens_by_the_family_it_holds() {
    let (seed, age) = (today()["skeleton"]["seed"].clone(), today()["age"].clone());
    for field in FAMILY_FIELDS {
        let document = json!({field: today(), "seed": seed, "age": age,
            "common_name": "Oak", "schema_revision": REVISION});
        assert_eq!(opened(&document), today());
        for (key, value, why) in [
            ("schema_revision", json!(REVISION + 1), "newer Telperion"),
            ("schema_revision", json!("1"), "schema_revision = \"1\""),
            ("age", json!(3), "\"age\" is 3"),
            ("species", json!("oak"), "unknown field \"species\""),
            (field, json!("oak"), "an object of its parameters"),
        ] {
            let mut document = document.clone();
            document[key] = value;
            let refused = refusal(&document);
            assert!(refused.contains(why), "{refused}");
        }
    }
}

#[test]
fn what_cannot_be_opened_is_refused_by_name() {
    let cases = [
        (json!("oak"), "an object of its parameters"),
        (json!({}), "states no /"),
        (
            without(today(), &["/bloom/lasts"]),
            "states no /bloom/lasts",
        ),
        (without(today(), &["/bloom"]), "states no /bloom/"),
        (
            put(today(), "/surface/lobes", json!(7)),
            "/surface/cambialFluting",
        ),
        (
            put(today(), "/surface/lobes", json!(7)),
            "migration-0.6.0.md",
        ),
        (
            put(today(), "/surface/twistRate", json!(0.2)),
            "/surface/spiralGrain",
        ),
        (put(today(), "/canopy/sparkle", json!(1)), "/canopy/sparkle"),
        (put(today(), "/space", json!({"wood": 1})), "/space"),
        (
            put(today(), "/skeleton/habit", json!(123)),
            "/skeleton/habit",
        ),
        (
            put(
                today(),
                "/skeleton/envelope",
                json!({"height": 15, "extra": 2}),
            ),
            "/skeleton/envelope",
        ),
        (put(today(), "/age", json!(-3)), "age"),
    ];
    for (tree, why) in cases {
        let refused = refusal(&tree);
        assert!(refused.contains(why), "{why}: {refused}");
    }
}
