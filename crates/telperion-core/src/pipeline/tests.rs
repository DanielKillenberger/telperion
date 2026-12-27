//! The pipeline's own tests: one sweep and one element a request, the same
//! bytes under either schedule, and the earliest failing stage's error.
use super::*;
use crate::{
    pipeline::surface,
    presets::{Preset, CATALOGUE},
    Error,
};
use std::cell::Cell;

/// The shared work a request ran, tallied on the thread that called it.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub(super) struct Tally {
    pub(super) sweeps: u32,
    pub(super) elements: u32,
    /// Whether a stage ran on a thread of its own.
    pub(super) split: bool,
}
thread_local!(static TALLY: Cell<Tally> = Cell::default());

pub(super) fn count(f: impl FnOnce(&mut Tally)) {
    TALLY.with(|t| {
        let mut tally = t.get();
        f(&mut tally);
        t.set(tally);
    });
}

/// `outputs`, and what it tallied.
fn tallied(tree: &Tree, family: &Family, request: Request) -> (Outputs, Tally) {
    TALLY.take();
    let outputs = outputs(tree, &Inputs::of(family, grown_envelope(tree)), request).unwrap();
    (outputs, TALLY.take())
}

fn ordinary() -> Family {
    let mut f = Preset::from_id("ordinary").unwrap().parameters();
    f.age = 15.0;
    f
}

fn grow_tree(family: &Family) -> Tree {
    let mut tree = skeleton(GrowInput::of(family).unwrap()).unwrap().tree;
    tree.carried = None;
    tree
}

fn request(wood: bool, leaves: bool, field: bool) -> Request {
    Request {
        wood,
        leaves,
        field: field.then_some(FieldRequest {
            n: 24,
            limb_order: None,
        }),
        ..Request::default()
    }
}

/// A family whose leaves sit on the wood sweeps its rings once a request:
/// the wood's where wood is asked for, which the leaves read in place, else
/// the leaves' own. A mesh request traces its curve and draws the wood's
/// rings from it, so the curve is that one sweep. Every request builds its
/// element at most once, and the wood and the curve are those a plain build
/// makes.
#[test]
fn one_sweep_and_one_element_serve_a_request() {
    let mut family = ordinary();
    family.canopy.surface_contact = 1.0;
    let tree = &grow_tree(&family);
    let height = grown_envelope(tree).height;
    let own = surface::build(tree, height, &family.surface).unwrap();
    let extra = surface::SurfaceExtra {
        seed: family.skeleton.seed,
        ..surface::SurfaceExtra::default()
    };
    let curve = surface::curve_with_extra(tree, height, &family.surface, extra).unwrap();
    for schedule in [Schedule::Serial, Schedule::Concurrent] {
        let count = |r: Request| {
            let t = tallied(tree, &family, Request { schedule, ..r }).1;
            (t.sweeps, t.elements)
        };
        assert_eq!(count(request(true, true, false)), (1, 1));
        assert_eq!(count(request(true, true, true)), (1, 1));
        assert_eq!(count(request(true, false, false)), (1, 0));
        assert_eq!(count(request(false, true, false)), (1, 1));
        assert_eq!(count(request(false, false, true)), (0, 1));
        let traced = Request {
            curve: true,
            ..request(false, false, false)
        };
        assert_eq!(count(traced), (1, 0));
        assert_eq!(count(Request::mesh()), (1, 1));
        let request = Request {
            schedule,
            ..Request::mesh()
        };
        let seated = tallied(tree, &family, request).0;
        assert_eq!(seated.wood.unwrap(), own, "{schedule:?}");
        assert_eq!(seated.curve.unwrap(), curve, "{schedule:?}");
    }
    family.canopy.surface_contact = 0.0;
    let t = tallied(tree, &family, Request::mesh()).1;
    assert_eq!((t.sweeps, t.elements), (1, 1));
}

/// The curves have a time of their own, whether the tree is drawn from them
/// alone or its wood is too; without them there is none.
#[test]
fn the_curves_are_timed_beside_the_other_stages() {
    use std::sync::atomic::{AtomicU32, Ordering};
    static TICKS: AtomicU32 = AtomicU32::new(0);
    let family = ordinary();
    let tree = &grow_tree(&family);
    let timed = |wood, curve| {
        let asked = Request {
            curve,
            schedule: Schedule::Serial,
            clock: || f64::from(TICKS.fetch_add(1, Ordering::Relaxed)),
            ..request(wood, false, false)
        };
        let s = tallied(tree, &family, asked).0.stages;
        [s.curve_ms, s.rings_ms, s.wood_ms].map(|ms| ms > 0.0)
    };
    assert_eq!(timed(false, true), [true, false, false]);
    assert_eq!(timed(true, true), [true, true, true]);
    assert_eq!(timed(true, false), [false, true, true]);
}

/// Asking for the bark's ages adds them and the wood's radius to each vertex
/// and moves nothing else: thin wood is young and the foot is old.
#[test]
fn bark_ages_come_beside_the_same_wood() {
    let mut family = ordinary();
    family.material.mature_radius = 0.02;
    family.material.shoot_radius = 0.004;
    let tree = &grow_tree(&family);
    let wood = |bark_ages| {
        let asked = Request {
            bark_ages,
            ..request(true, false, false)
        };
        tallied(tree, &family, asked).0.wood.unwrap()
    };
    let (plain, mut aged) = (wood(false), wood(true));
    let ages: Vec<Vec<u8>> = aged
        .chunks
        .iter_mut()
        .map(|c| std::mem::take(&mut c.ages))
        .collect();
    let girths: Vec<Vec<u16>> = aged
        .chunks
        .iter_mut()
        .map(|c| std::mem::take(&mut c.girths))
        .collect();
    assert_eq!(aged, plain);
    // The foot flares out past its girth.
    let foot = &plain.chunks[0].positions;
    let from_axis = f64::from(foot[0]).hypot(f64::from(foot[2]));
    let girth = (f64::from(girths[0][0]) / 65535.0).powi(2) * plain.along;
    assert!(
        (0.75..=1.0).contains(&(girth / from_axis)),
        "{girth} m against {from_axis} m"
    );
    for (chunk, girths) in plain.chunks.iter().zip(&girths) {
        assert_eq!(girths.len(), chunk.positions.len() / 3);
        assert!(girths.iter().all(|&g| g > 0));
    }
    for (chunk, ages) in plain.chunks.iter().zip(&ages) {
        assert_eq!(ages.len(), chunk.positions.len() / 3 * 2);
    }
    let of = |share: usize| ages.iter().flatten().skip(share).step_by(2);
    assert!(of(0).any(|&a| a > 200) && of(0).any(|&a| a == 0));
    assert!(of(1).any(|&a| a > 200) && of(1).any(|&a| a == 0));
}

/// Every shipped and in-work family the scaffold grows, and the ordinary
/// tree with its leaves seated on the wood, builds the same bytes whether
/// wood and leaves run side by side or one after the other, and side by
/// side is what a native target with threads does. An engine preset's rows
/// reach the scaffold's grower no more (fn-198), so it is skipped here; the
/// seated ordinary tree stands in for the spruce, the shipped family whose
/// needles sit on the wood.
#[test]
fn every_family_builds_the_same_bytes_under_either_schedule() {
    let mut seated = ordinary();
    seated.canopy.surface_contact = 1.0;
    let families = [("ordinary, seated", seated)];
    for (id, family) in families {
        let tree = grow_tree(&family);
        let run = |schedule| {
            let request = Request {
                schedule,
                ..Request::mesh()
            };
            tallied(&tree, &family, request)
        };
        let ((serial, apart), (concurrent, split)) =
            (run(Schedule::Serial), run(Schedule::Concurrent));
        assert!(!apart.split, "{id}");
        assert!(split.split, "{id}");
        assert_eq!(serial.wood, concurrent.wood, "{id}: wood");
        assert_eq!(serial.element, concurrent.element, "{id}: element");
        let leaves = |o: &Outputs| {
            let l = o.leaves.as_ref().unwrap();
            (l.instances.clone(), l.placed, l.retained, l.bounds)
        };
        assert_eq!(leaves(&serial), leaves(&concurrent), "{id}: leaves");
    }
}

/// With the wood and the leaves both failing, either schedule answers
/// with the wood's error, the earlier stage; the leaves alone answer with
/// their own.
#[test]
fn the_earliest_failing_stage_answers() {
    let mut family = ordinary();
    let tree = grow_tree(&family);
    family.surface.radial_segments = 0;
    family.canopy.forward_lean = 2.0;
    for schedule in [Schedule::Serial, Schedule::Concurrent] {
        let request = Request {
            schedule,
            ..Request::mesh()
        };
        let error = outputs(&tree, &Inputs::of(&family, grown_envelope(&tree)), request).err();
        assert_eq!(error, Some(Error::InvalidInput("surface parameters")));
    }
    let error = outputs(
        &tree,
        &Inputs::of(&family, grown_envelope(&tree)),
        request(false, true, false),
    )
    .err();
    assert_eq!(error, Some(Error::InvalidInput("forward lean")));
}

/// The wood fails before any of the Plan stage, the twig rows and the
/// element among it, seated or not, as the build always ran them.
#[test]
fn the_wood_fails_before_the_plan() {
    let mut family = ordinary();
    let tree = grow_tree(&family);
    family.skeleton.twigs.twig.diameter = -1.0;
    family.element.axial_segments = 0;
    family.surface.radial_segments = 0;
    for contact in [0.0, 1.0] {
        family.canopy.surface_contact = contact;
        for schedule in [Schedule::Serial, Schedule::Concurrent] {
            let request = Request {
                schedule,
                ..Request::mesh()
            };
            let error = outputs(&tree, &Inputs::of(&family, grown_envelope(&tree)), request).err();
            let surface = Some(Error::InvalidInput("surface parameters"));
            assert_eq!(error, surface, "{contact} {schedule:?}");
        }
    }
}

/// Within the Plan stage the element fails before the twig rows.
#[test]
fn the_element_fails_before_the_twig_rows() {
    let mut family = ordinary();
    let tree = grow_tree(&family);
    family.skeleton.twigs.twig.diameter = -1.0;
    family.element.axial_segments = 0;
    let error = outputs(
        &tree,
        &Inputs::of(&family, grown_envelope(&tree)),
        request(false, true, false),
    )
    .err();
    assert_eq!(error, Some(Error::InvalidInput("leaf segments")));
}

/// Leaves that sweep their own rings, with no wood to share them, fail
/// after the Plan stage and as the leaves.
#[test]
fn the_leaves_own_rings_fail_after_the_plan() {
    let mut family = ordinary();
    let tree = grow_tree(&family);
    family.canopy.surface_contact = 1.0;
    family.surface.radial_segments = 0;
    let leaves = request(false, true, false);
    let surface = Some(Error::InvalidInput("surface parameters"));
    assert_eq!(
        outputs(&tree, &Inputs::of(&family, grown_envelope(&tree)), leaves).err(),
        surface
    );
    family.element.axial_segments = 0;
    let element = Some(Error::InvalidInput("leaf segments"));
    assert_eq!(
        outputs(&tree, &Inputs::of(&family, grown_envelope(&tree)), leaves).err(),
        element
    );
}

/// Every shipped preset builds every artifact kind through the pipeline, one
/// request each: the skeleton, the wood surface, the leaves, the field and
/// the structure (docs/principles.md). A failure names the preset and the
/// artifact. A preset with no engine species is refused by name at the
/// skeleton (fn-198 host decision 9). The package entries are held by the
/// binding tests.
#[test]
fn every_shipped_preset_builds_every_artifact_through_the_pipeline() {
    let _turn = crate::one_tree::turn();
    for &(_, id, _, _) in CATALOGUE {
        let family = crate::presets::by_identity(id).unwrap();
        let grown = skeleton(GrowInput::of(&family).unwrap());
        let mut tree = grown
            .unwrap_or_else(|e| panic!("preset {id}: skeleton: {e}"))
            .tree;
        assert!(tree.nodes.len() > 1, "preset {id}: skeleton: no wood");
        let inputs = Inputs::of(&family, grown_envelope(&tree));
        clothe(&mut tree, &inputs, Request::drawn()).unwrap();
        let kinds: [(&str, Request); 4] = [
            (
                "surface",
                Request {
                    wood: true,
                    ..Request::default()
                },
            ),
            (
                "leaves",
                Request {
                    leaves: true,
                    ..Request::default()
                },
            ),
            (
                "field",
                Request {
                    field: Some(FieldRequest {
                        n: 24,
                        limb_order: None,
                    }),
                    ..Request::default()
                },
            ),
            (
                "structure",
                Request {
                    structure: true,
                    ..Request::default()
                },
            ),
        ];
        for (kind, request) in kinds {
            let out = outputs(&tree, &inputs, request)
                .unwrap_or_else(|e| panic!("preset {id}: {kind}: {e}"));
            let built = match kind {
                "surface" => out.wood.is_some_and(|w| w.triangles() > 0),
                "leaves" => out.leaves.is_some_and(|l| l.retained > 0),
                // Every shipped preset is on the leaf plan, so its field
                // holds wood and leaves (fn-257 R8).
                "field" => out.field.is_some_and(|g| {
                    let any = |f: fn(&field::Occupancy) -> bool| g.cells.iter().any(f);
                    any(|c| c.wood) && any(|c| c.foliage && c.limb.is_some())
                }),
                _ => out.structure.is_some_and(|s| !s.nodes.is_empty()),
            };
            assert!(built, "preset {id}: {kind}: nothing built");
        }
        let leaves = |leaves_drawn| {
            let request = Request {
                leaves: true,
                leaves_drawn,
                ..Request::default()
            };
            outputs(&tree, &inputs, request).unwrap()
        };
        let (drawn, measured) = (leaves(true), leaves(false));
        let blade = |o: &Outputs| {
            let e = o.element.as_ref().unwrap();
            e.indices
                .iter()
                .map(|i| e.positions[*i as usize])
                .collect::<Vec<_>>()
        };
        assert!(measured.organ.is_none());
        assert!(
            blade(&drawn) == blade(&measured),
            "preset {id}: another leaf"
        );
        let [a, b] = [&drawn, &measured].map(|o| &o.leaves.as_ref().unwrap().instances.leaves);
        assert!(a == b, "preset {id}: leaves elsewhere");
    }
}

/// A field reads the leaf plan: a family it cannot describe is refused by
/// name, never placed for its field, and a grid side outside 3 to 256 is
/// refused before any stage runs (fn-257 R8).
#[test]
fn a_field_the_pipeline_cannot_read_is_refused_by_name() {
    let _turn = crate::one_tree::turn();
    let mut family = crate::presets::by_identity("oregon-white-oak").unwrap();
    family.canopy.limb_clumping = 0.5;
    let ask = |n| Request {
        field: Some(FieldRequest {
            n,
            limb_order: None,
        }),
        ..Request::default()
    };
    let refused = build(&family, ask(24)).err();
    let unplanned = "a field reads the leaf plan, which does not describe this family";
    assert_eq!(refused, Some(Error::InvalidInput(unplanned)));
    for n in [0, 2, 257] {
        let side = Error::InvalidValue {
            field: "field grid side",
            value: n.to_string(),
        };
        assert_eq!(build(&family, ask(n)).err(), Some(side));
    }
}

/// The grown tree holds no spare capacity once it is clothed (fn-291 R2a):
/// in 32-bit Wasm a growth-doubled node buffer kept a fifth more than the
/// nodes past growth, through the wood's reservations.
#[test]
fn the_built_tree_keeps_no_spare_capacity() {
    let built = build(&ordinary(), Request::default()).unwrap();
    let t = &built.skeleton.tree;
    let spare = [
        t.nodes.capacity() - t.nodes.len(),
        t.sections.capacity() - t.sections.len(),
        t.frames.capacity() - t.frames.len(),
        t.keys.capacity() - t.keys.len(),
        t.grown.capacity() - t.grown.len(),
        t.blooms.capacity() - t.blooms.len(),
        t.clusters.capacity() - t.clusters.len(),
        t.clustered.capacity() - t.clustered.len(),
        t.leafing.capacity() - t.leafing.len(),
        t.unfolding.capacity() - t.unfolding.len(),
    ];
    assert_eq!(spare, [0; 10]);
}
