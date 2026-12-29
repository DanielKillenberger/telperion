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

/// The rows a tree may leave out, by group. The stored trees state few of
/// them, so this list holds the names: one that goes needs a step that opens
/// the trees that state it, and a new one is added here once a tree without it
/// draws as before.
const LEFT_OUT: [(&str, &str); 4] = [
    ("canopy", "size"),
    (
        "material",
        "leafFrontRed leafFrontGreen leafFrontBlue leafBackRed leafBackGreen leafBackBlue \
         marginRed marginGreen marginBlue",
    ),
    (
        "bloom",
        "florets rachis droop pedicel spread taper petals open petalLength petalWidth \
         petalWidest petalCup petalCurl stamens stamenLength stamenWidth scatter opens lasts \
         stagger",
    ),
    (
        "flowering internode primary",
        "age0 age1 age2 age3 age4 age5 age6 age7 age8 age9 age10 age11 age12 age13 age14",
    ),
];

#[test]
fn the_rows_a_tree_may_leave_out_are_the_ones_known() {
    let ordinary = Family::default();
    let optional = |e: &catalogue::Entry| {
        let kind = e.get(&ordinary).kind();
        matches!(kind, Kind::OptionalReal | Kind::OptionalSize)
    };
    let mut today: Vec<_> = catalogue::entries()
        .filter(optional)
        .map(|e| e.path().to_owned())
        .collect();
    for (groups, rows) in LEFT_OUT {
        for group in groups.split(' ') {
            for row in rows.split_whitespace() {
                let path = format!("/supernatural/{group}/{row}");
                let at = today.iter().position(|known| *known == path);
                today.remove(at.unwrap_or_else(|| panic!("{path} is gone")));
            }
        }
    }
    assert!(today.is_empty(), "new: {today:?}");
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
    // The rows the release did not have.
    assert_eq!(family.material.plate_stretch, 3.44);
    assert_eq!(family.material.bark_fibre, 0.0);
    assert_eq!(family.material.bark_shedding, 0.0);
    let since = "plateStretch barkFibre barkShedding sapwoodRed sapwoodGreen sapwoodBlue heartwoodRed heartwoodGreen \
        heartwoodBlue latewoodDarkness latewoodShare ringPores woodRays pithRadius bastRed bastGreen \
        bastBlue cutBarkShare";
    let since: Vec<_> = since
        .split_whitespace()
        .map(|row| format!("/material/{row}"))
        .collect();
    let sawn = Family::default().material;
    assert_eq!(family.material.sapwood_red, sawn.sapwood_red);
    assert_eq!(family.material.cut_bark_share, sawn.cut_bark_share);
    for entry in catalogue::entries().filter(|e| !since.iter().any(|row| *row == e.path())) {
        let saved = document["family"].pointer(entry.path());
        if entry.path() == CLOSENESS {
            continue;
        }
        // A row younger than the release opens at the answer `YOUNGER` gives it.
        let answer = YOUNGER.iter().find(|(path, _)| *path == entry.path());
        let saved = saved
            .cloned()
            .unwrap_or_else(|| json!(answer.map(|(_, value)| value)));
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

const CLOSENESS: &str = "/traits/form/neighbourCloseness";

/// A saved tree that states the height its trunk was bare up to, and how hard
/// it was kept so.
fn kept_bare(bare: f64, strength: Option<f64>) -> Value {
    let tree = without(today(), &[CLOSENESS]);
    let tree = put(tree, "/traits/form/crownClearFrac", json!(bare));
    match strength {
        Some(s) => put(tree, "/traits/form/crownClearStrength", json!(s)),
        None => tree,
    }
}

#[test]
fn a_trunk_kept_bare_to_a_height_opens_among_neighbours() {
    let closeness = |bare, strength| {
        number(&opened(&kept_bare(bare, strength)), CLOSENESS).expect("a closeness")
    };
    assert_eq!(closeness(0.0, Some(11.0)), 0.0);
    // From before the strength was a row of its own.
    assert_eq!(closeness(0.3, None), closeness(0.3, Some(0.0)));
    for strength in [0.0, 6.0, 12.0] {
        let by_height = [0.1, 0.3, 0.5, 0.8].map(|bare| closeness(bare, Some(strength)));
        assert!(by_height.is_sorted_by(|a, b| a <= b), "{by_height:?}");
        assert!(by_height[0] > 0.0 && by_height[3] <= 1.0);
    }
    assert!(closeness(0.4, Some(12.0)) > closeness(0.4, Some(0.0)));
    // A tree that already states its wood keeps it.
    let both = put(kept_bare(0.8, Some(12.0)), CLOSENESS, json!(0.25));
    assert_eq!(number(&opened(&both), CLOSENESS), Some(0.25));
}

#[test]
fn a_bare_trunk_no_release_could_save_is_refused_by_name() {
    for (bare, strength, name) in [
        (0.81, 0.0, "crownClearFrac"),
        (-0.1, 0.0, "crownClearFrac"),
        (0.3, 12.5, "crownClear"),
        (0.3, -1.0, "crownClear"),
    ] {
        let why = refusal(&kept_bare(bare, Some(strength)));
        assert!(why.contains(name), "{why}");
        assert!(!why.contains("opens with `open`"), "{why}");
    }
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
    assert_eq!(dropped, 77);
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
fn an_older_bark_keeps_the_plates_it_was_drawn_with() {
    let older = without(
        today(),
        &["/material/plateStretch", "/material/barkShedding"],
    );
    let older = put(older, "/material/plateElongation", json!(6.0));
    for (exfoliation, stretch) in [(0.0, 3.44), (0.05, 6.0), (1.0, 6.0)] {
        let tree = put(older.clone(), "/material/exfoliation", json!(exfoliation));
        for revision in 0..=REVISION {
            let document = json!({"family": tree, "schema_revision": revision});
            assert_eq!(
                opened(&document)["material"]["plateStretch"],
                json!(stretch)
            );
        }
    }
    for (exfoliation, wrong) in [(0.0, json!("long")), (0.0, json!(17)), (1.0, json!("long"))] {
        let tree = put(older.clone(), "/material/exfoliation", json!(exfoliation));
        let tree = put(tree, "/material/plateElongation", wrong);
        let why = refusal(&tree);
        assert!(
            why.contains("/material/plateStretch") || why.contains("bark plate stretch"),
            "{why}"
        );
    }
    let peels = put(older, "/material/exfoliation", json!(1.0));
    let both = put(peels, "/material/plateStretch", json!(2.0));
    let why = refusal(&both);
    assert!(
        why.contains("states both /material/plateElongation and /material/plateStretch"),
        "{why}"
    );
    assert!(!why.contains("opens with `open`"), "{why}");
    let new = put(today(), "/material/plateStretch", json!(2.0));
    assert_eq!(opened(&new), new);
}

#[test]
fn an_older_bark_sheds_what_its_curl_let_it_show() {
    let older = without(today(), &["/material/barkShedding"]);
    let older = put(older, "/material/exfoliation", json!(0.5));
    for (curl, shed) in [
        (0.0, 0.0),
        (0.04, 0.0),
        (0.08, 0.04),
        (0.5, 0.25),
        (1.0, 0.5),
    ] {
        let tree = put(older.clone(), "/material/peelCurl", json!(curl));
        for revision in 0..=REVISION {
            let document = json!({"family": tree, "schema_revision": revision});
            let opened = opened(&document);
            assert_eq!(opened["material"]["barkShedding"], json!(shed), "{curl}");
            assert_eq!(opened["material"]["peelCurl"], json!(curl));
        }
    }
    for wrong in [json!("much"), json!(1.5), json!(-0.1)] {
        let why = refusal(&put(older.clone(), "/material/exfoliation", wrong));
        assert!(
            why.contains("/material/barkShedding") || why.contains("bark shedding"),
            "{why}"
        );
    }
    let both = put(older, "/material/barkShedding", json!(0.5));
    let why = refusal(&both);
    assert!(
        why.contains("states both /material/exfoliation and /material/barkShedding"),
        "{why}"
    );
    let new = put(today(), "/material/barkShedding", json!(0.5));
    assert_eq!(opened(&new), new);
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

/// The dates are rewritten, which must not hide that they were wrong.
#[test]
fn an_older_tree_with_wrong_dates_is_refused_by_name() {
    let older = december("rosemary");
    assert!(refusal(&without(older.clone(), &["/bloom/opens"])).contains("states no /bloom/opens"));
    for (path, value, why) in [
        ("/bloom/opens", Value::Null, "/bloom/opens"),
        ("/bloom/opens", json!("soon"), "/bloom/opens"),
        ("/bloom/lasts", json!("long"), "/bloom/lasts"),
        (
            "/bloom/seasonAdvance",
            json!("late"),
            "/bloom/seasonAdvance",
        ),
        ("/bloom/seasonAdvance", json!(30), "season advance"),
        (
            "/supernatural/bloom/opens",
            json!("soon"),
            "/supernatural/bloom/opens",
        ),
    ] {
        let refused = refusal(&put(older.clone(), path, value));
        assert!(refused.contains(why), "{path}: {refused}");
    }
}

#[test]
fn a_document_is_read_as_it_was_written() {
    let written = today().to_string();
    assert_eq!(metadata(&read(written.as_bytes()).unwrap()), today());
    let refusal = |bytes: &[u8]| read(bytes).err().expect("refused");
    assert!(refusal(b"{").contains("a saved tree is JSON"));
    assert_eq!(refusal(&vec![b' '; LIMIT + 1]), TOO_LARGE);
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
        (put(today(), "/age", json!(0)), "whole years"),
        (put(today(), "/age", json!(1.5)), "whole years"),
    ];
    for (tree, why) in cases {
        let refused = refusal(&tree);
        assert!(refused.contains(why), "{why}: {refused}");
    }
}

/// Rays stood apart whatever `lobeDepth` said, and side lobes were round.
#[test]
fn an_older_leaf_keeps_its_rays_apart_and_its_lobes_round() {
    let new = ["/element/mainVeins", "/element/lobeBluntness"];
    let leaf = |rays: f64, lobes: u32, depth: f64| {
        let mut tree = without(today(), &new);
        tree = put(tree, "/element/palmate", json!(rays));
        tree = put(tree, "/element/lobeCount", json!(lobes));
        tree = put(tree, "/element/lobeDepth", json!(depth));
        let tree = opened(&tree);
        assert_eq!(number(&tree, "/element/mainVeins"), Some(7.0));
        assert_eq!(opened(&tree), tree);
        ["lobeCount", "lobeDepth", "lobeBluntness"]
            .map(|row| number(&tree, &format!("/element/{row}")).unwrap())
    };
    // A maple, and rays with side lobes that were none.
    assert_eq!(leaf(1.0, 3, 0.96), [3.0, 1.0, 0.0]);
    assert_eq!(leaf(0.7, 0, 0.3), [0.0, 1.0, 0.0]);
    assert_eq!(leaf(0.7, 5, 0.0), [0.0, 1.0, 0.0]);
    // An oak, a whole blade, and a plane between an oak and a maple.
    assert_eq!(leaf(0.0, 5, 0.6), [5.0, 0.6, 1.0]);
    assert_eq!(leaf(0.0, 0, 0.6), [0.0, 0.6, 0.0]);
    let [_, plane, blunt] = leaf(0.52, 2, 0.45);
    assert!((plane - 0.45).abs() < 0.01 && blunt == 0.0);
    // What was never a leaf is refused by its own name, not put right.
    let old = put(without(today(), &new), "/element/palmate", json!(1));
    for (row, value) in [
        ("lobeCount", json!(-1)),
        ("lobeCount", json!(2.5)),
        ("lobeCount", json!(65)),
        ("lobeCount", json!("three")),
        ("lobeDepth", json!(-0.1)),
        ("lobeDepth", json!(1.5)),
        ("lobeDepth", json!("deep")),
        ("palmate", json!(2)),
        ("palmate", json!(-1)),
    ] {
        let path = format!("/element/{row}");
        let refused = refusal(&put(old.clone(), &path, value.clone()));
        let label = match row {
            "lobeCount" => "leaf lobe count",
            "lobeDepth" => "leaf lobe depth",
            _ => "leaf palmate",
        };
        let named = refused.contains(&path) || refused.contains(label);
        assert!(named, "{row} {value}: {refused}");
        let refused = refusal(&without(old.clone(), &[&path]));
        assert!(refused.contains(&format!("states no {path}")), "{refused}");
    }
    // One that states a bluntness is no older leaf, whatever it leaves unsaid.
    let blunt = |value: f64| {
        let tree = without(today(), &["/element/mainVeins"]);
        let tree = put(tree, "/element/lobeBluntness", json!(value));
        put(
            put(tree, "/element/lobeCount", json!(5)),
            "/element/lobeDepth",
            json!(0.6),
        )
    };
    let kept = opened(&blunt(0.4));
    assert_eq!(number(&kept, "/element/lobeBluntness"), Some(0.4));
    assert_eq!(number(&kept, "/element/mainVeins"), Some(7.0));
    assert!(refusal(&blunt(2.0)).contains("lobe bluntness"));
    // What today's rows say is taken as it stands.
    let mine = put(today(), "/element/palmate", json!(1));
    assert_eq!(number(&opened(&mine), "/element/lobeDepth"), Some(0.0));
}
