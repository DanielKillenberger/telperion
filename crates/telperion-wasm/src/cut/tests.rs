use super::*;
use telperion_core::presets;

fn hold(id: &str) -> Held {
    aged(id, 20.0)
}

fn aged(id: &str, age: f64) -> Held {
    seeded(id, age, 42)
}

fn seeded(id: &str, age: f64, seed: u32) -> Held {
    let mut family = presets::by_identity(id).unwrap();
    family.age = age;
    family.skeleton.seed = seed;
    Held::of(&params::metadata(&family)).unwrap().0
}

/// All over one metre, off.
fn felled(tool: Value) -> Value {
    sawn(json!([{"point": [0, 1, 0], "normal": [0, -1, 0]}]), tool)
}

fn sawn(region: Value, tool: Value) -> Value {
    let ground = json!({"point": [0, 0, 0], "normal": [0, 1, 0]});
    json!({"region": region, "tool": tool, "smallest": 1, "ground": ground})
}

#[test]
fn a_tool_is_named_or_numbered_and_anything_else_is_refused() {
    let numbers = CutTool::AXE.numbers();
    assert_eq!(names(&json!("axe")), Ok(CutTool::AXE));
    assert_eq!(names(&json!(numbers)), Ok(CutTool::AXE));
    for wrong in [
        json!("spoon"),
        json!(numbers[1..]),
        json!(null),
        json!(vec!["a"; 11]),
    ] {
        assert!(names(&wrong).is_err(), "{wrong}");
    }
    let mut tree = hold("silver-birch");
    for wrong in [
        json!([]),
        json!(null),
        json!([{"point": [0, 1], "normal": [0, 1, 0]}]),
    ] {
        assert!(tree.cut(&sawn(wrong, json!("axe"))).is_err());
    }
}

#[test]
fn a_face_has_a_row_for_every_point_of_it() {
    let mut tree = hold("silver-birch");
    assert!(tree.face(false).is_err(), "nothing was cut");
    tree.cut(&felled(json!("break"))).unwrap();
    let mut sizes = Vec::new();
    for fine in [false, true] {
        tree.face(fine).unwrap();
        let faces = &tree.faces;
        let points = faces.positions.len() / 3;
        assert_eq!(
            (faces.normals.len(), faces.places.len()),
            (4 * points, 3 * points)
        );
        assert!(faces.indices.iter().all(|&v| (v as usize) < points));
        let place = faces.places[0] as usize;
        let [years, _, count] =
            [place + 30, place + 31, place + 32].map(|k| faces.table[k] as usize);
        let edges = &faces.table[years..years + count];
        assert!(
            edges.is_sorted() && edges[0] > 0.0,
            "the years, pith to bark"
        );
        sizes.push(points);
    }
    assert!(sizes[1] > 4 * sizes[0], "{sizes:?}");
}

#[test]
fn a_cut_through_the_air_takes_nothing() {
    let mut tree = hold("scots-pine");
    let sky = sawn(
        json!([{"point": [0, 900, 0], "normal": [0, -1, 0]}]),
        json!("axe"),
    );
    assert_eq!(tree.cut(&sky), Ok(Value::Null));
}

#[test]
fn a_side_off_leaves_faces_of_whole_numbers_on_every_twig() {
    for (id, age) in [("silver-birch", 20.0), ("scots-pine", 48.0)] {
        for tool in ["chainsaw", "axe", "break"] {
            let mut tree = aged(id, age);
            let side = json!([{"point": [0.6, 0, 0], "normal": [-1, 0, 0]}]);
            tree.cut(&sawn(side, json!(tool))).unwrap();
            for fine in [false, true] {
                tree.face(fine).unwrap();
                let faces = &tree.faces;
                let bad = faces.positions.iter().position(|v| !v.is_finite());
                let row = bad.map(|k| {
                    let row = faces.places[k / 3 * 3] as usize;
                    (
                        k,
                        faces.table[row..row + telperion_materials::cut::ROW].to_vec(),
                    )
                });
                assert_eq!(row, None, "{id} {tool} {fine}");
                assert!(faces
                    .table
                    .iter()
                    .chain(&faces.places)
                    .all(|v| v.is_finite()));
            }
        }
    }
}

/// Of each chunk every triangle that falls is some stem's, and once.
#[test]
fn the_stems_share_out_all_that_falls() {
    for (id, seed, height) in [
        ("silver-birch", 7, 1.3),
        ("oregon-white-oak", 42, 3.0),
        ("yoshino-cherry", 42, 2.5),
    ] {
        let mut tree = seeded(id, 20.0, seed);
        let level = json!([{"point": [0, height, 0], "normal": [0, -1, 0]}]);
        let said = tree.cut(&sawn(level, json!("chainsaw"))).unwrap();
        let cut = tree.cut.as_ref().unwrap();
        let stems = said["stems"].as_array().unwrap();
        let weight = |k: usize| stems[k][0].as_f64().unwrap();
        assert!((1..stems.len()).all(|k| weight(k) <= weight(k - 1)));
        let own = said["own"].as_u64().unwrap() as usize;
        println!("{id}: {} stems, {own} of their own", stems.len());
        assert!(stems.len() > 1 && (1..stems.len()).all(|k| (weight(k) >= 1.0) == (k < own)));
        for (chunk, fell) in cut.wood.iter().zip(&tree.fell) {
            let mut had = [chunk.indices[1].clone(), fell.indices.clone()];
            had.iter_mut().for_each(|had| had.sort_unstable());
            assert_eq!(had[0], had[1]);
            assert_eq!(fell.points.len(), chunk.divided[1].len());
            let sum = |k: usize| fell.stems.iter().map(|stem| stem[k]).sum::<usize>();
            assert_eq!([sum(1), sum(2)], [fell.indices.len(), fell.points.len()]);
        }
        // The core's own cut says by run what fell, and which stem each run is of.
        let mut twin = seeded(id, 20.0, seed).tree;
        let region = region(&json!([{"point": [0, height, 0], "normal": [0, -1, 0]}])).unwrap();
        let twin = twin.cut(&region, &CutTool::CHAINSAW).unwrap().unwrap();
        for (chunk, fell) in twin.wood.iter().zip(&tree.fell) {
            type Has = (Vec<u16>, Vec<Between>);
            let (mut wants, mut from) = (vec![Has::default(); stems.len()], [0; 2]);
            for &(run, to) in &chunk.fell {
                let want = &mut wants[twin.stems.of[run as usize] as usize];
                want.0.extend(&chunk.indices[1][from[0]..to[0]]);
                want.1.extend(&chunk.divided[1][from[1]..to[1]]);
                from = to;
            }
            let mut has = vec![Has::default(); stems.len()];
            from = [0; 2];
            for &[stem, indices, points] in &fell.stems {
                let to = [from[0] + indices, from[1] + points];
                has[stem].0.extend(&fell.indices[from[0]..to[0]]);
                has[stem].1.extend(&fell.points[from[1]..to[1]]);
                from = to;
            }
            assert_eq!(has, wants);
        }
        for (had, by_run) in [(&cut.leaves, &twin.leaves), (&cut.flowers, &twin.flowers)] {
            let of = |&[k, run]: &[u32; 2]| [k, twin.stems.of[run as usize]];
            assert_eq!(*had, by_run.iter().map(of).collect::<Vec<_>>());
        }
        assert!(!cut.leaves.is_empty());
        assert_eq!(cut.flowers.is_empty(), id != "yoshino-cherry");
        let several = |hung: &[[u32; 2]]| hung.iter().any(|hung| hung[1] > 0);
        assert!(several(&cut.leaves) && (cut.flowers.is_empty() || several(&cut.flowers)));
    }
}

/// No light stem stays in the air: each lies where its last frame has it.
#[test]
fn the_light_stems_fall_and_lie_down() {
    let mut tree = hold("oregon-white-oak");
    let level = json!([{"point": [0, 3, 0], "normal": [0, -1, 0]}]);
    let mut request = sawn(level, json!("chainsaw"));
    request["smallest"] = json!(1e9);
    let said = tree.cut(&request).unwrap();
    let twigs = said["stems"].as_array().unwrap().len() - 1;
    assert_eq!(said["own"], 1, "the heaviest is a piece whatever it weighs");
    let frames = tree.ways.as_chunks::<7>().0.chunks(twigs);
    println!("{twigs} twigs, {} frames", frames.len());
    assert!((2..(FRAMES * LONGEST) as usize).contains(&frames.len()));
    let (first, last) = (frames.clone().next().unwrap(), frames.last().unwrap());
    for (k, (from, to)) in first.iter().zip(last).enumerate() {
        let middle = said["stems"][1 + k][2].as_f64().unwrap() as f32;
        assert!(
            (from[1] - middle).abs() < 1e-4 && from[6] == 1.0,
            "{from:?}"
        );
        assert!(to[1] > -0.05 && to[1] < 0.5 * from[1], "{from:?} to {to:?}");
    }
    for wrong in [json!(-1), json!(null), json!("1")] {
        request["smallest"] = wrong;
        assert!(tree.cut(&request).is_err());
    }
}
