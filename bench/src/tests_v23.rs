//! Bench v2.3 focused unit tests pinning the hoisted light sweep against the naive
//! bilinear reference and verifying 3D aerodynamic wind lever-arm accumulation in `solve_sections`.

#[cfg(test)]
mod tests_v23 {
    use crate::arena::{Segment, FLAG_ALIVE};
    use crate::light::LightField;
    use crate::mechanics::{solve_sections, t_mech_of_moment, AnnualSnapshot};
    use crate::rng::{key_mix, unit_f64, V3};
    use crate::traits::Traits;

    fn assert_light_equiv(name: &str, deposits: &[(V3, f64)], ext_k: f64) {
        let fast = LightField::build(deposits, ext_k);
        let naive = LightField::build_naive_reference(deposits, ext_k);
        assert_eq!(fast.node_count, naive.node_count, "{name}: node_count mismatch");
        let max_diff = fast
            .raw_nodes()
            .iter()
            .zip(naive.raw_nodes())
            .map(|(&a, &b)| (a - b).abs())
            .fold(0.0f32, f32::max);
        assert!(
            max_diff <= 1e-5,
            "{name}: fast vs naive light sweep max_diff={max_diff} > 1e-5"
        );
    }

    #[test]
    fn light_fast_sweep_matches_naive_reference_across_canopies() {
        // 1. Asymmetric off-origin multi-layer canopy (exercises all 9 rays and interior seams).
        let mut off_origin = Vec::new();
        for idx in 0..80u64 {
            let x = -3.7 + 7.9 * unit_f64(key_mix(101, idx, 1, 0));
            let y = 2.3 + 6.4 * unit_f64(key_mix(101, idx, 2, 0));
            let z = 1.2 + 5.1 * unit_f64(key_mix(101, idx, 3, 0));
            let area = 0.05 + 1.8 * unit_f64(key_mix(101, idx, 4, 0));
            off_origin.push(([x, y, z], area));
        }
        assert_light_equiv("off_origin_canopy", &off_origin, 0.50);

        // 2. Thin single-layer horizontal slab (exercises top/bottom boundary conditions).
        let mut slab = Vec::new();
        for ix in -3..=4 {
            for iy in -2..=3 {
                slab.push(([f64::from(ix) * 0.5 + 0.13, f64::from(iy) * 0.5 - 0.19, 3.25], 0.45));
            }
        }
        assert_light_equiv("thin_slab", &slab, 0.65);

        // 3. Minimal one-cell lattice (nx=ny=nz=2, exercises i_lo >= i_hi boundary fallback).
        assert_light_equiv("one_cell_lattice", &[([0.12, -0.31, 0.44], 0.8)], 0.50);
    }

    #[test]
    fn wind_drag_two_segment_lever_arm_matches_hand_formula() {
        // Vertical 4 m trunk + horizontal 3 m limb carrying 20 m^2 leaf area (zero gravity mass).
        let mut tr = Traits::oak();
        tr.rho_green = 0.0;
        tr.leaf_wet_kg_m2 = 0.0;
        let wind_pa = 400.0;
        let r_ls = 0.30;
        let leaf_limb = 20.0;

        let segs = vec![
            Segment {
                parent: u32::MAX,
                key: 1,
                base: [0.0, 0.0, 0.0],
                tip: [0.0, 0.0, 4.0],
                heading: [0.0, 0.0, 1.0],
                side: [1.0, 0.0, 0.0],
                length: 4.0,
                path_len: 4.0,
                section: 0.0,
                sapwood: 0.0,
                pa: 0.0,
                peak_distal_leaf: 0.0,
                dormant_buds: 0.0,
                cohort_start: 0,
                cohort_len: 0,
                birth_year: 0,
                bare_years: 0,
                order: 0,
                flags: FLAG_ALIVE,
            },
            Segment {
                parent: 0,
                key: 2,
                base: [0.0, 0.0, 4.0],
                tip: [3.0, 0.0, 4.0],
                heading: [1.0, 0.0, 0.0],
                side: [0.0, 1.0, 0.0],
                length: 3.0,
                path_len: 7.0,
                section: 0.0,
                sapwood: 0.0,
                pa: 0.3,
                peak_distal_leaf: 0.0,
                dormant_buds: 0.0,
                cohort_start: 0,
                cohort_len: 0,
                birth_year: 0,
                bare_years: 0,
                order: 1,
                flags: FLAG_ALIVE,
            },
        ];

        let snap = AnnualSnapshot::zero_aging(2);
        let leaf = [0.0, leaf_limb];
        let fvol = [0.0, 0.0];
        let sol_wind = solve_sections(&snap, &segs, &leaf, &fvol, &[], r_ls, wind_pa, &tr);
        let sol_calm = solve_sections(&snap, &segs, &leaf, &fvol, &[], r_ls, 0.0, &tr);

        // Limb midpoint is at (1.5, 0, 4.0); trunk base is (0, 0, 0).
        // Parallel-axis transfer gives qa_trunk = [20*1.5, 0, 20*4.0] = [30, 0, 80].
        let m_limb_exact = wind_pa * (leaf_limb * 1.5);
        let m_trunk_exact = wind_pa * (30.0_f64.hypot(80.0));
        let t_limb_exact = t_mech_of_moment(m_limb_exact, tr.sigma_work_pa());
        let t_trunk_exact = t_mech_of_moment(m_trunk_exact, tr.sigma_work_pa());

        assert!(sol_wind.mech_bound_count == 2 && sol_calm.mech_bound_count == 0);
        assert!(sol_wind.t_final[0] > sol_calm.t_final[0]);
        assert!(
            ((sol_wind.t_final[1] - t_limb_exact) / t_limb_exact).abs() < 1e-3,
            "limb t={} vs exact={}",
            sol_wind.t_final[1],
            t_limb_exact
        );
        assert!(
            ((sol_wind.t_final[0] - t_trunk_exact) / t_trunk_exact).abs() < 1e-3,
            "trunk t={} vs exact={}",
            sol_wind.t_final[0],
            t_trunk_exact
        );
    }

    #[test]
    fn explicit_fine_zero_offset_identity_and_conservation() {
        use crate::arena::{Arena, Cohort, FLAG_TERMINAL_ALIVE};
        use crate::explicit::{collect_light_deposits, fine_shoot_sample_point, FineMode};
        use crate::grow::{grow, grow_with_mode};
        use crate::pass2::run_pass2a_summer_mode;
        use crate::traits::ModelConstants;

        let oak = Traits::oak();
        let mc = ModelConstants::default();

        // (a) Zero-length bearer + zero fine_shoot_len collapses ExplicitFine exactly to midpoint Carried.
        let mut tr_zero = oak;
        tr_zero.fine_shoot_len_m = 0.0;
        let seg = Segment {
            parent: u32::MAX, key: 77, base: [1.0, 2.0, 3.0], tip: [1.0, 2.0, 3.0],
            heading: [0.0, 0.0, 1.0], side: [1.0, 0.0, 0.0], length: 0.0, path_len: 3.0,
            section: 0.002, sapwood: 0.002, pa: 0.1, peak_distal_leaf: 0.0, dormant_buds: 0.0,
            cohort_start: 0, cohort_len: 1, birth_year: 0, bare_years: 0, order: 0,
            flags: FLAG_ALIVE | FLAG_TERMINAL_ALIVE,
        };
        let mut a1 = Arena {
            segs: vec![seg],
            cohorts: vec![Cohort {
                birth_year: 0, shoot_count: 5, orig_leaf_area: 0.225, leaf_area: 0.225, wood_vol: 0.0,
            }],
        };
        let mut a2 = a1.clone();
        let (mut d_c, mut d_e) = (Vec::new(), Vec::new());
        collect_light_deposits(&a1, &tr_zero, &mc, FineMode::Carried, &mut d_c);
        collect_light_deposits(&a2, &tr_zero, &mc, FineMode::ExplicitFine, &mut d_e);
        let lf_c = LightField::build(&d_c, tr_zero.extinction_k);
        let lf_e = LightField::build(&d_e, tr_zero.extinction_k);
        let s_c = run_pass2a_summer_mode(&mut a1, &lf_c, 0.0, 0.30, 16.0, &tr_zero, &mc, FineMode::Carried);
        let s_e = run_pass2a_summer_mode(&mut a2, &lf_e, 0.0, 0.30, 16.0, &tr_zero, &mc, FineMode::ExplicitFine);
        assert!((s_c.c_gross - s_e.c_gross).abs() < 1e-12);

        // (b) Real fine_shoot_len places sample points deterministically away from bearer axis.
        let seg_real = Segment {
            tip: [1.0, 2.0, 3.4], length: 0.4, path_len: 3.4, ..seg
        };
        let (p0, _) = fine_shoot_sample_point(&seg_real, 1, 0, 0.5, &oak, &mc);
        let (p1, _) = fine_shoot_sample_point(&seg_real, 1, 1, 0.5, &oak, &mc);
        let dist = ((p0[0] - p1[0]).powi(2) + (p0[1] - p1[1]).powi(2) + (p0[2] - p1[2]).powi(2)).sqrt();
        assert!(dist > 1e-4, "distinct shoot slots should occupy distinct 3D sample points");

        // (c) Multi-year ExplicitFine oak 40 maintains exact carbon conservation and alive state.
        let t_c = grow(&oak, &mc, 1001, 40);
        let t_e = grow_with_mode(&oak, &mc, 1001, 40, FineMode::ExplicitFine);
        assert!(t_c.alive && t_e.alive);
        assert!(t_e.max_eps_flow < 1e-6 && t_e.max_eps_stock < 1e-6);
    }

    #[test]
    fn birch_age40_alive_and_conserves_carbon() {
        use crate::grow::grow;
        use crate::traits::ModelConstants;

        let birch = Traits::birch();
        let mc = ModelConstants::default();
        let t40 = grow(&birch, &mc, 1001, 40);
        assert!(t40.alive, "silver birch seed 1001 should stay alive to age 40");
        assert!(t40.max_eps_flow < 1e-6, "eps_flow={}", t40.max_eps_flow);
        assert!(t40.max_eps_stock < 1e-6, "eps_stock={}", t40.max_eps_stock);
    }
}
