use crate::test_support::{create, session};
use crate::*;
use std::ffi::CStr;
use std::ptr;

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
            telperion_session_create(ptr::null(), 1, 10, ptr::null_mut()),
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

/// Unreal's material leaves what lies at nought standing, as a stalk does.
#[test]
fn a_notched_leaf_is_handed_over_with_a_foot_that_turns_about_its_stalks_end() {
    for cordation in [0., 0.3] {
        unsafe {
            let session = session("european-beech", &[("/element/cordation", cordation)], 1, 6);
            let mut age = 0;
            let grown = telperion_session_step_year(session, 6, &mut age);
            assert_eq!(grown, TelperionStatus::Ok);
            let mut mesh = ptr::null_mut();
            let built = telperion_session_build_mesh(session, 6., 0., 1., 0, &mut mesh);
            assert_eq!(built, TelperionStatus::Ok);
            let mut leaf = std::mem::zeroed::<TelperionElementView>();
            let status = telperion_mesh_leaf_element(mesh, &mut leaf);
            assert_eq!(status, TelperionStatus::Ok);
            // The blade's first corner is its foot.
            let (foot, pivot) = (
                *leaf.positions.add(1),
                *telperion_mesh_leaf_pivots(mesh).add(1),
            );
            assert_eq!(*leaf.uvs > 0., cordation > 0.);
            assert_eq!(pivot > foot, cordation > 0.);
            telperion_mesh_free(mesh);
            telperion_session_free(session);
        }
    }
}

#[test]
fn session_mesh_colliders_and_always_physical_wind_lifecycle() {
    unsafe {
        let session = session("oregon-white-oak", &[], 42, 20);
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
        // Y is up: the crown's middle stands above the trunk's foot, not beside it.
        let [x, up, z] = crown.center;
        assert!(
            up > crown.half_height && x.hypot(z) < crown.radius,
            "{crown:?}"
        );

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
        // Exact S16 regression: seed-42, age-14 oak, cutting interior collar stub limb 11
        // through the C API must preserve > 90% of leaf area (never wipe the standing trunk).
        let session = session("oregon-white-oak", &[], 42, 22);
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
    unsafe {
        let session = session("yoshino-cherry", &[], 42, 16);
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
fn exfoliation_vectors_reach_the_mesh_beside_the_material_parameters() {
    let mut f = telperion_core::presets::Preset::SilverBirch.parameters();
    f.material.bark_shedding = 0.75;
    f.material.peel_early_red = 0.125;
    f.material.peel_late_blue = 0.875;
    let family = telperion_core::params::metadata(&f).to_string();
    unsafe {
        let session = create(&family, 1, 10).unwrap();
        let mut mesh = ptr::null_mut();
        let mut age = 0;
        let mut output = [[0.; 4]; 4];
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
        // The bark's rows are the ones three.js draws by, in its order.
        let mut rows = [[0.; 4]; 20];
        assert_eq!(
            telperion_mesh_bark_rows(mesh, &mut rows),
            TelperionStatus::Ok
        );
        f.material = f.drawn_material();
        let drawn = &telperion_core::params::metadata(&f)["material"];
        let three = include_str!("../../../packages/three/bark.ts");
        let list = three
            .split("const ROWS: readonly Row[] = [")
            .nth(1)
            .unwrap();
        let named = list
            .split("];")
            .next()
            .unwrap()
            .split('"')
            .skip(1)
            .step_by(2);
        let named: Vec<f32> = named
            .map(|row| drawn[row].as_f64().expect(row) as f32)
            .collect();
        assert_eq!(rows.as_flattened(), named);
        assert_eq!(
            telperion_mesh_bark_rows(mesh, ptr::null_mut()),
            TelperionStatus::ErrNullPtr
        );
        telperion_mesh_free(mesh);
        telperion_session_free(session);
    }
}

#[test]
fn material_info_and_continuous_path_b_pbr_parameters() {
    let fetch_pbr = |preset_id: &str| -> TelperionProceduralPbrInfo {
        unsafe {
            let sess = session(preset_id, &[], 42, 10);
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
    let mean_wood_red = |rows: &[(&str, f64)]| -> f32 {
        unsafe {
            let sess = session("oregon-white-oak", rows, 42, 12);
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
    let shoot_small = mean_wood_red(&[
        ("/material/shootRed", 0.95),
        ("/material/shootGreen", 0.05),
        ("/material/shootBlue", 0.05),
        ("/material/shootRadius", 0.001),
    ]);
    let shoot_large = mean_wood_red(&[
        ("/material/shootRed", 0.95),
        ("/material/shootGreen", 0.05),
        ("/material/shootBlue", 0.05),
        ("/material/shootRadius", 0.030),
    ]);
    assert!(
        shoot_large > shoot_small + 0.05,
        "shootRadius must continuously affect shoot bark color distribution (small={shoot_small}, large={shoot_large})"
    );

    // Distinct bright red mature color: lowering matureRadius from 2.0 m (above trunk) to 0.005 m must raise mean red.
    let mature_high_thresh = mean_wood_red(&[
        ("/material/shootRadius", 0.0),
        ("/material/matureRed", 0.95),
        ("/material/matureGreen", 0.05),
        ("/material/matureBlue", 0.05),
        ("/material/matureRadius", 2.0),
        ("/material/matureSpan", 0.005),
        ("/material/upperBarkHeight", 0.0),
    ]);
    let mature_low_thresh = mean_wood_red(&[
        ("/material/shootRadius", 0.0),
        ("/material/matureRed", 0.95),
        ("/material/matureGreen", 0.05),
        ("/material/matureBlue", 0.05),
        ("/material/matureRadius", 0.005),
        ("/material/matureSpan", 0.005),
        ("/material/upperBarkHeight", 0.0),
    ]);
    assert!(
        mature_low_thresh > mature_high_thresh + 0.05,
        "matureRadius must continuously affect mature bark color distribution (high_thresh={mature_high_thresh}, low_thresh={mature_low_thresh})"
    );

    // Distinct bright red mature color controlled by upperBarkHeight: raising ceiling from 0.2 m to 20.0 m must raise mean red.
    let upper_low = mean_wood_red(&[
        ("/material/shootRadius", 0.0),
        ("/material/matureRed", 0.95),
        ("/material/matureGreen", 0.05),
        ("/material/matureBlue", 0.05),
        ("/material/matureRadius", 0.0),
        ("/material/upperBarkHeight", 0.2),
        ("/material/upperBarkSpan", 0.2),
    ]);
    let upper_high = mean_wood_red(&[
        ("/material/shootRadius", 0.0),
        ("/material/matureRed", 0.95),
        ("/material/matureGreen", 0.05),
        ("/material/matureBlue", 0.05),
        ("/material/matureRadius", 0.0),
        ("/material/upperBarkHeight", 20.0),
        ("/material/upperBarkSpan", 0.2),
    ]);
    assert!(
        upper_high > upper_low + 0.30,
        "upperBarkHeight must continuously affect mature bark color distribution (low={upper_low}, high={upper_high})"
    );
}

#[test]
fn element_lods_and_zero_rebuild_season_state_roundtrip() {
    unsafe {
        // 1. Conifer multi-LOD spray exposure (finest-first, strictly increasing deviation, valid normals).
        let spruce_sess = session("norway-spruce", &[], 42, 12);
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
        let cherry_sess = session("yoshino-cherry", &[], 42, 16);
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
        let stag_sess = session("yoshino-cherry", &[("/bloom/stagger", 1.0)], 42, 16);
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
    unsafe {
        // 1. Thick furrowed old oak gets rest-pose LOD0 macro silhouette relief + un-subdivided coarse LOD.
        let oak_sess = session("oregon-white-oak", &[], 7, 45);
        let mut cur_age = 0u32;
        assert_eq!(
            telperion_session_step_year(oak_sess, 45, &mut cur_age),
            TelperionStatus::Ok
        );
        let mut oak_mesh: *mut TelperionMesh = ptr::null_mut();
        assert_eq!(
            telperion_session_build_seasonal_mesh(oak_sess, 45.0, 0.0, 1.0, 0, &mut oak_mesh),
            TelperionStatus::Ok
        );
        let mut lod0 = std::mem::MaybeUninit::<TelperionWoodView>::uninit();
        let mut level = std::mem::MaybeUninit::<TelperionWoodLevel>::uninit();
        let mut inner = [9.0f32; 4];
        assert_eq!(
            telperion_mesh_wood(oak_mesh, lod0.as_mut_ptr()),
            TelperionStatus::Ok
        );
        assert_eq!(
            telperion_mesh_wood_level(oak_mesh, 0, level.as_mut_ptr()),
            TelperionStatus::Ok
        );
        assert_eq!(
            telperion_mesh_inner_bark(oak_mesh, &mut inner),
            TelperionStatus::Ok
        );
        let lod0 = lod0.assume_init();
        let level = level.assume_init();
        let (coarse, coarse_attrs) = (level.wood, level.attributes);
        let mut growth = std::mem::MaybeUninit::uninit();
        assert_eq!(
            telperion_mesh_wood_growth(oak_mesh, growth.as_mut_ptr()),
            TelperionStatus::Ok
        );
        for (growth, count) in [
            (growth.assume_init(), lod0.vertex_count),
            (level.growth, coarse.vertex_count),
        ] {
            assert_eq!(growth.vertex_count, count);
            let deltas = std::slice::from_raw_parts(growth.collapse_deltas, count as usize * 3);
            assert!(deltas.iter().all(|v| v.is_finite()));
            assert!(deltas.iter().any(|&v| v != 0.));
            assert!(deltas.chunks_exact(3).any(|d| d == [0.; 3]));
        }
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
            let sess = session(preset_name, &[], 7, age);
            let mut grew = 0u32;
            assert_eq!(
                telperion_session_step_year(sess, age, &mut grew),
                TelperionStatus::Ok
            );
            let mut mesh: *mut TelperionMesh = ptr::null_mut();
            assert_eq!(
                telperion_session_build_mesh(sess, f64::from(age), 0.0, 1.0, 0, &mut mesh),
                TelperionStatus::Ok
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

/// Zero degrees blows toward +X and 90 toward +Z, in C as in npm.
#[test]
fn the_wind_blows_where_its_degrees_say() {
    unsafe {
        let session = session("silver-birch", &[], 7, 9);
        let mut mesh = ptr::null_mut();
        telperion_session_step_year(session, 9, ptr::null_mut());
        telperion_session_build_mesh(session, 9.0, 0.0, 1.0, 0, &mut mesh);
        for (degrees, x, z) in [(0.0, 1.0, 0.0), (90.0, 0.0, 1.0), (180.0, -1.0, 0.0)] {
            let mut solver = ptr::null_mut();
            let made = telperion_wind_create(mesh, &mut solver);
            assert_eq!(made, TelperionStatus::Ok);
            let stepped = telperion_wind_step(solver, 4.0, 1.0, degrees, 0.0);
            assert_eq!(stepped, TelperionStatus::Ok);
            // How far the limbs' tips move, along the wind and across it.
            let (mut along, mut across) = (0.0, 0.0);
            for limb in 0..telperion_wind_limb_count(solver) {
                let (mut poses, mut count) = (ptr::null(), 0);
                telperion_wind_limb_poses(solver, &mut poses, &mut count);
                let pose = &*poses.add(limb as usize);
                let [px, py, pz, inverse] = pose.base_rest;
                let [dx, dy, dz, _] = pose.dir;
                let tip = [px + dx / inverse, py + dy / inverse, pz + dz / inverse];
                let (mut to, mut turn) = ([0.0f32; 3], [0.0f32; 4]);
                let read = telperion_wind_deform_point(
                    pose,
                    tip.as_ptr(),
                    to.as_mut_ptr(),
                    turn.as_mut_ptr(),
                );
                assert_eq!(read, TelperionStatus::Ok);
                let (mx, mz) = (to[0] - tip[0], to[2] - tip[2]);
                along += mx * x + mz * z;
                across += mx * z - mz * x;
            }
            println!("{degrees} degrees: {along:.2} m along, {across:.2} m across");
            assert!(along > 0.1 && across.abs() < 0.5 * along);
            telperion_wind_free(solver);
        }
        telperion_mesh_free(mesh);
        telperion_session_free(session);
    }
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
        let session = session("oregon-white-oak", &[], 7, 12);
        let mut grew = 0u32;
        assert_eq!(
            telperion_session_step_year(session, 12, &mut grew),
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
