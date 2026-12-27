use super::*;
#[test]
fn capacity_gate_requires_both_phases_to_fit() {
    assert_eq!(size_of::<WoodRun>(), 24);
    assert!(envelope(
        6_129_263, 889_552, 12_208, 800, 3_724_874, 21_682_080, 55_597, 8
    ));
    assert!(!envelope(0, 0, 0, 0, 3_724_874, 21_682_080, 55_597, 8));
}
const DRAWN: Sweep = Sweep {
    drawn: true,
    edges: false,
    distances: false,
};
/// Both phases on every worker, whatever the admission would say, in chunks
/// of at most `limit` vertices.
fn candidate(tree: &Tree, params: &SurfaceParams, limit: usize) -> Result<SurfaceMesh> {
    use super::super::rings::{distances, rank, table, Scratch};
    let height = 24.0;
    let mut paths = paths(tree)?;
    let segments = segments(params);
    let distance = distances(tree)?;
    let rounds = angular::Rounds::new(segments)?;
    let collars = buttress::trunk_collars(tree, height, params);
    super::super::vascular::prepare(
        tree,
        &mut paths,
        params,
        SurfaceExtra::default(),
        height,
        &distance,
        &collars,
    );
    let at = Swept {
        tree,
        height,
        params,
        extra: SurfaceExtra::default(),
        paths: &paths,
        distance: &distance,
        rounds: &rounds,
        collars: &collars,
    };
    let ordered = rank(at, &mut Scratch::new(at.longest()?)?)?;
    let runs = ordered.iter().map(|o| (at.rings(o.0), at.sides(o.1)));
    let layout = Layout::new(runs, true, limit)?;
    let mut out = Rings {
        chunks: Vec::new(),
        edges: Vec::new(),
        layout,
        runs: Vec::new(),
        order: Vec::new(),
        segments,
        along: distance.iter().copied().fold(0.0, f64::max),
        workers: None,
    };
    rings(at, None, &ordered, &mut out, at.longest()?, workers())?;
    let out = table(ordered, out)?;
    let faces = faces(
        &out,
        &Resweep::new(tree, height, params, SurfaceExtra::default()),
        workers(),
    )?;
    Ok(out.into_mesh(faces))
}
/// Both steps in turn, in chunks of at most `limit` vertices.
fn serial(tree: &Tree, height: f64, params: &SurfaceParams, limit: usize) -> Result<SurfaceMesh> {
    let rings = super::super::rings::rings_mode(
        tree,
        height,
        params,
        SurfaceExtra::default(),
        DRAWN,
        None,
        false,
        limit,
    )?;
    let faces = super::super::faces(&rings, tree, height, params)?;
    Ok(rings.into_mesh(faces))
}
fn tree(nodes: u32) -> Tree {
    use crate::tree::Node;
    Tree {
        nodes: (0..nodes)
            .map(|i| Node {
                position: Vec3::new((i % 5) as f64, i as f64 * 2.0, (i % 3) as f64),
                parent: if i == 0 { None } else { Some((i - 1) / 2) },
                radius: 1.0 / (i + 1) as f64,
                start_radius: 1.0,
                ..Node::root()
            })
            .collect(),
        ..Tree::default()
    }
}
/// Workers sweep and shade whole chunks: in one chunk, and in chunks of a
/// hundred and twenty vertices, where groups hold several chunks and the
/// longest runs split, the wood is the serial one to the bit.
#[test]
fn independent_slices_match_serial_with_modulation_and_caps() {
    if workers() < 2 {
        return;
    }
    let tree = tree(25);
    for (flute, spiral, limit) in [
        (0.0, 0.0, CHUNK_VERTICES),
        (0.65, 0.37, CHUNK_VERTICES),
        (0.65, 0.37, 200),
    ] {
        let p = SurfaceParams {
            cambial_fluting: flute,
            spiral_grain: spiral,
            ..Default::default()
        };
        let expected = serial(&tree, 24.0, &p, limit).unwrap();
        let actual = candidate(&tree, &p, limit).unwrap();
        assert_eq!(actual, expected);
        assert!(limit == CHUNK_VERTICES || actual.chunks.len() > 2);
        let (actual, expected) = (actual.flattened(), expected.flattened());
        let bits = |w: &FlatWood| {
            let floats = w.positions.iter().chain(&w.coords).chain(&w.normals);
            floats.map(|v| v.to_bits()).collect::<Vec<_>>()
        };
        assert_eq!(bits(&actual), bits(&expected));
    }
}
#[test]
fn collapsed_candidate_is_discarded_and_serial_keeps_its_error() {
    if workers() < 2 {
        return;
    }
    let mut tree = tree(25);
    // One run of thick wood, its rings a micrometre apart a hundred
    // kilometres up but for the two ends.
    for (i, node) in tree.nodes.iter_mut().enumerate() {
        let end = [-4.0, 0.0, 4.0][usize::from(i > 0) + usize::from(i == 24)];
        node.position = Vec3::new(0.0, 1e5 + end + i as f64 * 1e-6, 0.0);
        node.parent = i.checked_sub(1).map(|p| p as u32);
        (node.radius, node.start_radius) = (1.0, 1.0);
    }
    let p = SurfaceParams::default();
    assert!(candidate(&tree, &p, CHUNK_VERTICES).is_err());
    assert!(matches!(
        serial(&tree, 24.0, &p, CHUNK_VERTICES),
        Err(Error::InvalidValue {
            field: "surface triangles collapsed in float32",
            ..
        })
    ));
}
#[test]
fn failed_worker_does_not_skip_other_joins() {
    use std::sync::atomic::{AtomicBool, Ordering};
    let finished = AtomicBool::new(false);
    thread::scope(|scope| {
        let mut handles = std::array::from_fn(|_| None);
        handles[0] = Some(scope.spawn(|| -> Result<()> { Err(failed()) }));
        handles[1] = Some(scope.spawn(|| -> Result<()> {
            finished.store(true, Ordering::SeqCst);
            Ok(())
        }));
        assert!(join_all(&mut handles).is_err());
        assert!(finished.load(Ordering::SeqCst));
        assert!(handles.iter().all(Option::is_none));
    });
}
#[test]
fn spawn_failure_in_either_phase_returns_to_serial_after_join() {
    if workers() < 2 {
        return;
    }
    let t = tree(25);
    let p = SurfaceParams::default();
    let expected = serial(&t, 24.0, &p, CHUNK_VERTICES).unwrap();
    for after in [0, 1, workers(), workers() + 1] {
        SPAWN_FAILURE.with(|f| f.set(Some(after)));
        let result = candidate(&t, &p, CHUNK_VERTICES);
        SPAWN_FAILURE.with(|f| f.set(None));
        assert!(result.is_err());
        assert_eq!(serial(&t, 24.0, &p, CHUNK_VERTICES).unwrap(), expected);
    }
}
/// A spawn refused in the ring step sweeps the rings again in turn; one
/// refused in the mesh step builds only the faces again, on the same rings.
#[test]
fn admitted_public_build_retries_the_failed_step_in_turn() {
    if workers() < 2 {
        return;
    }
    // The public path admits parallel workers only when the serial scratch
    // budget can also cover their stacks. Give even eight workers enough
    // independent short runs, regardless of changes to growth or presets.
    let t = tree(65_535);
    let surface = SurfaceParams::default();
    let height = t.nodes.iter().map(|n| n.position.y).fold(0.0_f64, f64::max);
    let expected = serial(&t, height, &surface, CHUNK_VERTICES).unwrap();
    for (after, calls) in [(1, 2), (workers() + 1, workers() + 2)] {
        SPAWN_CALLS.with(|c| c.set(0));
        SPAWN_FAILURE.with(|f| f.set(Some(after)));
        let actual = super::super::build(&t, height, &surface);
        SPAWN_FAILURE.with(|f| f.set(None));
        assert_eq!(SPAWN_CALLS.with(|c| c.get()), calls, "{after}");
        assert_eq!(actual.unwrap(), expected, "{after}");
    }
}
/// A shoot that ends lying in the soil leaves its end cap out, which is no
/// fault but moves its run's span: the workers hand such wood to the serial
/// step, whose run table says so.
#[test]
fn wood_in_the_soil_is_left_to_the_serial_step() {
    use crate::tree::Node;
    if workers() < 2 {
        return;
    }
    let mut tree = tree(25);
    let mut last = 1;
    for (x, y) in [(3.0, 1.0), (5.0, -1.0), (7.0, -1.0), (9.0, -1.0)] {
        tree.nodes.push(Node {
            position: Vec3::new(x, y, 0.0),
            parent: Some(last),
            radius: 0.2,
            start_radius: 0.2,
            ..Node::root()
        });
        last = tree.nodes.len() as u32 - 1;
    }
    let p = SurfaceParams::default();
    let mesh = serial(&tree, 24.0, &p, CHUNK_VERTICES).unwrap();
    assert_eq!(mesh.dropped, 0);
    let whole = |r: &&WoodRun| r.span.index_count as usize % (6 * segments(&p)) == 0;
    assert!(
        !mesh.run_table.iter().all(|r| whole(&r)),
        "a cap is left out"
    );
    assert!(candidate(&tree, &p, CHUNK_VERTICES).is_err());
}
