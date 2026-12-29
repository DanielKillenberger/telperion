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

/// How many of `a` have none of `b` within a centimetre.
fn alone(a: &[[f32; 3]], b: &[[f32; 3]]) -> usize {
    let near = |p: &[f32; 3]| {
        let off = |q: &[f32; 3]| (0..3).map(|c| (p[c] - q[c]).powi(2)).sum::<f32>();
        b.iter().any(|q| off(q) < 1.0)
    };
    a.iter().filter(|p| !near(p)).count()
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
        let (lost, new) = (alone(&was, &is), alone(&is, &was));
        println!(
            "cut at {height} m: {} leaves, loaded {}",
            was.len(),
            is.len()
        );
        println!("{lost} lost, {new} new");
        assert_eq!((was.len(), lost, new), (is.len(), 0, 0));
    }
}
