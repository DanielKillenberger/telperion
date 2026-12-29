//! Every canopy row changes a grown tree, or its row says why it lies dormant
//! on that tree. `applies` is read here clause by clause, and each clause is
//! put to the tree: a row nothing reads cannot hide behind a sentence.
use crate::catalogue::{self, Dial, Entry};
use crate::pipeline::{self, foliage::joined, grow::SHOOTLET_TARGET_AREA, Built, Request};
use crate::{foliage::ElementParams, Family, Result};

/// A tree of each kind of foliage: two broad leaves, a needle, a palm young
/// enough that its fronds still grow, and the same palm's compound leaves on
/// a birch's shoots.
fn trees() -> Vec<(&'static str, Family)> {
    let grown = |id: &'static str, age| {
        let mut f = crate::presets::by_identity(id).unwrap();
        f.age = age;
        (id, f)
    };
    let mut compound = grown("silver-birch", 10.).1;
    compound.canopy.leaflet_count = 7.;
    compound.canopy.rachis_length = 0.12;
    let mut splayed = grown("norway-spruce", 10.).1;
    splayed.canopy.leaf_splay = 1.;
    let mut flattened = splayed.clone();
    flattened.canopy.spray_flatten = 1.;
    let mut paired = flattened.clone();
    (paired.canopy.leaf_splay, paired.canopy.opposite_leaves) = (0., 1.);
    let mut scaled = grown("norway-spruce", 5.).1;
    (scaled.element.scale_appress, scaled.element.length) = (0.9, 0.004);
    let mut card = scaled.clone();
    (card.element.card, card.element.section_roundness) = (true, 0.);
    let mut combed = grown("silver-birch", 10.).1;
    combed.canopy.spray_flatten = 1.;
    vec![
        ("broad and combed flat", combed),
        ("splayed", splayed),
        ("splayed and flattened", flattened),
        ("flattened pairs", paired),
        grown("silver-birch", 10.),
        grown("yoshino-cherry", 10.),
        grown("norway-spruce", 10.),
        grown("date-palm", 6.),
        ("compound", compound),
        ("scales pressed to forked shoots", scaled),
        ("the same on cards", card),
    ]
}

fn build(f: &Family) -> Result<Built> {
    let request = Request {
        wood: true,
        ..Request::drawn()
    };
    pipeline::build(f, request)
}

/// Whether any stem, wood vertex, leaf or leaf vertex stands elsewhere.
fn moved(a: &Built, b: &Built) -> bool {
    let leaves = |b: &Built| {
        let placed = b.outputs.leaves.as_ref();
        placed.map(|l| l.instances.matrices().collect::<Vec<_>>())
    };
    let element = |b: &Built| b.outputs.element.as_ref().map(|e| e.positions.clone());
    leaves(a) != leaves(b)
        || element(a) != element(b)
        || a.skeleton.tree.nodes != b.skeleton.tree.nodes
        || a.outputs.wood != b.outputs.wood
}

/// Whether the shoots of this leaf are shoots of needles.
fn needles(e: &ElementParams) -> bool {
    e.uses_frond(SHOOTLET_TARGET_AREA / (e.length * e.width * 0.65).max(1e-5))
}

/// Whether one clause of a row's `applies` holds on this tree. A clause of no
/// known wording fails: write the row's text in these, or teach it here.
fn holds(clause: &str, f: &Family, built: &Built) -> bool {
    let (p, e) = (&f.canopy, &f.element);
    let zero = |key: &str| {
        let row = catalogue::entry(&format!("/canopy/{key}")).expect("a clause names a row");
        row.get(f).number() == Some(0.)
    };
    let grouped = p.leaflet_count > 1. && p.rachis_length > 0.;
    let base = p.leaf_bases > 0. && p.leaf_base_length > 0.;
    let spines = grouped && p.acanthophylls > 0. && p.acanthophyll_length > 0.;
    // Free needles in pairs are not flattened (`spray.rs`).
    let flat = p.spray_flatten * (1. - p.opposite_leaves);
    let pressed = e.scale_appress;
    match clause {
        "only a placement with no twig table reads it, which no production caller passes"
        | "every grown tree: only leaves set along bare wood read it"
        | "every tree as drawn: read by a field and by leaves set along bare wood" => true,
        "every shoot ends in fronds" => {
            let crown = built.skeleton.tree.carried.as_ref();
            p.rosette_fronds > 0. && crown.is_none_or(|c| c.bearers.is_empty())
        }
        "broad leaves" => !needles(e),
        "needles fully splayed, neither flattened nor pressed to their shoot (`leafSplay` one)" => {
            needles(e) && p.leaf_splay >= 1. && pressed <= 0. && flat <= 0.
        }
        "free needles combed flat (`sprayFlatten` one, `oppositeLeaves` and `scaleAppress` zero)" => {
            needles(e) && flat >= 1. && pressed <= 0.
        }
        "no leaf pressed to its shoot (`scaleAppress` zero)" => pressed <= 0.,
        "broad leaves combed flat (`sprayFlatten` one and `oppositeLeaves` zero)" => {
            !needles(e) && flat >= 1.
        }
        "round needles (`sectionRoundness` one) and no fronds" => {
            needles(e) && e.section_roundness >= 1. && p.rosette_fronds <= 0.
        }
        "no leaflet grouping (`leafletCount` one or `rachisLength` zero)" => !grouped,
        "leaflets joined into one blade (`leafletJoin` above zero, `pinnaContinuation` zero, \
         neither a card nor `cauline` leaves beside the fronds)" => {
            joined::share(p, e) > 0. && joined::sheeted(p) > 0.
        }
        "`leafletCount` one" => p.leaflet_count <= 1.,
        "`leafletCount` below two" => p.leaflet_count < 2.,
        "no rosette and no leaf bases (`rosetteFronds` and `leafBases` zero)" => {
            p.rosette_fronds <= 0. && p.leaf_bases <= 0.
        }
        "no leaf base" => !base,
        "no spine" => !spines,
        "spines (`acanthophylls` above zero)" => spines,
        "no dead frond" => p.skirt_fronds <= 0. || p.skirt_length <= 0. || p.rosette_fronds <= 0.,
        "a card" => e.card,
        "a rosette beside `cauline` leaves" => p.rosette_fronds > 0. && p.cauline > 0.,
        "a whole frond beside `cauline` leaves" => p.rosette_fronds >= 1. && p.cauline > 0.,
        "a frond still establishing" => {
            p.rosette_fronds > 0. && p.frond_establishment > 0. && f.age < p.frond_establishment
        }
        "a crown of fronds" => p.rosette_fronds > 0.,
        _ => {
            let named: Vec<_> = clause.split('`').collect();
            match named[..] {
                ["", a, " zero"] => zero(a),
                ["", a, " and ", b, " both zero"] => zero(a) && zero(b),
                _ => panic!("no reading for the dormancy clause {clause:?}"),
            }
        }
    }
}

fn dormant(e: Entry, f: &Family, built: &Built) -> bool {
    let applies = e.info().applies;
    !applies.is_empty() && applies.split(", or ").any(|c| holds(c, f, built))
}

/// The end of the row's tuning window farther from its value, or its bound.
fn far(e: Entry, f: &Family) -> f64 {
    let info = e.info();
    let window = match info.dial {
        Dial::Tuned(t) => t.window,
        _ => None,
    };
    let [low, high] = window.unwrap_or([info.bounds.low, info.bounds.high]);
    let now = e.get(f).number().unwrap();
    match high - now >= now - low {
        true => high,
        false => low,
    }
}

#[test]
fn every_canopy_row_changes_a_grown_tree_or_says_why_not() {
    let rows = || catalogue::entries().filter(|e| e.path().starts_with("/canopy/"));
    let mut faults = vec![];
    for (name, f) in trees() {
        let before = build(&f).unwrap();
        for e in rows() {
            let mut other = f.clone();
            e.set(&mut other).put(far(e, &f));
            // A value the build refuses by name was read.
            let live = build(&other).map_or(true, |after| moved(&before, &after));
            let silent = dormant(e, &f, &before);
            if live == silent {
                let does = if live {
                    "changes it"
                } else {
                    "changes nothing"
                };
                let says = if silent { "dormant" } else { "live" };
                faults.push(format!("{name} {}: {does}, says {says}", e.path()));
            }
        }
    }
    assert!(faults.is_empty(), "{faults:#?}");
}
