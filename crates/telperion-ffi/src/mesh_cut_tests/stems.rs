//! `telperion_mesh_stems`: a piece parts into the stems nothing joins, and
//! they are the piece, no more and no less.
use super::*;

const DOWN: [f32; 3] = [0., -1., 0.];

fn count(piece: &TelperionMesh, least_kg: f64) -> u32 {
    let mut count = 0;
    let read = unsafe { telperion_mesh_stems(piece, least_kg, ptr::null_mut(), 0, &mut count) };
    assert_eq!(read, TelperionStatus::Ok);
    count
}

fn stems(piece: &TelperionMesh, least_kg: f64) -> Vec<Box<TelperionMesh>> {
    let mut out = vec![ptr::null_mut(); count(piece, least_kg) as usize];
    let (mut count, room) = (0, out.len() as u32);
    unsafe {
        let made = telperion_mesh_stems(piece, least_kg, out.as_mut_ptr(), room, &mut count);
        assert_eq!((made, count), (TelperionStatus::Ok, room));
        out.into_iter().map(|stem| Box::from_raw(stem)).collect()
    }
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
        let stems = stems(&piece, least_kg);
        println!("at {height} m from {least_kg} kg: {} stems", stems.len());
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
        assert_eq!(sum(&|m| m.capsules.len()), piece.capsules.len());
        let kg: Vec<_> = stems.iter().map(|stem| mass(stem).mass_kg).collect();
        let (all, whole) = (kg.iter().sum::<f64>(), mass(&piece).mass_kg);
        assert!((all - whole).abs() < 1e-6 * whole);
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

/// The leaf bases on a palm's trunk that the saw goes through too, and limbs
/// cut where they still are one trunk.
#[test]
fn wood_that_touches_at_the_cut_is_one_stem() {
    for (species, age, height, runs) in [("date-palm", 25, 1.3, 3), ("japanese-maple", 30, 0.3, 3)]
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
        assert_eq!(count(&piece, 0.0), 1, "{species}");
    }
}

/// A light stem falls with the nearest heavy one, and where all are light with
/// the heaviest: none is lost and there is always one.
#[test]
fn the_least_weight_only_gathers_stems() {
    let grown = Grown::new("silver-birch", &[], 20);
    let piece = felled(&grown.seasonal(), &grown, 3.5);
    let counts = [0.0, 0.01, 0.1, 1.0, 10.0, 1e6].map(|kg| count(&piece, kg));
    println!("{counts:?}");
    assert!(counts.is_sorted_by(|a, b| a >= b) && counts[0] > 20);
    assert_eq!(counts[5], 1);
}

/// One body cannot stand on two feet. Each stem has a foot of its own, so each
/// starts where the wind held it.
#[test]
fn each_stem_starts_where_the_wind_held_it() {
    let vec = |p: [f32; 3]| Vec3::new(p[0].into(), p[1].into(), p[2].into());
    let made = |mesh: &TelperionMesh| unsafe {
        let mut solver = ptr::null_mut();
        let made = telperion_wind_create(mesh, &mut solver);
        assert_eq!(made, TelperionStatus::Ok);
        solver
    };
    let at = |solver, limb, rest: [f32; 3]| unsafe {
        let mut out = [0.0f32; 3];
        let (to, turn) = (out.as_mut_ptr(), ptr::null_mut());
        let read = telperion_wind_deform_twig_point(solver, limb, rest.as_ptr(), to, turn);
        assert_eq!(read, TelperionStatus::Ok);
        vec(out)
    };
    let grown = Grown::new("silver-birch", &[], 20);
    let whole = grown.seasonal();
    let tree = made(&whole);
    for frame in 0..120 {
        let seconds = 3.0 + frame as f32 / 60.0;
        let step = unsafe { telperion_wind_step(tree, seconds, 0.5, 30.0, 0.5) };
        assert_eq!(step, TelperionStatus::Ok);
    }
    for stem in stems(&felled(&whole, &grown, 1.3), 1.0) {
        let solver = made(&stem);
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
        println!("{:.1} kg: {jump:.4} m of {lean:.4}", mass(&stem).mass_kg);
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
    let stem = stems(&piece, 1.0).swap_remove(0);
    let mut count = 7;
    for (mesh, least_kg) in [
        (&whole, 1.0),
        (&standing, 1.0),
        (&stem, 1.0),
        (&piece, -1.0),
        (&piece, f64::NAN),
    ] {
        let none = ptr::null_mut();
        let read = unsafe { telperion_mesh_stems(&**mesh, least_kg, none, 0, &mut count) };
        assert_eq!((read, count), (TelperionStatus::ErrInvalidArg, 0));
    }
}
