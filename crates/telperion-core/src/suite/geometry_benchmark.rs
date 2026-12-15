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
        // fn-24 retired the tagged habit, the tagged element anatomy and the
        // tagged canopy attachment for numeric trait tables, so the frozen
        // file speaks the old shape for those three objects and no other.
        given["skeleton"]
            .as_object_mut()
            .unwrap()
            .remove("habit")
            .expect("frozen parameters carry a habit");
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
        // The frozen protocol predates palmate radiation, serration, and scale appression.
        // Verify their neutral values before comparing its original rows.
        for name in [
            "palmate",
            "serrationDepth",
            "serrationCount",
            "scaleAppress",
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
        // fn-37 turned the curtain from a hidden mode into four twig rows,
        // fn-44 added the sag as a fifth, fn-47 the variation as a sixth and
        // fn-51 the drop and its clearance. The frozen file predates them and
        // states none; each is neutral or the magnitude the mode already
        // used, so none is a geometry parameter the frozen protocol left
        // unsaid.
        for row in [
            "hang",
            "pendulousLength",
            "pendulousRadius",
            "curtainSeparation",
            "sag",
            "pendulousVariation",
            "curtainDrop",
            "curtainClearance",
        ] {
            emitted["skeleton"]["twigs"]
                .as_object_mut()
                .unwrap()
                .remove(row)
                .expect("the twig layer publishes its curtain rows");
        }
        // fn-45 made the twig layer's depth a row. The frozen file predates
        // it and states none; the neutral is the top of the rail, which is the
        // unbounded depth the frozen protocol was measured at.
        emitted["skeleton"]["twigs"]
            .as_object_mut()
            .unwrap()
            .remove("generations")
            .expect("the twig layer publishes its generation count");
        // fn-39 gave the envelope its outline rows. The frozen file predates
        // them and states neither; the amplitude is zero there, which is the
        // smooth shell the frozen protocol was measured on.
        for row in ["irregularity", "lobeScale"] {
            emitted["skeleton"]["envelope"]
                .as_object_mut()
                .unwrap()
                .remove(row)
                .expect("the envelope publishes its outline rows");
        }
        // fn-53 names formerly hidden budgets without changing their defaults.
        // Assert those exact historical values before comparing the older schema.
        for (path, key, expected) in [
            ("/canopy", "clumpSystemOrder", 2.),
            ("/canopy", "clumpNeighbours", 12.),
            ("/radii", "maxTaperExponent", 12.),
            ("/surface", "socketContainment", 0.9),
            ("/skeleton", "samplingAttemptsPerAttractor", 64.),
            ("/skeleton/habit", "reachProbeSteps", 96.),
            ("/skeleton/twigs", "maxInternodes", 32.),
            ("/skeleton/twigs", "maxDroop", 0.35),
            ("/skeleton/twigs", "curtainStepClearance", 0.8),
            ("/skeleton/bias/supernatural", "maxWritheMagnitude", 0.9),
        ] {
            let object = emitted.pointer_mut(path).unwrap().as_object_mut().unwrap();
            assert_eq!(
                object.remove(key).unwrap().as_f64(),
                Some(expected),
                "{path}/{key}"
            );
        }
        // fn-170 divides wood at a fork by role. The frozen file predates the
        // two shares and states neither; at one both are the pipe model the
        // frozen protocol was measured on.
        for key in ["lateralShare", "forkBalance"] {
            let radii = emitted["radii"].as_object_mut().unwrap();
            assert_eq!(radii.remove(key).unwrap().as_f64(), Some(1.0), "{key}");
        }
        // fn-177 holds a limb's girth over its reach; at zero hold the wood
        // is the pipe model's, whatever the fall.
        for (key, value) in [("girthHold", 0.0), ("girthFall", 2.0)] {
            let radii = emitted["radii"].as_object_mut().unwrap();
            assert_eq!(radii.remove(key).unwrap().as_f64(), Some(value), "{key}");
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
            ("oppositeLeaves", 0.0),
        ];
        for (key, value) in dormant {
            assert_eq!(canopy.remove(key).unwrap().as_f64(), Some(value), "{key}");
        }
        // fn-216 added the flowers' rows. The frozen file predates them;
        // where no age flowers, which is every frozen tree, they act on
        // nothing.
        emitted
            .as_object_mut()
            .unwrap()
            .remove("bloom")
            .expect("the flowers' rows");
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
