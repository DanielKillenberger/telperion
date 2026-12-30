//! A cut tree is saved as its family and its cuts, and grown again from them.
use super::*;
use std::ffi::CString;

/// Where each leaf of `mesh` stands, in centimetres.
fn leaves(mesh: &TelperionMesh) -> Vec<[f32; 3]> {
    unsafe {
        let mut view = std::mem::zeroed();
        let read = telperion_mesh_foliage(mesh, &mut view);
        assert_eq!(read, TelperionStatus::Ok);
        let all = slice::from_raw_parts(view.instances, view.total_count as usize);
        let leaf = |of: &&TelperionFoliageInstance| of.organ_flag & TELPERION_ORGAN_FLOWER == 0;
        let at = |of: &TelperionFoliageInstance| [12, 13, 14].map(|c| 100.0 * of.transform[c]);
        all.iter().filter(leaf).map(at).collect()
    }
}

/// The leaves of each tree that have none of their own in the other within a
/// centimetre. Each is the match of one alone, the closest first.
fn alone(trees: [&[[f32; 3]]; 2]) -> [Vec<[f32; 3]>; 2] {
    let [a, b] = trees;
    let mut by_height: Vec<usize> = (0..b.len()).collect();
    by_height.sort_by(|&i, &j| b[i][1].total_cmp(&b[j][1]));
    let mut pairs = Vec::new();
    for (i, p) in a.iter().enumerate() {
        let from = by_height.partition_point(|&j| b[j][1] < p[1] - 1.0);
        let level = by_height[from..].iter();
        for &j in level.take_while(|&&j| b[j][1] <= p[1] + 1.0) {
            let off = (0..3).map(|c| (p[c] - b[j][c]).powi(2)).sum::<f32>();
            if off < 1.0 {
                pairs.push((off, i, j));
            }
        }
    }
    pairs.sort_by(|x, y| x.0.total_cmp(&y.0));
    let mut met = trees.map(|all| vec![false; all.len()]);
    for (_, i, j) in pairs {
        if !met[0][i] && !met[1][j] {
            (met[0][i], met[1][j]) = (true, true);
        }
    }
    [0, 1].map(|t| {
        let left = trees[t].iter().zip(&met[t]).filter(|(_, met)| !**met);
        left.map(|(p, _)| *p).collect()
    })
}

/// Opens `text`, a saved tree, and grows it to `age`.
unsafe fn opened(text: *const std::ffi::c_char, age: u32) -> *mut TelperionSession {
    let (mut family, mut seed, mut years) = (ptr::null_mut(), 0, 0);
    let read = telperion_family_open(text, &mut family, &mut seed, &mut years);
    assert_eq!(read, TelperionStatus::Ok);
    let mut session = ptr::null_mut();
    let made = telperion_session_create(family, seed, years, &mut session);
    assert_eq!(made, TelperionStatus::Ok);
    telperion_text_free(family);
    let grown = telperion_session_step_year(session, age, ptr::null_mut());
    assert_eq!(grown, TelperionStatus::Ok);
    session
}

/// A birch cut at half its height, as a game cuts it on screen, is the same
/// tree when it is loaded.
#[test]
fn a_cut_tree_loads_as_it_was_seen() {
    unsafe {
        let mut text = ptr::null_mut();
        let read = telperion_preset_family(c"silver-birch".as_ptr(), &mut text);
        assert_eq!(read, TelperionStatus::Ok);
        let rows = CString::new(r#"{"/skeleton/seed": 7, "/age": 20}"#).unwrap();
        let mut saved = ptr::null_mut();
        let made = telperion_family_change(text, rows.as_ptr(), &mut saved);
        assert_eq!(made, TelperionStatus::Ok);
        telperion_text_free(text);

        let grown = Grown::of(opened(saved, 20), 20);
        let whole = grown.seasonal();
        let view = wood(&whole, 0);
        let places = slice::from_raw_parts(view.positions, 3 * view.vertex_count as usize);
        let ups = places.as_chunks::<3>().0.iter().map(|p| p[1]);
        let height = 0.5 * ups.fold(0.0, f32::max);
        let mut region = saw([0.0, height, 0.0], [0.0, -1.0, 0.0]);
        let [standing, _] = cut(&whole, &grown, &region).unwrap();

        let again = Grown::of(opened(saved, 20), 20);
        telperion_text_free(saved);
        region.kind = TELPERION_CUT_PLANES;
        region.plane_count = 1;
        region.plane_points[0] = region.origin;
        region.plane_normals[0] = region.normal;
        let done = telperion_session_cut(again.0, &region, ptr::null(), ptr::null_mut());
        assert_eq!(done, TelperionStatus::Ok);
        let back = again.seasonal();

        let [was, is] = [&standing, &back].map(|mesh| leaves(mesh));
        let left = alone([&was, &is]);
        println!(
            "cut at {height} m: {} leaves, loaded {}",
            was.len(),
            is.len()
        );
        println!("without a match: {left:?}");
        // The drawn tree is parted by places stored to about a tenth of a
        // millimetre and the grown one by exact ones, so a leaf that near the
        // saw may stand on either side (owner, 30 Dec 2026). It was one leaf
        // when this was written, and more would hide a fault.
        let at_saw = |p: &[f32; 3]| (p[1] - 100.0 * height).abs() <= 0.01;
        assert!(left.iter().flatten().all(at_saw), "{left:?}");
        assert!(left.iter().flatten().count() <= 3, "{left:?}");
    }
}
