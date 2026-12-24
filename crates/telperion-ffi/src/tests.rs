use crate::*;
use std::ffi::{CStr, CString};
use std::ptr;

#[test]
fn abi_version_presets_and_462_float_blend_roundtrip() {
    assert_eq!(telperion_abi_version(), TELPERION_ABI_VERSION);
    let n = telperion_param_count();
    assert_eq!(n as usize, telperion_core::catalogue::entries().count());
    assert!(n >= 400);
    let presets = telperion_preset_count();
    assert!(presets >= 8);

    let mut info = TelperionPresetInfo {
        abi_id: 0,
        id: ptr::null(),
        name: ptr::null(),
        scientific_note: ptr::null(),
    };
    unsafe {
        assert_eq!(telperion_preset_info(0, &mut info), TelperionStatus::Ok);
        assert!(!info.id.is_null() && !info.name.is_null());

        let mut oak = vec![0.0f32; n as usize];
        let mut spruce = vec![0.0f32; n as usize];
        let mut blended = vec![0.0f32; n as usize];
        let oak_id = CString::new("oregon-white-oak").unwrap();
        let spruce_id = CString::new("norway-spruce").unwrap();
        assert_eq!(
            telperion_preset_params_by_id(oak_id.as_ptr(), oak.as_mut_ptr(), n),
            TelperionStatus::Ok
        );
        assert_eq!(
            telperion_preset_params_by_id(spruce_id.as_ptr(), spruce.as_mut_ptr(), n),
            TelperionStatus::Ok
        );
        assert_eq!(
            telperion_params_blend(oak.as_ptr(), spruce.as_ptr(), n, 0.5, blended.as_mut_ptr()),
            TelperionStatus::Ok
        );
        assert_ne!(oak, blended);

        // Exact f32 endpoint rounding regression: 0.8_f64 as f32 widens to 0.800000011920929_f64
        // (e.g. Scots pine's crownClearFrac = 0.8) and must round-trip cleanly, while 0.81 is refused.
        let clear_idx = telperion_core::catalogue::entries()
            .position(|e| e.path().ends_with("/crownClearFrac"))
            .expect("crownClearFrac catalogue entry");
        {
            let mut at_bound = oak.clone();
            at_bound[clear_idx] = 0.8f32;
            let mut s_bound: *mut TelperionSession = ptr::null_mut();
            assert_eq!(
                telperion_session_create(at_bound.as_ptr(), n, 7, 10, &mut s_bound),
                TelperionStatus::Ok
            );
            telperion_session_free(s_bound);

            let mut over_bound = oak.clone();
            over_bound[clear_idx] = 0.81f32;
            let mut s_over: *mut TelperionSession = ptr::null_mut();
            assert_eq!(
                telperion_session_create(over_bound.as_ptr(), n, 7, 10, &mut s_over),
                TelperionStatus::ErrInvalidArg
            );
        }
        assert_ne!(spruce, blended);

        // In-place aliasing blend `blend(a, b, n, 0.5, a)` must be sound and match out-of-place.
        let mut inplace = oak.clone();
        assert_eq!(
            telperion_params_blend(
                inplace.as_ptr(),
                spruce.as_ptr(),
                n,
                0.5,
                inplace.as_mut_ptr()
            ),
            TelperionStatus::Ok
        );
        for (x, y) in inplace.iter().zip(blended.iter()) {
            assert_eq!(x.is_nan(), y.is_nan());
            if !x.is_nan() {
                assert_eq!(x.to_bits(), y.to_bits());
            }
        }

        // Every shipped preset in CATALOGUE must round-trip cleanly through the 462-float f32 buffer.
        let mut buf = vec![0.0f32; n as usize];
        for idx in 0..presets {
            assert_eq!(
                telperion_preset_params(idx, buf.as_mut_ptr(), n),
                TelperionStatus::Ok,
                "preset {idx} export"
            );
            let mut sess: *mut TelperionSession = ptr::null_mut();
            assert_eq!(
                telperion_session_create(buf.as_ptr(), n, 7, 5, &mut sess),
                TelperionStatus::Ok,
                "preset {idx} session create failed: {:?}",
                CStr::from_ptr(telperion_last_error())
            );
            telperion_session_free(sess);
        }
    }
}

#[test]
fn null_pointers_and_bad_args_return_clean_status_without_panicking() {
    unsafe {
        assert_eq!(
            telperion_preset_info(0, ptr::null_mut()),
            TelperionStatus::ErrNullPtr
        );
        let msg = CStr::from_ptr(telperion_last_error()).to_str().unwrap();
        assert!(!msg.is_empty());

        assert_eq!(
            telperion_session_create(ptr::null(), 0, 1, 10, ptr::null_mut()),
            TelperionStatus::ErrNullPtr
        );
        assert_eq!(
            telperion_wind_step(ptr::null_mut(), 0.1, 0.5, 0.0, 0.5),
            TelperionStatus::ErrNullPtr
        );
        assert_eq!(
            telperion_mesh_leaf_element_lods(ptr::null(), ptr::null_mut()),
            TelperionStatus::ErrNullPtr
        );
        assert_eq!(
            telperion_mesh_organ_element_lods(ptr::null(), ptr::null_mut()),
            TelperionStatus::ErrNullPtr
        );
        assert_eq!(
            telperion_session_season_state(ptr::null(), 1.0, ptr::null_mut()),
            TelperionStatus::ErrNullPtr
        );
        assert_eq!(
            telperion_session_build_seasonal_mesh(ptr::null(), 1.0, 0.0, 1.0, 0, ptr::null_mut()),
            TelperionStatus::ErrNullPtr
        );
        telperion_session_free(ptr::null_mut());
        telperion_mesh_free(ptr::null_mut());
        telperion_wind_free(ptr::null_mut());
    }
}

#[test]
fn session_mesh_colliders_and_always_physical_wind_lifecycle() {
    let n = telperion_param_count();
    let mut params = vec![0.0f32; n as usize];
    let oak_id = CString::new("oregon-white-oak").unwrap();
    unsafe {
        assert_eq!(
            telperion_preset_params_by_id(oak_id.as_ptr(), params.as_mut_ptr(), n),
            TelperionStatus::Ok
        );

        let mut session: *mut TelperionSession = ptr::null_mut();
        assert_eq!(
            telperion_session_create(params.as_ptr(), n, 42, 20, &mut session),
            TelperionStatus::Ok
        );
        let mut age = 0u32;
        assert_eq!(
            telperion_session_step_year(session, 12, &mut age),
            TelperionStatus::Ok
        );
        assert_eq!(age, 12);

        let mut crown = TelperionCrownSummary {
            center: [0.0; 3],
            radius: 0.0,
            half_height: 0.0,
            leaf_area: 0.0,
            extinction_k: 0.0,
        };
        assert_eq!(
            telperion_session_crown_summary(session, &mut crown),
            TelperionStatus::Ok
        );
        assert!(crown.leaf_area > 0.0 && crown.radius > 0.0);

        let mut mesh: *mut TelperionMesh = ptr::null_mut();
        assert_eq!(
            telperion_session_build_mesh(session, 12.0, 0.0, 1.0, 0, &mut mesh),
            TelperionStatus::Ok
        );

        let mut wood = std::mem::MaybeUninit::<TelperionWoodView>::uninit();
        assert_eq!(
            telperion_mesh_wood(mesh, wood.as_mut_ptr()),
            TelperionStatus::Ok
        );
        let wood = wood.assume_init();
        assert!(wood.vertex_count > 100 && wood.index_count > 100);
        assert!(
            !wood.limb_ids.is_null() && !wood.bark_maturation.is_null() && !wood.tangents.is_null()
        );
        // Verify UV0.y is normalized circumference turn and no triangle wraps > 0.5 across the seam.
        let uvs = std::slice::from_raw_parts(wood.uvs, wood.vertex_count as usize * 2);
        let max_v = uvs.chunks_exact(2).map(|uv| uv[1]).fold(0.0f32, f32::max);
        assert!(
            (0.5..=1.501).contains(&max_v),
            "UV0.y must be normalized circumference turn (with split seam), got max_v={max_v}"
        );
        let wood_idx = std::slice::from_raw_parts(wood.indices, wood.index_count as usize);
        for tri in wood_idx.chunks_exact(3) {
            let v0 = uvs[tri[0] as usize * 2 + 1];
            let v1 = uvs[tri[1] as usize * 2 + 1];
            let v2 = uvs[tri[2] as usize * 2 + 1];
            let span = v0.max(v1).max(v2) - v0.min(v1).min(v2);
            let s0 = if v0 < 0.5 { v0 + 1.0 } else { v0 };
            let s1 = if v1 < 0.5 { v1 + 1.0 } else { v1 };
            let s2 = if v2 < 0.5 { v2 + 1.0 } else { v2 };
            let wrapped_span = s0.max(s1).max(s2) - s0.min(s1).min(s2);
            assert!(
                span <= 0.501 || wrapped_span >= span - 1e-3,
                "wood triangle must not wrap backward across UV0.y seam (span={span}, wrapped={wrapped_span})"
            );
        }

        let mut foliage = std::mem::MaybeUninit::<TelperionFoliageView>::uninit();
        assert_eq!(
            telperion_mesh_foliage(mesh, foliage.as_mut_ptr()),
            TelperionStatus::Ok
        );
        let foliage = foliage.assume_init();
        assert!(foliage.leaf_count > 0);

        let mut colliders = std::mem::MaybeUninit::<TelperionColliderView>::uninit();
        assert_eq!(
            telperion_mesh_colliders(mesh, colliders.as_mut_ptr()),
            TelperionStatus::Ok
        );
        let colliders = colliders.assume_init();
        assert!(colliders.count > 0);

        let mut solver: *mut TelperionWindSolver = ptr::null_mut();
        assert_eq!(
            telperion_wind_create(mesh, &mut solver),
            TelperionStatus::Ok
        );
        let limb_count = telperion_wind_limb_count(solver);
        assert!(limb_count > 2);

        // Every wood vertex limb_id is in bounds of WindSolver.
        let wood_limbs = std::slice::from_raw_parts(wood.limb_ids, wood.vertex_count as usize);
        assert!(wood_limbs.iter().all(|&l| l < limb_count));

        // Query real curve radius at s=0.25 on limb 1, sever it, and apply cut_region.
        let mut r_seg = 0.0f32;
        assert_eq!(
            telperion_wind_limb_sample(
                solver,
                1,
                0.25,
                ptr::null_mut(),
                ptr::null_mut(),
                &mut r_seg
            ),
            TelperionStatus::Ok
        );
        assert!(r_seg > 0.0);
        let dir = [0.0f32, -1.0, 0.0];
        let mut sres = std::mem::MaybeUninit::<TelperionStrikeResult>::uninit();
        assert_eq!(
            telperion_wind_apply_strike(
                solver,
                1,
                0.25,
                dir.as_ptr(),
                35.0,
                r_seg * 2.5,
                sres.as_mut_ptr()
            ),
            TelperionStatus::Ok
        );
        let sres = sres.assume_init();
        assert_eq!(sres.fractured, 1);

        let mut ev_count = 0u32;
        let mut limb_buf_count = 0u32;
        assert_eq!(
            telperion_wind_take_fractures(
                solver,
                ptr::null_mut(),
                0,
                &mut ev_count,
                ptr::null_mut(),
                0,
                &mut limb_buf_count
            ),
            TelperionStatus::Ok
        );
        assert_eq!(ev_count, 1);
        assert!(limb_buf_count >= 1);

        let mut events = vec![std::mem::zeroed::<TelperionFractureEvent>(); ev_count as usize];
        let mut sev_limbs = vec![0u32; limb_buf_count as usize];
        assert_eq!(
            telperion_wind_take_fractures(
                solver,
                events.as_mut_ptr(),
                ev_count,
                &mut ev_count,
                sev_limbs.as_mut_ptr(),
                limb_buf_count,
                &mut limb_buf_count
            ),
            TelperionStatus::Ok
        );
        assert_eq!(ev_count, 1);
        let mut cut_out = std::mem::MaybeUninit::<TelperionCutOutcome>::uninit();
        assert_eq!(
            telperion_session_add_cut(session, &events[0].cut_region, cut_out.as_mut_ptr()),
            TelperionStatus::Ok
        );
        let cut_out = cut_out.assume_init();
        assert!(cut_out.severed >= 1);

        // Also test TrunkFell -> session cut -> stump mesh rebuild succeeds cleanly.
        let mut trunk_r = 0.0f32;
        assert_eq!(
            telperion_wind_limb_sample(
                solver,
                0,
                0.05,
                ptr::null_mut(),
                ptr::null_mut(),
                &mut trunk_r
            ),
            TelperionStatus::Ok
        );
        let trunk_dir = [1.0f32, 0.0, 0.0];
        let mut fell_res = std::mem::MaybeUninit::<TelperionStrikeResult>::uninit();
        assert_eq!(
            telperion_wind_apply_strike(
                solver,
                0,
                0.05,
                trunk_dir.as_ptr(),
                80.0,
                trunk_r * 3.0,
                fell_res.as_mut_ptr()
            ),
            TelperionStatus::Ok
        );
        let fell_res = fell_res.assume_init();
        assert_eq!(fell_res.fractured, 1);

        let mut fev_count = 0u32;
        let mut flimb_count = 0u32;
        assert_eq!(
            telperion_wind_take_fractures(
                solver,
                ptr::null_mut(),
                0,
                &mut fev_count,
                ptr::null_mut(),
                0,
                &mut flimb_count
            ),
            TelperionStatus::Ok
        );
        assert_eq!(fev_count, 1);
        let mut fevents = vec![std::mem::zeroed::<TelperionFractureEvent>(); 1];
        let mut flimbs = vec![0u32; flimb_count as usize];
        assert_eq!(
            telperion_wind_take_fractures(
                solver,
                fevents.as_mut_ptr(),
                1,
                &mut fev_count,
                flimbs.as_mut_ptr(),
                flimb_count,
                &mut flimb_count
            ),
            TelperionStatus::Ok
        );
        assert_eq!(fevents[0].kind, TELPERION_FRACTURE_TRUNK_FELL);
        assert!(fevents[0].cut_point[1] >= 0.15);

        let mut fell_cut_out = std::mem::MaybeUninit::<TelperionCutOutcome>::uninit();
        assert_eq!(
            telperion_session_add_cut(session, &fevents[0].cut_region, fell_cut_out.as_mut_ptr()),
            TelperionStatus::Ok
        );
        let mut stump_mesh: *mut TelperionMesh = ptr::null_mut();
        assert_eq!(
            telperion_session_build_mesh(session, 12.0, 0.0, 1.0, 0, &mut stump_mesh),
            TelperionStatus::Ok
        );
        telperion_mesh_free(stump_mesh);

        telperion_wind_free(solver);
        telperion_mesh_free(mesh);
        telperion_session_free(session);
    }
}

#[test]
fn c_abi_preserves_cut_exclusion_planes_notch_dir_and_detached_isolation() {
    unsafe {
        let count = telperion_param_count() as usize;
        let mut oak = vec![0.0f32; count];
        let oak_id = CString::new("oregon-white-oak").unwrap();
        assert_eq!(
            telperion_preset_params_by_id(oak_id.as_ptr(), oak.as_mut_ptr(), count as u32),
            TelperionStatus::Ok
        );

        // Exact S16 regression: seed-42, age-14 oak, cutting interior collar stub limb 11
        // through the C API must preserve > 90% of leaf area (never wipe the standing trunk).
        let mut session: *mut TelperionSession = ptr::null_mut();
        assert_eq!(
            telperion_session_create(oak.as_ptr(), count as u32, 42, 22, &mut session),
            TelperionStatus::Ok
        );
        let mut age = 0u32;
        assert_eq!(
            telperion_session_step_year(session, 14, &mut age),
            TelperionStatus::Ok
        );
        let mut pre_crown = std::mem::zeroed::<TelperionCrownSummary>();
        assert_eq!(
            telperion_session_crown_summary(session, &mut pre_crown),
            TelperionStatus::Ok
        );

        let mut mesh: *mut TelperionMesh = ptr::null_mut();
        assert_eq!(
            telperion_session_build_mesh(session, 14.0, 0.0, 1.0, 0, &mut mesh),
            TelperionStatus::Ok
        );
        let mut solver: *mut TelperionWindSolver = ptr::null_mut();
        assert_eq!(
            telperion_wind_create(mesh, &mut solver),
            TelperionStatus::Ok
        );

        // Verify notch_dir is preserved on TelperionLimbDamage (S9).
        let mut r1 = 0.0f32;
        assert_eq!(
            telperion_wind_limb_sample(solver, 1, 0.3, ptr::null_mut(), ptr::null_mut(), &mut r1),
            TelperionStatus::Ok
        );
        let custom_dir = [0.6f32, -0.8, 0.0];
        let mut strike_res = std::mem::zeroed::<TelperionStrikeResult>();
        assert_eq!(
            telperion_wind_apply_strike(
                solver,
                1,
                0.3,
                custom_dir.as_ptr(),
                20.0,
                r1 * 0.5,
                &mut strike_res
            ),
            TelperionStatus::Ok
        );
        let mut dmg = std::mem::zeroed::<TelperionLimbDamage>();
        assert_eq!(
            telperion_wind_limb_damage(solver, 1, &mut dmg),
            TelperionStatus::Ok
        );
        assert!((dmg.notch_dir[0] - 0.6).abs() < 1e-4);
        assert!((dmg.notch_dir[1] + 0.8).abs() < 1e-4);

        // Cut limb 11 through the C ABI and verify the core exclusion planes survive intact.
        let mut r11 = 0.0f32;
        assert_eq!(
            telperion_wind_limb_sample(solver, 11, 0.5, ptr::null_mut(), ptr::null_mut(), &mut r11),
            TelperionStatus::Ok
        );
        let dir = [0.0f32, -1.0, 0.0];
        assert_eq!(
            telperion_wind_apply_strike(
                solver,
                11,
                0.5,
                dir.as_ptr(),
                20.0,
                r11 * 3.0,
                &mut strike_res
            ),
            TelperionStatus::Ok
        );
        assert_eq!(strike_res.fractured, 1);
        let mut ev_count = 0u32;
        let mut limb_count = 0u32;
        assert_eq!(
            telperion_wind_take_fractures(
                solver,
                ptr::null_mut(),
                0,
                &mut ev_count,
                ptr::null_mut(),
                0,
                &mut limb_count
            ),
            TelperionStatus::Ok
        );
        assert_eq!(ev_count, 1);
        let mut events = vec![std::mem::zeroed::<TelperionFractureEvent>(); 1];
        let mut limbs = vec![0u32; limb_count as usize];
        assert_eq!(
            telperion_wind_take_fractures(
                solver,
                events.as_mut_ptr(),
                1,
                &mut ev_count,
                limbs.as_mut_ptr(),
                limb_count,
                &mut limb_count
            ),
            TelperionStatus::Ok
        );
        assert_eq!(events[0].cut_region.kind, TELPERION_CUT_PLANES);
        assert!(events[0].cut_region.plane_count >= 7);

        let mut cut_out = std::mem::zeroed::<TelperionCutOutcome>();
        assert_eq!(
            telperion_session_add_cut(session, &events[0].cut_region, &mut cut_out),
            TelperionStatus::Ok
        );
        let mut post_crown = std::mem::zeroed::<TelperionCrownSummary>();
        assert_eq!(
            telperion_session_crown_summary(session, &mut post_crown),
            TelperionStatus::Ok
        );
        assert!(
            post_crown.leaf_area > pre_crown.leaf_area * 0.9,
            "C ABI limb-11 cut must preserve >90% crown (pre={:.2}, post={:.2})",
            pre_crown.leaf_area,
            post_crown.leaf_area
        );

        // Verify detached piece isolation + cut-root truncation via C ABI (S4).
        let mut detached_solver: *mut TelperionWindSolver = ptr::null_mut();
        assert_eq!(
            telperion_wind_create(mesh, &mut detached_solver),
            TelperionStatus::Ok
        );
        assert_eq!(
            telperion_wind_isolate_limbs(detached_solver, limbs.as_ptr(), limb_count, 11, 0.5),
            TelperionStatus::Ok
        );
        let mut root_info = std::mem::zeroed::<TelperionLimbInfo>();
        assert_eq!(
            telperion_wind_limb_info(detached_solver, 11, &mut root_info),
            TelperionStatus::Ok
        );
        assert_eq!(root_info.parent, TELPERION_LIMB_NONE);

        // Verify exact full-profile limb picking via C ABI (S10): trunk 0 @ 0.95 & bough 2 @ 0.10.
        let mut t95 = [0.0f32; 3];
        assert_eq!(
            telperion_wind_limb_sample(
                solver,
                0,
                0.95,
                t95.as_mut_ptr(),
                ptr::null_mut(),
                ptr::null_mut()
            ),
            TelperionStatus::Ok
        );
        let (mut pid, mut ps) = (TELPERION_LIMB_NONE, 0.0f32);
        assert_eq!(
            telperion_wind_pick_limb(solver, t95.as_ptr(), ptr::null(), 0, &mut pid, &mut ps),
            TelperionStatus::Ok
        );
        assert_eq!(pid, 0);
        assert!((ps - 0.95).abs() < 0.02);

        let mut b2_10 = [0.0f32; 3];
        assert_eq!(
            telperion_wind_limb_sample(
                solver,
                2,
                0.10,
                b2_10.as_mut_ptr(),
                ptr::null_mut(),
                ptr::null_mut()
            ),
            TelperionStatus::Ok
        );
        assert_eq!(
            telperion_wind_pick_limb(solver, b2_10.as_ptr(), ptr::null(), 0, &mut pid, &mut ps),
            TelperionStatus::Ok
        );
        assert_eq!(pid, 2);
        assert!((ps - 0.10).abs() < 0.02);

        telperion_wind_free(detached_solver);
        telperion_wind_free(solver);
        telperion_mesh_free(mesh);
        telperion_session_free(session);
    }
}

#[test]
fn element_normals_align_with_winding_including_small_flower_organs() {
    let n = telperion_param_count();
    let mut params = vec![0.0f32; n as usize];
    let cherry = CString::new("yoshino-cherry").unwrap();
    unsafe {
        assert_eq!(
            telperion_preset_params_by_id(cherry.as_ptr(), params.as_mut_ptr(), n),
            TelperionStatus::Ok
        );
        let mut session: *mut TelperionSession = ptr::null_mut();
        assert_eq!(
            telperion_session_create(params.as_ptr(), n, 42, 16, &mut session),
            TelperionStatus::Ok
        );
        let mut age = 0u32;
        assert_eq!(
            telperion_session_step_year(session, 14, &mut age),
            TelperionStatus::Ok
        );
        let mut mesh: *mut TelperionMesh = ptr::null_mut();
        assert_eq!(
            telperion_session_build_mesh(session, 14.0, 0.0, 1.0, 0, &mut mesh),
            TelperionStatus::Ok
        );

        let mut phase = [0.; 4];
        assert_eq!(
            telperion_mesh_leaf_phase(mesh, &mut phase),
            TelperionStatus::Ok
        );
        assert!(phase[0] == 0. && phase[1] > 0.5 && phase[2] > 0.);
        let mut leaf = std::mem::zeroed::<TelperionElementView>();
        let mut organ = std::mem::zeroed::<TelperionElementView>();
        assert_eq!(
            telperion_mesh_leaf_element(mesh, &mut leaf),
            TelperionStatus::Ok
        );
        assert_eq!(
            telperion_mesh_organ_element(mesh, &mut organ),
            TelperionStatus::Ok
        );
        assert!(leaf.index_count >= 3 && organ.index_count >= 3);

        for view in [leaf, organ] {
            let pos = std::slice::from_raw_parts(view.positions, (view.vertex_count * 3) as usize);
            let norm = std::slice::from_raw_parts(view.normals, (view.vertex_count * 3) as usize);
            let idx = std::slice::from_raw_parts(view.indices, view.index_count as usize);
            for tri in idx.chunks_exact(3) {
                let [i0, i1, i2] = [tri[0] as usize, tri[1] as usize, tri[2] as usize];
                let a = [pos[i0 * 3], pos[i0 * 3 + 1], pos[i0 * 3 + 2]];
                let b = [pos[i1 * 3], pos[i1 * 3 + 1], pos[i1 * 3 + 2]];
                let c = [pos[i2 * 3], pos[i2 * 3 + 1], pos[i2 * 3 + 2]];
                let e1 = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
                let e2 = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
                let cr = [
                    e1[1] * e2[2] - e1[2] * e2[1],
                    e1[2] * e2[0] - e1[0] * e2[2],
                    e1[0] * e2[1] - e1[1] * e2[0],
                ];
                let nsum = [
                    norm[i0 * 3] + norm[i1 * 3] + norm[i2 * 3],
                    norm[i0 * 3 + 1] + norm[i1 * 3 + 1] + norm[i2 * 3 + 1],
                    norm[i0 * 3 + 2] + norm[i1 * 3 + 2] + norm[i2 * 3 + 2],
                ];
                let dot = cr[0] * nsum[0] + cr[1] * nsum[1] + cr[2] * nsum[2];
                assert!(
                    dot > 0.0,
                    "element triangle winding must align with its normals (dot={dot})"
                );
            }
        }

        telperion_mesh_free(mesh);
        telperion_session_free(session);
    }
}

#[test]
fn exfoliation_vectors_reach_the_mesh_without_extending_material_v2() {
    let mut f = telperion_core::presets::Preset::SilverBirch.parameters();
    f.material.exfoliation = 0.75;
    f.material.peel_early_red = 0.125;
    f.material.peel_late_blue = 0.875;
    let mut params = vec![0.; telperion_param_count() as usize];
    crate::params::write_family_params(&f, &mut params).unwrap();
    unsafe {
        let mut session = ptr::null_mut();
        let mut mesh = ptr::null_mut();
        let mut age = 0;
        let mut output = [[0.; 4]; 4];
        assert_eq!(
            telperion_session_create(
                params.as_ptr(),
                telperion_param_count(),
                1,
                10,
                &mut session
            ),
            TelperionStatus::Ok
        );
        assert_eq!(
            telperion_session_step_year(session, 6, &mut age),
            TelperionStatus::Ok
        );
        assert_eq!(
            telperion_session_build_mesh(session, 6., 0., 1., 0, &mut mesh),
            TelperionStatus::Ok
        );
        assert_eq!(
            telperion_mesh_exfoliation(mesh, &mut output),
            TelperionStatus::Ok
        );
        assert_eq!(
            output,
            telperion_materials::inputs::peel_inputs(&f.drawn_material(), 1)
        );
        assert_eq!(
            (output[1][0], output[1][3], output[2][2]),
            (0.125, 0.75, 0.875)
        );
        assert_eq!(
            telperion_mesh_exfoliation(mesh, ptr::null_mut()),
            TelperionStatus::ErrNullPtr
        );
        telperion_mesh_free(mesh);
        telperion_session_free(session);
    }
}

#[test]
fn material_info_abi_v1_size_and_continuous_path_b_pbr_parameters() {
    // ABI v1 compatibility guard: TelperionMaterialInfo must stay 52 bytes so existing callers never overrun.
    assert_eq!(std::mem::size_of::<TelperionMaterialInfo>(), 52);

    let n = telperion_param_count();
    let fetch_pbr = |preset_id: &str| -> TelperionProceduralPbrInfo {
        let mut params = vec![0.0f32; n as usize];
        let cid = CString::new(preset_id).unwrap();
        unsafe {
            assert_eq!(
                telperion_preset_params_by_id(cid.as_ptr(), params.as_mut_ptr(), n),
                TelperionStatus::Ok
            );
            let mut sess: *mut TelperionSession = ptr::null_mut();
            assert_eq!(
                telperion_session_create(params.as_ptr(), n, 42, 10, &mut sess),
                TelperionStatus::Ok
            );
            let mut age = 0u32;
            assert_eq!(
                telperion_session_step_year(sess, 6, &mut age),
                TelperionStatus::Ok
            );
            let mut mesh: *mut TelperionMesh = ptr::null_mut();
            assert_eq!(
                telperion_session_build_mesh(sess, 6.0, 0.0, 1.0, 0, &mut mesh),
                TelperionStatus::Ok
            );
            let mut pbr = std::mem::zeroed::<TelperionProceduralPbrInfo>();
            assert_eq!(
                telperion_mesh_procedural_pbr(mesh, &mut pbr),
                TelperionStatus::Ok
            );
            assert_eq!(
                telperion_mesh_procedural_pbr(mesh, ptr::null_mut()),
                TelperionStatus::ErrNullPtr
            );
            telperion_mesh_free(mesh);
            telperion_session_free(sess);
            pbr
        }
    };

    let oak = fetch_pbr("oregon-white-oak");
    let birch = fetch_pbr("silver-birch");
    let beech = fetch_pbr("european-beech");

    assert!(oak.bark_fissure_depth > 0.45 && oak.bark_furrow_freq >= 20.0);
    assert!(oak.bark_roughness_min < oak.bark_roughness_max);
    assert!(oak.bark_crevice_darken > 0.5);
    // The moss is `barkMoss` alone: the default foot on the oak, none on a palm of dry sites.
    assert_eq!(oak.bark_moss_strength, 0.5);
    assert_eq!(fetch_pbr("date-palm").bark_moss_strength, 0.0);
    assert!(oak.leaf_vein_scale >= 5.0 && oak.leaf_vein_contrast > 0.2);
    assert!(oak.leaf_transmission > 0.3);

    assert!(birch.bark_lenticel_strength > 0.6 && birch.bark_lenticel_density > 10.0);
    assert!(birch.bark_lenticel_tint < -0.3);

    assert!(beech.bark_fissure_depth < 0.05 && beech.bark_furrow_freq == 0.0);
}

#[test]
fn wood_vertex_colors_respond_continuously_to_shoot_and_mature_thresholds() {
    use telperion_core::catalogue;
    let entries: Vec<_> = catalogue::entries().collect();
    let find_idx = |name: &str| -> usize {
        let exact = format!("/material/{name}");
        entries
            .iter()
            .position(|e| e.path() == exact)
            .unwrap_or_else(|| panic!("missing catalogue param {exact}"))
    };
    let idx_shoot_radius = find_idx("shootRadius");
    let idx_shoot_red = find_idx("shootRed");
    let idx_shoot_green = find_idx("shootGreen");
    let idx_shoot_blue = find_idx("shootBlue");
    let idx_mature_radius = find_idx("matureRadius");
    let idx_mature_span = find_idx("matureSpan");
    let idx_mature_red = find_idx("matureRed");
    let idx_mature_green = find_idx("matureGreen");
    let idx_mature_blue = find_idx("matureBlue");
    let idx_upper_height = find_idx("upperBarkHeight");
    let idx_upper_span = find_idx("upperBarkSpan");

    let n = telperion_param_count();
    let mean_wood_red = |mutate: &dyn Fn(&mut [f32])| -> f32 {
        let mut params = vec![0.0f32; n as usize];
        let cid = CString::new("oregon-white-oak").unwrap();
        unsafe {
            assert_eq!(
                telperion_preset_params_by_id(cid.as_ptr(), params.as_mut_ptr(), n),
                TelperionStatus::Ok
            );
            mutate(&mut params);
            let mut sess: *mut TelperionSession = ptr::null_mut();
            assert_eq!(
                telperion_session_create(params.as_ptr(), n, 42, 12, &mut sess),
                TelperionStatus::Ok
            );
            let mut age = 0u32;
            assert_eq!(
                telperion_session_step_year(sess, 10, &mut age),
                TelperionStatus::Ok
            );
            let mut mesh: *mut TelperionMesh = ptr::null_mut();
            assert_eq!(
                telperion_session_build_mesh(sess, 10.0, 0.0, 1.0, 0, &mut mesh),
                TelperionStatus::Ok
            );
            let mut wood = std::mem::MaybeUninit::<TelperionWoodView>::uninit();
            assert_eq!(
                telperion_mesh_wood(mesh, wood.as_mut_ptr()),
                TelperionStatus::Ok
            );
            let wood = wood.assume_init();
            let colors = std::slice::from_raw_parts(wood.colors, wood.vertex_count as usize * 4);
            let sum: f32 = colors.chunks_exact(4).map(|c| c[0]).sum();
            let mean = sum / (wood.vertex_count.max(1) as f32);
            telperion_mesh_free(mesh);
            telperion_session_free(sess);
            mean
        }
    };

    // Distinct bright red shoot color: increasing shootRadius from 1 mm to 30 mm must visibly raise mean red.
    let shoot_small = mean_wood_red(&|p| {
        p[idx_shoot_red] = 0.95;
        p[idx_shoot_green] = 0.05;
        p[idx_shoot_blue] = 0.05;
        p[idx_shoot_radius] = 0.001;
    });
    let shoot_large = mean_wood_red(&|p| {
        p[idx_shoot_red] = 0.95;
        p[idx_shoot_green] = 0.05;
        p[idx_shoot_blue] = 0.05;
        p[idx_shoot_radius] = 0.030;
    });
    assert!(
        shoot_large > shoot_small + 0.05,
        "shootRadius must continuously affect shoot bark color distribution (small={shoot_small}, large={shoot_large})"
    );

    // Distinct bright red mature color: lowering matureRadius from 2.0 m (above trunk) to 0.005 m must raise mean red.
    let mature_high_thresh = mean_wood_red(&|p| {
        p[idx_shoot_radius] = 0.0;
        p[idx_mature_red] = 0.95;
        p[idx_mature_green] = 0.05;
        p[idx_mature_blue] = 0.05;
        p[idx_mature_radius] = 2.0;
        p[idx_mature_span] = 0.005;
        p[idx_upper_height] = 0.0;
    });
    let mature_low_thresh = mean_wood_red(&|p| {
        p[idx_shoot_radius] = 0.0;
        p[idx_mature_red] = 0.95;
        p[idx_mature_green] = 0.05;
        p[idx_mature_blue] = 0.05;
        p[idx_mature_radius] = 0.005;
        p[idx_mature_span] = 0.005;
        p[idx_upper_height] = 0.0;
    });
    assert!(
        mature_low_thresh > mature_high_thresh + 0.05,
        "matureRadius must continuously affect mature bark color distribution (high_thresh={mature_high_thresh}, low_thresh={mature_low_thresh})"
    );

    // Distinct bright red mature color controlled by upperBarkHeight: raising ceiling from 0.2 m to 20.0 m must raise mean red.
    let upper_low = mean_wood_red(&|p| {
        p[idx_shoot_radius] = 0.0;
        p[idx_mature_red] = 0.95;
        p[idx_mature_green] = 0.05;
        p[idx_mature_blue] = 0.05;
        p[idx_mature_radius] = 0.0;
        p[idx_upper_height] = 0.2;
        p[idx_upper_span] = 0.2;
    });
    let upper_high = mean_wood_red(&|p| {
        p[idx_shoot_radius] = 0.0;
        p[idx_mature_red] = 0.95;
        p[idx_mature_green] = 0.05;
        p[idx_mature_blue] = 0.05;
        p[idx_mature_radius] = 0.0;
        p[idx_upper_height] = 20.0;
        p[idx_upper_span] = 0.2;
    });
    assert!(
        upper_high > upper_low + 0.30,
        "upperBarkHeight must continuously affect mature bark color distribution (low={upper_low}, high={upper_high})"
    );
}

#[test]
fn element_lods_and_zero_rebuild_season_state_roundtrip() {
    let n = telperion_param_count();
    unsafe {
        // 1. Conifer multi-LOD spray exposure (finest-first, strictly increasing deviation, valid normals).
        let mut spruce = vec![0.0f32; n as usize];
        let spruce_id = CString::new("norway-spruce").unwrap();
        assert_eq!(
            telperion_preset_params_by_id(spruce_id.as_ptr(), spruce.as_mut_ptr(), n),
            TelperionStatus::Ok
        );
        let mut spruce_sess: *mut TelperionSession = ptr::null_mut();
        assert_eq!(
            telperion_session_create(spruce.as_ptr(), n, 42, 12, &mut spruce_sess),
            TelperionStatus::Ok
        );
        let mut age = 0u32;
        assert_eq!(
            telperion_session_step_year(spruce_sess, 10, &mut age),
            TelperionStatus::Ok
        );
        let mut spruce_mesh: *mut TelperionMesh = ptr::null_mut();
        assert_eq!(
            telperion_session_build_seasonal_mesh(spruce_sess, 10.0, 0.0, 1.0, 0, &mut spruce_mesh),
            TelperionStatus::Ok
        );
        let mut leaf_elem = std::mem::MaybeUninit::<TelperionElementView>::uninit();
        assert_eq!(
            telperion_mesh_leaf_element(spruce_mesh, leaf_elem.as_mut_ptr()),
            TelperionStatus::Ok
        );
        let leaf_elem = leaf_elem.assume_init();
        let mut leaf_lods = std::mem::MaybeUninit::<TelperionElementLodView>::uninit();
        assert_eq!(
            telperion_mesh_leaf_element_lods(spruce_mesh, leaf_lods.as_mut_ptr()),
            TelperionStatus::Ok
        );
        let leaf_lods = leaf_lods.assume_init();
        assert!(
            leaf_lods.level_count >= 2,
            "spruce spray must expose >= 2 LOD levels, got {}",
            leaf_lods.level_count
        );
        let levels = std::slice::from_raw_parts(leaf_lods.levels, leaf_lods.level_count as usize);
        let lod_indices =
            std::slice::from_raw_parts(leaf_lods.indices, leaf_lods.total_index_count as usize);
        let normals =
            std::slice::from_raw_parts(leaf_elem.normals, leaf_elem.vertex_count as usize * 3);
        assert_eq!(levels[0].deviation_m, 0.0);
        assert_eq!(levels[0].index_count, leaf_elem.index_count);
        for w in levels.windows(2) {
            assert!(
                w[1].deviation_m > w[0].deviation_m,
                "element LODs must be finest-first with strictly increasing deviation: {w:?}"
            );
            assert!(
                w[1].index_count <= w[0].index_count,
                "coarser LOD must not exceed finer index count: {w:?}"
            );
        }
        for lvl in levels {
            assert!(lvl.index_count >= 3 && lvl.index_count % 3 == 0);
            let slice = &lod_indices
                [lvl.index_offset as usize..(lvl.index_offset + lvl.index_count) as usize];
            for &idx in slice {
                assert!(idx < leaf_elem.vertex_count);
                let nx = normals[idx as usize * 3];
                let ny = normals[idx as usize * 3 + 1];
                let nz = normals[idx as usize * 3 + 2];
                let nlen = (nx * nx + ny * ny + nz * nz).sqrt();
                assert!(
                    nlen > 0.5,
                    "every vertex referenced by LOD indices must carry a valid unit normal (idx={idx}, len={nlen})"
                );
            }
        }
        telperion_mesh_free(spruce_mesh);
        telperion_session_free(spruce_sess);

        // 2. Yoshino cherry seasonal mesh + O(1) season_state query across Spring -> Summer -> Autumn.
        let mut cherry = vec![0.0f32; n as usize];
        let cherry_id = CString::new("yoshino-cherry").unwrap();
        assert_eq!(
            telperion_preset_params_by_id(cherry_id.as_ptr(), cherry.as_mut_ptr(), n),
            TelperionStatus::Ok
        );
        let mut cherry_sess: *mut TelperionSession = ptr::null_mut();
        assert_eq!(
            telperion_session_create(cherry.as_ptr(), n, 42, 16, &mut cherry_sess),
            TelperionStatus::Ok
        );
        assert_eq!(
            telperion_session_step_year(cherry_sess, 14, &mut age),
            TelperionStatus::Ok
        );
        // Build at summer (13.35) via seasonal mesh: must STILL keep full summer leaves + peak-bloom flowers!
        let mut cherry_mesh: *mut TelperionMesh = ptr::null_mut();
        assert_eq!(
            telperion_session_build_seasonal_mesh(
                cherry_sess,
                13.35,
                0.0,
                1.0,
                0,
                &mut cherry_mesh
            ),
            TelperionStatus::Ok
        );
        let mut cherry_fol = std::mem::MaybeUninit::<TelperionFoliageView>::uninit();
        assert_eq!(
            telperion_mesh_foliage(cherry_mesh, cherry_fol.as_mut_ptr()),
            TelperionStatus::Ok
        );
        let cherry_fol = cherry_fol.assume_init();
        let mut growth = TelperionFoliageGrowthView::default();
        assert_eq!(
            telperion_mesh_foliage_growth(cherry_mesh, &mut growth),
            TelperionStatus::Ok
        );
        assert_eq!(growth.leaf_count, cherry_fol.leaf_count);
        let buds = std::slice::from_raw_parts(growth.bud_origins, growth.leaf_count as usize * 3);
        assert!(buds.iter().all(|v| v.is_finite()));

        assert!(
            cherry_fol.leaf_count > 500 && cherry_fol.organ_count > 100,
            "full-phenology seasonal cherry mesh must retain both leaves ({}) and peak-bloom flowers ({})",
            cherry_fol.leaf_count,
            cherry_fol.organ_count
        );
        let mut organ_lods = std::mem::MaybeUninit::<TelperionElementLodView>::uninit();
        assert_eq!(
            telperion_mesh_organ_element_lods(cherry_mesh, organ_lods.as_mut_ptr()),
            TelperionStatus::Ok
        );
        let organ_lods = organ_lods.assume_init();
        assert!(organ_lods.level_count >= 1 && organ_lods.total_index_count >= 3);

        // Sweep season state across the year with zero mesh rebuilds.
        let mut spring = std::mem::MaybeUninit::<TelperionSeasonState>::uninit();
        let mut summer = std::mem::MaybeUninit::<TelperionSeasonState>::uninit();
        let mut autumn = std::mem::MaybeUninit::<TelperionSeasonState>::uninit();
        assert_eq!(
            telperion_session_season_state(cherry_sess, 14.0, spring.as_mut_ptr()),
            TelperionStatus::Ok
        );
        assert_eq!(
            telperion_session_season_state(cherry_sess, 13.30, summer.as_mut_ptr()),
            TelperionStatus::Ok
        );
        assert_eq!(
            telperion_session_season_state(cherry_sess, 13.62, autumn.as_mut_ptr()),
            TelperionStatus::Ok
        );
        let spring = spring.assume_init();
        let summer = summer.assume_init();
        let autumn = autumn.assume_init();
        assert!(
            spring.flower_presence > 0.5 && spring.bloom_lasts > 0.0,
            "yoshino-cherry at display phase (14.0) must be in bloom: {spring:?}"
        );
        assert_eq!(
            summer.flower_presence, 0.0,
            "yoshino-cherry in summer (13.30) must have flower_presence == 0: {summer:?}"
        );
        assert!(
            summer.leaf_scale > 0.9 && summer.leaf_phase[0] < 0.05,
            "summer cherry must have full expanded green leaves: {summer:?}"
        );
        assert!(
            autumn.leaf_phase[0] > 0.3,
            "autumn cherry (13.62) must show autumn colouring: {autumn:?}"
        );

        // Verify full-phenology florets carry canonical opening draws in color[3] without
        // midpoint dropping or double-scaling even at maximum stagger = 1.0.
        let stagger_idx = telperion_core::catalogue::entries()
            .position(|e| e.path() == "/bloom/stagger")
            .expect("/bloom/stagger parameter must exist");
        let mut staggered = cherry.clone();
        staggered[stagger_idx] = 1.0;
        let mut stag_sess: *mut TelperionSession = ptr::null_mut();
        assert_eq!(
            telperion_session_create(staggered.as_ptr(), n, 42, 16, &mut stag_sess),
            TelperionStatus::Ok
        );
        assert_eq!(
            telperion_session_step_year(stag_sess, 14, &mut age),
            TelperionStatus::Ok
        );
        let mut stag_seasonal: *mut TelperionMesh = ptr::null_mut();
        let mut stag_mid: *mut TelperionMesh = ptr::null_mut();
        assert_eq!(
            telperion_session_build_seasonal_mesh(
                stag_sess,
                13.35,
                0.0,
                1.0,
                0,
                &mut stag_seasonal
            ),
            TelperionStatus::Ok
        );
        let mid_age = 13.0 + (spring.bloom_opens + 0.5 * spring.bloom_lasts) as f64;
        assert_eq!(
            telperion_session_build_mesh(stag_sess, mid_age, 0.0, 1.0, 0, &mut stag_mid),
            TelperionStatus::Ok
        );
        let mut fol_stag = std::mem::MaybeUninit::<TelperionFoliageView>::uninit();
        let mut fol_mid = std::mem::MaybeUninit::<TelperionFoliageView>::uninit();
        assert_eq!(
            telperion_mesh_foliage(stag_seasonal, fol_stag.as_mut_ptr()),
            TelperionStatus::Ok
        );
        assert_eq!(
            telperion_mesh_foliage(stag_mid, fol_mid.as_mut_ptr()),
            TelperionStatus::Ok
        );
        let fol_stag = fol_stag.assume_init();
        let fol_mid = fol_mid.assume_init();
        assert!(
            fol_stag.organ_count > fol_mid.organ_count,
            "full-phenology seasonal mesh at stagger=1.0 must retain early/late florets ({} > {})",
            fol_stag.organ_count,
            fol_mid.organ_count
        );
        let stag_slice =
            std::slice::from_raw_parts(fol_stag.instances, fol_stag.total_count as usize);
        for inst in stag_slice {
            assert_eq!(
                inst.color[3], 1.0,
                "TelperionFoliageInstance.color[3] must preserve RGBA alpha == 1.0"
            );
        }
        let mut draws_ptr: *const f32 = ptr::null();
        let mut draws_count = 0u32;
        assert_eq!(
            telperion_mesh_organ_opening_draws(stag_seasonal, &mut draws_ptr, &mut draws_count),
            TelperionStatus::Ok
        );
        assert_eq!(draws_count, fol_stag.organ_count);
        assert!(!draws_ptr.is_null());
        let draws_slice = std::slice::from_raw_parts(draws_ptr, draws_count as usize);
        let mut early_seen = false;
        let mut late_seen = false;
        for &u in draws_slice {
            assert!(
                (0.0..=1.0).contains(&u) || (u - (-1.0)).abs() < 1e-4,
                "full-phenology organ opening draw must be in [0,1] or -1.0 rachis, got {u}"
            );
            if (0.0..0.15).contains(&u) {
                early_seen = true;
            }
            if (0.85..=1.0).contains(&u) {
                late_seen = true;
            }
        }
        assert!(
            early_seen && late_seen,
            "staggered full-phenology florets must span early and late opening draws"
        );
        // Legacy single-phase build preserves alpha == 1.0 and exposes 0 opening draws.
        let mut mid_draws_ptr: *const f32 = ptr::null();
        let mut mid_draws_count = 99u32;
        assert_eq!(
            telperion_mesh_organ_opening_draws(stag_mid, &mut mid_draws_ptr, &mut mid_draws_count),
            TelperionStatus::Ok
        );
        assert_eq!(mid_draws_count, 0);
        assert!(mid_draws_ptr.is_null());
        telperion_mesh_free(stag_mid);
        telperion_mesh_free(stag_seasonal);
        telperion_session_free(stag_sess);

        telperion_mesh_free(cherry_mesh);
        telperion_session_free(cherry_sess);
    }
}

/// The share of the bark's relief each of the mesh's `count` vertices carries.
unsafe fn relief_shares(mesh: *const TelperionMesh, count: u32) -> Vec<f32> {
    let (mut at, mut found): (*const f32, u32) = (ptr::null(), 0);
    assert_eq!(
        telperion_mesh_wood_relief_shares(mesh, &mut at, &mut found),
        TelperionStatus::Ok
    );
    assert_eq!(found, count);
    std::slice::from_raw_parts(at, count as usize).to_vec()
}

#[test]
fn lod0_bark_relief_subdivides_furrowed_trunks_only_and_preserves_smooth_and_coarse() {
    let n = telperion_param_count();
    unsafe {
        // 1. Thick furrowed old oak gets rest-pose LOD0 macro silhouette relief + un-subdivided coarse LOD.
        let mut oak_p = vec![0.0f32; n as usize];
        let oak_id = CString::new("oregon-white-oak").unwrap();
        assert_eq!(
            telperion_preset_params_by_id(oak_id.as_ptr(), oak_p.as_mut_ptr(), n),
            TelperionStatus::Ok
        );
        let mut oak_sess: *mut TelperionSession = ptr::null_mut();
        assert_eq!(
            telperion_session_create(oak_p.as_ptr(), n, 7, 45, &mut oak_sess),
            TelperionStatus::Ok
        );
        let mut cur_age = 0u32;
        assert_eq!(
            telperion_session_grow_to(oak_sess, 45.0, &mut cur_age),
            TelperionStatus::Ok
        );
        let mut oak_mesh: *mut TelperionMesh = ptr::null_mut();
        assert_eq!(
            telperion_session_build_seasonal_mesh(oak_sess, 45.0, 0.0, 1.0, 0, &mut oak_mesh),
            TelperionStatus::Ok
        );
        let mut lod0 = std::mem::MaybeUninit::<TelperionWoodView>::uninit();
        let mut coarse = std::mem::MaybeUninit::<TelperionWoodView>::uninit();
        let mut coarse_attrs = std::mem::MaybeUninit::<TelperionWoodAttributesView>::uninit();
        let mut inner = [9.0f32; 4];
        assert_eq!(
            telperion_mesh_wood(oak_mesh, lod0.as_mut_ptr()),
            TelperionStatus::Ok
        );
        assert_eq!(
            telperion_mesh_wood_coarse(oak_mesh, coarse.as_mut_ptr()),
            TelperionStatus::Ok
        );
        assert_eq!(
            telperion_mesh_wood_coarse_attributes(oak_mesh, coarse_attrs.as_mut_ptr()),
            TelperionStatus::Ok
        );
        assert_eq!(
            telperion_mesh_inner_bark(oak_mesh, &mut inner),
            TelperionStatus::Ok
        );
        let lod0 = lod0.assume_init();
        let coarse = coarse.assume_init();
        for (coarse_view, count) in [(false, lod0.vertex_count), (true, coarse.vertex_count)] {
            let mut growth = std::mem::MaybeUninit::uninit();
            let query = if coarse_view {
                telperion_mesh_wood_coarse_growth
            } else {
                telperion_mesh_wood_growth
            };
            assert_eq!(query(oak_mesh, growth.as_mut_ptr()), TelperionStatus::Ok);
            let growth = growth.assume_init();
            assert_eq!(growth.vertex_count, count);
            let deltas = std::slice::from_raw_parts(growth.collapse_deltas, count as usize * 3);
            assert!(deltas.iter().all(|v| v.is_finite()));
            assert!(deltas.iter().any(|&v| v != 0.));
            assert!(deltas.chunks_exact(3).any(|d| d == [0.; 3]));
        }
        let coarse_attrs = coarse_attrs.assume_init();
        assert!(
            coarse.vertex_count > 0 && lod0.vertex_count > coarse.vertex_count,
            "thick furrowed oak must expose subdivided LOD0 ({}) > coarse LOD ({})",
            lod0.vertex_count,
            coarse.vertex_count
        );
        let mut lod0_attrs = std::mem::MaybeUninit::<TelperionWoodAttributesView>::uninit();
        let mut contacts_ptr: *const f32 = ptr::null();
        let mut contacts_count = 0u32;
        assert_eq!(
            telperion_mesh_wood_attributes(oak_mesh, lod0_attrs.as_mut_ptr()),
            TelperionStatus::Ok
        );
        assert_eq!(
            telperion_mesh_wood_contacts(oak_mesh, &mut contacts_ptr, &mut contacts_count),
            TelperionStatus::Ok
        );
        let lod0_attrs = lod0_attrs.assume_init();
        assert_eq!(lod0_attrs.vertex_count, lod0.vertex_count);
        assert_eq!(contacts_count, lod0.vertex_count);
        // R1-1 regression: LOD0 sky_visibility must stay in normalized [0, 1] matching coarse LOD.
        let lod0_sky =
            std::slice::from_raw_parts(lod0_attrs.sky_visibility, lod0.vertex_count as usize);
        let coarse_sky =
            std::slice::from_raw_parts(coarse_attrs.sky_visibility, coarse.vertex_count as usize);
        let max_lod0_sky = lod0_sky.iter().copied().fold(0.0f32, f32::max);
        let max_coarse_sky = coarse_sky.iter().copied().fold(0.0f32, f32::max);
        assert!(
            max_lod0_sky > 0.5 && (max_lod0_sky - max_coarse_sky).abs() < 0.15,
            "LOD0 sky_visibility ({max_lod0_sky}) must match normalized coarse range ({max_coarse_sky})"
        );
        // The trunk near the ground stands in the mesh, whole; the crown is left
        // to the ray.
        let shares = relief_shares(oak_mesh, lod0.vertex_count);
        let whole = shares.iter().filter(|&&s| s > 0.99).count();
        let none = shares.iter().filter(|&&s| s == 0.0).count();
        assert!(shares.iter().all(|s| (0.0..=1.0).contains(s)));
        assert!(
            whole > 10_000 && none > 10_000,
            "{whole} whole, {none} none"
        );
        // R1-6 regression: welded primary-root contacts carry nonzero parent share.
        let contacts = std::slice::from_raw_parts(contacts_ptr, (contacts_count as usize) * 4);
        assert!(
            contacts.chunks_exact(4).any(|c| c[3] > 0.05 && c[2] > 0.02),
            "furrowed oak with primary roots must emit nonzero dual-chart parent collar contacts"
        );
        assert_eq!(coarse_attrs.vertex_count, coarse.vertex_count);
        assert!(inner.iter().all(|v| v.is_finite()));
        telperion_mesh_free(oak_mesh);
        telperion_session_free(oak_sess);

        // 2. Smooth-bark species (beech & birch) and young trees pay strictly 0 extra LOD0 verts.
        for (preset_name, age) in [
            ("european-beech", 30u32),
            ("silver-birch", 30u32),
            ("oregon-white-oak", 5u32),
        ] {
            let mut p = vec![0.0f32; n as usize];
            let cid = CString::new(preset_name).unwrap();
            assert_eq!(
                telperion_preset_params_by_id(cid.as_ptr(), p.as_mut_ptr(), n),
                TelperionStatus::Ok
            );
            let mut sess: *mut TelperionSession = ptr::null_mut();
            assert_eq!(
                telperion_session_create(p.as_ptr(), n, 7, age, &mut sess),
                TelperionStatus::Ok
            );
            let mut grew = 0u32;
            assert_eq!(
                telperion_session_grow_to(sess, f64::from(age), &mut grew),
                TelperionStatus::Ok
            );
            let mut mesh: *mut TelperionMesh = ptr::null_mut();
            assert_eq!(
                telperion_session_build_mesh(sess, f64::from(age), 0.0, 1.0, 0, &mut mesh),
                TelperionStatus::Ok
            );
            let mut c = std::mem::MaybeUninit::<TelperionWoodView>::uninit();
            assert_eq!(
                telperion_mesh_wood_coarse(mesh, c.as_mut_ptr()),
                TelperionStatus::Ok
            );
            let c = c.assume_init();
            assert_eq!(
                c.vertex_count, 0,
                "{preset_name} age {age} must not trigger LOD0 relief subdivision"
            );
            let mut fine = std::mem::MaybeUninit::<TelperionWoodView>::uninit();
            assert_eq!(
                telperion_mesh_wood(mesh, fine.as_mut_ptr()),
                TelperionStatus::Ok
            );
            let shares = relief_shares(mesh, fine.assume_init().vertex_count);
            assert!(
                shares.iter().all(|&s| s == 0.0),
                "{preset_name} carries relief"
            );
            // R2-S6 regression: welded primary roots/branches still populate parent contacts
            // independently of macro-displacement eligibility.
            if preset_name == "european-beech" {
                let mut cp: *const f32 = ptr::null();
                let mut cc = 0u32;
                assert_eq!(
                    telperion_mesh_wood_contacts(mesh, &mut cp, &mut cc),
                    TelperionStatus::Ok
                );
                let cs = std::slice::from_raw_parts(cp, (cc as usize) * 4);
                assert!(
                    cs.chunks_exact(4).any(|v| v[3] > 0.05 && v[2] > 0.02),
                    "smooth-bark european-beech welded collars must still emit nonzero parent contacts"
                );
            }
            telperion_mesh_free(mesh);
            telperion_session_free(sess);
        }
    }
}

/// A family no preset ships: Yoshino cherry's rows with these laid over them.
const CUSTOM_CHERRY: [(&str, f64); 6] = [
    ("/traits/form/apicalControl", 0.31),
    ("/traits/form/lateralAngleTarget", 0.87),
    ("/bloom/florets", 3.0),
    ("/bloom/petalLength", 0.021),
    ("/material/leafFrontRed", 0.13),
    ("/supernatural/bloom/petals", 7.0),
];
/// Past 2^24, where a float would round it.
const CUSTOM_SEED: u32 = 4_000_000_007;

fn custom_cherry_json() -> serde_json::Value {
    let cherry = telperion_core::presets::by_identity("yoshino-cherry").unwrap();
    let mut family = telperion_core::params::metadata(&cherry);
    for (path, value) in CUSTOM_CHERRY {
        *family.pointer_mut(path).expect(path) = value.into();
    }
    family["age"] = 9.into();
    family["skeleton"]["seed"] = CUSTOM_SEED.into();
    family
}

/// The status, parameters, seed and age a document loads as, over outputs that
/// start as sentinels.
fn load_family_json(text: &str) -> (TelperionStatus, Vec<f32>, u32, u32) {
    let n = telperion_param_count();
    let mut params = vec![-77.0f32; n as usize];
    let (mut seed, mut age) = (77, 77);
    let json = CString::new(text).unwrap();
    let status = unsafe {
        telperion_params_from_json(json.as_ptr(), params.as_mut_ptr(), n, &mut seed, &mut age)
    };
    (status, params, seed, age)
}

fn last_error() -> String {
    let message = unsafe { CStr::from_ptr(telperion_last_error()) };
    message.to_str().unwrap().to_owned()
}

/// Every wood position and foliage instance of the tree `params` grow, as bits.
fn grown_bits(params: &[f32], seed: u32, age: u32) -> (Vec<u32>, Vec<u32>) {
    unsafe {
        let mut session: *mut TelperionSession = ptr::null_mut();
        assert_eq!(
            telperion_session_create(
                params.as_ptr(),
                params.len() as u32,
                seed,
                age,
                &mut session
            ),
            TelperionStatus::Ok,
            "{}",
            last_error()
        );
        assert_eq!(
            telperion_session_step_year(session, age, ptr::null_mut()),
            TelperionStatus::Ok
        );
        let mut mesh: *mut TelperionMesh = ptr::null_mut();
        assert_eq!(
            telperion_session_build_mesh(session, f64::from(age), 0.0, 1.0, 0, &mut mesh),
            TelperionStatus::Ok
        );
        let mut wood = std::mem::MaybeUninit::<TelperionWoodView>::uninit();
        let mut foliage = std::mem::MaybeUninit::<TelperionFoliageView>::uninit();
        assert_eq!(
            telperion_mesh_wood(mesh, wood.as_mut_ptr()),
            TelperionStatus::Ok
        );
        assert_eq!(
            telperion_mesh_foliage(mesh, foliage.as_mut_ptr()),
            TelperionStatus::Ok
        );
        let (wood, foliage) = (wood.assume_init(), foliage.assume_init());
        let positions = std::slice::from_raw_parts(wood.positions, wood.vertex_count as usize * 3);
        let instances = std::slice::from_raw_parts(foliage.instances, foliage.total_count as usize);
        let grown = (
            positions.iter().map(|v| v.to_bits()).collect(),
            instances
                .iter()
                .flat_map(|i| i.transform.iter().chain(&i.color).map(|v| v.to_bits()))
                .collect(),
        );
        telperion_mesh_free(mesh);
        telperion_session_free(session);
        grown
    }
}

#[test]
fn family_json_grows_the_same_tree_as_its_parameters_in_every_exported_shape() {
    let n = telperion_param_count();
    let row = |path: &str| {
        telperion_core::catalogue::entries()
            .position(|e| e.path() == path)
            .unwrap()
    };
    let mut direct = vec![0.0f32; n as usize];
    let cherry = CString::new("yoshino-cherry").unwrap();
    unsafe {
        assert_eq!(
            telperion_preset_params_by_id(cherry.as_ptr(), direct.as_mut_ptr(), n),
            TelperionStatus::Ok
        );
    }
    let preset = direct.clone();
    for (path, value) in CUSTOM_CHERRY {
        direct[row(path)] = value as f32;
    }
    direct[row("/age")] = 9.0;
    direct[row("/skeleton/seed")] = CUSTOM_SEED as f32;
    assert!(
        direct[row("/supernatural/bloom/rachis")].is_nan(),
        "an optional row left unset travels as NaN"
    );

    let family = custom_cherry_json();
    let metrics = serde_json::json!({"height": 5.1, "foliageInstances": 900});
    let documents = [
        family.clone(),
        // Studio's Download JSON, and `tune export` with its `ok`.
        serde_json::json!({
            "ok": true, "schema_revision": 1, "core_version": "0.1.0", "family": family,
            "seed": CUSTOM_SEED, "age": 9, "metrics": metrics, "provenance": {"rows": {}},
        }),
        // The Library submission an MCP client reads from `get_publish_payload`.
        serde_json::json!({
            "family": family, "seed": CUSTOM_SEED, "age": 9, "core_version": "0.1.0",
            "params_revision": "r", "common_name": "Sargent cherry", "scientific_name": "",
            "tags": [], "author": "ada", "licence": "CC0", "summary": "", "metrics": metrics,
            "provenance": {"sources": [], "notes": "", "citations": {}},
        }),
        // GET /api/trees/:id.
        serde_json::json!({
            "id": "a", "slug": "a", "tier": "community", "status": "published",
            "common_name": "Sargent cherry", "scientific_name": "", "tags_json": [],
            "author": "ada", "licence": "CC0", "summary": "", "family_json": family,
            "seed": CUSTOM_SEED, "age": 9, "core_version": "0.1.0", "params_revision": "r",
            "provenance_json": {}, "metrics_json": metrics, "thumb_key": null,
            "thumb_bytes": 0, "created_at": 0, "updated_at": 0,
        }),
    ];
    let bits = |params: &[f32]| params.iter().map(|v| v.to_bits()).collect::<Vec<_>>();
    for document in &documents {
        let (status, params, seed, age) = load_family_json(&document.to_string());
        assert_eq!(status, TelperionStatus::Ok, "{}", last_error());
        assert_eq!((seed, age), (CUSTOM_SEED, 9));
        assert_eq!(bits(&params), bits(&direct));
    }

    let (_, loaded, seed, age) = load_family_json(&documents[0].to_string());
    let grown = grown_bits(&loaded, seed, age);
    assert!(!grown.0.is_empty() && !grown.1.is_empty());
    assert_eq!(grown, grown_bits(&direct, CUSTOM_SEED, 9));
    assert_ne!(grown, grown_bits(&preset, CUSTOM_SEED, 9));
}

#[test]
fn family_json_reads_partial_families_and_whole_year_ages() {
    let (status, params, seed, age) =
        load_family_json(r#"{"age": 0.2, "canopy": {"scatter": 12}}"#);
    assert_eq!(status, TelperionStatus::Ok, "{}", last_error());
    let ordinary = telperion_core::presets::by_identity("ordinary").unwrap();
    assert_eq!((seed, age), (ordinary.skeleton.seed, 1));
    for (entry, &value) in telperion_core::catalogue::entries().zip(&params) {
        let expected = match entry.path() {
            "/age" => Some(0.2),
            "/canopy/scatter" => Some(12.0),
            _ => entry.get(&ordinary).number(),
        };
        let expected = expected.map_or(f32::NAN, |v| v as f32);
        assert_eq!(value.to_bits(), expected.to_bits(), "{}", entry.path());
    }
    for (stated, whole) in [("0", 0), ("12.6", 13), ("40", 40)] {
        let (status, _, _, age) = load_family_json(&format!(r#"{{"age": {stated}}}"#));
        assert_eq!((status, age), (TelperionStatus::Ok, whole));
    }

    // The seed and age are optional outputs.
    let json = CString::new(r#"{"age": 12}"#).unwrap();
    let mut params = vec![0.0f32; telperion_param_count() as usize];
    let status = unsafe {
        telperion_params_from_json(
            json.as_ptr(),
            params.as_mut_ptr(),
            params.len() as u32,
            ptr::null_mut(),
            ptr::null_mut(),
        )
    };
    assert_eq!(status, TelperionStatus::Ok);
}

#[test]
fn family_json_refuses_what_it_cannot_read_by_name_and_writes_nothing() {
    let mut mismatched = serde_json::json!({"family": custom_cherry_json(), "seed": 8});
    let wrong_seed = mismatched.to_string();
    mismatched["seed"] = CUSTOM_SEED.into();
    mismatched["age"] = 10.into();
    for (document, named) in [
        ("", "malformed family JSON"),
        (r#"{"age": 12"#, "malformed family JSON"),
        (r#"{"age": 12} {}"#, "malformed family JSON"),
        (r#""yoshino-cherry""#, "not a preset id"),
        ("[]", "family object"),
        ("{}", "states no parameters"),
        (r#"{"family": {}}"#, "states no parameters"),
        (r#"{"traits": {"form": {}}}"#, "states no parameters"),
        (r#"{"age": 12, "space": {"ages": 7}}"#, "(/space)"),
        (
            r#"{"surface": {"cambialFluting": 1.00000001}}"#,
            "cambialFluting = 1.00000001",
        ),
        (r#"{"family": null}"#, "family object"),
        (
            r#"{"traits": {"form": {"apicalControll": 0.3}}}"#,
            "/traits/form/apicalControll",
        ),
        (r#"{"preset": "yoshino-cherry"}"#, "/preset"),
        (r#"{"surface": {"lobes": 5}}"#, "/surface/lobes"),
        (r#"{"canopy": {"scatter": "wide"}}"#, "/canopy/scatter"),
        (r#"{"age": -1}"#, "age = -1"),
        (r#"{"bloom": {"petalNotch": 40}}"#, "bloom petal notch"),
        (
            r#"{"traits": {"form": {"crownClearFrac": 0.81}}}"#,
            "crownClearFrac = 0.81",
        ),
        (
            r#"{"family": {"age": 12}, "canopy": {"scatter": 1}}"#,
            "\"canopy\" beside \"family\"",
        ),
        (
            r#"{"family": {"age": 12}, "family_json": {"age": 9}}"#,
            "\"family_json\" beside",
        ),
        (&wrong_seed, "\"seed\" is 8"),
        (&mismatched.to_string(), "\"age\" is 10"),
    ] {
        let (status, params, seed, age) = load_family_json(document);
        let why = last_error();
        assert_eq!(status, TelperionStatus::ErrInvalidArg, "{document}: {why}");
        assert!(why.contains(named), "{document}: {why}");
        assert!(params.iter().all(|&v| v == -77.0), "{document}");
        assert_eq!((seed, age), (77, 77), "{document}");
    }

    let n = telperion_param_count();
    let mut params = vec![-77.0f32; n as usize + 1];
    let json = CString::new(r#"{"age": 12}"#).unwrap();
    let latin1 = CString::new(vec![b'"', 0xe9, b'"']).unwrap();
    let (mut seed, mut age) = (77, 77);
    let mut call = |json: *const std::ffi::c_char, out: *mut f32, len: u32| unsafe {
        let status = telperion_params_from_json(json, out, len, &mut seed, &mut age);
        assert_eq!((seed, age), (77, 77));
        (status, last_error())
    };
    let out = params.as_mut_ptr();
    let null = (
        TelperionStatus::ErrNullPtr,
        "json_utf8 or out_params is null".to_owned(),
    );
    assert_eq!(call(ptr::null(), out, n), null);
    assert_eq!(call(json.as_ptr(), ptr::null_mut(), n), null);
    for len in [0, n - 1, n + 1] {
        let (status, why) = call(json.as_ptr(), out, len);
        assert_eq!(status, TelperionStatus::ErrInvalidArg);
        assert!(why.contains(&format!("expected {n} parameter floats, got {len}")));
    }
    let (status, why) = call(latin1.as_ptr(), out, n);
    assert_eq!(status, TelperionStatus::ErrInvalidArg);
    assert!(why.contains("not valid UTF-8"), "{why}");
    assert!(params.iter().all(|&v| v == -77.0));
}

#[test]
fn params_validate_refuses_the_switches_and_counts_a_session_would_coerce() {
    let n = telperion_param_count();
    let check = |params: &[f32]| {
        let status = unsafe { telperion_params_validate(params.as_ptr(), params.len() as u32) };
        (status, last_error())
    };
    let mut preset = vec![0.0f32; n as usize];
    for index in 0..telperion_preset_count() {
        let status = unsafe { telperion_preset_params(index, preset.as_mut_ptr(), n) };
        assert_eq!(status, TelperionStatus::Ok);
        assert_eq!(check(&preset).0, TelperionStatus::Ok, "{}", last_error());
    }
    // The largest seed rounds up past u32 as a float, and is still a seed.
    let (status, params, seed, _) = load_family_json(r#"{"skeleton": {"seed": 4294967295}}"#);
    assert_eq!((status, seed), (TelperionStatus::Ok, u32::MAX));
    assert_eq!(check(&params).0, TelperionStatus::Ok, "{}", last_error());

    for (path, value, why) in [
        ("/element/card", 2.0, "/element/card = 2 is not a switch"),
        ("/element/card", -5.0, "/element/card = -5 is not a switch"),
        ("/surface/radialSegments", 64.5, "= 64.5 is not a count"),
        ("/surface/radialSegments", 65.0, "surface parameters"),
    ] {
        let mut wild = params.clone();
        let index = telperion_core::catalogue::entries()
            .position(|e| e.path() == path)
            .unwrap();
        wild[index] = value;
        let (status, said) = check(&wild);
        assert_eq!(status, TelperionStatus::ErrInvalidArg, "{path} = {value}");
        assert!(said.contains(why), "{path} = {value}: {said}");
    }
    assert_eq!(check(&params[1..]).0, TelperionStatus::ErrInvalidArg);
    let null = unsafe { telperion_params_validate(ptr::null(), n) };
    assert_eq!(null, TelperionStatus::ErrNullPtr);
}

/// A flat blade a coarser level draws for a trough is lit as the trough is:
/// Unreal reads these normals.
#[test]
fn a_coarser_blade_turns_its_edges_out() {
    use telperion_core::{
        foliage::{Element, Level},
        math::Vec3,
    };
    let point = |x: f64, y: f64, z: f64| Vec3::new(x, y, z);
    let trough = |z| {
        [
            Vec3::ZERO,
            point(-0.01, 0.05, z),
            point(0.01, 0.05, z),
            point(0., 0.1, 0.),
        ]
    };
    let element = Element {
        positions: [trough(0.01), trough(0.)].concat(),
        coords: [0., 0., 0.5, -1., 0.5, 1., 1., 0.].repeat(2),
        indices: vec![0, 3, 1, 0, 2, 3],
        level_indices: vec![4, 6, 5, 5, 6, 7, 0, 3, 1, 0, 2, 3],
        levels: [(0..6, 0.01), (6..12, 0.)]
            .map(|(indices, deviation)| Level { indices, deviation })
            .to_vec(),
        ..Element::default()
    };
    let normals = crate::mesh::OwnedElement::from_element(&element).normals;
    let half = std::f32::consts::FRAC_1_SQRT_2;
    for (corner, out) in [(5, -half), (6, half)] {
        let n = &normals[3 * corner..3 * corner + 3];
        assert!(
            (n[0] - out).abs() < 1e-4 && (n[2] - half).abs() < 1e-4,
            "{n:?}"
        );
    }
}

/// A quarter of the crown's leaves are drawn larger, by the core's rule, and
/// stand where they stood.
#[test]
fn a_share_of_the_leaves_covers_what_all_of_them_do() {
    unsafe {
        let n = telperion_param_count();
        let mut p = vec![0.0f32; n as usize];
        let name = CString::new("oregon-white-oak").unwrap();
        assert_eq!(
            telperion_preset_params_by_id(name.as_ptr(), p.as_mut_ptr(), n),
            TelperionStatus::Ok
        );
        let mut session: *mut TelperionSession = ptr::null_mut();
        assert_eq!(
            telperion_session_create(p.as_ptr(), n, 7, 12, &mut session),
            TelperionStatus::Ok
        );
        let mut grew = 0u32;
        assert_eq!(
            telperion_session_grow_to(session, 12.0, &mut grew),
            TelperionStatus::Ok
        );
        let leaves = |share: f32| {
            let mut mesh: *mut TelperionMesh = ptr::null_mut();
            assert_eq!(
                telperion_session_build_mesh(session, 12.0, 0.0, share, 0, &mut mesh),
                TelperionStatus::Ok
            );
            let mut view = std::mem::MaybeUninit::<TelperionFoliageView>::uninit();
            assert_eq!(
                telperion_mesh_foliage(mesh, view.as_mut_ptr()),
                TelperionStatus::Ok
            );
            let view = view.assume_init();
            let all = std::slice::from_raw_parts(view.instances, view.leaf_count as usize);
            let transforms: Vec<[f32; 16]> = all.iter().map(|i| i.transform).collect();
            telperion_mesh_free(mesh);
            transforms
        };
        let (full, quarter) = (leaves(1.0), leaves(0.25));
        telperion_session_free(session);
        let size = |m: &[f32; 16]| m[4].hypot(m[5]).hypot(m[6]);
        let away = |a: &[f32; 16], b: &[f32; 16]| {
            let [x, y, z] = [12, 13, 14].map(|axis| a[axis] - b[axis]);
            x.hypot(y).hypot(z)
        };
        // A leaf's size varies with what else is placed, so the mean speaks.
        let mut larger = 0.0;
        for few in &quarter {
            let near = |a: &&[f32; 16], b: &&[f32; 16]| away(few, a).total_cmp(&away(few, b));
            let all = full.iter().min_by(near).unwrap();
            assert!(away(few, all) < 1e-3, "a kept leaf moved");
            larger += size(few) / size(all) / quarter.len() as f32;
        }
        println!("{} of {} leaves, {larger} times", quarter.len(), full.len());
        assert!((1.6..1.95).contains(&larger), "{larger}");
    }
}
