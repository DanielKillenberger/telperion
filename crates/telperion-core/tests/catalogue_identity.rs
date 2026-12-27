//! The parameter catalogue changes how rows are declared, never what a family
//! is. Four digests hold that, each over the text of what it reads:
//!
//! - the family: every shipped and in-work preset as its table builds it and
//!   as its identity serves it;
//! - the walk: walks between the presets at points inside the walk;
//! - the overrides: families whose growth overrides are stated on one side,
//!   both or neither, read and written through the wire;
//! - the refusals: what the wire and `Family::validate` answer for a value off
//!   every row's rail, so every refusal the family's own check makes is pinned.
//!
//! A digest that moves means a change moved a value, a walk, an override or a
//! refusal. A re-pin names its spec and what moved in its commit; the history
//! is `git log -- crates/telperion-core/tests/catalogue_identity.rs`.
mod pins;
use telperion_core::{blend, params, presets::Preset, Family};

const PRESETS: [Preset; 12] = [
    Preset::Ordinary,
    Preset::OregonWhiteOak,
    Preset::NorwaySpruce,
    Preset::ScotsPine,
    Preset::JapaneseMaple,
    Preset::EuropeanBeech,
    Preset::SilverBirch,
    Preset::WeepingWillow,
    Preset::DatePalm,
    Preset::YoshinoCherry,
    Preset::Telperion,
    Preset::Laurelin,
];

/// FNV-1a over the text, enough to tell two runs of the same code apart.
fn digest(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    })
}

fn family(text: &mut String, f: &Family) {
    text.push_str(&format!("{f:?}\n"));
}

#[test]
fn every_preset_is_the_family_it_was() {
    let mut text = String::new();
    for preset in PRESETS {
        family(&mut text, &preset.parameters());
    }
    for (_, id, _, _) in params::CATALOGUE.iter().chain(params::IN_WORK) {
        text.push_str(&format!("{id}: {:?}\n", params::by_identity(id)));
    }
    pins::hold([(
        "the family".to_owned(),
        // fn-328 moved the oak's and spruce's coarse rows; fn-349 replaced
        // the upkeep row with the inverse height; fn-354 gave the Two Trees
        // the beech's, renamed the pipe the primary radius, added the
        // sapwood rows and deleted the pipe model's, then set every age's
        // sag to its wood's 4ρg/E; fn-354 R5 gave the spruce, the birch and
        // the ordinary tree their leaf years; the birch's sapwood 4.6; R7
        // gave every age a shade table and the beech its full-light tables;
        // task 7 gave the ordinary tree a leaf of 15.7 cm² and the beech's
        // short shoot a life of twelve years. fn-367 deleted `/fidelity` and
        // the oak's, spruce's and birch's coarse rows. fn-371 gave the
        // ordinary tree the leaf of its drawn blade, 44.245 cm².
        // fn-351 (OAK-SAPWOOD-BY-SIZE.md) added the four rows that state
        // the sapwood rows at two tree heights, in every family at their
        // neutral 1, 1, 0, 0, and gave the oak Phillips's two plots and
        // Hollstein's two classes.
        // fn-383 (Rung 2A) calibrated real-species materials; fn-384 (Rung 2B)
        // added the 64 continuous closed-loop `/traits/wood/*` and `/traits/form/*`
        // rows across all presets; fn-387 calibrated `norway-spruce.values`
        // against Picea abies literature (`OSU-SPRUCE`/`NCSU-SPRUCE`, 3/3 pass);
        // 0.2.0 cleanup deleted `telperion-space` and all `/space/*` rows.
        // fn-232 adds the thirteen draw-only /supernatural/light rows.
        // Two Trees redesign adds three rows and recalibrates both legends.
        // Root calibration appends wires 449–455 across the catalogue.
        // height-bark-maturation-and-shoot-radius appends wires 456–457 and widens shootRadius to 2.0 m.
        // petal-tip-notch-morphology appends wire 458 (/bloom/petalNotch).
        // crown-maturation-and-self-pruning appends /traits/form/apicalRelax at wire 459.
        // species-scots-pine, species-japanese-maple, species-weeping-willow, species-yoshino-cherry (12 presets).
        // decurrent-crown-apical-relax appends /traits/form/{apicalRelaxHeightM,sympodialOrderDecay,crownClearStrength} at wires 463-465.
        // oak-crown-botanical-silhouette tunes OregonWhiteOak form/canopy rows using wires 463-465.
        // scale-conifer-sprays appends /element/scaleAppress (466) and /canopy/sprayFlatten (467).
        // palmate-compound-and-fan-fronds appends /canopy/{leafletFanSpread,leafletFanArc,leafletTaper} at wires 468-470.
        // opposite-attachment appends /traits/form/oppositeBranching (wire 471) and /canopy/oppositeLeaves (wire 472).
        // cambial-storage-parenchyma appends /traits/wood/{storageParenchyma,storageFocus} at wires 473-474.
        // basitony-multistem appends /traits/form/basitony at wire 475.
        // retire-80-dead-legacy-rows retires 75 dead legacy rows (476 -> 401), keeps 5 live /skeleton/bias/supernatural rows, compacts wires 0..400.
        // umbellate-crown-release appends /traits/form/crownArrest at wire 401 (402 total rows).
        // per-leaf-form-color-variation appends the material rows at wires 402–403.
        // organic-cambial-fluting retires /surface/{lobes,lobeDepth,twistRate} (wires 13-15),
        // appends /surface/{cambialFluting,spiralGrain} (wires 404-405), and updates Laurelin & Telperion.
        // branch-tip-terminal-rosettes adds the default-zero canopy row at wire 406.
        // bipinnate-secondary-rachises adds /canopy/pinnaContinuation at wire 407.
        // Botanical fruit maturation appends wires 408–416.
        // bark-exfoliation-fruit-integration adds seven dormant material rows at 417–423.
        // The corolla adds three zero-valued bloom parameters on wires 424–426.
        // adventitious-aerial-roots adds three defaulted rows on wires 427–429.
        // basalStoolSpread appends wire 430. Margin roll and leaf back pubescence append 431–432.
        // Subshrub establishment adds dormant basalBudRelease and basalDecumbency on 433–434.
        // Rosemary adds axillary flush, tuft, shedding and two bloom shares on 435–439.
        // Wires 440–442 add three zero defaults. Tip sharpness now starts at 0.02.
        // Integrated shoot-law retunes.
        // Annual clock and anthocyanin on wires 443–447.
        // Photorealistic deep-furrow bark spec added 4 continuous `/material/innerBark*` rows
        // and calibrated `scots-pine` and `oregon-white-oak` lower-bole bark parameters.
        // Cherry flowers appends /bloom/{lateralFlowering,pedicelWidth,pedicelVariation,spreadVariation}
        // at wires 452-455 and moves the Yoshino's flowers and the Two Trees' stalk width.
        // Flower stalks append /material/{stalk,cup}{Red,Green,Blue} and stalkShare at wires 456-462.
        // Bark relief: the oak's depthStrength goes from 0.5375 to 1.
        // a-fan-palm-s-leaf-is-one-blade adds /canopy/leafletJoin at wire 463.
        // Moss on bark appends /material/barkMoss at wire 464, and the date palm sets it to 0.
        // A forking flower stalk appends /bloom/stalkBranching at wire 465, zero in every preset.
        // a-grown-tree-s-leaves-sit-the-way-its-species-says retires /canopy/divergence and sets
        // the spruce's lean.
        // the-norway-spruce-preset-is-the-one-the-owner-accepted moves twenty-one spruce rows.
        // a-norway-spruce-is-as-full-as-a-healthy-one-in-the-open moves seven spruce rows.
        // The bark's plateStretch and barkFibre, and the pine's and the willow's bark, join it (#437, #453).
        13_152_834_169_825_431_211,
        digest(&text),
    )]);
}

/// Families with optional supernatural overrides stated on neither side, one or both.
fn overridden() -> Vec<Family> {
    let mut stated = Preset::OregonWhiteOak.parameters();
    stated.supernatural.canopy.size = Some(1.6);
    stated.supernatural.bloom.florets = Some(4.0);
    let mut half = Preset::NorwaySpruce.parameters();
    half.supernatural.canopy.size = Some(1.2);
    vec![stated, half, Preset::SilverBirch.parameters()]
}

#[test]
fn every_walk_is_the_walk_it_was() {
    let mut text = String::new();
    let mut ends: Vec<Family> = PRESETS.iter().map(|p| p.parameters()).collect();
    ends.extend(overridden());
    // Every pair's walk at once (fn-271), its lines in the pairs' order.
    let lines: Vec<String> = std::thread::scope(|scope| {
        let pairs: Vec<_> = ends
            .iter()
            .enumerate()
            .flat_map(|(i, a)| ends[i + 1..].iter().map(move |b| (a, b)))
            .map(|(a, b)| {
                scope.spawn(move || {
                    [0.0, 0.13, 0.5, 0.731, 1.0]
                        .map(|t| format!("{:?}\n", blend::families(a, b, t)))
                        .concat()
                })
            })
            .collect();
        pairs.into_iter().map(|pair| pair.join().unwrap()).collect()
    });
    for line in lines {
        text.push_str(&line);
    }
    // Re-pinned by fn-308 (host ruling 4, 2026-10-22): between the ends
    // each engine species is read at the frame's age, so every row of an
    // age one end never reaches is the other's, each lifespan is clamped
    // at the age and an unreached end takes the leaving end's exits. Was
    // 18_002_361_237_904_030_670; measured 14_357_345_262_323_445_191.
    // fn-326 adds `fidelity` and the coarse rows: the family's four digests move
    // by those rows and their refusals, measured 12_053_129_307_611_014_394.
    // fn-328 moved the oak's and spruce's coarse rows, measured
    // 3_687_963_222_161_500_942.
    pins::hold([(
        "the walks".to_owned(),
        // fn-349 replaced the upkeep row with the inverse height; fn-354
        // gave the Two Trees the beech's, then renamed the pipe the primary
        // radius, added the sapwood rows and deleted the pipe model's, and
        // set every age's sag to its wood's 4ρg/E; R5 gave the spruce, the
        // birch and the ordinary tree their leaf years; the birch's sapwood
        // 4.6; R7 gave every age a shade table and the beech its full-light
        // tables; task 7 gave the ordinary tree a leaf of 15.7 cm² and the
        // beech's short shoot a life of twelve years. fn-367 deleted
        // `/fidelity` and the coarse rows, which every walk carried. fn-371
        // gave the ordinary tree the leaf of its drawn blade, 44.245 cm².
        // fn-351 (OAK-SAPWOOD-BY-SIZE.md) added the four rows that state
        // the sapwood rows at two tree heights, in every family at their
        // neutral 1, 1, 0, 0, and gave the oak Phillips's two plots and
        // Hollstein's two classes.
        // fn-383/fn-384: calibrated materials + 64 closed-loop `/traits/*` rows;
        // fn-387: Picea abies calibration in `norway-spruce.values`;
        // 0.2.0 cleanup deleted `telperion-space` and all `/space/*` rows.
        // fn-232 adds the thirteen draw-only /supernatural/light rows.
        // Two Trees redesign adds three rows and recalibrates both legends.
        // Root calibration appends wires 449–455 across the catalogue.
        // height-bark-maturation-and-shoot-radius appends wires 456–457 and widens shootRadius to 2.0 m.
        // petal-tip-notch-morphology appends wire 458 (/bloom/petalNotch).
        // crown-maturation-and-self-pruning appends /traits/form/apicalRelax at wire 459.
        // species-scots-pine, species-japanese-maple, species-weeping-willow, species-yoshino-cherry (12 presets).
        // decurrent-crown-apical-relax appends /traits/form/{apicalRelaxHeightM,sympodialOrderDecay,crownClearStrength} at wires 463-465.
        // oak-crown-botanical-silhouette tunes OregonWhiteOak form/canopy rows using wires 463-465.
        // scale-conifer-sprays appends /element/scaleAppress (466) and /canopy/sprayFlatten (467).
        // palmate-compound-and-fan-fronds appends /canopy/{leafletFanSpread,leafletFanArc,leafletTaper} at wires 468-470.
        // opposite-attachment appends /traits/form/oppositeBranching (wire 471) and /canopy/oppositeLeaves (wire 472).
        // cambial-storage-parenchyma appends /traits/wood/{storageParenchyma,storageFocus} at wires 473-474.
        // basitony-multistem appends /traits/form/basitony at wire 475.
        // retire-80-dead-legacy-rows retires 75 dead legacy rows (476 -> 401).
        // umbellate-crown-release appends /traits/form/crownArrest at wire 401.
        // per-leaf-form-color-variation appends the material rows at wires 402–403.
        // organic-cambial-fluting retires /surface/{lobes,lobeDepth,twistRate} (wires 13-15),
        // appends /surface/{cambialFluting,spiralGrain} (wires 404-405), and updates Laurelin & Telperion.
        // branch-tip-terminal-rosettes adds the default-zero canopy row at wire 406.
        // bipinnate-secondary-rachises adds /canopy/pinnaContinuation at wire 407.
        // Botanical fruit maturation appends wires 408–416.
        // bark-exfoliation-fruit-integration adds seven dormant material rows at 417–423.
        // The corolla adds three zero-valued bloom parameters on wires 424–426.
        // adventitious-aerial-roots adds three defaulted rows on wires 427–429.
        // basalStoolSpread appends wire 430. Margin roll and leaf back pubescence append 431–432.
        // Subshrub establishment adds dormant basalBudRelease and basalDecumbency on 433–434.
        // Rosemary adds axillary flush, tuft, shedding and two bloom shares on 435–439.
        // Wires 440–442 add three zero defaults. Tip sharpness now starts at 0.02.
        // Integrated shoot-law retunes.
        // Annual clock and anthocyanin on wires 443–447.
        // Cherry flowers appends /bloom/{lateralFlowering,pedicelWidth,pedicelVariation,spreadVariation}
        // at wires 452-455 and moves the Yoshino's and the Two Trees' ends.
        // Flower stalks append /material/{stalk,cup}{Red,Green,Blue} and stalkShare at wires 456-462.
        // Bark relief: the oak's depthStrength goes from 0.5375 to 1.
        // a-fan-palm-s-leaf-is-one-blade adds /canopy/leafletJoin at wire 463.
        // Moss on bark appends /material/barkMoss at wire 464, and the date palm sets it to 0.
        // A forking flower stalk appends /bloom/stalkBranching at wire 465, zero in every preset.
        // a-grown-tree-s-leaves-sit-the-way-its-species-says retires /canopy/divergence and sets
        // the spruce's lean.
        // the-norway-spruce-preset-is-the-one-the-owner-accepted moves twenty-one spruce rows.
        // a-norway-spruce-is-as-full-as-a-healthy-one-in-the-open moves seven spruce rows.
        // The bark's plateStretch and barkFibre, and the pine's and the willow's bark, join it (#437, #453).
        17_610_929_726_098_720_891,
        digest(&text),
    )]);
}

#[test]
fn every_override_reads_and_writes_as_it_did() {
    let mut text = String::new();
    for f in overridden() {
        let wire = params::metadata(&f);
        text.push_str(&format!("{wire}\n{:?}\n", params::parse(&wire)));
    }
    let mut none = params::metadata(&Preset::DatePalm.parameters());
    none["supernatural"]["canopy"]["size"] = serde_json::Value::Null;
    none["supernatural"]["bloom"]["florets"] = serde_json::Value::Null;
    text.push_str(&format!("{none}\n{:?}\n", params::parse(&none)));
    pins::hold([(
        "the overrides".to_owned(),
        // fn-328 moved the oak's and spruce's coarse rows; fn-349 replaced
        // the upkeep row with the inverse height; fn-354 renamed the
        // supernatural pipe the primary radius and deleted the coarse pipe,
        // and set every age's sag to its wood's 4ρg/E; R5 gave the spruce
        // and the birch their leaf years; the birch's sapwood 4.6; R7 gave
        // every age a shade table. fn-367 deleted `/fidelity` from the wire
        // and the coarse rows.
        // fn-351 (OAK-SAPWOOD-BY-SIZE.md) added the four rows that state
        // the sapwood rows at two tree heights, in every family at their
        // neutral 1, 1, 0, 0, and gave the oak Phillips's two plots and
        // Hollstein's two classes.
        // fn-383/fn-384: calibrated materials + 64 closed-loop `/traits/*` rows;
        // fn-387: Picea abies calibration in `norway-spruce.values`;
        // 0.2.0 cleanup deleted `telperion-space` and all `/space/*` rows.
        // fn-232 adds the thirteen draw-only /supernatural/light rows.
        // Two Trees redesign adds three rows and recalibrates both legends.
        // Root calibration appends wires 449–455 across the catalogue.
        // height-bark-maturation-and-shoot-radius appends wires 456–457 and widens shootRadius to 2.0 m.
        // petal-tip-notch-morphology appends wire 458 (/bloom/petalNotch).
        // crown-maturation-and-self-pruning appends /traits/form/apicalRelax at wire 459.
        // decurrent-crown-apical-relax appends /traits/form/{apicalRelaxHeightM,sympodialOrderDecay,crownClearStrength} at wires 463-465.
        // oak-crown-botanical-silhouette tunes OregonWhiteOak form/canopy rows using wires 463-465.
        // scale-conifer-sprays appends /element/scaleAppress (466) and /canopy/sprayFlatten (467).
        // palmate-compound-and-fan-fronds appends /canopy/{leafletFanSpread,leafletFanArc,leafletTaper} at wires 468-470.
        // opposite-attachment appends /traits/form/oppositeBranching (wire 471) and /canopy/oppositeLeaves (wire 472).
        // cambial-storage-parenchyma appends /traits/wood/{storageParenchyma,storageFocus} at wires 473-474.
        // basitony-multistem appends /traits/form/basitony at wire 475.
        // retire-80-dead-legacy-rows retires 75 dead legacy rows (476 -> 401) and tests supernatural optional overrides.
        // umbellate-crown-release appends /traits/form/crownArrest at wire 401.
        // per-leaf-form-color-variation appends the material rows at wires 402–403.
        // organic-cambial-fluting retires /surface/{lobes,lobeDepth,twistRate} (wires 13-15)
        // and appends /surface/{cambialFluting,spiralGrain} (wires 404-405).
        // branch-tip-terminal-rosettes adds the default-zero canopy row at wire 406.
        // bipinnate-secondary-rachises adds /canopy/pinnaContinuation at wire 407.
        // Botanical fruit maturation appends wires 408–416.
        // bark-exfoliation-fruit-integration adds seven dormant material rows at 417–423.
        // The corolla adds three zero-valued bloom parameters on wires 424–426.
        // adventitious-aerial-roots adds three defaulted rows on wires 427–429.
        // basalStoolSpread appends wire 430. Margin roll and leaf back pubescence append 431–432.
        // Subshrub establishment adds dormant basalBudRelease and basalDecumbency on 433–434.
        // Rosemary adds axillary flush, tuft, shedding and two bloom shares on 435–439.
        // Wires 440–442 add three zero defaults. Tip sharpness now starts at 0.02.
        // Integrated shoot-law retunes.
        // Annual clock and anthocyanin on wires 443–447.
        // Cherry flowers appends /bloom/{lateralFlowering,pedicelWidth,pedicelVariation,spreadVariation}
        // at wires 452-455.
        // Flower stalks append /material/{stalk,cup}{Red,Green,Blue} and stalkShare at wires 456-462.
        // Bark relief: the oak's depthStrength goes from 0.5375 to 1.
        // a-fan-palm-s-leaf-is-one-blade adds /canopy/leafletJoin at wire 463.
        // Moss on bark appends /material/barkMoss at wire 464, and the date palm sets it to 0.
        // A forking flower stalk appends /bloom/stalkBranching at wire 465, zero in every preset.
        // a-grown-tree-s-leaves-sit-the-way-its-species-says retires /canopy/divergence and sets
        // the spruce's lean.
        // the-norway-spruce-preset-is-the-one-the-owner-accepted moves twenty-one spruce rows.
        // a-norway-spruce-is-as-full-as-a-healthy-one-in-the-open moves seven spruce rows.
        // The bark's plateStretch and barkFibre, and the pine's and the willow's bark, join it (#437, #453).
        9_703_297_450_250_556_927,
        digest(&text),
    )]);
}

/// Every numeric leaf of the wire, as a JSON pointer.
fn leaves(value: &serde_json::Value, at: String, out: &mut Vec<String>) {
    match value {
        serde_json::Value::Object(map) => {
            for (key, child) in map {
                leaves(child, format!("{at}/{key}"), out);
            }
        }
        _ => out.push(at),
    }
}

/// What the wire and the family's own check answer for one row set to one
/// value, and for a second row set with it.
fn answer(base: &serde_json::Value, rows: &[(&str, serde_json::Value)]) -> String {
    let mut wire = base.clone();
    for (row, value) in rows {
        *wire.pointer_mut(row).unwrap() = value.clone();
    }
    match params::parse(&wire) {
        Ok(f) => format!("{:?}", f.validate()),
        Err(error) => format!("parse {error:?}"),
    }
}

#[test]
fn every_refusal_is_the_refusal_it_was() {
    let base = params::metadata(&Family::default());
    let mut rows = Vec::new();
    leaves(&base, String::new(), &mut rows);
    let values: [serde_json::Value; 7] = [
        serde_json::json!(-1e9),
        serde_json::json!(-1),
        serde_json::json!(0),
        serde_json::json!(0.5),
        serde_json::json!(3),
        serde_json::json!(1e9),
        serde_json::json!(true),
    ];
    let mut text = String::new();
    for (i, row) in rows.iter().enumerate() {
        for value in &values {
            text.push_str(&format!(
                "{row}={value}: {}\n",
                answer(&base, &[(row, value.clone())])
            ));
        }
        // A second row off its rail with it: the first refusal must stay first.
        let other = &rows[(i * 7 + 3) % rows.len()];
        let pair = [
            (row.as_str(), values[5].clone()),
            (other.as_str(), values[0].clone()),
        ];
        text.push_str(&format!("{row}+{other}: {}\n", answer(&base, &pair)));
    }
    pins::hold([(
        "the refusals".to_owned(),
        // fn-354 renamed the pipe the primary radius, added the sapwood
        // rows' refusals and deleted the pipe model's. fn-367 deleted
        // `/fidelity` and its refusal. fn-384 added the 64 `/traits/*` rows
        // and their bounds refusals.
        // fn-232 adds the thirteen draw-only /supernatural/light rows.
        // Two Trees redesign adds three rows and recalibrates both legends.
        // Root calibration appends wires 449–455 across the catalogue.
        // height-bark-maturation-and-shoot-radius appends wires 456–457 and widens shootRadius to 2.0 m.
        // petal-tip-notch-morphology appends wire 458 (/bloom/petalNotch).
        // crown-maturation-and-self-pruning appends /traits/form/apicalRelax at wire 459.
        // decurrent-crown-apical-relax appends /traits/form/{apicalRelaxHeightM,sympodialOrderDecay,crownClearStrength} at wires 463-465.
        // scale-conifer-sprays appends /element/scaleAppress (466) and /canopy/sprayFlatten (467).
        // palmate-compound-and-fan-fronds appends /canopy/{leafletFanSpread,leafletFanArc,leafletTaper} at wires 468-470.
        // opposite-attachment appends /traits/form/oppositeBranching (wire 471) and /canopy/oppositeLeaves (wire 472).
        // cambial-storage-parenchyma appends /traits/wood/{storageParenchyma,storageFocus} at wires 473-474.
        // basitony-multistem appends /traits/form/basitony at wire 475.
        // retire-80-dead-legacy-rows retires 75 dead legacy rows (476 -> 401).
        // umbellate-crown-release appends /traits/form/crownArrest at wire 401.
        // per-leaf-form-color-variation appends the material rows at wires 402–403.
        // organic-cambial-fluting retires /surface/{lobes,lobeDepth,twistRate} (wires 13-15)
        // and appends /surface/{cambialFluting,spiralGrain} (wires 404-405).
        // branch-tip-terminal-rosettes adds the default-zero canopy row at wire 406.
        // bipinnate-secondary-rachises adds /canopy/pinnaContinuation at wire 407.
        // Botanical fruit maturation appends wires 408–416.
        // bark-exfoliation-fruit-integration adds seven dormant material rows at 417–423.
        // The corolla adds three zero-valued bloom parameters on wires 424–426.
        // adventitious-aerial-roots adds three defaulted rows on wires 427–429.
        // basalStoolSpread appends wire 430. Margin roll and leaf back pubescence append 431–432.
        // Subshrub establishment adds dormant basalBudRelease and basalDecumbency on 433–434.
        // Rosemary adds axillary flush, tuft, shedding and two bloom shares on 435–439.
        // Wires 440–442 add three zero defaults. Tip sharpness now starts at 0.02.
        // Annual clock and anthocyanin on wires 443–447.
        // The wire now rejects invalid bloom and annual rows before growth, even without flowers.
        // Cherry flowers appends /bloom/{lateralFlowering,pedicelWidth,pedicelVariation,spreadVariation}
        // at wires 452-455.
        // Flower stalks append /material/{stalk,cup}{Red,Green,Blue} and stalkShare at wires 456-462.
        // a-fan-palm-s-leaf-is-one-blade adds /canopy/leafletJoin at wire 463.
        // Moss on bark appends /material/barkMoss at wire 464, and the date palm sets it to 0.
        // A forking flower stalk appends /bloom/stalkBranching at wire 465, zero in every preset,
        // and the florets a cluster have no highest count.
        // a-grown-tree-s-leaves-sit-the-way-its-species-says retires /canopy/divergence and sets
        // the spruce's lean.
        13_210_634_879_094_183_456,
        digest(&text),
    )]);
}

/// fn-297 R6: a rosette's divergence is one turn either way. -360 and 360
/// are admitted; a thousandth of a degree past either, and a value that is
/// not finite, are refused by name.
#[test]
fn a_rosette_divergence_is_one_turn() {
    let base = params::metadata(&Family::default());
    let row = "/canopy/rosetteDivergence";
    for turn in [-360.0, 360.0] {
        assert_eq!(answer(&base, &[(row, serde_json::json!(turn))]), "Ok(())");
    }
    for past in [-360.001, 360.001] {
        let refused = answer(&base, &[(row, serde_json::json!(past))]);
        assert!(refused.contains("rosette divergence"), "{past}: {refused}");
    }
    for bad in [f64::NAN, f64::INFINITY] {
        let mut f = Family::default();
        f.canopy.rosette_divergence = bad;
        let refused = format!("{:?}", f.validate());
        assert!(refused.contains("rosette divergence"), "{bad}: {refused}");
    }
}

#[test]
fn scots_pine_has_a_stable_botanical_identity() {
    let pine = Preset::from_id("scots-pine").unwrap();
    assert_eq!(pine, Preset::ScotsPine);
    assert_eq!(pine.profile_id(), Some("scots-pine"));
    assert!(params::CATALOGUE.contains(&(9, "scots-pine", "Scots pine", "Pinus sylvestris")));
}

#[test]
fn japanese_maple_has_a_stable_botanical_identity() {
    let maple = Preset::from_id("japanese-maple").unwrap();
    assert_eq!(maple, Preset::JapaneseMaple);
    assert_eq!(maple.profile_id(), Some("japanese-maple"));
    assert!(params::CATALOGUE.contains(&(11, "japanese-maple", "Japanese maple", "Acer palmatum")));
}

#[test]
fn weeping_willow_has_a_stable_botanical_identity() {
    let willow = Preset::from_id("weeping-willow").unwrap();
    assert_eq!(willow, Preset::WeepingWillow);
    assert_eq!(willow.profile_id(), Some("weeping-willow"));
    assert!(params::CATALOGUE.contains(&(
        10,
        "weeping-willow",
        "Weeping willow",
        "Salix babylonica"
    )));
}
