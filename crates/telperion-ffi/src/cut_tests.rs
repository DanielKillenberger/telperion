use crate::*;
use std::ptr;

/// The highest vertex of the wood `session` is drawn with.
unsafe fn wood_top(session: *const TelperionSession) -> f32 {
    let mut mesh: *mut TelperionMesh = ptr::null_mut();
    let built = telperion_session_build_mesh(session, 0., 0., 1., 0, &mut mesh);
    assert_eq!(built, TelperionStatus::Ok);
    let mut wood = std::mem::MaybeUninit::<TelperionWoodView>::uninit();
    assert_eq!(
        telperion_mesh_wood(mesh, wood.as_mut_ptr()),
        TelperionStatus::Ok
    );
    let wood = wood.assume_init();
    let positions = std::slice::from_raw_parts(wood.positions, 3 * wood.vertex_count as usize);
    let top = positions.chunks_exact(3).map(|p| p[1]);
    let top = top.fold(f32::MIN, f32::max);
    telperion_mesh_free(mesh);
    top
}

/// The mesh an engine draws ends at the cut, its twigs included: no wood
/// stands higher over the plane than a cut limb is thick.
#[test]
fn the_wood_mesh_ends_where_the_session_was_cut() {
    unsafe {
        let session = test_support::session("yoshino-cherry", &[], 7, 26);
        let grown = telperion_session_step_year(session, 26, ptr::null_mut());
        assert_eq!(grown, TelperionStatus::Ok);

        let height = 0.6 * wood_top(session);
        let mut region: TelperionCutRegion = std::mem::zeroed();
        region.kind = TELPERION_CUT_HALF_SPACE;
        region.origin = [0., height, 0.];
        region.normal = [0., -1., 0.];
        let mut out = std::mem::MaybeUninit::<TelperionCutOutcome>::uninit();
        let cut = telperion_session_add_cut(session, &region, out.as_mut_ptr());
        assert_eq!(cut, TelperionStatus::Ok);
        assert!(out.assume_init().removed_carbon > 0.);
        let over = wood_top(session) - height;
        println!("cut at {height:.3} m, wood {over:.3} m over it");
        assert!(over < 0.1);
        telperion_session_free(session);
    }
}
