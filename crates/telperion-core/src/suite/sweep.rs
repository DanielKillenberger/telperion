//! The walk through tree space. Every pair of shipped presets in ten steps,
//! each step a family that validates and grows a tree with finite positions;
//! the oak-to-spruce walk with no frame where the tree changes kind; and every
//! wire parameter a preset moves proved to be walked at all. No device is
//! needed; this is the core's own arithmetic.
use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;
use telperion_core::{
    blend, branching, foliage, mesh, params,
    presets::{Family, Preset},
};

const IDS: &[&str] = &[
    "ordinary",
    "oregon-white-oak",
    "norway-spruce",
    "scots-pine",
    "japanese-maple",
    "european-beech",
    "silver-birch",
    "weeping-willow",
    "yoshino-cherry",
    "telperion",
    "laurelin",
];
const SEED: u32 = 7;
/// Ten linear steps, endpoints included, which is what the spec walks.
const STEPS: usize = 10;
/// The sweep proves that every step of every walk validates and generates, not
/// that it does so at full size: every step alike is grown under one node cap,
/// which keeps the walk inside a test suite.
const SWEEP_NODES: usize = 8_000;

/// Wire paths every shipped row agrees on, so no pair of presets moves them and
/// the sweep cannot prove the walk carries them. Every other path in the wire is
/// moved by some pair below and proved to walk; a parameter added to the wire is
/// either moved by a preset or named here.
// Age differs on the new species, so the sweep walks it.
// fn-37 turns the curtain into four twig rows. Hang, the pendulous length and
// the curtain's shoot separation differ between the oak, the spruce and the
// birch, so the sweep walks all three. The radius threshold is 1 on every
// shipped row - every shoot under a descending limb hangs - and is held here.
// fn-38 makes the clump three habit rows, and the silver birch is the table
// that declares one: two stems, their bearings and their lean. Every other
// table stands on one stem, so the sweep walks all three.
// fn-44 adds the sag, the fifth curtain row. The birch is the table that
// states one, so the oak-to-birch walk moves it and the sweep walks it.
// fn-45 makes the twig layer's depth a row. The beech states two generations
// and every other table leaves it at the top of its rail, so the sweep walks
// it and it is not held here.
// Round 6b gives the beech its own local departure angle, and round 6c its
// own two-ranked local divergence, so both leave this list.
// Round 11 moves the beech's twig-layer threshold, where the twig layer
// starts on the scaffold, so the sweep walks it and it leaves this list.
// fn-47 adds the pendulous variation, the sixth. The birch states one, so the
// sweep walks it.
// fn-51 adds the drop and the clearance, the seventh and eighth. The birch
// states both, so the sweep walks them.
// fn-48 adds the clump's lean spread, and the birch states the whole of it, so
// the sweep walks it. At the whole spread the birch's first stem stands
// upright and has no bearing to part from, so its divergence goes to none and
// every table agreed on it. fn-179 gives the divergence a default of a
// quarter turn, so `codominance` builds on its own, and the birch states its
// none: the sweep walks it.
// fn-48.2 adds the clump's fork height, and the birch states half the bole,
// so the sweep walks it.
// fn-109's ten rosette rows and fn-110's eight trunk-organ rows are the date
// palm's, and the palm is not a preset the sweep walks: every other table
// leaves them at their neutral, so they are held here.
// fn-120's three skirt rows and its dead colour are the palm's too, held for
// the same reason, and so are fn-144's two lattice rows.
// fn-198 walks no pair of one preset with an engine species and one without
// (the walk is refused), and the engine beech and oak no longer clump their
// limbs: the limb clumping moved only between such pairs, so it is held. The shell depth
// moves again between the ordinary tree and the beech (fn-215).
// fn-221's six old-bark rows are stated by the birch (fn-213), so the sweep
// walks them.
// fn-217's supernatural group is off on every preset but the Two Trees
// (fn-218, fn-219), which state its scale, leaves, silver underside
// (Telperion), florets and the petals' colours: the sweep walks those. The
// rows both leave unset (the other ages' flowering, the window in the year)
// are held. Telperion stands on the beech's rows (fn-219), so the scaffold's
// growth, writhe, twig and surface rows only his old table moved are held
// with the rest of the scaffold; the birch (fn-213) moves the envelope, the
// clump, the peel, the curtain and the twig length, so the sweep walks
// those. Every preset is now an engine preset, so every pair is walked.
const HELD: &[&str] = &[
    "/bloom/taper",
    "/bloom/petals",
    "/bloom/stamenLength",
    "/canopy/clumpSystemOrder",
    "/canopy/limbClumping",
    "/canopy/rosetteFronds",
    "/canopy/rosetteDivergence",
    "/canopy/rosettePitch",
    "/canopy/rosettePitchSpread",
    "/canopy/rosetteDepth",
    "/canopy/leafletCount",
    "/canopy/rachisLength",
    // palmate-compound-and-fan-fronds: no shipped preset gathers a fan.
    "/canopy/leafletFanSpread",
    "/canopy/leafletFanArc",
    "/canopy/leafletTaper",
    "/canopy/leafletPitch",
    "/canopy/rachisArch",
    "/canopy/terminalLeaflet",
    "/canopy/rachisWidth",
    "/canopy/leafBases",
    "/canopy/leafBaseLength",
    "/canopy/leafBaseRadius",
    "/canopy/leafBasePitch",
    "/canopy/leafBaseWeathering",
    "/canopy/leafBaseWidth",
    "/canopy/leafBaseFlatness",
    "/canopy/acanthophylls",
    "/canopy/cauline",
    "/canopy/acanthophyllLength",
    "/canopy/acanthophyllPitch",
    "/canopy/skirtFronds",
    "/canopy/skirtPitch",
    "/canopy/skirtLength",
    // fn-270: the years a frond lives, stated by the palm alone,
    // which the sweep does not walk; the named autumn colours moved off this
    // list, as the walked presets now differ in them.
    "/canopy/frondLife",
    // fn-275: a crown's establishment, stated by the palm alone.
    "/canopy/frondEstablishment",
    "/canopy/frondEarlyShare",
    "/canopy/clumpNeighbours",
    "/surface/socketContainment",
    "/skeleton/habit/reachProbeSteps",
    "/skeleton/habit/pitchByHeight",
    "/skeleton/habit/raggedReach",
    "/skeleton/habit/forkHeightSpread",
    "/skeleton/habit/forkWays",
    "/radii/lateralShare",
    "/radii/forkBalance",
    "/radii/girthHold",
    "/radii/girthFall",
    "/skeleton/samplingAttemptsPerAttractor",
    "/radii/maxTaperExponent",
    "/skeleton/bias/supernatural/enabled",
    "/skeleton/bias/supernatural/maxWritheMagnitude",
    "/skeleton/twigs/maxInternodes",
    "/skeleton/twigs/maxDroop",
    "/skeleton/twigs/curtainStepClearance",
    "/material/leafReflectance",
    "/material/plateFurrowWidth",
    "/canopy/maxInstances",
    "/element/card",
    "/element/cup",
    "/element/curl",
    "/skeleton/growth/influenceRadius",
    "/skeleton/growth/killDistance",
    "/skeleton/growth/maxNodes",
    "/skeleton/growth/stepDistance",
    "/skeleton/growth/trunkHeight",
    "/skeleton/seed",
    "/skeleton/step",
    "/skeleton/twigs/angleVariation",
    "/skeleton/twigs/pendulousRadius",
    "/skeleton/twigs/ratioPower",
    "/skeleton/twigs/reach",
    "/skeleton/twigs/twig/stationsPerInternode",
    "/skeleton/twigs/vigourVariation",
    "/surface/flareDepth",
    "/surface/forkSocket",
    "/surface/forkSwell",
    "/surface/radialSegments",
    // fn-248: the Two Trees grow large through their coarse ages, at
    // scale one; their twelve coarse-age rows are walked.
    "/supernatural/bloom/opens",
    "/supernatural/bloom/lasts",
    "/supernatural/bloom/stagger",
    "/supernatural/flowering/age0",
    "/supernatural/flowering/age1",
    "/supernatural/flowering/age2",
    "/supernatural/flowering/age3",
    "/supernatural/flowering/age4",
    "/supernatural/flowering/age5",
    "/supernatural/flowering/age6",
    "/supernatural/flowering/age7",
    "/supernatural/flowering/age8",
    "/supernatural/flowering/age9",
    "/supernatural/flowering/age10",
    "/supernatural/flowering/age11",
    "/supernatural/flowering/age12",
    "/supernatural/flowering/age13",
    "/supernatural/internode/age0",
    "/supernatural/internode/age1",
    "/supernatural/internode/age3",
    "/supernatural/internode/age9",
    "/supernatural/internode/age10",
    "/supernatural/internode/age11",
    "/supernatural/internode/age12",
    "/supernatural/internode/age13",
    "/supernatural/internode/age14",
    "/supernatural/primary/age0",
    "/supernatural/primary/age1",
    "/supernatural/primary/age3",
    "/supernatural/primary/age9",
    "/supernatural/primary/age10",
    "/supernatural/primary/age11",
    "/supernatural/primary/age12",
    "/supernatural/primary/age13",
    "/supernatural/primary/age14",
    "/canopy/spacing",
    "/skeleton/attractors",
    "/skeleton/bias/supernatural/spiralRate",
    "/skeleton/bias/supernatural/writheAmplitude",
    "/skeleton/bias/supernatural/writheWavelength",
    "/skeleton/growth/maxTurnPerStep",
    "/skeleton/twigs/internodeFactor",
    // fn-384 Rung 2B: closed-loop physiology rows held constant across the 7
    // woody presets (3 monocot-only rows + 9 shared woody physiology baselines).
    "/traits/form/caulineFrac",
    "/traits/form/rosetteLeafCap",
    "/traits/form/secondaryGrowth",
    "/traits/wood/coarseRootRatio",
    "/traits/wood/fineRootRatio",
    "/traits/wood/growthResp",
    "/traits/wood/nSapYHi",
    "/traits/wood/nSapYLo",
    "/traits/wood/nscCapFrac",
    "/traits/wood/rLsHHi",
    "/traits/wood/rLsHLo",
    "/traits/wood/sapwoodResp",
    // scale-conifer-sprays: dormant at 0 across all 12 shipped presets.
    "/canopy/sprayFlatten",
    "/element/scaleAppress",
    // opposite-attachment: dormant at 0 across all 12 shipped presets.
    "/canopy/oppositeLeaves",
    "/traits/form/oppositeBranching",
    // cambial-storage-parenchyma: no shipped preset deposits any, where
    // both rows are dormant.
    "/traits/wood/storageFocus",
    "/traits/wood/storageParenchyma",
    // basitony-multistem: dormant at 0 across all 12 shipped presets.
    "/traits/form/basitony",
    // umbellate-crown-release: dormant at 0 across all 12 shipped presets.
    "/traits/form/crownArrest",
];

fn family(id: &str) -> Family {
    let mut f = Preset::from_id(id).expect("preset identity").parameters();
    f.skeleton.seed = SEED;
    f
}

/// Every pair a walk joins: two presets with an engine species, or two
/// without; a walk from one to the other is refused by name (fn-198).
fn pairs() -> impl Iterator<Item = (&'static str, &'static str)> {
    IDS.iter()
        .enumerate()
        .flat_map(|(i, a)| IDS[i + 1..].iter().map(move |b| (*a, *b)))
}

/// The step's parameter, 0 at the first and 1 at the last.
fn at(step: usize) -> f64 {
    step as f64 / (STEPS - 1) as f64
}

fn walk(a: &str, b: &str, step: usize) -> Family {
    blend::families(&family(a), &family(b), at(step)).unwrap_or_else(|e| panic!("{a}->{b}: {e}"))
}

/// FNV-1a over the bytes, the pattern the identity pins already hash with.
fn fnv(bytes: impl IntoIterator<Item = u8>) -> u64 {
    let mut hash = 14695981039346656037_u64;
    for byte in bytes {
        hash = (hash ^ byte as u64).wrapping_mul(1099511628211);
    }
    hash
}

/// Every leaf of the wire object by its pointer path, but the engine
/// species' `/space` rows: the engine's own walk holds those (fn-206,
/// `telperion-space`'s blend tests), and pads a walked age to four zones.
fn flat(value: &Value) -> BTreeMap<String, Value> {
    fn walk(value: &Value, at: &str, out: &mut BTreeMap<String, Value>) {
        match value {
            Value::Object(map) => {
                for (key, value) in map {
                    walk(value, &format!("{at}/{key}"), out);
                }
            }
            leaf => {
                out.insert(at.to_owned(), leaf.clone());
            }
        }
    }
    let mut out = BTreeMap::new();
    walk(value, "", &mut out);
    out.retain(|path, _| !path.starts_with("/space/"));
    out
}

#[test]
fn the_ends_of_a_walk_are_the_rows_themselves_and_a_row_walked_with_itself_holds() {
    for (a, b) in pairs() {
        let (from, to) = (family(a), family(b));
        for (t, end) in [(0.0, &from), (1.0, &to)] {
            assert_eq!(
                flat(&params::metadata(&blend::families(&from, &to, t).unwrap())),
                flat(&params::metadata(end)),
                "{a}->{b} at {t} is not the row itself"
            );
        }
    }
    for id in IDS {
        let row = family(id);
        assert_eq!(
            flat(&params::metadata(
                &blend::families(&row, &row, 0.37).unwrap()
            )),
            flat(&params::metadata(&row)),
            "{id} walked with itself moved"
        );
    }
    // A parameter outside the walk is not a point in the space.
    for t in [-0.001, 1.001, f64::NAN, f64::INFINITY] {
        assert_eq!(
            blend::families(&family("ordinary"), &family("telperion"), t).err(),
            Some(telperion_core::Error::InvalidInput("blend parameter")),
            "{t} was accepted"
        );
    }
}

#[test]
fn every_wire_parameter_a_preset_moves_is_walked() {
    let rows: Vec<(&str, BTreeMap<String, Value>)> = IDS
        .iter()
        .map(|id| (*id, flat(&params::metadata(&family(id)))))
        .collect();
    let (mut moved, mut still) = (BTreeSet::new(), BTreeSet::new());
    for (index, (a, from)) in rows.iter().enumerate() {
        for (b, to) in &rows[index + 1..] {
            if !pairs().any(|pair| pair == (*a, *b)) {
                continue;
            }
            // The three points at once (fn-271): each a size solve.
            let steps: Vec<_> = std::thread::scope(|scope| {
                let points: Vec<_> = [0.25, 0.5, 0.75]
                    .map(|t| {
                        scope.spawn(move || {
                            flat(&params::metadata(
                                &blend::families(&family(a), &family(b), t).unwrap(),
                            ))
                        })
                    })
                    .into_iter()
                    .collect();
                points.into_iter().map(|p| p.join().unwrap()).collect()
            });
            for (path, value) in from {
                // A space row an engine species leaves at an age passed
                // through is not on the other's wire.
                if to.get(path) == Some(value) {
                    continue;
                }
                moved.insert(path.clone());
                if steps.iter().all(|step| step.get(path) == Some(value)) {
                    still.insert(format!("{path} ({a}->{b})"));
                }
            }
        }
    }
    assert!(still.is_empty(), "the walk never moves {still:#?}");
    let held: BTreeSet<&str> = rows[0]
        .1
        .keys()
        .map(String::as_str)
        .filter(|path| !moved.contains(*path))
        .collect();
    assert_eq!(
        held,
        HELD.iter().copied().collect::<BTreeSet<_>>(),
        "the parameters no preset moves have changed"
    );
}

#[test]
fn every_pair_of_presets_grows_a_tree_at_every_step() {
    for (a, b) in pairs() {
        // The steps at once (fn-271): each is a small tree of its own.
        std::thread::scope(|scope| {
            let steps: Vec<_> = (0..STEPS)
                .map(|step| scope.spawn(move || grows(a, b, step)))
                .collect();
            for step in steps {
                step.join().unwrap_or_else(|p| std::panic::resume_unwind(p));
            }
        });
    }
}

/// The walk from `a` to `b` at `step` grows a tree, or is refused by name
/// where it has no engine species.
fn grows(a: &str, b: &str, step: usize) {
    let mut family = walk(a, b, step);
    // Small: the scaffold's node cap, and a young engine tree.
    family.skeleton.growth.max_nodes = Some(SWEEP_NODES);
    family.age = family.age.min(12.0);
    let at = at(step);
    let mesh = mesh::build(&family).unwrap_or_else(|e| panic!("{a}->{b} at {at}: {e}"));
    assert!(
        mesh.wood
            .as_ref()
            .expect("build makes the wood surface")
            .chunks
            .iter()
            .flat_map(|c| &c.positions)
            .all(|v| v.is_finite())
            && mesh.bounds.min.is_finite()
            && mesh.bounds.max.is_finite(),
        "{a}->{b} at {at}: a position is not finite"
    );
    // A node cap this low truncates the tree before its twigs, and a
    // step that keeps no leaf under it still keeps its wood.
    assert!(
        mesh.wood_vertices() > Some(0),
        "{a}->{b} at {at}: nothing was built"
    );
}

#[ignore = "fn-198: the scaffold's grower on an engine preset's rows, which no build grows now; R0 removes both"]
#[test]
fn the_oak_to_birch_walk_ramps_the_curtain_up_from_nothing() {
    // The oak never hangs and the birch does, so this is the walk that crosses
    // the curtain. Hang is a row and not a switch: it rises through the walk,
    // every step grows a tree the step before it did not, and no step is the
    // frame where the curtain arrives.
    let (mut hangs, mut skeletons) = (Vec::new(), Vec::new());
    for step in 0..STEPS {
        let mut family = walk("oregon-white-oak", "silver-birch", step);
        family.skeleton.growth.max_nodes = Some(SWEEP_NODES);
        hangs.push(family.skeleton.twigs.hang);
        let tree = branching::generate(&family.skeleton, family.radii)
            .unwrap_or_else(|e| panic!("step {step}: {e}"))
            .tree;
        skeletons.push(fnv(tree.nodes.iter().skip(1).flat_map(|n| {
            [n.position.x, n.position.y, n.position.z]
                .into_iter()
                .flat_map(f64::to_le_bytes)
        })));
    }
    assert_eq!(hangs[0], family("oregon-white-oak").skeleton.twigs.hang);
    assert_eq!(hangs[0], 0.0, "the oak hangs");
    assert_eq!(
        hangs[STEPS - 1],
        family("silver-birch").skeleton.twigs.hang,
        "the walk did not reach the birch's own row"
    );
    for step in 1..STEPS {
        assert!(
            hangs[step] > hangs[step - 1],
            "step {step} did not raise the hang row"
        );
        assert_ne!(
            skeletons[step - 1],
            skeletons[step],
            "step {step} grew the tree the step before it did"
        );
    }
}

#[test]
fn the_oak_to_spruce_walk_has_no_switch_frame() {
    let (mut skeletons, mut elements, mut sections) = (Vec::new(), Vec::new(), Vec::new());
    for step in 0..STEPS {
        let mut family = walk("oregon-white-oak", "norway-spruce", step);
        family.skeleton.growth.max_nodes = Some(SWEEP_NODES);
        let tree = branching::generate(&family.skeleton, family.radii)
            .unwrap_or_else(|e| panic!("step {step}: {e}"))
            .tree;
        skeletons.push(fnv(tree.nodes.iter().skip(1).flat_map(|n| {
            [n.position.x, n.position.y, n.position.z]
                .into_iter()
                .flat_map(f64::to_le_bytes)
        })));
        let element =
            foliage::build_element(family.element).unwrap_or_else(|e| panic!("step {step}: {e}"));
        elements.push(fnv(element
            .positions
            .iter()
            .flat_map(|p| [p.x, p.y, p.z].into_iter().flat_map(f64::to_le_bytes))
            .chain(element.indices.iter().flat_map(|i| i.to_le_bytes()))));
        sections.push(family.element.axial_segments);
    }
    for step in 1..STEPS {
        assert_ne!(
            skeletons[step - 1],
            skeletons[step],
            "step {step} grew the tree the step before it did"
        );
        assert_ne!(
            elements[step - 1],
            elements[step],
            "step {step} built the leaf the step before it did"
        );
    }
    // Sections are rounded up out of a linear walk, so one step moves them by
    // the walk's own stride and at most one more.
    let (from, to) = (
        family("oregon-white-oak").element.axial_segments,
        family("norway-spruce").element.axial_segments,
    );
    let stride = (f64::from(from.abs_diff(to)) / (STEPS - 1) as f64).ceil() as u32 + 1;
    for step in 1..STEPS {
        assert!(
            sections[step - 1].abs_diff(sections[step]) <= stride,
            "step {step}: sections jumped from {} to {}",
            sections[step - 1],
            sections[step]
        );
    }
}
