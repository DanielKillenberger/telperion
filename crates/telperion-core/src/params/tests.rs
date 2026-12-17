//! What the wire publishes, read back through the wire.
use super::*;
use crate::presets::Preset;

#[test]
fn the_material_row_travels_the_wire_and_is_refused_by_field_name() {
    // Every shipped family carries a row a leaf can be drawn from, and the
    // row survives the wire in both directions like any other trait.
    for &(abi, _, _, _) in CATALOGUE.iter() {
        let family = preset(abi).unwrap();
        assert_eq!(family.material.validate(), Ok(()));
        let mut value = metadata(&family);
        assert_eq!(value, metadata(&parse(&value).unwrap()));
        for (trait_name, set) in [
            ("exfoliation", json!(0.7)),
            ("peelEarlyRed", json!(0.7)),
            ("peelEarlyGreen", json!(0.7)),
            ("peelEarlyBlue", json!(0.7)),
            ("peelLateRed", json!(0.7)),
            ("peelLateGreen", json!(0.7)),
            ("peelLateBlue", json!(0.7)),
            ("barkRed", json!(0.4)),
            ("barkRoughness", json!(0.45)),
            ("leafFrontGreen", json!(0.3)),
            ("leafBackBlue", json!(0.2)),
            ("leafFormVariation", json!(0.0)),
            ("leafChromaVariation", json!(1.0)),
            ("hueRangeLow", json!(-0.2)),
            ("brightnessRangeHigh", json!(0.4)),
            ("interiorDarkening", json!(0.9)),
            ("barkReflectance", json!(0.1)),
            ("bladeGrainScale", json!(120.0)),
        ] {
            value["material"][trait_name] = set;
            assert_eq!(value, metadata(&parse(&value).unwrap()));
        }
    }
    // A value off its range and a range that runs backwards are both
    // refused by the wire, each naming what was wrong with it.
    for (trait_name, bad, message) in [
        ("exfoliation", json!(1.1), "bark exfoliation"),
        ("peelEarlyRed", json!(1.1), "bark peel early red"),
        ("peelEarlyGreen", json!(1.1), "bark peel early green"),
        ("peelEarlyBlue", json!(1.1), "bark peel early blue"),
        ("peelLateRed", json!(1.1), "bark peel late red"),
        ("peelLateGreen", json!(1.1), "bark peel late green"),
        ("peelLateBlue", json!(1.1), "bark peel late blue"),
        ("barkRed", json!(1.5), "bark red"),
        ("barkRoughness", json!(-0.1), "bark roughness"),
        ("leafFrontGreen", json!(2.0), "leaf front green"),
        ("interiorDarkening", json!(1.4), "leaf interior darkening"),
        ("leafFormVariation", json!(-0.1), "leaf form variation"),
        ("leafChromaVariation", json!(1.1), "leaf chroma variation"),
        ("hueRangeLow", json!(0.4), "leaf hue range"),
        ("brightnessRangeLow", json!(0.9), "leaf brightness range"),
        ("leafReflectance", json!(1.5), "leaf reflectance"),
        ("bladeGrainScale", json!(300.0), "leaf blade grain scale"),
    ] {
        let mut value = metadata(&preset(0).unwrap());
        value["material"][trait_name] = bad;
        assert_eq!(parse(&value).err(), Some(Error::InvalidInput(message)));
    }
    // The material is a closed schema too: a swatch name is not a trait.
    assert_eq!(
        parse(&json!({"material":{"barkTexture":"furrowed"}})).err(),
        Some(Error::InvalidInput("unknown material trait"))
    );
}

#[test]
fn catalogue_roundtrips_all_controls_and_identities() {
    for &(abi, id, _, _) in CATALOGUE.iter().rev() {
        let mut value = metadata(&preset(abi).unwrap());
        assert_eq!(value, metadata(&by_identity(id).unwrap()));
        assert!(parse(&json!(id)).is_err(), "{id}: an id is not parameters");
        assert_eq!(value, metadata(&parse(&value).unwrap()));
        value["skeleton"]["bias"]["supernatural"] = json!({"enabled":false,"writheAmplitude":0.12,"writheWavelength":0.4,"spiralRate":3.0,"maxWritheMagnitude":0.9});
        value["element"]["connectorLength"] = json!(0.002);
        assert_eq!(value, metadata(&parse(&value).unwrap()));
    }
    assert!(preset(999).is_err());
    assert!(parse(&json!("missing")).is_err());
    // The element's outline traits are flat numeric rows too.
    for &(abi, _, _, _) in CATALOGUE.iter() {
        let mut value = metadata(&preset(abi).unwrap());
        for (trait_name, set) in [
            ("lobeCount", json!(3)),
            ("lobeDepth", json!(0.55)),
            ("sectionRoundness", json!(0.4)),
            ("axialSegments", json!(20)),
        ] {
            value["element"][trait_name] = set;
            assert_eq!(value, metadata(&parse(&value).unwrap()));
        }
        assert!(crate::foliage::build_element(parse(&value).unwrap().element).is_ok());
    }
    // An anatomy tag is a retired shape, not a parameter: the closed schema
    // refuses it by name, and every trait keeps its range.
    for bad in [
        json!({"anatomy":"lobedBlade"}),
        json!({"anatomy":"fourSidedNeedle","width":0.02}),
    ] {
        assert_eq!(
            parse(&json!({"element":bad})).err(),
            Some(Error::InvalidInput("unknown element trait"))
        );
    }
    for (trait_name, bad, message) in [
        ("lobeCount", json!(9), "leaf lobe count"),
        ("lobeDepth", json!(1.5), "leaf lobe depth"),
        ("sectionRoundness", json!(-0.5), "leaf section roundness"),
        (
            "lobeDepth",
            json!(0.5),
            "leaf axial segments too few for the lobe count",
        ),
    ] {
        let mut value = metadata(&preset(0).unwrap());
        value["element"]["lobeCount"] = json!(5);
        value["element"][trait_name] = bad;
        assert_eq!(
            parse(&value).and_then(|f| crate::foliage::build_element(f.element)),
            Err(Error::InvalidInput(message))
        );
    }
    // The canopy's lean and contact are flat numeric rows as well.
    for &(abi, _, _, _) in CATALOGUE.iter() {
        let mut value = metadata(&preset(abi).unwrap());
        for (trait_name, set) in [
            ("forwardLean", json!(0.3)),
            ("leanRise", json!(0.8)),
            ("surfaceContact", json!(0.5)),
            // Signed, so a leaf can lean back down its shoot and toward the
            // ground; the wire carries the sign as readily as the magnitude.
            ("forwardLean", json!(-0.45)),
            ("leanRise", json!(-1.5)),
            ("outward", json!(-0.2)),
            ("upward", json!(-0.6)),
            // The gap between limb systems is a row too, neutral at none.
            ("limbClumping", json!(0.4)),
        ] {
            value["canopy"][trait_name] = set;
            assert_eq!(value, metadata(&parse(&value).unwrap()));
        }
    }
    // An attachment tag is a retired shape, not a parameter: the closed
    // schema refuses it by name, and every trait keeps its range.
    for bad in [
        json!({"attachment":"alternate"}),
        json!({"attachment":"radialNeedles","shootRadius":0.02}),
    ] {
        assert_eq!(
            parse(&json!({"canopy":bad})).err(),
            Some(Error::InvalidInput("unknown canopy trait"))
        );
    }
    #[cfg(feature = "geometry")]
    for (trait_name, bad, message) in [
        ("forwardLean", json!(1.5), "forward lean"),
        ("forwardLean", json!(-1.5), "forward lean"),
        ("leanRise", json!(-2.5), "lean rise"),
        ("outward", json!(-1.5), "outward"),
        ("upward", json!(-1.5), "upward"),
        ("surfaceContact", json!(2.0), "surface contact"),
        ("limbClumping", json!(1.5), "limb clumping"),
        ("limbClumping", json!(-0.1), "limb clumping"),
    ] {
        let mut value = metadata(&preset(0).unwrap());
        value["canopy"][trait_name] = bad;
        let f = parse(&value).unwrap();
        assert_eq!(f.validate().err(), Some(Error::InvalidInput(message)));
    }
    assert!(parse(&json!({"skeleton":{"bias":{"writheAmplitude":0.1}}})).is_err());
    assert!(parse(&json!({"skeleton":{"bias":{"supernatural":{"enabled":1}}}})).is_err());
}

#[test]
fn age_round_trips_and_refuses_invalid_values() {
    let mut family = preset(0).unwrap();
    family.age = 12.25;
    let wire = metadata(&family);
    assert_eq!(wire["age"], 12.25);
    assert_eq!(parse(&wire).unwrap().age, family.age);
    for value in [-1.0, 1_000_001.0] {
        let mut bad = wire.clone();
        bad["age"] = serde_json::json!(value);
        let message = parse(&bad).unwrap_err().to_string();
        assert!(message.contains("age"), "{message}");
        assert!(message.contains(&value.to_string()), "{message}");
        let mut f = family.clone();
        f.age = value;
        assert!(f.validate().unwrap_err().to_string().contains("age"));
    }
}

/// The growth path's rows went with it: a wire that still names them is
/// refused by name, never read silently.
#[test]
fn the_retired_growth_rows_are_refused_by_name() {
    let why = "/growth is retired";
    for wire in [json!({"growth": {"rate": 0.08}}), json!({"growth": {}})] {
        let error = parse(&wire).unwrap_err().to_string();
        assert!(error.contains(why), "{error}");
    }
    let oak = preset(0).unwrap();
    let error = overlay(&oak, &json!({"growth": {"leafLifetime": 6.0}})).unwrap_err();
    assert!(error.to_string().contains(why), "{error}");
}

#[test]
fn a_table_in_work_is_reserved_unlisted_and_not_built_by_name() {
    for &(abi, id, _, _) in IN_WORK {
        assert!(
            CATALOGUE
                .iter()
                .all(|entry| entry.0 != abi && entry.1 != id),
            "{id}"
        );
        assert!(preset(abi).is_err(), "{id} served by id");
        assert!(by_identity(id).is_err(), "{id} built by name");
        assert!(parse(&json!(id)).is_err(), "{id} parsed by name");
        assert!(
            Preset::from_id(id).is_some(),
            "{id} unreachable by the core"
        );
    }
}

/// Retired legacy scaffold, radii, and shellDepth rows are refused by name on
/// parse and overlay, never silently ignored.
#[test]
fn retired_legacy_rows_are_refused_by_name() {
    let oak = preset(0).unwrap();
    for (wire, needle) in [
        (json!({"shellDepth": 0.5}), "/shellDepth is retired"),
        (
            json!({"skeleton": {"habit": {"apicalDominance": 0.5}}}),
            "/skeleton/habit is retired",
        ),
        (
            json!({"skeleton": {"envelope": {"height": 20.0}}}),
            "/skeleton/envelope is retired",
        ),
        (
            json!({"skeleton": {"growth": {"maxNodes": 1000}}}),
            "/skeleton/growth is retired",
        ),
        (
            json!({"skeleton": {"attractors": 500}}),
            "/skeleton/attractors is retired",
        ),
        (
            json!({"skeleton": {"bias": {"gravitropism": 0.5}}}),
            "/skeleton/bias/gravitropism is retired",
        ),
        (
            json!({"skeleton": {"twigs": {"hang": 1.0}}}),
            "/skeleton/twigs/hang is retired",
        ),
        (
            json!({"skeleton": {"twigs": {"twig": {"length": 0.25}}}}),
            "/skeleton/twigs/twig/length is retired",
        ),
        (
            json!({"radii": {"forkExponent": 2.0}}),
            "/radii/forkExponent is retired",
        ),
    ] {
        let parse_err = parse(&wire).unwrap_err().to_string();
        assert!(parse_err.contains(needle), "parse {wire}: {parse_err}");
        let overlay_err = overlay(&oak, &wire).unwrap_err().to_string();
        assert!(
            overlay_err.contains(needle),
            "overlay {wire}: {overlay_err}"
        );
    }
}

#[test]
fn an_overlay_moves_the_rows_it_names_and_nothing_else() {
    let base = preset(3).unwrap();
    let moved = overlay(
        &base,
        &json!({"traits": {"form": {"heightScale": 31.0}}, "radii": {"trunkRadius": 0.025}}),
    )
    .unwrap();
    let mut expected = metadata(&base);
    expected["traits"]["form"]["heightScale"] = json!(31.0);
    expected["radii"]["trunkRadius"] = json!(0.025);
    assert_eq!(metadata(&moved), expected);
    assert_eq!(
        metadata(&overlay(&base, &json!({})).unwrap()),
        metadata(&base)
    );
    assert_eq!(
        overlay(&base, &json!({"traits": {"form": {"noSuchTrait": 1.0}}})).err(),
        Some(Error::InvalidInput("unknown family parameter"))
    );
    assert_eq!(
        overlay(&base, &json!({"material": {"barkRed": 1.5}})).err(),
        Some(Error::InvalidInput("bark red"))
    );
}

/// A wire with several values of the wrong type is refused by the one that
/// came first on the wire before the catalogue, whatever order the catalogue
/// declares its groups in.
#[test]
fn the_first_malformed_row_on_the_wire_names_the_refusal() {
    for (wire, first) in [
        (
            json!({"skeleton": {"seed": "bad"}, "radii": {"trunkRadius": "bad"}}),
            "/skeleton/seed",
        ),
        (
            json!({"skeleton": {"bias": {"supernatural": {"spiralRate": "bad", "writheAmplitude": "bad"}}}}),
            "/skeleton/bias/supernatural/writheAmplitude",
        ),
        (
            json!({"material": {"barkRed": "bad"}, "traits": {"form": {"heightScale": "bad"}}}),
            "/material/barkRed",
        ),
        (
            json!({"element": {"connectorLength": "bad"}, "skeleton": {"seed": "bad"}}),
            "/element/connectorLength",
        ),
    ] {
        assert_eq!(
            parse(&wire).unwrap_err(),
            Error::InvalidInput(first),
            "{wire}"
        );
    }
}
