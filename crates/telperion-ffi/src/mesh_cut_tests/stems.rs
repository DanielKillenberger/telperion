//! `telperion_mesh_stems`: a piece parts into the stems nothing joins, and
//! they are the piece, no more and no less.
use super::*;
use crate::wind::telperion_wind_lies;

const DOWN: [f32; 3] = [0., -1., 0.];

/// How many meshes a piece parts into, and how many twigs the last one holds.
fn count(piece: &TelperionMesh, least_kg: f64) -> [u32; 2] {
    let [mut count, mut loose] = [0; 2];
    let none = ptr::null_mut();
    let read = unsafe { telperion_mesh_stems(piece, least_kg, none, 0, &mut count, &mut loose) };
    assert_eq!(read, TelperionStatus::Ok);
    [count, loose]
}

/// The heavy stems, and the light ones in one mesh.
fn parted(piece: &TelperionMesh, least_kg: f64) -> [Vec<Box<TelperionMesh>>; 2] {
    let [room, twigs] = count(piece, least_kg);
    let mut out = vec![ptr::null_mut(); room as usize];
    let [mut count, mut loose] = [0; 2];
    let mut stems: Vec<_> = unsafe {
        let to = out.as_mut_ptr();
        let made = telperion_mesh_stems(piece, least_kg, to, room, &mut count, &mut loose);
        assert_eq!((made, count, loose), (TelperionStatus::Ok, room, twigs));
        out.into_iter().map(|stem| Box::from_raw(stem)).collect()
    };
    let light = stems.split_off(stems.len() - usize::from(loose > 0));
    [stems, light]
}

/// A solver of `mesh` as an engine makes it.
fn made(mesh: &TelperionMesh) -> *mut TelperionWindSolver {
    let mut solver = ptr::null_mut();
    let made = unsafe { telperion_wind_create(mesh, &mut solver) };
    assert_eq!(made, TelperionStatus::Ok);
    solver
}

/// Where `solver` draws a point its limb has at rest.
fn at(solver: *const TelperionWindSolver, limb: u32, rest: [f32; 3]) -> Vec3 {
    let mut out = [0.0f32; 3];
    let (to, turn) = (out.as_mut_ptr(), ptr::null_mut());
    let read = unsafe { telperion_wind_deform_twig_point(solver, limb, rest.as_ptr(), to, turn) };
    assert_eq!(read, TelperionStatus::Ok);
    vec(out)
}

fn vec(p: [f32; 3]) -> Vec3 {
    Vec3::new(p[0].into(), p[1].into(), p[2].into())
}

/// The solver of a tree the wind has bent.
fn blown(whole: &TelperionMesh) -> *mut TelperionWindSolver {
    let tree = made(whole);
    for frame in 0..120 {
        let seconds = 3.0 + frame as f32 / 60.0;
        let step = unsafe { telperion_wind_step(tree, seconds, 0.5, 30.0, 0.5) };
        assert_eq!(step, TelperionStatus::Ok);
    }
    tree
}

/// What falls of a tree sawn level at a height.
fn felled(whole: &TelperionMesh, grown: &Grown, height: f32) -> Box<TelperionMesh> {
    let [_, piece] = cut(whole, grown, &saw([0., height, 0.], DOWN)).unwrap();
    piece
}

/// Wood, leaves, colliders and weight, at every level, and each stem is closed
/// by the faces of its own.
#[test]
fn the_stems_of_a_piece_make_it_up() {
    let grown = Grown::new("silver-birch", &[], 20);
    let whole = grown.seasonal();
    for (height, least_kg) in [(1.3, 1.0), (3.5, 0.0), (3.5, 1.0)] {
        let piece = felled(&whole, &grown, height);
        let [stems, light] = parted(&piece, least_kg);
        println!("at {height} m from {least_kg} kg: {} stems", stems.len());
        let heavy = stems.len();
        let stems: Vec<_> = stems.into_iter().chain(light).collect();
        assert!(stems.len() > 1);
        for level in 0..=whole.wood_levels.len() as u32 {
            let bare = |mesh: &TelperionMesh| {
                let view = faces(mesh, level);
                area(&unsafe { triangles(view.positions, view.indices, view.index_count) })
            };
            let bark = |mesh: &TelperionMesh| area(&wood_triangles(mesh, level));
            let sum = |of: &dyn Fn(&TelperionMesh) -> f64| -> f64 {
                stems.iter().map(|stem| of(stem)).sum()
            };
            let had = bark(&piece).0;
            assert!((sum(&|stem| bark(stem).0) - had).abs() < 1e-6 * had);
            let had = bare(&piece).0;
            assert!((sum(&|stem| bare(stem).0) - had).abs() < 1e-6 * had);
            // How far each is from closed by its own faces.
            let open = |mesh: &TelperionMesh| {
                let (bark, face) = (bark(mesh).1, bare(mesh));
                let left: f64 = (0..3).map(|c| (bark[c] + face.1[c]).powi(2)).sum();
                (left.sqrt(), face.0)
            };
            // The coarser levels leave thin twigs open. At the finest the cut
            // itself may, by a square millimetre: a stem by no more than all.
            let (had, _) = open(&piece);
            for stem in stems.iter().filter(|_| level == 0) {
                let (left, face) = open(stem);
                assert!(face > 0.0 && left < had + 1e-3 * face, "{left} is open");
            }
        }
        let sum = |of: &dyn Fn(&TelperionMesh) -> usize| -> usize {
            stems.iter().map(|stem| of(stem)).sum()
        };
        assert_eq!(sum(&|m| m.leaf_count as usize), piece.leaf_count as usize);
        assert_eq!(
            sum(&|m| m.foliage_instances.len()),
            piece.foliage_instances.len()
        );
        let kg: Vec<_> = stems.iter().map(|stem| mass(stem).mass_kg).collect();
        let (all, whole) = (kg.iter().sum::<f64>(), mass(&piece).mass_kg);
        assert!((all - whole).abs() < 1e-6 * whole);
        let kg = &kg[..heavy];
        assert!(kg.is_sorted_by(|a, b| a >= b) && kg.iter().all(|&kg| kg >= least_kg));
        for stem in &stems {
            let at = |k: u32| stem.capsules.get(k as usize);
            let tied = stem.capsules.iter().enumerate();
            let tied = tied.filter(|(_, c)| c.parent_capsule != u32::MAX);
            for (k, c) in tied {
                assert!((c.parent_capsule as usize) < k && at(c.parent_capsule).is_some());
            }
        }
    }
}

/// A thin bough has capsules along its length too, not at its foot alone: on
/// those it lies down.
#[test]
fn a_stem_can_lie_on_its_capsules() {
    for (species, age, height) in [("silver-birch", 20, 1.3), ("silver-birch", 20, 3.5)] {
        let grown = Grown::new(species, &[], age);
        let whole = grown.seasonal();
        for stem in &parted(&felled(&whole, &grown, height), 1.0)[0] {
            let points = || stem.capsules.iter().flat_map(|c| [vec(c.a), vec(c.b)]);
            let along = points().flat_map(|a| points().map(move |b| a.distance(b)));
            let along = along.fold(0.0, f64::max);
            let size = (stem.bounds.max - stem.bounds.min).length();
            let kg = mass(stem).mass_kg;
            println!(
                "{kg:.1} kg: {} capsules on {along:.2} m of {size:.2}",
                stem.capsules.len()
            );
            assert!(along > 0.25 * size, "{kg} kg lies on {along} m of {size}");
        }
    }
}

/// How far apart the rounds of two capsules are, below nothing where they reach
/// into each other.
fn apart(x: &TelperionCapsule, y: &TelperionCapsule) -> f64 {
    let [a, b, p, q] = [x.a, x.b, y.a, y.b].map(vec);
    between(a, b, p, q) - f64::from(x.radius + y.radius)
}

/// Every capsule of one of the bodies a level cut leaves of `whole`, beside
/// every one of another, and how far apart they are.
fn beside(whole: &TelperionMesh, grown: &Grown, height: f32, mut pair: impl FnMut([u32; 2], f64)) {
    let [stump, piece] = cut(whole, grown, &saw([0., height, 0.], DOWN)).unwrap();
    let mut others = vec![stump];
    for stem in parted(&piece, 1.0).into_iter().next().unwrap() {
        for y in others.iter().flat_map(|other| &other.capsules) {
            for x in &stem.capsules {
                pair([y.run_id, x.run_id], apart(x, y));
            }
        }
        others.push(stem);
    }
}

/// Two bodies that start in each other are thrown apart: no stem's capsules
/// reach into the stump's, nor into another stem's.
#[test]
fn stems_start_beside_each_other_and_the_stump() {
    for (species, age, height) in [("silver-birch", 20, 1.3), ("oregon-white-oak", 60, 6.7)] {
        let grown = Grown::new(species, &[], age);
        let mut whole = grown.seasonal();
        // Capsules know no levels, and a cut holds the mesh and both halves.
        whole.wood_levels = Vec::new();
        beside(&whole, &grown, height, |runs, apart| {
            assert!(apart > -0.005, "{species}: {apart} m between {runs:?}");
        });
    }
}

/// Limbs that are clear of each other in the wood are so as two bodies, at any
/// height and on a stump that is sawn again. Two pairs of this oak's have grown
/// through each other, 46 and 35 mm deep: a cut adds nothing to what their
/// capsules reach into each other on the whole tree.
#[test]
fn no_cut_pushes_two_limbs_into_each_other() {
    let grown = Grown::new("oregon-white-oak", &[], 60);
    let mut whole = ptr::null_mut();
    // Its limbs have three sides: capsules follow the wood's course and not its
    // mesh, and to cut one with all its sides this often takes over a GiB.
    let built =
        unsafe { telperion_session_build_seasonal_mesh(grown.0, 0.0, 0.0, 1.0, 3, &mut whole) };
    assert_eq!(built, TelperionStatus::Ok);
    let mut whole = unsafe { Box::from_raw(whole) };
    whole.wood_levels = Vec::new();
    let limbs = vec![0; whole.curve.runs.len()];
    let fine = crate::cut_mesh::fine_capsules(&whole.curve, &limbs).unwrap();
    let standing = |runs: [u32; 2]| {
        let [of, other] = runs.map(|run| fine.iter().filter(move |c| c.run_id == run));
        let pairs = of.flat_map(|x| other.clone().map(move |y| apart(x, y)));
        pairs.fold(0.0, f64::min)
    };
    let mut known = std::collections::BTreeMap::new();
    let [stump, _] = cut(&whole, &grown, &saw([0., 11.0, 0.], DOWN)).unwrap();
    let cuts = (0..26).map(|step| (&whole, step));
    for (tree, step) in cuts.chain((20..26).map(|step| (&stump, step))) {
        let height = 4.5 + 0.2 * step as f32;
        beside(tree, &grown, height, |runs, apart| {
            if apart < -0.005 {
                let stood = *known.entry(runs).or_insert_with(|| standing(runs));
                assert!(
                    apart > stood - 0.005,
                    "{height} m: {apart} m between {runs:?}, {stood} m uncut"
                );
            }
        });
    }
    println!("reach into each other uncut: {known:?}");
    assert!(known.keys().eq([&[42, 35], &[46, 1243]]), "{known:?}");
}

/// The leaf bases on a palm's trunk that the saw goes through too, and limbs
/// cut where they still are one trunk.
#[test]
fn wood_that_touches_at_the_cut_is_one_stem() {
    for (species, age, height, runs) in [("date-palm", 25, 1.3, 4), ("japanese-maple", 30, 0.3, 3)]
    {
        let grown = Grown::new(species, &[], age);
        let whole = grown.seasonal();
        let piece = felled(&whole, &grown, height);
        let view = faces(&piece, 0);
        let places = 4 * view.vertex_count as usize;
        let places = unsafe { slice::from_raw_parts(view.places, places) };
        let mut rows: Vec<_> = places
            .as_chunks::<4>()
            .0
            .iter()
            .map(|p| p[0] as u32)
            .collect();
        rows.dedup();
        assert_eq!(rows.len(), runs, "{species} shows so many faces");
        assert_eq!(count(&piece, 0.0), [1, 0], "{species}");
    }
}

/// None is lost by its weight, and there is always one that is heavy.
#[test]
fn the_least_weight_only_says_which_share_a_mesh() {
    let grown = Grown::new("silver-birch", &[], 20);
    let piece = felled(&grown.seasonal(), &grown, 3.5);
    let counts = [0.0, 0.01, 0.1, 1.0, 10.0, 1e6].map(|kg| count(&piece, kg));
    println!("{counts:?}");
    let [all, none] = counts[0];
    assert!(all > 20 && none == 0 && counts.is_sorted_by(|a, b| a[1] <= b[1]));
    for [meshes, loose] in &counts[1..] {
        assert_eq!(meshes - 1 + loose, all);
    }
    assert_eq!(counts[5], [2, all - 1]);
}

/// Each light stem starts where the wind held it, falls by itself and lies on
/// the ground with its leaves.
#[test]
fn light_stems_fall_each_by_itself() {
    let grown = Grown::new("silver-birch", &[], 20);
    let whole = grown.seasonal();
    let tree = blown(&whole);
    let piece = felled(&whole, &grown, 3.5);
    let run_to_limb = &piece
        .cut
        .as_ref()
        .unwrap()
        .fell
        .as_ref()
        .unwrap()
        .run_to_limb;
    let [_, light] = parted(&piece, 1.0);
    let (light, twigs) = (&light[0], count(&piece, 1.0)[1]);
    let limbs = light.foliage_instances.iter().map(|leaf| leaf.limb_id);
    assert!(light.leaf_count > 100 && limbs.max().unwrap() < twigs);
    let mut points = Vec::new();
    for level in [&light.wood]
        .into_iter()
        .chain(light.wood_levels.iter().map(|l| &l.wood))
    {
        let stops = level.runs.iter().skip(1).map(|run| run[1] as usize);
        let stops = stops.chain([level.indices.len()]);
        for (&[run, first], stop) in level.runs.iter().zip(stops) {
            for &v in level.indices[first as usize..stop].iter().step_by(97) {
                let v = v as usize;
                let rest = [0, 1, 2].map(|c| level.positions[3 * v + c]);
                assert!(level.limb_ids[v] < twigs);
                points.push((level.limb_ids[v], run_to_limb[run as usize], rest));
            }
        }
    }
    let solver = made(light);
    // The oak has these limbs and more, and the birch grew on in a year.
    for (name, age) in [("oregon-white-oak", 15), ("silver-birch", 21)] {
        let other = made(&Grown::new(name, &[], age).seasonal());
        let none = ptr::null_mut();
        let refused = unsafe { telperion_wind_go_on_from(solver, other, none, none) };
        assert_eq!(refused, TelperionStatus::ErrInvalidArg, "{name}");
        for &(limb, _, rest) in &points {
            assert!(at(solver, limb, rest).distance(vec(rest)) < 1e-5);
        }
        unsafe { telperion_wind_free(other) };
    }
    let (mut shift, mut turn) = ([0.0f32; 3], [0.0f32; 4]);
    let (to, by) = (shift.as_mut_ptr(), turn.as_mut_ptr());
    let went = unsafe { telperion_wind_go_on_from(solver, tree, to, by) };
    assert_eq!((went, shift), (TelperionStatus::Ok, [0.0; 3]));
    // Stiff at once, a twig the wind bent moves its side twigs by a little.
    let (mut jump, mut size) = (vec![0.0f64; twigs as usize], vec![0.0f64; twigs as usize]);
    for &(limb, held, rest) in &points {
        let k = limb as usize;
        jump[k] = jump[k].max(at(solver, limb, rest).distance(at(tree, held, rest)));
        let first = points.iter().find(|p| p.0 == limb).unwrap().2;
        size[k] = size[k].max(vec(rest).distance(vec(first)));
    }
    let shares = jump
        .iter()
        .zip(&size)
        .map(|(jump, size)| jump / size.max(0.1));
    println!("{twigs} twigs jump {jump:.3?}");
    assert!(shares.fold(0.0, f64::max) < 0.1, "{jump:.3?} of {size:.3?}");
    let plane = TelperionGroundPlane {
        point: [0.0; 3],
        normal: [0.0, 1.0, 0.0],
        stiffness: 1.0,
        friction: 0.6,
    };
    let planes = vec![plane; twigs as usize];
    let laid = unsafe { telperion_wind_apply_ground_planes(solver, planes.as_ptr(), twigs) };
    assert_eq!(
        (laid, unsafe { telperion_wind_lies(solver) }),
        (TelperionStatus::Ok, 0)
    );
    let mut frames = 0;
    while unsafe { telperion_wind_lies(solver) } == 0 {
        frames += 1;
        let seconds = 5.0 + frames as f32 / 60.0;
        let step = unsafe { telperion_wind_step(solver, seconds, 0.5, 30.0, 0.5) };
        assert_eq!(step, TelperionStatus::Ok);
        assert!(frames < 1200, "still not at rest");
    }
    println!("all lie after {frames} frames");
    let mut lowest = vec![f64::INFINITY; twigs as usize];
    for &(limb, _, rest) in &points {
        let low = &mut lowest[limb as usize];
        *low = low.min(at(solver, limb, rest).y);
    }
    println!("{lowest:.3?}");
    assert!(
        lowest.iter().all(|low| (-0.03..0.03).contains(low)),
        "{lowest:?}"
    );
    unsafe { (telperion_wind_free(solver), telperion_wind_free(tree)) };
}

/// One body cannot stand on two feet. Each stem has a foot of its own, so each
/// starts where the wind held it.
#[test]
fn each_stem_starts_where_the_wind_held_it() {
    let grown = Grown::new("silver-birch", &[], 20);
    let whole = grown.seasonal();
    let tree = blown(&whole);
    for stem in &parted(&felled(&whole, &grown, 1.3), 1.0)[0] {
        let solver = made(stem);
        let (mut shift, mut turn) = ([0.0f32; 3], [0.0f32; 4]);
        let (to, by) = (shift.as_mut_ptr(), turn.as_mut_ptr());
        let went = unsafe { telperion_wind_go_on_from(solver, tree, to, by) };
        assert_eq!(went, TelperionStatus::Ok);
        let [x, y, z, w] = turn.map(f64::from);
        let axis = Vec3::new(x, y, z);
        let (mut jump, mut lean) = (0.0f64, 0.0f64);
        for capsule in &stem.capsules {
            let own = at(solver, capsule.limb_id, capsule.a);
            let turned = own + (axis.cross(own) * w + axis.cross(axis.cross(own))) * 2.0;
            let held = at(tree, capsule.limb_id, capsule.a);
            jump = jump.max((turned + vec(shift)).distance(held));
            lean = lean.max(held.distance(vec(capsule.a)));
        }
        println!("{:.1} kg: {jump:.4} m of {lean:.4}", mass(stem).mass_kg);
        assert!(jump <= 0.04 * lean, "{jump} m of {lean}");
        unsafe { telperion_wind_free(solver) };
    }
    unsafe { telperion_wind_free(tree) };
}

#[test]
fn only_a_piece_is_parted() {
    let grown = Grown::new("silver-birch", &[], 20);
    let whole = grown.seasonal();
    let [standing, piece] = cut(&whole, &grown, &saw([0., 1.3, 0.], DOWN)).unwrap();
    let stem = parted(&piece, 1.0)[0].swap_remove(0);
    let [mut count, mut loose] = [7; 2];
    for (mesh, least_kg) in [
        (&whole, 1.0),
        (&standing, 1.0),
        (&stem, 1.0),
        (&piece, -1.0),
        (&piece, f64::NAN),
    ] {
        let none = ptr::null_mut();
        let read =
            unsafe { telperion_mesh_stems(&**mesh, least_kg, none, 0, &mut count, &mut loose) };
        assert_eq!((read, count, loose), (TelperionStatus::ErrInvalidArg, 0, 0));
    }
}

/// How far each leaf of `mesh` is from the nearest wood of its own runs and of
/// the others, in metres.
fn leaves_off(mesh: &TelperionMesh, runs: &[u32], others: &[u32]) -> f64 {
    let curve = &mesh.curve;
    let near = |runs: &[u32], at: Vec3| {
        let legs = runs.iter().flat_map(|&run| {
            let points = curve.run_points(&curve.runs[run as usize]);
            points.windows(2).map(|p| (p[0].centre, p[1].centre))
        });
        legs.fold(f64::INFINITY, |least, (a, b)| {
            let way = b - a;
            let share = ((at - a).dot(way) / way.dot(way).max(1e-12)).clamp(0.0, 1.0);
            least.min(at.distance(a + way * share))
        })
    };
    let leaves = mesh.foliage_instances[..mesh.leaf_count as usize].iter();
    let off = leaves.map(|leaf| {
        let [x, y, z] = [12, 13, 14].map(|c| f64::from(leaf.transform[c]));
        let at = Vec3::new(x, y, z);
        near(runs, at) - near(others, at)
    });
    off.fold(0.0, f64::max)
}

/// No part of a stem hangs in the air beside it, and no leaf on another's twig.
#[test]
fn every_part_of_a_stem_is_joined_to_it() {
    let grown = Grown::new("silver-birch", &[], 20);
    let whole = grown.seasonal();
    let piece = felled(&whole, &grown, 3.5);
    let ends = &piece
        .cut
        .as_ref()
        .unwrap()
        .fell
        .as_ref()
        .unwrap()
        .parting
        .ends;
    let runs_of = |mesh: &TelperionMesh| mesh.wood.runs.iter().map(|r| r[0]).collect::<Vec<_>>();
    let all = runs_of(&piece);
    let [each, _] = parted(&piece, 0.0);
    let stems = each.iter().map(|stem| runs_of(stem));
    let stems: Vec<_> = stems.collect();
    let [heavy, light] = parted(&piece, 1.0);
    // The twigs are the light stems in their order.
    let (own, twigs) = stems.split_at(heavy.len());
    assert!(heavy
        .iter()
        .zip(own)
        .all(|(stem, own)| runs_of(stem) == *own));
    assert_eq!(
        runs_of(&light[0]).len(),
        twigs.iter().map(|t| t.len()).sum::<usize>()
    );
    for stem in &each {
        let runs = runs_of(stem);
        // The run each hangs on, or the first it touches where both are cut.
        let mut tied: Vec<_> = runs.clone();
        let place = |run: u32| runs.iter().position(|&r| r == run);
        let mut tie = |a: usize, b: usize| {
            let (from, to) = (tied[a].max(tied[b]), tied[a].min(tied[b]));
            tied.iter_mut()
                .filter(|t| **t == from)
                .for_each(|t| *t = to);
        };
        for (k, &run) in runs.iter().enumerate() {
            let cut = |run: u32| ends.iter().find(|end| end.run == run);
            match cut(run) {
                None => tie(k, place(piece.curve.runs[run as usize].parent).unwrap()),
                Some(a) => runs.iter().enumerate().for_each(|(l, &other)| {
                    let touches = |b: &telperion_core::surface::LimbEnd| {
                        a.centre.distance(b.centre) < a.radius + b.radius
                    };
                    if cut(other).is_some_and(touches) {
                        tie(k, l);
                    }
                }),
            }
        }
        tied.sort_unstable();
        tied.dedup();
        assert_eq!(
            tied.len(),
            1,
            "{:.1} kg in {} parts",
            mass(&stem).mass_kg,
            tied.len()
        );
        let others: Vec<_> = all.iter().copied().filter(|r| !runs.contains(r)).collect();
        let off = leaves_off(stem, &runs, &others);
        assert!(off < 0.01, "a leaf is {off} m nearer to another stem");
    }
}
