//! The declared capability vocabulary, and the preset derivation beside it.

use std::collections::BTreeSet;

use telperion_core::capability::{self, Support, DERIVABLE, EXPRESSED, UNEXPRESSED};
use telperion_core::presets::Preset;

/// Every preset a caller can name.
const PRESETS: &[&str] = &[
    "ordinary",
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
];

fn declared() -> Vec<&'static capability::Capability> {
    EXPRESSED.iter().chain(UNEXPRESSED).collect()
}

#[test]
fn every_name_is_declared_once_and_carries_one_line_of_meaning() {
    let mut seen = BTreeSet::new();
    for entry in declared() {
        assert!(
            seen.insert(entry.name),
            "{} is declared twice; a name belongs to one list once",
            entry.name
        );
        assert!(
            !entry.name.is_empty() && !entry.meaning.is_empty(),
            "{} has no meaning written beside it",
            entry.name
        );
        assert!(
            !entry.meaning.contains('\n'),
            "{}'s meaning is more than one line",
            entry.name
        );
        assert!(
            entry
                .name
                .chars()
                .all(|c| c.is_ascii_lowercase() || c == '-'),
            "{} is not in the register the other names are written in",
            entry.name
        );
    }
}

#[test]
fn the_thirteen_names_the_derivation_produces_are_all_in_the_vocabulary() {
    assert_eq!(DERIVABLE.len(), 13);
    for name in DERIVABLE {
        assert_eq!(
            capability::support(name),
            Support::Expressed,
            "{name} is a name the derivation produces, so the generator expresses it"
        );
    }
}

#[test]
fn the_derivation_produces_no_name_the_vocabulary_does_not_carry() {
    let mut produced = BTreeSet::new();
    for id in PRESETS {
        let preset = Preset::from_id(id).unwrap();
        for name in capability::derived(preset) {
            assert!(
                DERIVABLE.contains(&name),
                "{id} derives {name}, which is outside the derivable set"
            );
            produced.insert(name);
        }
    }
    let derivable: BTreeSet<&str> = DERIVABLE.iter().copied().collect();
    assert_eq!(
        produced, derivable,
        "the presets between them produce every derivable name"
    );
}

/// The shipped presets' own value tables, as they read today. A value move
/// that changes one of these lines changes what the preset claims to draw.
#[test]
fn the_shipped_presets_derive_what_they_derive_today() {
    let derived = |id: &str| capability::derived(Preset::from_id(id).unwrap());
    assert_eq!(
        derived("oregon-white-oak"),
        ["woody-axes", "lobed-blade", "alternate-petiole"]
    );
    assert_eq!(
        derived("norway-spruce"),
        [
            "woody-axes",
            "four-sided-needle",
            "radial-peg",
            "tiered-secondary"
        ]
    );
    assert_eq!(
        derived("european-beech"),
        ["woody-axes", "alternate-petiole", "tiered-secondary"]
    );
    assert_eq!(
        derived("silver-birch"),
        ["woody-axes", "alternate-petiole", "tiered-secondary"]
    );
}

#[test]
fn the_date_palms_recorded_needs_read_as_five_met_and_one_absent() {
    // The list `.flow/evidence/date-palm/pipeline/manifest.json` recorded on
    // 2026-09-19, which the gate then read as six missing capabilities. The
    // rosette and the frond are drawn from fn-109 on and the trunk organs from
    // fn-110, so the gate halts on the infructescence alone.
    for name in [
        "woody-axes",
        "apical-rosette",
        "pinnate-frond",
        "acanthophyll",
        "persistent-leaf-base",
    ] {
        assert_eq!(capability::support(name), Support::Expressed, "{name}");
    }
    assert_eq!(capability::support("infructescence"), Support::Absent);
}

/// The palm's own value table is what produces the two names the gate reads,
/// and the grouping it draws is the compound leaf the vocabulary already had a
/// word for.
#[test]
fn the_palms_table_produces_the_crown_the_compound_leaf_the_trunk_organs_and_the_skirt() {
    let derived = capability::derived(Preset::from_id("date-palm").unwrap());
    for name in [
        "apical-rosette",
        "pinnate-frond",
        "pinnate-compound",
        "persistent-leaf-base",
        "acanthophyll",
        "dead-frond-skirt",
    ] {
        assert!(
            derived.contains(&name),
            "the date palm derives {name}: {derived:?}"
        );
    }
}

#[test]
fn a_name_nobody_has_declared_is_unrecognised() {
    assert_eq!(capability::support("woody-axe"), Support::Unrecognised);
    assert_eq!(capability::support(""), Support::Unrecognised);
}

/// Every capability required by the former species packets remains recognised,
/// whether expressed or absent.
#[test]
fn the_catalogue_requires_no_name_the_vocabulary_lacks() {
    for name in [
        "alternate-petiole",
        "entire-blade",
        "four-sided-needle",
        "lobed-blade",
        "opposite-attachment",
        "pendulous-laterals",
        "pinnate-compound",
        "radial-peg",
        "tiered-secondary",
        "woody-axes",
    ] {
        assert_ne!(capability::support(name), Support::Unrecognised, "{name}");
    }
}

#[test]
fn the_version_is_a_digest_of_the_declared_names() {
    let version = capability::version();
    assert!(
        version.starts_with('v') && version.len() == 17,
        "the version reads as a digest: {version}"
    );
    assert_eq!(version, capability::version(), "and it is stable");
}

#[test]
fn the_printed_vocabulary_carries_the_version_and_every_declared_name() {
    let printed = capability::vocabulary();
    assert_eq!(printed["vocabulary_version"], capability::version());
    for (key, list) in [("expressed", EXPRESSED), ("unexpressed", UNEXPRESSED)] {
        let entries = printed[key].as_array().expect("a list of entries");
        assert_eq!(entries.len(), list.len(), "{key} is printed whole");
        for (entry, declared) in entries.iter().zip(list) {
            assert_eq!(entry["name"], declared.name);
            assert_eq!(entry["meaning"], declared.meaning);
        }
    }
}

#[test]
fn opposite_attachment_is_expressed_and_not_unexpressed() {
    assert_eq!(
        capability::support("opposite-attachment"),
        Support::Expressed
    );
    assert!(EXPRESSED.iter().any(|c| c.name == "opposite-attachment"));
    assert!(!UNEXPRESSED.iter().any(|c| c.name == "opposite-attachment"));
}

#[test]
fn cambial_parenchyma_is_expressed() {
    assert_eq!(
        capability::support("cambial-parenchyma"),
        Support::Expressed
    );
}

#[test]
fn basal_reiteration_is_expressed() {
    assert_eq!(capability::support("basal-reiteration"), Support::Expressed);
}

#[test]
fn umbellate_crown_release_is_expressed() {
    assert_eq!(
        capability::support("umbellate-crown-release"),
        Support::Expressed
    );
}
