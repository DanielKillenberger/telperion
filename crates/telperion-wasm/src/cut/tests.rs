use super::*;
use telperion_core::presets;

fn hold(id: &str) -> Held {
    aged(id, 20.0)
}

fn aged(id: &str, age: f64) -> Held {
    let mut family = presets::by_identity(id).unwrap();
    family.age = age;
    family.skeleton.seed = 42;
    Held::of(&params::metadata(&family)).unwrap().0
}

fn felled(tool: Value) -> Value {
    json!({"region": [{"point": [0, 1, 0], "normal": [0, -1, 0]}], "tool": tool})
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
        assert!(tree.cut(&json!({"region": wrong, "tool": "axe"})).is_err());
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
    let sky = json!({"region": [{"point": [0, 900, 0], "normal": [0, -1, 0]}], "tool": "axe"});
    assert_eq!(tree.cut(&sky), Ok(Value::Null));
}

#[test]
fn a_side_off_leaves_faces_of_whole_numbers_on_every_twig() {
    for (id, age) in [("silver-birch", 20.0), ("scots-pine", 48.0)] {
        for tool in ["chainsaw", "axe", "break"] {
            let mut tree = aged(id, age);
            let side =
                json!({"region": [{"point": [0.6, 0, 0], "normal": [-1, 0, 0]}], "tool": tool});
            tree.cut(&side).unwrap();
            for fine in [false, true] {
                tree.face(fine).unwrap();
                let faces = &tree.faces;
                let bad = faces.positions.iter().position(|v| !v.is_finite());
                let row = bad.map(|k| {
                    let row = faces.places[k / 3 * 3] as usize;
                    (k, faces.table[row..row + ROW].to_vec())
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

/// A page moves a chunk that falls whole as it stands, so what the cut took
/// off a limb's foot in it would come back.
#[test]
fn a_chunk_a_foot_was_taken_off_does_not_fall_whole() {
    let mut chunk = telperion_core::surface::PartedChunk::default();
    chunk.indices[1] = vec![0, 1, 2];
    assert_eq!(way(&chunk), 1);
    chunk.lost = true;
    assert_eq!(way(&chunk), 2);
    chunk.lost = false;
    let corner = telperion_core::surface::Between {
        from: 0,
        to: 1,
        share: 0.5,
    };
    chunk.divided[1] = vec![corner; 3];
    assert_eq!(way(&chunk), 2);
}
