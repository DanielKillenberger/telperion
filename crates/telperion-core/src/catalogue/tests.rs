use super::{check::GROUP_LIMIT, entries, entry, Dial, Growth, Kind, Stage};
use crate::{presets::Preset, Family};
use std::collections::BTreeMap;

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

#[test]
fn every_wire_row_has_one_entry() {
    let paths: Vec<_> = entries().map(|e| e.path()).collect();
    assert_eq!(paths.len(), 524);
    let mut seen = std::collections::BTreeSet::new();
    for path in &paths {
        assert!(seen.insert(*path), "{path} is declared twice");
        let key = path.rsplit('/').next().unwrap();
        assert!(
            key.chars().next().is_some_and(|c| c.is_ascii_lowercase()) && !key.contains('_'),
            "{path}: a wire key is camelCase"
        );
    }
}

#[test]
fn every_site_judges_its_rows_in_one_order() {
    // Rank is per site and per group: two rows of one group on one site never
    // share a rank, and a site's ranks run from zero without a gap.
    let mut ranks: BTreeMap<(String, String), Vec<u8>> = BTreeMap::new();
    for e in entries() {
        if let Some(c) = e.info().check {
            let group = e.path().rsplit_once('/').unwrap().0.to_owned();
            ranks
                .entry((group, format!("{:?}", c.site)))
                .or_default()
                .push(c.rank);
        }
    }
    for ((group, site), mut r) in ranks {
        r.sort_unstable();
        let first = r[0];
        let expected: Vec<u8> = (first..first + r.len() as u8).collect();
        assert_eq!(r, expected, "{group} on {site}: ranks {r:?}");
    }
}

#[test]
fn every_group_fits_the_check() {
    let mut groups: BTreeMap<&str, usize> = BTreeMap::new();
    for e in entries() {
        *groups
            .entry(e.path().rsplit_once('/').unwrap().0)
            .or_default() += 1;
    }
    assert!(groups.values().all(|&n| n <= GROUP_LIMIT), "{groups:?}");
}

#[test]
fn every_checked_row_admits_every_preset() {
    for preset in PRESETS {
        let f = preset.parameters();
        for e in entries().filter(|e| e.info().check.is_some()) {
            if let Some(v) = e.get(&f).number() {
                assert!(e.info().bounds.admits(v), "{preset:?}: {} = {v}", e.path());
            }
        }
    }
}

#[test]
fn every_dial_steps_inside_its_row() {
    let mut ids = std::collections::BTreeSet::new();
    for e in entries() {
        let info = e.info();
        let Dial::Tuned(t) = info.dial else { continue };
        assert!(ids.insert(t.id), "dial id {} is used twice", t.id);
        assert!(
            !info.deprecated,
            "{}: a deprecated row offers a dial",
            e.path()
        );
        let [low, high] = t.window.unwrap_or([info.bounds.low, info.bounds.high]);
        assert!(
            low < high && high.is_finite(),
            "{}: window [{low}, {high}]",
            e.path()
        );
        // The pilot's `leaves` window is pinned by the hash its calibrated
        // manifests were qualified against, and runs past the eight leaves a
        // cluster may carry; the generator refuses a step above eight.
        let pinned = t.id == "leaves";
        assert!(
            pinned || info.bounds.admits(low) && info.bounds.admits(high),
            "{}: window [{low}, {high}] leaves its bounds",
            e.path()
        );
        assert!(0.0 < t.small && t.small < t.substantial && t.substantial <= high - low);
        // An unset optional row has no number on the wire, so its dial steps
        // from the value unset stands for, and that value is inside the window.
        let optional = matches!(
            e.get(&Family::default()).kind(),
            Kind::OptionalReal | Kind::OptionalSize
        );
        assert_eq!(
            t.unset.is_some(),
            optional,
            "{}: unset {:?}",
            e.path(),
            t.unset
        );
        assert!(
            t.unset.is_none_or(|v| low <= v && v <= high),
            "{}: unset {:?} outside [{low}, {high}]",
            e.path(),
            t.unset
        );
    }
}

#[test]
fn every_row_without_a_dial_says_why() {
    let defaults = Family::default();
    for e in entries() {
        let info = e.info();
        if info.dial != Dial::Derived {
            continue;
        }
        let kind = e.get(&defaults).kind();
        assert!(
            info.deprecated
                || info.growth == Growth::Only
                || matches!(kind, Kind::Switch | Kind::OptionalReal | Kind::OptionalSize),
            "{}: no dial and no reason",
            e.path()
        );
    }
}

#[test]
fn the_three_rows_no_stage_reads_are_deprecated() {
    let deprecated: Vec<_> = entries()
        .filter(|e| e.info().deprecated)
        .map(|e| e.path())
        .collect();
    assert_eq!(
        deprecated,
        ["/canopy/spacing", "/canopy/clump", "/canopy/clumpSpan"]
    );
}

/// Deprecated rows stay on the wire: a family written with them reads, lays
/// over and writes back exactly as before.
#[cfg(feature = "json")]
#[test]
fn the_deprecated_rows_parse_overlay_and_serialise_as_before() {
    use crate::params;
    let over = serde_json::json!({"canopy": {"spacing": 0.02, "clump": 3, "clumpSpan": 0.4}});
    let f = params::overlay(&Preset::OregonWhiteOak.parameters(), &over).unwrap();
    assert_eq!(
        (f.canopy.spacing, f.canopy.clump, f.canopy.clump_span),
        (0.02, 3, 0.4)
    );
    let wire = params::metadata(&f);
    for (key, value) in [("spacing", 0.02), ("clump", 3.0), ("clumpSpan", 0.4)] {
        assert_eq!(wire["canopy"][key].as_f64(), Some(value), "{key}");
    }
    assert_eq!(params::parse(&wire).unwrap().canopy.clump, 3);
    let off = serde_json::json!({"canopy": {"clump": 65}});
    assert_eq!(
        params::overlay(&f, &off).and_then(|f| f.validate()),
        Err(crate::Error::InvalidInput("foliage clump"))
    );
}

#[test]
fn every_row_has_its_own_rank_on_the_wire() {
    let mut ranks: Vec<u16> = entries().map(|e| e.info().wire).collect();
    ranks.sort_unstable();
    // Retired `/surface/{lobes,lobeDepth,twistRate}` vacated wire ranks 13..=15;
    // `/traits/form/crownArrest` is at 401 and `/surface/{cambialFluting,spiralGrain}` at 404..=405.
    // Canopy rows occupy 406–407, fruit 408–416, shedding 417–423 and corolla 424–426.
    // Adventitious root traits occupy 427–429 and basal stool spread occupies 430.
    // Margin roll and underside pubescence follow on 431 and 432. Form, canopy and bloom append 433 through 442.
    // Side buds, stalk width and the two cluster variations append 452 through 455.
    // The flower stalk's and its cup's colours append 456 through 462.
    // The joined leaf's share appends 463, the bark's moss 464, the flower
    // stalks' branching 465, the bark's long fibres 466, what a saw lays open 467 through 479
    // and 489 and 490, the rows of a fern's frond, its habit and its buried stem 480 through 488,
    // a trunk's loose fibre and a stalk's bare foot 491 through 494, how long a fruit ripens and hangs
    // 495 and 496. How slender a hanging shoot is appends 497, the closeness of a tree's neighbours
    // 498, and branch wood, creep and reaction strain 499 through 501,
    // how fast a dead stalk gives way 502, how far a frond's stalk twists 503,
    // the bare foot of a flower stalk 504 and when a frond's axil may flower 505,
    // a fruit's flat sides, its wing and its two parts 506 through 512, a pod's length 513,
    // the stamens of a double flower that are petals 514,
    // how readily a shoot hardens 515 and how long its thorn grows 516,
    // how many prickles bark bears 517, their length, hook and life 518 through 520
    // and how much of one is a shoot's own skin 536,
    // how long a dead limb stands 521,
    // how far a flower's inner petals stand along the fruit and how long they stay 522 and 523,
    // the main veins of a palmate leaf 524 and how blunt its lobes end 525,
    // how far a leaf's base grows back past its stalk 526, and how far its tip runs out 535.
    // How readily a forked shoot's side buds open is 527,
    // and how tall a tree's neighbours are 534.
    // 528 through 533 are kept for other open work.
    // Retired `/canopy/divergence` vacated 24, the two rows of a trunk kept bare to a height 343
    // and 390, and `/traits/form/limbLift` 371.
    let expected: Vec<u16> = (0..=536)
        .filter(|r| {
            !(13..=15).contains(r) && !(528..=533).contains(r) && ![24, 343, 371, 390].contains(r)
        })
        .collect();
    assert_eq!(ranks, expected);
    for (wire, path) in [
        (433, "/traits/form/basalBudRelease"),
        (434, "/traits/form/basalDecumbency"),
        (435, "/canopy/axillaryFlush"),
        (436, "/canopy/apicalTuft"),
        (437, "/canopy/basalShedding"),
        (438, "/bloom/flowering"),
        (439, "/bloom/axillaryShare"),
        (440, "/canopy/caulineStemShare"),
        (441, "/traits/form/shootOrthotropy"),
        (442, "/canopy/leafSplay"),
        (499, "/traits/wood/limbMoeShare"),
        (500, "/traits/wood/creepRatio"),
        (501, "/traits/wood/reactionStrain"),
        (497, "/traits/form/twigSlenderness"),
    ] {
        assert_eq!(entry(path).unwrap().info().wire, wire, "{path}");
    }
}

/// Every live catalogue row names at least one stage that reads it; only the
/// three deprecated canopy rows have empty `reads`. All 77 retired legacy
/// scaffold/radius/shellDepth/divergence rows are refused by `catalogue::retired`.
#[test]
fn every_row_names_the_stages_that_read_it() {
    for e in entries() {
        let info = e.info();
        if info.deprecated || info.growth == Growth::Only {
            assert!(info.reads.is_empty(), "{}", e.path());
        } else {
            assert!(
                !info.reads.is_empty(),
                "{} has empty reads without being deprecated",
                e.path()
            );
        }
        let scaffold = ["/skeleton/", "/radii/"]
            .iter()
            .any(|g| e.path().starts_with(g));
        if scaffold && info.reads.contains(&Stage::Grow) {
            assert!(
                e.path() == "/skeleton/seed"
                    || e.path().starts_with("/skeleton/bias/supernatural/"),
                "{}: unexpected Grow read under /skeleton or /radii",
                e.path()
            );
        }
    }
    for retired in [
        "/shellDepth",
        "/canopy/divergence",
        "/traits/form/limbLift",
        "/skeleton/attractors",
        "/skeleton/samplingAttemptsPerAttractor",
        "/skeleton/step",
        "/skeleton/habit",
        "/skeleton/habit/apicalDominance",
        "/skeleton/habit/codominance",
        "/skeleton/habit/stemDivergence",
        "/skeleton/envelope",
        "/skeleton/envelope/height",
        "/skeleton/growth",
        "/skeleton/growth/maxNodes",
        "/skeleton/bias/gravitropism",
        "/skeleton/bias/lean",
        "/skeleton/twigs/twig/length",
        "/skeleton/twigs/twig/bearingDiameter",
        "/skeleton/twigs/hang",
        "/skeleton/twigs/generations",
        "/radii/forkExponent",
        "/radii/lengthTaper",
        "/radii/maxTaperExponent",
        "/radii/lateralShare",
        "/radii/forkBalance",
        "/radii/girthHold",
        "/radii/girthFall",
        "/material/plateElongation",
        "/material/exfoliation",
    ] {
        assert!(entry(retired).is_none(), "{retired} must not be live");
        assert!(
            super::retired(retired).is_some(),
            "{retired} must have a named retirement refusal"
        );
    }
    for live in [
        "/skeleton/seed",
        "/skeleton/bias/supernatural/enabled",
        "/skeleton/bias/supernatural/writheAmplitude",
        "/skeleton/bias/supernatural/writheWavelength",
        "/skeleton/bias/supernatural/spiralRate",
        "/skeleton/bias/supernatural/maxWritheMagnitude",
        "/skeleton/twigs/twig/diameter",
        "/skeleton/twigs/twig/internodeLength",
        "/skeleton/twigs/twig/stationsPerInternode",
        "/radii/trunkRadius",
    ] {
        assert!(entry(live).is_some(), "{live} must remain live");
        assert!(
            super::retired(live).is_none(),
            "{live} must not be marked retired"
        );
    }
}
