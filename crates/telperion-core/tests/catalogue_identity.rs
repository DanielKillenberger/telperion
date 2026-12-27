//! What the wire answers for a family: it reads what it wrote, refuses what is
//! off a row's rail, and knows each species by its identity.
use telperion_core::{params, presets::Preset, Family};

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
fn every_family_reads_back_as_it_was_written() {
    let shipped = params::CATALOGUE.iter().chain(params::IN_WORK);
    let shipped = shipped.map(|(_, id, ..)| Preset::from_id(id).unwrap().parameters());
    for f in shipped.chain(overridden()) {
        let read = params::parse(&params::metadata(&f)).unwrap();
        assert_eq!(format!("{read:?}"), format!("{f:?}"));
    }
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

/// Whatever number a row is set to, alone or with another, the answer is a
/// family or a refusal by name, never a panic; a word is always refused.
#[test]
fn every_row_off_its_rail_is_answered() {
    let base = params::metadata(&Family::default());
    let mut rows = Vec::new();
    leaves(&base, String::new(), &mut rows);
    for (i, row) in rows.iter().enumerate() {
        for value in [-1e9, -1., 0., 0.5, 3., 1e9] {
            answer(&base, &[(row, value.into())]);
        }
        let other = &rows[(i * 7 + 3) % rows.len()];
        answer(&base, &[(row, 1e9.into()), (other, (-1e9).into())]);
        let word = answer(&base, &[(row, "word".into())]);
        assert!(word.starts_with("parse "), "{row}: {word}");
    }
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
