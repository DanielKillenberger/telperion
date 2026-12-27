//! Added appearance rows leave older documents intact and walk like geometry rows.
use serde_json::json;
use telperion_core::{blend, params, presets::Preset, Error};

const FIELDS: [(&str, &str, f64, f64); 85] = [
    ("furrowStrength", "bark furrow strength", 0.0, 1.0),
    ("ridgeScale", "bark ridge scale", 0.0, 1.0),
    ("plateScale", "bark plate scale", 0.0, 1.0),
    ("roughnessDetail", "bark roughness detail", 0.0, 1.0),
    ("veinScale", "leaf vein scale", 0.0, 32.0),
    ("veinContrast", "leaf vein contrast", 0.0, 1.0),
    (
        "transmissionStrength",
        "leaf transmission strength",
        0.0,
        1.0,
    ),
    ("transmissionRed", "leaf transmission red", 0.0, 1.0),
    ("transmissionGreen", "leaf transmission green", 0.0, 1.0),
    ("transmissionBlue", "leaf transmission blue", 0.0, 1.0),
    ("thickness", "leaf thickness", 0.0, 8.0),
    ("fissureRed", "bark fissure red", -1.0, 1.0),
    ("fissureGreen", "bark fissure green", -1.0, 1.0),
    ("fissureBlue", "bark fissure blue", -1.0, 1.0),
    ("fissureStrength", "bark fissure strength", 0.0, 1.0),
    ("crestRed", "bark crest red", -1.0, 1.0),
    ("crestGreen", "bark crest green", -1.0, 1.0),
    ("crestBlue", "bark crest blue", -1.0, 1.0),
    ("crestStrength", "bark crest strength", 0.0, 1.0),
    ("barkMottleScale", "bark mottle scale", 0.0, 8.0),
    ("barkMottleStrength", "bark mottle strength", 0.0, 1.0),
    ("cavityStrength", "bark cavity strength", 0.0, 1.0),
    ("bladeMottleScale", "leaf blade mottle scale", 0.0, 32.0),
    (
        "bladeMottleStrength",
        "leaf blade mottle strength",
        0.0,
        1.0,
    ),
    ("marginWidth", "leaf margin width", 0.0, 0.5),
    ("marginRed", "leaf margin red", -1.0, 1.0),
    ("marginGreen", "leaf margin green", -1.0, 1.0),
    ("marginBlue", "leaf margin blue", -1.0, 1.0),
    ("cuticleGloss", "leaf cuticle gloss", 0.0, 1.0),
    ("skyOcclusionStrength", "sky occlusion strength", 0.0, 1.0),
    ("shootRed", "young shoot red", 0.0, 1.0),
    ("shootGreen", "young shoot green", 0.0, 1.0),
    ("shootBlue", "young shoot blue", 0.0, 1.0),
    ("shootRadius", "young shoot radius", 0.0, 2.0),
    ("upperBarkHeight", "upper bark height", 0.0, 100.0),
    ("upperBarkSpan", "upper bark span", 0.0, 100.0),
    ("plateCellScale", "bark plate cell scale", 0.0, 1.0),
    ("plateStretch", "bark plate stretch", 0.0, 16.0),
    ("plateDome", "bark plate dome", 0.0, 1.0),
    ("plateEdgeLift", "bark plate edge lift", 0.0, 1.0),
    ("plateFurrowWidth", "bark plate furrow width", 0.0, 1.0),
    ("plateEdgeShape", "bark plate edge shape", 0.0, 1.0),
    ("plateIdentity", "bark plate identity", 0.0, 1.0),
    ("weatheringStrength", "bark weathering strength", 0.0, 1.0),
    ("weatheringRed", "bark weathering red", -1.0, 1.0),
    ("weatheringGreen", "bark weathering green", -1.0, 1.0),
    ("weatheringBlue", "bark weathering blue", -1.0, 1.0),
    ("orientationStrength", "bark orientation strength", 0.0, 1.0),
    ("orientationRed", "bark orientation red", -1.0, 1.0),
    ("orientationGreen", "bark orientation green", -1.0, 1.0),
    ("orientationBlue", "bark orientation blue", -1.0, 1.0),
    (
        "directionalOcclusion",
        "bark directional occlusion",
        0.0,
        1.0,
    ),
    ("depthStrength", "bark depth strength", 0.0, 1.0),
    ("canopyNormal", "leaf canopy normal", 0.0, 1.0),
    ("lightWrap", "leaf light wrap", 0.0, 1.0),
    ("diffuseTransmission", "leaf diffuse transmission", 0.0, 1.0),
    ("leafSheen", "leaf sheen", 0.0, 0.5),
    ("crownShade", "leaf crown shade", 0.0, 1.0),
    ("lichenScale", "bark lichen scale", 0.0, 1.0),
    ("lichenCoverage", "bark lichen coverage", 0.0, 1.0),
    ("lichenRed", "bark lichen red", 0.0, 1.0),
    ("lichenGreen", "bark lichen green", 0.0, 1.0),
    ("lichenBlue", "bark lichen blue", 0.0, 1.0),
    ("lichenStrength", "bark lichen strength", 0.0, 1.0),
    ("barkMoss", "bark moss", 0.0, 1.0),
    ("lenticelDensity", "bark lenticel density", 0.0, 400.0),
    ("lenticelLength", "bark lenticel length", 0.0, 0.5),
    ("lenticelStrength", "bark lenticel strength", 0.0, 1.0),
    ("lenticelTint", "bark lenticel tint", -1.0, 1.0),
    ("peelCurl", "bark peel curl", 0.0, 1.0),
    ("peelRed", "bark peel red", 0.0, 1.0),
    ("peelGreen", "bark peel green", 0.0, 1.0),
    ("peelBlue", "bark peel blue", 0.0, 1.0),
    ("barkFibre", "bark fibre", 0.0, 1.0),
    ("exfoliation", "bark exfoliation", 0.0, 1.0),
    ("peelEarlyRed", "bark peel early red", 0.0, 1.0),
    ("peelEarlyGreen", "bark peel early green", 0.0, 1.0),
    ("peelEarlyBlue", "bark peel early blue", 0.0, 1.0),
    ("peelLateRed", "bark peel late red", 0.0, 1.0),
    ("peelLateGreen", "bark peel late green", 0.0, 1.0),
    ("peelLateBlue", "bark peel late blue", 0.0, 1.0),
    ("innerBarkRed", "inner bark red", 0.0, 1.0),
    ("innerBarkGreen", "inner bark green", 0.0, 1.0),
    ("innerBarkBlue", "inner bark blue", 0.0, 1.0),
    ("innerBarkExposure", "inner bark exposure", 0.0, 1.0),
];

#[test]
fn detail_rows_refuse_both_bounds_by_name_and_roundtrip_the_endpoints() {
    for (key, name, low, high) in FIELDS {
        for value in [low - 0.01, high + 0.01] {
            assert_eq!(
                params::parse(&json!({"material": {key: value}})).err(),
                Some(Error::InvalidInput(name)),
                "{key} at {value}"
            );
        }
        for value in [low, high] {
            let family = params::parse(&json!({"material": {key: value}})).unwrap();
            assert_eq!(params::metadata(&family)["material"][key], json!(value));
        }
    }
}

#[test]
fn detail_rows_all_walk_at_an_interior_point() {
    for (key, _, low, high) in FIELDS {
        let from = params::parse(&json!({"material": {key: low}})).unwrap();
        let to = params::parse(&json!({"material": {key: high}})).unwrap();
        let walked = blend::families(&from, &to, 0.25).unwrap();
        assert_eq!(
            params::metadata(&walked)["material"][key],
            json!(low * 0.75 + high * 0.25)
        );
    }
}

#[test]
fn older_material_documents_gain_only_inert_detail_defaults() {
    let mut old = params::metadata(&Preset::Ordinary.parameters());
    for (key, _, _, _) in FIELDS {
        old["material"].as_object_mut().unwrap().remove(key);
    }
    let emitted = params::metadata(&params::parse(&old).unwrap());
    for key in [
        "fissureRed",
        "fissureGreen",
        "fissureBlue",
        "fissureStrength",
        "crestRed",
        "crestGreen",
        "crestBlue",
        "crestStrength",
        "barkMottleScale",
        "barkMottleStrength",
        "cavityStrength",
        "bladeMottleScale",
        "bladeMottleStrength",
        "marginWidth",
        "marginRed",
        "marginGreen",
        "marginBlue",
        "cuticleGloss",
        "skyOcclusionStrength",
        "shootRadius",
        "upperBarkHeight",
        "upperBarkSpan",
        "plateCellScale",
        "plateDome",
        "plateEdgeLift",
        "plateFurrowWidth",
        "plateEdgeShape",
        "plateIdentity",
        "weatheringStrength",
        "weatheringRed",
        "weatheringGreen",
        "weatheringBlue",
        "orientationStrength",
        "orientationRed",
        "orientationGreen",
        "orientationBlue",
        "directionalOcclusion",
        "depthStrength",
        "canopyNormal",
        "lightWrap",
        "diffuseTransmission",
        "leafSheen",
        "crownShade",
        "lichenScale",
        "lichenCoverage",
        "lichenRed",
        "lichenGreen",
        "lichenBlue",
        "lichenStrength",
        "lenticelDensity",
        "lenticelLength",
        "lenticelStrength",
        "lenticelTint",
        "peelCurl",
        "peelRed",
        "peelGreen",
        "peelBlue",
        "barkFibre",
        "exfoliation",
        "peelEarlyRed",
        "peelEarlyGreen",
        "peelEarlyBlue",
        "peelLateRed",
        "peelLateGreen",
        "peelLateBlue",
        "ridgeScale",
        "plateScale",
        "roughnessDetail",
        "veinContrast",
        "transmissionStrength",
    ] {
        assert_eq!(emitted["material"][key], json!(0.0), "{key}");
    }
    // The plates every bark drew before the row shaped them.
    assert_eq!(emitted["material"]["plateStretch"], 3.44);
    let mut stripped = emitted;
    for (key, _, _, _) in FIELDS {
        assert!(stripped["material"]
            .as_object_mut()
            .unwrap()
            .remove(key)
            .is_some());
    }
    assert_json_eq(&stripped, &old);
}

fn brief(v: &serde_json::Value) -> String {
    match v {
        serde_json::Value::Object(m) => format!("<object ({} keys)>", m.len()),
        serde_json::Value::Array(a) => format!("<array ({} items)>", a.len()),
        _ => v.to_string(),
    }
}

fn diff_json(
    left: &serde_json::Value,
    right: &serde_json::Value,
    path: &str,
    out: &mut Vec<String>,
) {
    if out.len() >= 10 || left == right {
        return;
    }
    match (left, right) {
        (serde_json::Value::Object(a), serde_json::Value::Object(b)) => {
            for (k, av) in a {
                let next = format!("{path}/{k}");
                match b.get(k) {
                    Some(bv) => diff_json(av, bv, &next, out),
                    None => out.push(format!("{next}: left={}, right=<missing>", brief(av))),
                }
                if out.len() >= 10 {
                    return;
                }
            }
            for (k, bv) in b {
                if !a.contains_key(k) {
                    out.push(format!("{path}/{k}: left=<missing>, right={}", brief(bv)));
                    if out.len() >= 10 {
                        return;
                    }
                }
            }
        }
        (serde_json::Value::Array(a), serde_json::Value::Array(b)) => {
            for i in 0..a.len().max(b.len()) {
                let next = format!("{path}/{i}");
                match (a.get(i), b.get(i)) {
                    (Some(av), Some(bv)) => diff_json(av, bv, &next, out),
                    (Some(av), None) => {
                        out.push(format!("{next}: left={}, right=<missing>", brief(av)))
                    }
                    (None, Some(bv)) => {
                        out.push(format!("{next}: left=<missing>, right={}", brief(bv)))
                    }
                    (None, None) => {}
                }
                if out.len() >= 10 {
                    return;
                }
            }
        }
        _ => {
            let at = if path.is_empty() { "/" } else { path };
            out.push(format!(
                "{at}: left={}, right={}",
                brief(left),
                brief(right)
            ));
        }
    }
}

fn assert_json_eq(left: &serde_json::Value, right: &serde_json::Value) {
    if left == right {
        return;
    }
    let mut diffs = Vec::new();
    diff_json(left, right, "", &mut diffs);
    panic!("family JSON diverged:\n  {}", diffs.join("\n  "));
}

/// The page sends a family as its wire text and the native still takes the
/// preset whole; both hand the parsed material to the one renderer. So the
/// two paths draw the same young wood exactly when the wire carries it whole.
#[test]
fn every_shipped_young_wood_row_crosses_the_wire_the_page_sends_unchanged() {
    for (_, id, _, _) in params::CATALOGUE.iter().chain(params::IN_WORK) {
        let native = Preset::from_id(id).unwrap().parameters().material;
        let page = params::parse(&params::metadata(
            &Preset::from_id(id).unwrap().parameters(),
        ))
        .unwrap()
        .material;
        assert_eq!(
            [
                page.shoot_red,
                page.shoot_green,
                page.shoot_blue,
                page.shoot_radius
            ],
            [
                native.shoot_red,
                native.shoot_green,
                native.shoot_blue,
                native.shoot_radius
            ],
            "{id}"
        );
    }
    // Only tables with a positive shoot radius give young wood its own colour.
    let young: Vec<_> = params::CATALOGUE
        .iter()
        .chain(params::IN_WORK)
        .filter(|entry| {
            Preset::from_id(entry.1)
                .unwrap()
                .parameters()
                .material
                .shoot_radius
                > 0.0
        })
        .map(|entry| entry.1)
        .collect();
    assert_eq!(
        young,
        [
            "oregon-white-oak",
            "scots-pine",
            "japanese-maple",
            "european-beech",
            "silver-birch",
            "weeping-willow",
            "yoshino-cherry",
            "telperion",
            "laurelin",
        ]
    );
}

/// The canopy rows cross the page's wire as the native still reads them, so
/// the browser and the headless renderer light one crown alike.
#[test]
fn every_shipped_canopy_row_crosses_the_wire_the_page_sends_unchanged() {
    let canopy = |m: telperion_core::material::MaterialParams| {
        [
            m.canopy_normal,
            m.light_wrap,
            m.diffuse_transmission,
            m.leaf_sheen,
            m.crown_shade,
            m.lobe_shade,
        ]
    };
    let mut lit = Vec::new();
    for (_, id, _, _) in params::CATALOGUE.iter().chain(params::IN_WORK) {
        let family = Preset::from_id(id).unwrap().parameters();
        let page = params::parse(&params::metadata(&family)).unwrap().material;
        assert_eq!(canopy(page), canopy(family.material), "{id}");
        if canopy(family.material).iter().any(|&v| v > 0.0) {
            lit.push(*id);
        }
    }
    // All species except the ordinary baseline carry canopy shading rows.
    assert_eq!(
        lit,
        [
            "oregon-white-oak",
            "norway-spruce",
            "scots-pine",
            "japanese-maple",
            "european-beech",
            "silver-birch",
            "weeping-willow",
            "date-palm",
            "telperion",
            "laurelin",
        ]
    );
}
