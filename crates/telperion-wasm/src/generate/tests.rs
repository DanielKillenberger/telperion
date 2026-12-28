//! The binding's tests: the diagnostics, the stages a field request runs,
//! and the field request's grid and limb order.
use super::*;
use telperion_core::tree::Diagnostics;

/// A preset as a caller passes it: its parameters, not its id.
fn wire(id: &str) -> Value {
    params::metadata(&params::by_identity(id).unwrap())
}

/// fn-317 R2: a preset's id is refused by name; its parameters build.
#[test]
fn a_preset_id_is_refused_and_its_parameters_build() {
    let refused = generate(json!({"family": "oregon-white-oak", "outputs": {}})).err();
    assert!(
        matches!(refused, Some(Error::InvalidInput(m)) if m.contains("presetById")),
        "{refused:?}"
    );
    assert!(generate(json!({"family": wire("oregon-white-oak"), "outputs": {}})).is_ok());
}

#[test]
fn a_reduced_tree_reports_the_detail_it_kept() {
    let reduced = Diagnostics {
        twig_detail: Some(14),
        ..Default::default()
    };
    assert_eq!(twig_detail(reduced), Some(14));
    // Incomplete is not reduced, and a full build kept everything.
    let incomplete = Diagnostics {
        node_capped: true,
        ..reduced
    };
    assert_eq!(twig_detail(incomplete), None);
    assert_eq!(twig_detail(Diagnostics::default()), None);
}
/// A field request reads the plan and places no leaf, and the metadata
/// says which stages ran and names the grid, for every shipped preset the
/// pipeline grows (R1); the date palm's fronds are planned frond by frond
/// (fn-150). A preset with no engine species is refused by name (fn-198).
#[test]
fn a_field_request_reads_the_plan_and_names_its_stages_for_every_preset() {
    for &(_, id, _, _) in params::CATALOGUE.iter() {
        let request = json!({"family": wire(id), "outputs": {"field": {"n": 24}}});
        let (out, meta) = generate(request).unwrap_or_else(|e| panic!("{id}: {e}"));
        let stages = &meta["stages"];
        assert_eq!(stages["plan"], json!(true), "{id}: {stages}");
        assert_eq!(stages["placement"], json!(false), "{id}: {stages}");
        assert_eq!(stages["contacts"], json!(false), "{id}: {stages}");
        assert_eq!(stages["surface"], json!(false), "{id}: {stages}");
        assert_eq!(meta["leavesPlaced"], json!(0), "{id}");
        assert!(meta["leavesPlanned"].as_u64().unwrap() > 0, "{id}");
        assert_eq!(meta["field"]["n"], json!(24), "{id}");
        assert_eq!(out.field.occupancy.len(), 24 * 24 * 24, "{id}");
        assert_eq!(out.field.wood_radii.len(), 24 * 24 * 24, "{id}");
    }
    let (_, meta) = generate(json!({
        "family": wire("oregon-white-oak"), "outputs": {"foliage": true, "field": {"n": 24}}
    }))
    .unwrap();
    assert_eq!(meta["stages"]["plan"], json!(true));
    assert_eq!(meta["stages"]["placement"], json!(true));
    assert_eq!(meta["biologicalUnits"], meta["instances"]);
}

/// fn-317 R4c: the binding names each limb system by the cell where it
/// holds the most leaves.
#[test]
fn the_field_names_each_limb_by_its_densest_cell() {
    let request = json!({"family": wire("oregon-white-oak"), "outputs": {"field": {"n": 12}}});
    let field = generate(request).unwrap().0.field;
    let mut densest = std::collections::HashMap::<u32, (f32, usize)>::new();
    for (i, (&l, &leaves)) in field.limbs.iter().zip(&field.leaves).enumerate() {
        let best = densest.entry(l).or_insert((leaves, i));
        if leaves > best.0 {
            *best = (leaves, i);
        }
    }
    densest.remove(&u32::MAX);
    assert!(densest.len() > 1, "{} systems", densest.len());
    for (name, (_, cell)) in densest {
        assert_eq!(
            name as usize, cell,
            "a system densest at {cell} is named {name}"
        );
    }
}

/// R10: no limb order and the family's own answer byte for byte alike; a
/// shallower order parts the oak's crown into fewer systems; a malformed
/// request is refused by name, and a grid side outside 3 to 256 as the
/// core refuses it.
#[test]
fn the_field_request_selects_the_limb_order_and_defaults_to_the_family() {
    let family = params::by_identity("oregon-white-oak").unwrap();
    let field = |field: Value| {
        generate(json!({"family": wire("oregon-white-oak"), "outputs": {"field": field}}))
            .unwrap()
            .0
            .field
    };
    let default = field(json!({"n": 8}));
    let order = family.canopy.clump_system_order;
    let same = field(json!({"n": 8, "limbOrder": order}));
    assert_eq!(default.limbs, same.limbs);
    assert_eq!(default.leaves, same.leaves);
    let limbs = |f: &FieldCells| {
        let held = f.limbs.iter().filter(|&&l| l != u32::MAX);
        held.collect::<std::collections::HashSet<_>>().len()
    };
    // The engine's oak at 40 has no system past its family's order, so a
    // shallower order parts it into fewer (fn-198: 41 at order 0, 144 at 2).
    let coarser = field(json!({"n": 8, "limbOrder": 0}));
    assert!(
        limbs(&coarser) < limbs(&default),
        "{} against {}",
        limbs(&coarser),
        limbs(&default)
    );
    assert!(default.wood_radii.iter().any(|&r| r > 0.0));
    for bad in [
        json!(true),
        json!({}),
        json!({"limbOrder": 1}),
        json!({"n": 8, "limbOrder": -1}),
        json!({"n": 8.5}),
        json!({"n": 8, "x": 1}),
        json!(1),
    ] {
        let error =
            generate(json!({"family": wire("oregon-white-oak"), "outputs": {"field": bad}})).err();
        assert!(
            matches!(error, Some(Error::InvalidInput("field request"))),
            "{bad}: {error:?}"
        );
    }
    let side =
        generate(json!({"family": wire("oregon-white-oak"), "outputs": {"field": {"n": 2}}}));
    assert!(
        matches!(
            side.err(),
            Some(Error::InvalidValue {
                field: "field grid side",
                ..
            })
        ),
        "the side"
    );
    let (out, meta) =
        generate(json!({"family": wire("oregon-white-oak"), "outputs": {"field": false}})).unwrap();
    assert!(out.field.occupancy.is_empty() && meta["stages"]["field"] == json!(false));
}

/// Entry coverage (fn-151 R2): every shipped preset builds its wood and its
/// leaves through the main binding, or is refused by name where it has no
/// engine species (fn-198); a failure names the entry and the preset. A
/// preset that grows no flowers hands empty organ slots and a null organ
/// reference, and only the Yoshino cherry, Telperion and Laurelin flower
/// (fn-294 R1, read here so no preset is built twice; host, fn-304 ruling 3;
/// species-yoshino-cherry added the cherry).
#[test]
fn every_shipped_preset_builds_through_the_main_entry() {
    let mut flowering = Vec::new();
    for &(_, id, _, _) in params::CATALOGUE.iter() {
        let request = json!({"family": wire(id), "outputs": {"surface": true, "foliage": true}});
        let (out, meta) = generate(request)
            .unwrap_or_else(|e| panic!("entry telperion (main Wasm): preset {id}: {e}"));
        let leaves = meta["instances"].as_u64().unwrap_or(0);
        assert!(
            leaves > 0,
            "entry telperion (main Wasm): preset {id}: no leaves"
        );
        chunks_read_whole(&out, &meta, id);
        if meta["organReference"] == Value::Null {
            assert!(
                [27, 28, 29].iter().all(|&n| crate::slot(&out, n).1 == 0),
                "{id}: organ slots without an organ"
            );
        } else {
            flowering.push(id);
        }
    }
    assert_eq!(flowering, FLOWERING);
}

/// The shipped presets the pipeline grows flowers for.
const FLOWERING: [&str; 3] = ["yoshino-cherry", "telperion", "laurelin"];

/// The metadata counts the wood's chunks and the accessor hands each one's
/// positions, oct normals and indices whole, and nothing past the last.
fn chunks_read_whole(out: &Output, meta: &Value, id: &str) {
    let count = meta["surfaceChunks"].as_u64().unwrap() as u32;
    assert!(count > 0, "{id}: no wood chunk");
    for chunk in 0..count {
        let [positions, normals, indices] = [0, 1, 2].map(|f| crate::chunk_field(out, chunk, f).1);
        let vertices = positions / 3;
        assert!(vertices <= telperion_core::surface::CHUNK_VERTICES, "{id}");
        assert_eq!(normals, vertices * 2, "{id}");
        assert!(indices > 0 && indices % 3 == 0, "{id}");
    }
    assert_eq!(crate::chunk_field(out, count, 0).1, 0, "{id}");
    assert_eq!(crate::chunk_field(out, 0, 3).1, 0, "{id}");
}

/// The flowers cross the binding (fn-294 R1): where the pipeline grows an
/// organ for a shipped preset, its element, its florets and their reference
/// reach the output slots and the metadata whole; where no foliage is asked
/// for, the slots are empty and the reference is null. The presets that grow
/// none are read by `every_shipped_preset_builds_through_the_main_entry`.
#[test]
fn flowers_cross_the_binding_where_the_pipeline_grows_them() {
    let words = telperion_core::foliage::WORDS;
    for id in FLOWERING {
        let f = params::by_identity(id).unwrap();
        let request = pipeline::Request {
            leaves: true,
            ..Default::default()
        };
        let organ = pipeline::build(&f, request).unwrap().outputs.organ;
        let (out, meta) =
            generate(json!({"family": wire(id), "outputs": {"foliage": true}})).unwrap();
        let len = |n| crate::slot(&out, n).1;
        let organ = organ.unwrap_or_else(|| panic!("{id}: the pipeline grows no organ"));
        let florets = organ.instances.leaves.len();
        assert!(florets > 0, "{id}: an organ with no floret");
        assert_eq!(len(27), organ.element.positions.len() * 3, "{id}");
        // A rachis's own triangles follow the flower's, where one grows.
        let bloom = f.applied().bloom;
        let rachis = telperion_core::foliage::rachis_triangles(&organ.element);
        assert!(!rachis.is_empty(), "{id}: no rachis level");
        let flower = organ.element.indices.len();
        let own = if bloom.rachis > 0.0 { rachis.len() } else { 0 };
        assert_eq!(len(28), flower + own, "{id}");
        for (at, &i) in out.organ_indices.iter().enumerate() {
            let on_rachis = organ.element.coords[2 * i as usize] < -1.5;
            assert_eq!(on_rachis, at >= flower, "{id}");
        }
        let stalks = json!({
            "rows": [bloom.rachis, bloom.droop, 0.5 * bloom.pedicel_width, bloom.pedicel],
            "load": bloom.fruit_load(),
            "colours": f.drawn_material().stalk_colours(),
        });
        assert_eq!(meta["organStalks"], stalks, "{id}");
        assert_eq!(len(29), florets * words, "{id}");
        let r = organ.instances.reference;
        let expected = json!({"min": [r.min.x, r.min.y, r.min.z],
            "extent": [r.extent.x, r.extent.y, r.extent.z]});
        assert_eq!(meta["organReference"], expected, "{id}");
        let (bare, meta) =
            generate(json!({"family": wire(id), "outputs": {"surface": true}})).unwrap();
        assert!(
            [27, 28, 29].iter().all(|&n| crate::slot(&bare, n).1 == 0),
            "{id}"
        );
        assert_eq!(meta["organReference"], Value::Null, "{id}");
        assert_eq!(meta["organStalks"], Value::Null, "{id}");
    }
}

/// The marks' rows cross where the bark has pores, curls or is shed, and
/// null where it has none, so that a page fetches their shader for no other.
#[test]
fn the_barks_marks_cross_only_where_it_has_them() {
    let marks = |id: &str, exfoliation: f64| {
        let mut family = params::metadata(&params::by_identity(id).unwrap());
        family["age"] = json!(3.0);
        if exfoliation > 0.0 {
            family["material"]["barkShedding"] = json!(exfoliation);
            family["material"]["peelCurl"] = json!(0.4);
            family["material"]["plateCellScale"] = json!(0.12);
        }
        let request = json!({"family": family, "outputs": {"surface": true}});
        generate(request).unwrap().1["maps"]["marks"].clone()
    };
    assert_eq!(marks("norway-spruce", 0.0), Value::Null);
    assert_eq!(
        marks("silver-birch", 0.0).as_array().map(Vec::len),
        Some(16)
    );
    let shed = marks("norway-spruce", 0.7);
    assert!((shed[7].as_f64().unwrap() - 0.7).abs() < 1e-6, "{shed}");
}

/// A flowering window of no length flowers never (`/bloom/lasts` zero,
/// natural and supernatural): the binding hands no organ, not an empty one.
#[test]
fn a_window_of_no_length_crosses_no_organ() {
    let mut family = params::metadata(&params::by_identity("laurelin").unwrap());
    family["bloom"]["lasts"] = json!(0.0);
    family["supernatural"]["bloom"]["lasts"] = json!(0.0);
    let (out, meta) = generate(json!({"family": family, "outputs": {"foliage": true}})).unwrap();
    assert!([27, 28, 29].iter().all(|&n| crate::slot(&out, n).1 == 0));
    assert_eq!(meta["organReference"], Value::Null);
}
