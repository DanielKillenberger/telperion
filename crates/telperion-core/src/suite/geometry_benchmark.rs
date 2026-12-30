#[path = "../../examples/geometry_benchmark/metrics.rs"]
mod metrics;
use serde_json::{json, Value};
use telperion_core::{
    foliage::{self, ElementParams, Instances},
    math::Vec3,
    params,
    tree::{Node, NodeKind, Tree},
};
fn tree() -> Tree {
    let node = |x, y, p, r, s| Node {
        position: Vec3::new(x, y, 0.),
        parent: p,
        radius: r,
        start_radius: s,
        base_radius: r,
        branch: 0,
        kind: NodeKind::Structural,
        ..Node::root()
    };
    Tree {
        nodes: vec![
            node(0., 0., None, 1., 1.),
            node(0., 2., Some(0), 0.8, 1.),
            node(0., 4., Some(1), 0.6, 0.8),
            node(3., 2., Some(1), 0.1, 0.4),
        ],
        ..Tree::default()
    }
}
fn near(v: &Value, n: f64) {
    assert!((v.as_f64().unwrap() - n).abs() < 1e-10, "{v} != {n}");
}
#[test]
fn analytic_axes_taper_angles_and_degeneracy() {
    let mut t = tree();
    assert_eq!(
        metrics::distribution((1..=10).map(f64::from).collect()),
        json!({"count":10,"min":1.,"max":10.,"median":5.5,"p10":1.,"p90":9.})
    );
    let m = metrics::axes(&t).unwrap();
    let s = &m["value"]["samples"];
    assert_eq!(m["status"], "estimated");
    near(&s[0]["length_m"], 4.);
    near(&s[0]["mean_diameter_m"], 1.6);
    near(&s[0]["taper"]["proximal_m"], 1.92);
    near(&s[0]["taper"]["distal_m"], 1.28);
    near(&s[0]["taper"]["ratio"], 2. / 3.);
    near(&s[0]["taper"]["slope_m_per_m"], 0.2);
    assert_eq!(s[1]["order"], 1);
    near(&s[1]["length_m"], 3.);
    near(&s[1]["angle_deg"], 90.);
    assert!(s[0]["angle_deg"].is_null());
    t.nodes[3].start_radius = 0.8;
    let tie = metrics::axes(&t).unwrap();
    assert_eq!(tie["value"]["samples"][0]["edge_nodes"], json!([1, 2]));
    assert_eq!(tie["support"]["excluded"], 2);
    assert_eq!(tie["value"]["by_order"][0]["length_m"]["count"], 0);
    assert!(tie["value"]["by_order"][0]["length_m"]["median"].is_null());
    t.nodes.truncate(2);
    t.nodes[1].position = Vec3::ZERO;
    let zero = metrics::axes(&t).unwrap();
    assert_eq!(zero["support"]["excluded"], 1);
    assert!(zero["value"]["samples"][0]["taper"].is_null());
    t.nodes[1].position.x = f64::NAN;
    assert!(metrics::axes(&t).is_err());
}
#[test]
fn biological_centroid_bins_count_needles_and_exclude_connectors() {
    let t = tree();
    let matrix = |x, y| [1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., x, y, 0., 1.];
    // The two stations are the box's own corners, so both decode to exactly
    // where they were put.
    let mut kept = Instances::new(foliage::Reference::spanning(
        Vec3::new(1., 0., 0.),
        Vec3::new(4., 4., 0.),
    ));
    kept.push(&matrix(1., 0.));
    kept.push(&matrix(4., 4.));
    let p = ElementParams {
        section_roundness: 1.0,
        cross_segments: 4,
        length: 0.02,
        width: 0.002,
        connector_length: 0.001,
        ..ElementParams::default()
    };
    let e = foliage::build_element(p).unwrap();
    let m = metrics::foliage_bins(&t, &e, &kept).unwrap();
    assert_eq!(m["value"]["total"], 2);
    assert_eq!(m["value"]["unit"], "needle");
    assert_eq!(m["value"]["counts"][0][1], 1);
    assert_eq!(m["value"]["counts"][3][3], 1);
    let other = foliage::build_element(ElementParams {
        connector_length: 0.009,
        ..p
    })
    .unwrap();
    let other = metrics::foliage_bins(&t, &other, &kept).unwrap();
    assert_eq!(m["value"]["counts"], other["value"]["counts"]);
    assert!(
        (other["value"]["normalization"]["ymin_m"].as_f64().unwrap()
            - m["value"]["normalization"]["ymin_m"].as_f64().unwrap()
            - 0.008)
            .abs()
            // The leaf axis is read back through ten bits a quaternion
            // component, so it stands up to 0.0024 rad off true and a
            // 8 mm shift along it measures 2e-8 short.
            < 1e-7
    );
    assert_eq!(
        metrics::foliage_bins(&t, &e, &Instances::default()).unwrap()["status"],
        "unavailable"
    );
    // A leaf cannot be malformed - three words are three words - so what the
    // bins refuse is a box that is not a box.
    let mut bad = kept;
    bad.reference.extent.x = f64::NAN;
    assert!(metrics::foliage_bins(&t, &e, &bad).is_err());
}
#[test]
fn frozen_parameters_resolve_without_default_substitution() {
    let p: Value = serde_json::from_str(include_str!(
        "../../../../.flow/evidence/fn19/protocol.json"
    ))
    .unwrap();
    for s in p["species"].as_array().unwrap() {
        let mut given = s["parameters"].clone();
        // Retire legacy scaffold, radius, and shellDepth rows the frozen fn-19
        // protocol carried before the closed-loop grower replaced them.
        given.as_object_mut().unwrap().remove("shellDepth");
        let sk = given["skeleton"].as_object_mut().unwrap();
        for k in [
            "habit",
            "envelope",
            "growth",
            "attractors",
            "samplingAttemptsPerAttractor",
            "step",
        ] {
            sk.remove(k);
        }
        if let Some(bias) = sk.get_mut("bias").and_then(Value::as_object_mut) {
            bias.remove("gravitropism");
            bias.remove("lean");
        }
        if let Some(twigs) = sk.get_mut("twigs").and_then(Value::as_object_mut) {
            twigs.retain(|k, _| k == "twig");
            if let Some(twig) = twigs.get_mut("twig").and_then(Value::as_object_mut) {
                twig.remove("length");
                twig.remove("bearingDiameter");
            }
        }
        if let Some(radii) = given.get_mut("radii").and_then(Value::as_object_mut) {
            radii.retain(|k, _| k == "trunkRadius");
        }
        if let Some(surface) = given.get_mut("surface").and_then(Value::as_object_mut) {
            for k in ["lobes", "lobeDepth", "twistRate"] {
                surface.remove(k);
            }
        }
        given["element"]
            .as_object_mut()
            .unwrap()
            .remove("anatomy")
            .expect("frozen parameters carry an anatomy");
        given["canopy"]
            .as_object_mut()
            .unwrap()
            .remove("attachment")
            .expect("frozen parameters carry an attachment");
        given["canopy"]
            .as_object_mut()
            .unwrap()
            .remove("divergence");
        let f = params::parse(&given).unwrap();
        let mut emitted = params::metadata(&f);
        // fn-14 added the material row - bark and leaf colour - and the frozen
        // file is a geometry protocol that predates appearance entirely: it
        // never stated a colour, and no colour it does not state is a geometry
        // parameter silently defaulted in.
        emitted
            .as_object_mut()
            .unwrap()
            .remove("material")
            .expect("the family publishes its material row");
        // fn-11 added the age, and the frozen file is a geometry protocol that
        // predates it: it never stated an age, so this is not a stated geometry
        // parameter silently defaulted in.
        emitted
            .as_object_mut()
            .unwrap()
            .remove("age")
            .expect("the family publishes its age");
        // fn-217 adds the supernatural group, which the frozen file predates
        // and states none of; off, as every natural family has it, it moves
        // no geometry, so none is a geometry parameter left unsaid.
        emitted
            .as_object_mut()
            .unwrap()
            .remove("supernatural")
            .expect("the family publishes its supernatural group");
        // The frozen protocol predates palmate radiation, serration, scale appression and margin roll.
        // Verify their neutral values before comparing its original rows.
        for name in ["cambialFluting", "spiralGrain"] {
            let value = emitted["surface"]
                .as_object_mut()
                .unwrap()
                .remove(name)
                .unwrap();
            assert_eq!(value.as_f64(), Some(0.0), "{name}");
        }
        for name in [
            "palmate",
            "serrationDepth",
            "serrationCount",
            "scaleAppress",
            "marginRoll",
        ] {
            let value = emitted["element"]
                .as_object_mut()
                .unwrap()
                .remove(name)
                .unwrap();
            assert_eq!(value.as_f64(), Some(0.0), "{name}");
        }
        for trait_name in ["lobeCount", "lobeDepth", "sectionRoundness"] {
            emitted["element"]
                .as_object_mut()
                .unwrap()
                .remove(trait_name)
                .expect("the element publishes its outline traits");
        }
        for trait_name in ["forwardLean", "leanRise", "surfaceContact"] {
            emitted["canopy"]
                .as_object_mut()
                .unwrap()
                .remove(trait_name)
                .expect("the canopy publishes its lean and contact traits");
        }
        // fn-109 adds the apical rosette and the pinnate grouping as ten
        // canopy rows. The frozen file predates them and states none; the
        // frond count and the rachis are zero there, which stands no rosette
        // and groups no placement, so none is a geometry parameter left
        // unsaid.
        for row in [
            "rosetteFronds",
            "rosetteDivergence",
            "rosettePitch",
            "rosettePitchSpread",
            "rosetteDepth",
            "leafletCount",
            "rachisLength",
            "leafletPitch",
            "rachisArch",
            "terminalLeaflet",
        ] {
            emitted["canopy"]
                .as_object_mut()
                .unwrap()
                .remove(row)
                .expect("the canopy publishes its rosette and leaflet rows");
        }
        // fn-110 adds the palm's trunk organs as eight more canopy rows. The
        // frozen file predates them too, and the two counts are zero there,
        // which clothes no trunk and hardens no leaflet.
        for row in [
            "leafBases",
            "leafBaseLength",
            "leafBaseRadius",
            "leafBasePitch",
            "leafBaseWeathering",
            "acanthophylls",
            "acanthophyllLength",
            "acanthophyllPitch",
        ] {
            emitted["canopy"]
                .as_object_mut()
                .unwrap()
                .remove(row)
                .expect("the canopy publishes its trunk-organ rows");
        }
        // fn-144 packs the bases into their lattice with two more canopy
        // rows. The frozen file predates them, and at no width a base is the
        // round peg it always was.
        for row in ["leafBaseWidth", "leafBaseFlatness"] {
            emitted["canopy"]
                .as_object_mut()
                .unwrap()
                .remove(row)
                .expect("the canopy publishes its lattice rows");
        }
        // fn-283 draws a frond's rachis as wood at a width of its own. The
        // frozen file predates it, and at no width no rachis is drawn.
        emitted["canopy"]
            .as_object_mut()
            .unwrap()
            .remove("rachisWidth")
            .expect("the canopy publishes its rachis width");
        // fn-120 adds the skirt as three more canopy rows, fn-270 the years
        // a frond lives and fn-275 its crown's establishment. The frozen
        // file predates them, and the counts are zero there, which keep no
        // dead frond and leave the crown dormant.
        for row in [
            "skirtFronds",
            "skirtPitch",
            "skirtLength",
            "frondLife",
            "frondEstablishment",
            "frondEarlyShare",
        ] {
            emitted["canopy"]
                .as_object_mut()
                .unwrap()
                .remove(row)
                .expect("the canopy publishes its skirt rows");
        }
        // fn-54 adds the gap between limb systems; the frozen file predates
        // it, and at none it thins no leaf.
        emitted["canopy"]
            .as_object_mut()
            .unwrap()
            .remove("limbClumping")
            .expect("the canopy publishes its limb clumping");
        // scale-conifer-sprays adds sprayFlatten; the frozen file predates it,
        // and at zero it is dormant.
        let spray_flatten = emitted["canopy"]
            .as_object_mut()
            .unwrap()
            .remove("sprayFlatten")
            .expect("the canopy publishes its spray flatten");
        assert_eq!(spray_flatten.as_f64(), Some(0.0), "sprayFlatten");
        // fn-53 names formerly hidden budgets without changing their defaults.
        // Assert those exact historical values before comparing the older schema.
        for (path, key, expected) in [
            ("/canopy", "clumpSystemOrder", 2.),
            ("/canopy", "clumpNeighbours", 12.),
            ("/surface", "socketContainment", 0.9),
            ("/skeleton/bias/supernatural", "maxWritheMagnitude", 0.9),
        ] {
            let object = emitted.pointer_mut(path).unwrap().as_object_mut().unwrap();
            assert_eq!(
                object.remove(key).unwrap().as_f64(),
                Some(expected),
                "{path}/{key}"
            );
        }
        // fn-277 added the cauline share; at one, every frozen tree's, all
        // leaf-bearing wood bears as it did.
        let canopy = emitted["canopy"].as_object_mut().unwrap();
        assert_eq!(
            canopy.remove("cauline").unwrap().as_f64(),
            Some(1.0),
            "cauline"
        );
        // palmate-compound-and-fan-fronds added the fan's two rows and the
        // leaflets' taper; opposite-attachment added oppositeLeaves. The frozen
        // file predates them; at no spread, no taper, and oppositeLeaves = 0,
        // every frozen tree stays as it was.
        let dormant = [
            ("leafletFanSpread", 0.0),
            ("leafletFanArc", 180.0),
            ("leafletTaper", 0.0),
            ("leafletEstablishment", 1.0),
            ("leafletDecline", 0.0),
            ("frondVariation", 0.0),
            ("stemBurial", 0.0),
            ("frondSag", 0.0),
            ("frondWander", 0.0),
            ("frondTwist", 0.0),
            ("leafletLoss", 0.0),
            ("rachisDecline", 0.0),
            ("frondUnrolling", 0.0),
            ("stemFibre", 0.0),
            ("stemFibreLength", 0.3),
            ("stemFibreWear", 0.0),
            ("petioleShare", 0.0),
            ("skirtWilt", 0.0),
            ("leafletJoin", 0.0),
            ("pinnaContinuation", 0.0),
            ("oppositeLeaves", 0.0),
            ("axillaryFlush", 0.0),
            ("branchRosette", 0.0),
            ("apicalTuft", 0.0),
            ("basalShedding", 0.0),
            ("caulineStemShare", 0.0),
            ("leafSplay", 0.0),
            ("sideBudBreak", 1.0),
        ];
        for (key, value) in dormant {
            assert_eq!(canopy.remove(key).unwrap().as_f64(), Some(value), "{key}");
        }
        // A lobed leaf's main veins, how blunt its lobes end and the lobes
        // behind a stalk: the frozen file predates all three, and no frozen leaf is a hand.
        let element = emitted["element"].as_object_mut().unwrap();
        for (key, value) in [
            ("mainVeins", 7.0),
            ("lobeBluntness", 0.0),
            ("cordation", 0.0),
            ("acumination", 0.0),
        ] {
            assert_eq!(element.remove(key).unwrap().as_f64(), Some(value), "{key}");
        }
        // fn-216 added the flowers' rows. The frozen file predates them;
        // where no age flowers, which is every frozen tree, they act on
        // nothing.
        emitted
            .as_object_mut()
            .unwrap()
            .remove("bloom")
            .expect("the flowers' rows");
        assert_eq!(
            emitted["traits"]["form"]["shootOrthotropy"].as_f64(),
            Some(0.)
        );
        // fn-384 added the closed-loop physiology and architecture trait group,
        // which the frozen fn-19 protocol predates.
        emitted
            .as_object_mut()
            .unwrap()
            .remove("traits")
            .expect("the family publishes its traits group");
        for key in ["element", "canopy", "radii", "surface"] {
            same_numbers(&emitted[key], &given[key]);
        }
        // Every parameter the wire publishes is stated, never defaulted in.
        stated(&emitted, &given, "");
    }
    assert!(params::parse(&json!({"unknown":3})).is_err());
    let mut bad = p["species"][0]["parameters"].clone();
    bad["skeleton"]["seed"] = json!(1.5);
    assert!(params::parse(&bad).is_err());
    assert!(params::by_identity("not-implemented").is_err());
}

/// Every leaf of the published schema is present in the frozen parameters.
fn stated(schema: &Value, given: &Value, path: &str) {
    for (key, value) in schema.as_object().unwrap() {
        if value.is_null() {
            // An override the family leaves to the envelope's own derivation.
            continue;
        }
        if path.is_empty() && key == "skeleton" {
            // The habit is the one object the frozen file no longer speaks.
            let mut narrowed = value.clone();
            narrowed.as_object_mut().unwrap().remove("habit");
            stated(&narrowed, &given[key], "skeleton");
            continue;
        }
        let stated_here = given
            .get(key)
            .unwrap_or_else(|| panic!("frozen parameters omit {path}/{key}"));
        if value.is_object() {
            stated(value, stated_here, &format!("{path}/{key}"));
        }
    }
}

fn same_numbers(a: &Value, b: &Value) {
    match (a, b) {
        (Value::Number(_), Value::Number(_)) => assert_eq!(a.as_f64(), b.as_f64()),
        (Value::Object(a), Value::Object(b)) => {
            assert_eq!(a.len(), b.len());
            for (k, v) in a {
                same_numbers(v, &b[k]);
            }
        }
        _ => assert_eq!(a, b),
    }
}

#[test]
fn receipt_manifest_and_replay_controls() {
    let status = std::process::Command::new("python3")
        .env("PYTHONDONTWRITEBYTECODE", "1")
        .arg(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/examples/geometry_benchmark/test_controls.py"
        ))
        .status()
        .expect("Python 3 receipt controls");
    assert!(status.success());
}
