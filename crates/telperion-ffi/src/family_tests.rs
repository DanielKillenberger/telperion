//! A tree's parameters by name: what a family reads as, what is refused, and
//! that several rows change and two families blend as the core has it.
use crate::test_support::{change, create, last_error, preset, text};
use crate::*;
use serde_json::{json, Value};
use std::ffi::{c_char, CString};
use std::ptr;
use telperion_core::{blend, params, presets, Family};
use TelperionStatus::{ErrInvalidArg, ErrNullPtr};

fn parsed(family: &str) -> Family {
    params::parse(&serde_json::from_str(family).unwrap()).unwrap()
}

/// A document's family, seed and age, or why it was refused, over outputs
/// that start as sentinels.
fn opened(document: &str) -> Result<(String, u32, u32), (TelperionStatus, String)> {
    let document = CString::new(document).unwrap();
    let (mut seed, mut age) = (77, 77);
    let family =
        text(|out| unsafe { telperion_family_open(document.as_ptr(), out, &mut seed, &mut age) });
    match family {
        Ok(family) => Ok((family, seed, age)),
        Err(why) => {
            assert_eq!((seed, age), (77, 77), "a refusal writes nothing");
            Err(why)
        }
    }
}

fn blended(a: &str, b: &str, t: f64) -> Result<String, (TelperionStatus, String)> {
    let (a, b) = (CString::new(a).unwrap(), CString::new(b).unwrap());
    text(|out| unsafe { telperion_family_blend(a.as_ptr(), b.as_ptr(), t, out) })
}

/// Past 2^24, where a float would round it.
const SEED: u32 = 4_000_000_007;
/// A family no preset ships: Yoshino cherry's with these rows changed.
const ROWS: &str = r#"{
    "/traits/form/apicalControl": 0.31, "/traits/form/lateralAngleTarget": 0.87,
    "/bloom/florets": 3, "/bloom/petalLength": 0.021, "/material/leafFrontRed": 0.13,
    "/supernatural/bloom/petals": 7, "/age": 9, "/skeleton/seed": 4000000007
}"#;

fn custom_cherry() -> Value {
    let family = change(&preset("yoshino-cherry"), ROWS).unwrap();
    serde_json::from_str(&family).unwrap()
}

/// What C hands out is what the core holds, to the last bit, and it reads
/// back as the same family.
#[test]
fn every_preset_is_handed_out_number_for_number() {
    assert_eq!(telperion_preset_count() as usize, presets::CATALOGUE.len());
    for index in 0..telperion_preset_count() {
        let mut info = std::mem::MaybeUninit::uninit();
        let id = unsafe {
            let status = telperion_preset_info(index, info.as_mut_ptr());
            assert_eq!(status, TelperionStatus::Ok);
            let info: TelperionPresetInfo = info.assume_init();
            assert!(!info.name.is_null() && !info.scientific_note.is_null());
            std::ffi::CStr::from_ptr(info.id).to_str().unwrap()
        };
        let shipped = presets::by_identity(id).unwrap();
        let family = preset(id);
        let (again, seed, age) = opened(&family).unwrap();
        assert_eq!(
            params::metadata(&parsed(&family)),
            params::metadata(&shipped),
            "{id}"
        );
        assert_eq!(again, family, "{id}");
        assert_eq!(
            (seed, f64::from(age)),
            (shipped.skeleton.seed, shipped.age),
            "{id}"
        );
        let session = create(&family, 7, 5).unwrap();
        unsafe { telperion_session_free(session) };
    }
}

#[test]
fn a_family_reads_the_same_in_every_exported_shape() {
    let family = custom_cherry();
    let metrics = json!({"height": 5.1, "foliageInstances": 900});
    for document in [
        family.clone(),
        // Studio's Download JSON, and `tune export` with its `ok`.
        json!({
            "ok": true, "schema_revision": 1, "core_version": "0.1.0", "family": family,
            "seed": SEED, "age": 9, "metrics": metrics, "provenance": {"rows": {}},
        }),
        // The Library submission an MCP client reads from `get_publish_payload`.
        json!({
            "family": family, "seed": SEED, "age": 9, "core_version": "0.1.0",
            "params_revision": "r", "common_name": "Sargent cherry", "scientific_name": "",
            "tags": [], "author": "ada", "licence": "CC0", "summary": "", "metrics": metrics,
            "provenance": {"sources": [], "notes": "", "citations": {}},
        }),
        // GET /api/trees/:id.
        json!({
            "id": "a", "slug": "a", "tier": "community", "status": "published",
            "common_name": "Sargent cherry", "scientific_name": "", "tags_json": [],
            "author": "ada", "licence": "CC0", "summary": "", "family_json": family,
            "seed": SEED, "age": 9, "core_version": "0.1.0", "params_revision": "r",
            "provenance_json": {}, "metrics_json": metrics, "thumb_key": null,
            "thumb_bytes": 0, "created_at": 0, "updated_at": 0,
        }),
    ] {
        let (tree, seed, age) = opened(&document.to_string()).unwrap();
        assert_eq!((seed, age), (SEED, 9));
        assert_eq!(serde_json::from_str::<Value>(&tree).unwrap(), family);
    }
}

/// The Library's families of 19 Dec 2026 and a document 0.6.2 wrote.
#[test]
fn a_tree_an_older_release_saved_opens_as_the_core_opens_it() {
    let library = include_str!("../../../tests/fixtures/library-50684d316464c391.json");
    let library: Value = serde_json::from_str(library).unwrap();
    let release = include_str!("../../../tests/fixtures/saved-0.6.2.json");
    let mut documents: Vec<Value> = library.as_object().unwrap().values().cloned().collect();
    documents.push(serde_json::from_str(release).unwrap());
    assert!(documents.len() > 2);
    for document in documents {
        let core = params::saved::open(&document).unwrap();
        let (tree, seed, age) = opened(&document.to_string()).unwrap();
        assert!(tree == params::metadata(&core).to_string());
        assert_eq!((seed, f64::from(age)), (core.skeleton.seed, core.age));
        // What it hands out is whole: it opens again, and the grower takes it.
        let (_, seed_again, age_again) = opened(&tree).unwrap();
        assert_eq!((seed_again, age_again), (seed, age));
        let session = create(&tree, seed, age).unwrap();
        unsafe { telperion_session_free(session) };
    }
}

#[test]
fn a_saved_tree_is_refused_by_the_name_of_what_is_wrong() {
    let cherry = custom_cherry();
    let with = |path: &str, value: Value| {
        let mut family = cherry.clone();
        *family.pointer_mut(path).unwrap() = value;
        family.to_string()
    };
    let beside = |key: &str, value: Value| json!({"family": cherry, key: value}).to_string();
    // An older tree with a row that is gone since, and a preset with its own id.
    let library = include_str!("../../../tests/fixtures/library-50684d316464c391.json");
    let library: Value = serde_json::from_str(library).unwrap();
    let older = library.as_object().unwrap().values();
    let mut older = older
        .map(|document| params::saved::rows(document).0)
        .find(|rows| rows.pointer("/canopy/divergence").is_some())
        .unwrap()
        .clone();
    older["surface"]["radialSegments"] = json!(65);
    let mut preset = cherry.clone();
    preset["id"] = json!("sargent-cherry");
    preset["surface"]["radialSegments"] = json!(65);
    for (document, named) in [
        ("".into(), "a saved tree is JSON"),
        (r#"{"canopy": {"scatter": 12}}"#.into(), "states no /"),
        (r#"{"family": null}"#.into(), "object of its parameters"),
        (with("/age", json!(12.6)), "age = 12.6"),
        (with("/age", json!(0)), "age = 0"),
        (
            with("/surface/radialSegments", json!(65)),
            "/surface/radialSegments = 65: ",
        ),
        (older.to_string(), "/surface/radialSegments = 65: "),
        (preset.to_string(), "/surface/radialSegments = 65: "),
        (
            " ".repeat(params::saved::LIMIT + 1),
            params::saved::TOO_LARGE,
        ),
        (beside("schema_revision", json!(99)), "newer Telperion"),
        (beside("seed", json!(8)), "\"seed\" is 8"),
        (beside("age", json!(10)), "\"age\" is 10"),
        (
            beside("canopy", json!({"scatter": 1})),
            "\"canopy\" beside \"family\"",
        ),
    ] {
        let (status, why) = opened(&document).unwrap_err();
        assert_eq!(status, ErrInvalidArg, "{named}: {why}");
        assert!(why.contains(named), "{named}: {why}");
    }
}

/// A family with nothing changed: what the library reads in what is passed in.
fn passed(family: &str) -> Result<String, (TelperionStatus, String)> {
    change(family, "{}")
}

#[test]
fn a_row_left_out_is_ordinarys() {
    let family = passed(r#"{"canopy": {"scatter": 12}}"#).unwrap();
    let mut ordinary = presets::by_identity("ordinary").unwrap();
    ordinary.canopy.scatter = 12.0;
    assert_eq!(family, params::metadata(&ordinary).to_string());
}

#[test]
fn a_family_is_refused_by_the_name_of_what_is_wrong() {
    let wrapped = json!({"family": custom_cherry()}).to_string();
    for (family, named) in [
        ("", "malformed family JSON"),
        (r#"{"age": 12"#, "malformed family JSON"),
        (r#"{"age": 12} {}"#, "malformed family JSON"),
        (r#""yoshino-cherry""#, "not a preset id"),
        ("[]", "family object"),
        ("{}", "states no parameters"),
        (r#"{"traits": {"form": {}}}"#, "states no parameters"),
        (r#"{"age": 12, "space": {"ages": 7}}"#, "(/space)"),
        (
            r#"{"surface": {"cambialFluting": 1.00000001}}"#,
            "cambialFluting = 1.00000001",
        ),
        (&wrapped, "(/family)"),
        (
            r#"{"traits": {"form": {"apicalControll": 0.3}}}"#,
            "/traits/form/apicalControll",
        ),
        (r#"{"preset": "yoshino-cherry"}"#, "/preset"),
        (r#"{"surface": {"lobes": 5}}"#, "/surface/lobes"),
        // A path written as one key reads as the row or group it names.
        (r#"{"skeleton/seed": 1}"#, "unknown family parameter"),
        (r#"{"skeleton/seed": 1, "zz": 1}"#, "(/zz)"),
        (
            r#"{"surface": {"radialSegments": 65}}"#,
            "/surface/radialSegments = 65: ",
        ),
        (r#"{"canopy": {"scatter": "wide"}}"#, "/canopy/scatter"),
        (r#"{"age": -1}"#, "age = -1"),
        (r#"{"bloom": {"petalNotch": 40}}"#, "bloom petal notch"),
        (
            r#"{"traits": {"form": {"neighbourCloseness": 1.01}}}"#,
            "neighbourCloseness = 1.01",
        ),
    ] {
        let (status, why) = passed(family).unwrap_err();
        assert_eq!(status, ErrInvalidArg, "{family}: {why}");
        assert!(why.contains(named), "{family}: {why}");
        // A session reads its family through the same door.
        assert_eq!(create(family, 1, 5).unwrap_err(), (status, why));
    }
}

#[test]
fn several_rows_change_at_once_and_nothing_else_does() {
    let cherry = preset("yoshino-cherry");
    let mut expected = presets::by_identity("yoshino-cherry").unwrap();
    expected.traits.form.apical_control = 0.31;
    expected.bloom.florets = 3.0;
    expected.surface.radial_segments = 24;
    expected.element.card = true;
    expected.supernatural.bloom.petals = Some(7.0);
    // Whole numbers and switches also come as the doubles a Blueprint map holds.
    let rows = r#"{"/traits/form/apicalControl": 0.31, "/bloom/florets": 3,
        "/surface/radialSegments": 24.0,
        "/element/card": 1.0, "/supernatural/bloom/petals": 7}"#;
    let changed = change(&cherry, rows).unwrap();
    assert_eq!(
        params::metadata(&parsed(&changed)),
        params::metadata(&expected)
    );

    let unset = change(&changed, r#"{"/supernatural/bloom/petals": null}"#).unwrap();
    expected.supernatural.bloom.petals = None;
    assert_eq!(
        params::metadata(&parsed(&unset)),
        params::metadata(&expected)
    );
    assert_eq!(change(&cherry, "{}").unwrap(), cherry);

    let (status, why) = change(&cherry, r#"{"/element/card": 2}"#).unwrap_err();
    assert_eq!(status, ErrInvalidArg);
    assert!(why.contains("/element/card"), "{why}");
    for (rows, named) in [
        (
            r#"{"/canopy/scater": 12}"#,
            "unknown parameter /canopy/scater",
        ),
        (
            r#"{"/canopy": {"scatter": 12}}"#,
            "unknown parameter /canopy",
        ),
        (
            r#"{"canopy/scatter": 12}"#,
            "unknown parameter canopy/scatter",
        ),
        (r#"{"": 12}"#, "unknown parameter "),
        (r#"{"/shellDepth": 0.5}"#, "/shellDepth is retired"),
        (
            r#"{"/surface/radialSegments": 2.5}"#,
            "/surface/radialSegments",
        ),
        (
            r#"{"/surface/radialSegments": -1}"#,
            "/surface/radialSegments",
        ),
        (
            r#"{"/surface/radialSegments": 1e300}"#,
            "/surface/radialSegments",
        ),
        (
            r#"{"/surface/radialSegments": 5e9}"#,
            "/surface/radialSegments",
        ),
        (
            r#"{"/canopy/scatter": 12, "/surface/radialSegments": 65, "/bloom/florets": 3}"#,
            "/surface/radialSegments = 65: ",
        ),
        (r#"{"/canopy/scatter": null}"#, "/canopy/scatter"),
        (
            r#"{"/traits/form/neighbourCloseness": 1.01}"#,
            "neighbourCloseness = 1.01",
        ),
        ("[1.5]", "an object of paths and values"),
        ("", "malformed rows JSON"),
    ] {
        let (status, why) = change(&cherry, rows).unwrap_err();
        assert_eq!(status, ErrInvalidArg, "{rows}: {why}");
        assert!(why.contains(named), "{rows}: {why}");
    }
}

#[test]
fn a_blend_is_the_cores_own() {
    let (oak, spruce) = (preset("oregon-white-oak"), preset("norway-spruce"));
    assert_eq!(blended(&oak, &spruce, 0.0).unwrap(), oak);
    assert_eq!(blended(&oak, &spruce, 1.0).unwrap(), spruce);
    let core = blend::families(&parsed(&oak), &parsed(&spruce), 0.35).unwrap();
    let mixed = blended(&oak, &spruce, 0.35).unwrap();
    assert_eq!(mixed, params::metadata(&core).to_string());
    // The first family's seed, at either end and between.
    let other = change(&spruce, r#"{"/skeleton/seed": 43}"#).unwrap();
    for t in [0.0, 0.35, 1.0] {
        for (a, b) in [(&oak, &other), (&other, &oak)] {
            let mixed = parsed(&blended(a, b, t).unwrap());
            assert_eq!(mixed.skeleton.seed, parsed(a).skeleton.seed, "at {t}");
        }
    }
    assert_ne!(parsed(&oak).skeleton.seed, parsed(&other).skeleton.seed);
    let part = blended(r#"{"age": 9.6}"#, r#"{"age": 20.4}"#, 0.0).unwrap();
    assert_eq!(parsed(&part).age, 10.0);
    let part = blended(r#"{"age": 9.6}"#, r#"{"age": 20.4}"#, 1.0).unwrap();
    assert_eq!(parsed(&part).age, 20.0);
    let session = create(&mixed, 7, 5).unwrap();
    unsafe { telperion_session_free(session) };
    for t in [-0.1, 1.1, f64::NAN] {
        let (status, why) = blended(&oak, &spruce, t).unwrap_err();
        assert_eq!(status, ErrInvalidArg);
        assert!(why.contains("blend parameter"), "{why}");
    }
    let (_, why) = blended(&oak, "{}", 0.5).unwrap_err();
    assert!(why.contains("states no parameters"), "{why}");
}

#[test]
fn a_session_starts_from_a_family_or_a_name_and_grows_a_year_at_least() {
    let from_name = |id: &str, age: u32| {
        let id = CString::new(id).unwrap();
        let mut session = ptr::null_mut();
        let made = unsafe { telperion_session_create_preset(id.as_ptr(), 7, age, &mut session) };
        assert_eq!(session.is_null(), made != TelperionStatus::Ok);
        (made, session)
    };
    let wood = |session: *mut TelperionSession| unsafe {
        let (mut mesh, mut age) = (ptr::null_mut(), 0);
        telperion_session_step_year(session, 6, &mut age);
        assert_eq!(age, 6);
        telperion_session_build_mesh(session, 6.0, 0.0, 1.0, 0, &mut mesh);
        let mut view = std::mem::MaybeUninit::<TelperionWoodView>::uninit();
        telperion_mesh_wood(mesh, view.as_mut_ptr());
        let view = view.assume_init();
        let at = std::slice::from_raw_parts(view.positions, 3 * view.vertex_count as usize);
        let at: Vec<u32> = at.iter().map(|v| v.to_bits()).collect();
        telperion_mesh_free(mesh);
        telperion_session_free(session);
        at
    };
    let named = wood(from_name("silver-birch", 6).1);
    assert!(!named.is_empty());
    assert_eq!(named, wood(create(&preset("silver-birch"), 7, 6).unwrap()));

    assert_eq!(from_name("silver-birch", 0).0, ErrInvalidArg);
    assert!(last_error().contains("age"), "{}", last_error());
    let (status, why) = create(&preset("silver-birch"), 7, 0).unwrap_err();
    assert_eq!(status, ErrInvalidArg);
    assert!(why.contains("age"), "{why}");
    assert_eq!(from_name("silver-brich", 6).0, ErrInvalidArg);
}

#[test]
fn a_missing_pointer_is_named() {
    let family = CString::new(preset("ordinary")).unwrap();
    let latin1 = CString::new(vec![b'"', 0xe9, b'"']).unwrap();
    let (family, latin1) = (family.as_ptr(), latin1.as_ptr());
    let none: *const c_char = ptr::null();
    let nowhere: *mut *mut c_char = ptr::null_mut();
    unsafe {
        let mut out = ptr::null_mut();
        let mut session = ptr::null_mut();
        for (status, named) in [
            (telperion_preset_family(none, &mut out), "preset_id"),
            (telperion_preset_family(family, nowhere), "out_family"),
            (telperion_family_change(none, family, &mut out), "family"),
            (telperion_family_change(family, none, &mut out), "rows"),
            (
                telperion_family_change(family, family, nowhere),
                "out_family",
            ),
            (
                telperion_family_blend(none, family, 0.5, &mut out),
                "family_a",
            ),
            (
                telperion_family_blend(family, none, 0.5, &mut out),
                "family_b",
            ),
            (
                telperion_family_blend(family, family, 0.5, nowhere),
                "out_family",
            ),
            (telperion_session_create(none, 1, 5, &mut session), "family"),
            (
                telperion_session_create(family, 1, 5, ptr::null_mut()),
                "out_session",
            ),
            (
                telperion_session_create_preset(none, 1, 5, &mut session),
                "preset_id",
            ),
        ] {
            assert_eq!(status, ErrNullPtr, "{named}");
        }
        let null = ptr::null_mut();
        assert_eq!(
            telperion_family_open(none, &mut out, null, null),
            ErrNullPtr
        );
        assert_eq!(last_error(), "document is null");
        assert_eq!(
            telperion_family_open(latin1, &mut out, null, null),
            ErrInvalidArg
        );
        assert_eq!(last_error(), "document is not valid UTF-8");
        assert!(out.is_null() && session.is_null());
        telperion_text_free(ptr::null_mut());
    }
}
