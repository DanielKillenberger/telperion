//! Bench v2 R2 unit tests (`BENCH-V2-DESIGN.md` §7.2): all 6 strengthened tests
//! closing every Stage 1 audit gap.

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use crate::arena::{merge_year_cohort, Arena, Cohort, Segment, FLAG_ALIVE, FLAG_TERMINAL_ALIVE};
    use crate::grow::grow;
    use crate::light::LightField;
    use crate::mechanics::solve_mechanical_section;
    use crate::pass2::{run_pass2a_summer, run_pass2b_turnover};
    use crate::rng::norm;
    use crate::sag::{sag_tree, settle_fall};
    use crate::sinks::{build_sink_candidates, SinkKind};
    use crate::traits::{ModelConstants, Traits, GRAVITY};

    /// R2 test 1: all three closed-form cantilever sag loads (tip force FL^2/(2EI),
    /// uniform self-weight wL^3/(6EI), AND pure tip moment M0*L/(EI)) + settle_fall.
    #[test]
    fn cantilever_sag_matches_closed_form_all_three_loads() {
        let mut tr = Traits::oak();
        tr.moe_gpa = 1000.0; // stiff small-deflection regime (< 1% linear EB error)
        tr.rho_green = 1000.0;
        tr.leaf_wet_kg_m2 = 1.0;

        let len = 2.0;
        let radius = 0.10;
        let sec = std::f64::consts::PI * radius * radius;
        let inertia = (sec * sec) / (4.0 * std::f64::consts::PI);
        let e_pa = tr.moe_pa();

        let base_seg = Segment {
            parent: u32::MAX, key: 1, base: [0.0, 0.0, 5.0], tip: [len as f32, 0.0, 5.0],
            heading: [1.0, 0.0, 0.0], side: [0.0, 1.0, 0.0], length: len, path_len: len,
            section: sec, sapwood: sec, pa: 0.3, peak_distal_leaf: 0.0, dormant_buds: 0.0,
            cohort_start: 0, cohort_len: 0, birth_year: 0, bare_years: 0, order: 1,
            flags: FLAG_ALIVE,
        };

        // Case A: Uniform self-weight w * L^3 / (6 * E * I)
        let arena_u = Arena { segs: vec![base_seg], cohorts: vec![] };
        let pose_u = sag_tree(&arena_u, &tr);
        let slope_u = (-pose_u.headings[0][2]).atan2(pose_u.headings[0][0]);
        let exact_u = (tr.rho_green * sec * GRAVITY * len.powi(3)) / (6.0 * e_pa * inertia);
        assert!(((slope_u - exact_u) / exact_u).abs() < 0.01);

        // Case B: Tip point force F * L^2 / (2 * E * I)
        let mut tr_zero_wood = tr;
        tr_zero_wood.rho_green = 0.0;
        let tip_child = Segment {
            parent: 0, key: 2, base: [len as f32, 0.0, 5.0], tip: [(len + 1e-6) as f32, 0.0, 5.0],
            length: 1e-6, cohort_start: 0, cohort_len: 1, ..base_seg
        };
        let arena_t = Arena {
            segs: vec![base_seg, tip_child],
            cohorts: vec![Cohort { birth_year: 0, shoot_count: 1, orig_leaf_area: 50.0, leaf_area: 50.0, wood_vol: 0.0 }],
        };
        let pose_t = sag_tree(&arena_t, &tr_zero_wood);
        let slope_t = (-pose_t.headings[0][2]).atan2(pose_t.headings[0][0]);
        let exact_t = (50.0 * GRAVITY * len * len) / (2.0 * e_pa * inertia);
        assert!(((slope_t - exact_t) / exact_t).abs() < 0.01);

        // Case C: Pure tip moment M0 * L / (E * I) via tiny mass at long horizontal lever arm
        let (arm, m_tiny) = (50_000.0, 1e-3);
        let mom_child = Segment {
            parent: 0, key: 3, base: [(len + arm) as f32, 0.0, 5.0],
            tip: [(len + arm + 1e-4) as f32, 0.0, 5.0], length: 1e-4,
            cohort_start: 0, cohort_len: 1, ..base_seg
        };
        let arena_m = Arena {
            segs: vec![base_seg, mom_child],
            cohorts: vec![Cohort { birth_year: 0, shoot_count: 1, orig_leaf_area: m_tiny, leaf_area: m_tiny, wood_vol: 0.0 }],
        };
        let pose_m = sag_tree(&arena_m, &tr_zero_wood);
        let slope_m = (-pose_m.headings[0][2]).atan2(pose_m.headings[0][0]);
        let exact_m = (m_tiny * GRAVITY * arm * len) / (e_pa * inertia);
        assert!(((slope_m - exact_m) / exact_m).abs() < 0.01);

        // Case D: Hanging settle monotonicity and vertical boundary.
        let mut prev_f = std::f64::consts::FRAC_PI_2;
        for step in 1..=20 {
            let f = settle_fall(std::f64::consts::FRAC_PI_2, f64::from(step) * 0.5);
            assert!(f >= 0.0 && f <= prev_f);
            prev_f = f;
        }
        assert!(settle_fall(std::f64::consts::FRAC_PI_2, 100.0) < 1e-10);
        assert!((settle_fall(std::f64::consts::PI, 10.0) - std::f64::consts::PI).abs() < 1e-12);
    }

    /// R2 test 2: safeguarded bracketed mechanical solver under opposing moments + wind drag.
    #[test]
    fn safeguarded_mechanical_solver_handles_opposing_moments() {
        let sigma_pa = 12.7e6;
        let (t_sol, bound) =
            solve_mechanical_section(0.001, [-5000.0, 0.0], [800.0, 0.0], 0.0, sigma_pa);
        assert!(bound);
        assert!(t_sol > 0.001);
        let q = -5000.0 + 800.0 * t_sol;
        let m = GRAVITY * q.abs();
        let r = (t_sol / std::f64::consts::PI).sqrt();
        let stress = (4.0 * m) / (std::f64::consts::PI * r * r * r);
        assert!(stress <= 1.001 * sigma_pa);

        // Wind drag increases section above zero-wind baseline while keeping stress <= sigma_work.
        let (t_wind, bound_w) =
            solve_mechanical_section(0.001, [0.0, 0.0], [0.0, 0.0], 80_000.0, sigma_pa);
        assert!(bound_w && t_wind > 0.001);
        let rw = (t_wind / std::f64::consts::PI).sqrt();
        let sw = (4.0 * 80_000.0) / (std::f64::consts::PI * rw * rw * rw);
        assert!(sw <= 1.001 * sigma_pa);
    }

    /// R2 test 3: actual Pass 3 non-compounding subdivision invariance on 1x vs 2x stem graphs.
    #[test]
    fn non_compounding_sink_weights_are_subdivision_invariant() {
        let oak = Traits::oak();
        let mc = ModelConstants::default();
        let light = LightField::build(&[], 0.0);
        let r_ls = 0.23;
        let inv_pipe = 1.0 / (r_ls * 1e4);

        let make_arena = |subdiv: usize| -> (Arena, Vec<f64>, Vec<f64>) {
            let mut segs = Vec::new();
            let mut path_mid = Vec::new();
            let mut path_tip = Vec::new();
            let mut parent = u32::MAX;
            let n_steps = 10 * subdiv;
            let dz = 10.0 / (n_steps as f64);
            for k in 0..n_steps {
                let z0 = (k as f64) * dz;
                let z1 = z0 + dz;
                let is_tip = k + 1 == n_steps;
                let idx = segs.len() as u32;
                segs.push(Segment {
                    parent, key: 100 + u64::from(idx), base: [0.0, 0.0, z0 as f32],
                    tip: [0.0, 0.0, z1 as f32], heading: [0.0, 0.0, 1.0], side: [1.0, 0.0, 0.0],
                    length: dz, path_len: z1, section: 0.01, sapwood: 0.01, pa: 0.05,
                    peak_distal_leaf: 10.0, dormant_buds: 0.0, cohort_start: 0, cohort_len: 0,
                    birth_year: 0, bare_years: 0, order: 0,
                    flags: FLAG_ALIVE | if is_tip { FLAG_TERMINAL_ALIVE } else { 0 },
                });
                path_mid.push((z0 + 0.5 * dz) * inv_pipe);
                path_tip.push(z1 * inv_pipe);
                parent = idx;
                if (k + 1) % subdiv == 0 {
                    let lat_idx = segs.len() as u32;
                    segs.push(Segment {
                        parent: idx, key: 10_000 + u64::from(lat_idx), base: [0.0, 0.0, z1 as f32],
                        tip: [0.5, 0.0, z1 as f32], heading: [1.0, 0.0, 0.0], side: [0.0, 1.0, 0.0],
                        length: 0.5, path_len: z1 + 0.5, section: 0.002, sapwood: 0.002, pa: 0.28,
                        peak_distal_leaf: 1.0, dormant_buds: 0.0, cohort_start: 0, cohort_len: 0,
                        birth_year: 0, bare_years: 0, order: 1,
                        flags: FLAG_ALIVE | FLAG_TERMINAL_ALIVE,
                    });
                    path_mid.push((z1 + 0.25) * inv_pipe);
                    path_tip.push((z1 + 0.5) * inv_pipe);
                }
            }
            (Arena { segs, cohorts: vec![] }, path_mid, path_tip)
        };

        let (a, pma, pta) = make_arena(1);
        let (b, pmb, ptb) = make_arena(2);
        let zeros_a = vec![0.0; a.segs.len()];
        let zeros_b = vec![0.0; b.segs.len()];
        let cap_a = vec![0u32; a.segs.len()];
        let cap_b = vec![0u32; b.segs.len()];
        let m_a = vec![true; a.segs.len()];
        let m_b = vec![true; b.segs.len()];
        let ca = build_sink_candidates(&a, &m_a, &zeros_a, &pma, &pta, &cap_a, &cap_a, &light, 0.0, r_ls, 16.0, 10, 10.0, &oak, &mc);
        let cb = build_sink_candidates(&b, &m_b, &zeros_b, &pmb, &ptb, &cap_b, &cap_b, &light, 0.0, r_ls, 16.0, 10, 10.0, &oak, &mc);

        let ratio = |cands: &[crate::sinks::SinkCandidate], arena: &Arena| -> f64 {
            let lead = cands
                .iter()
                .find(|c| c.kind == SinkKind::Apex && arena.segs[c.seg_idx].order == 0)
                .unwrap()
                .ref_share;
            let lats: f64 = cands
                .iter()
                .filter(|c| c.kind == SinkKind::Apex && arena.segs[c.seg_idx].order == 1)
                .map(|c| c.ref_share)
                .sum();
            lead / lats
        };
        assert!((ratio(&ca, &a) - ratio(&cb, &b)).abs() < 1e-12);
    }

    /// R2 test 4: Segment layout (128 B), flat sidecar uniqueness in real grow, AND
    /// deciduous off-main-stem branch with zero living apex surviving >= 5 yr sunlit
    /// then shedding cleanly 2 bare years after deep shading.
    #[test]
    fn flat_cohort_sidecar_and_deciduous_aborted_branch_survival() {
        assert_eq!(std::mem::size_of::<Segment>(), 128);
        let oak = Traits::oak();
        let mc = ModelConstants::default();

        // (a) Flat sidecar uniqueness in multi-year grow.
        let t25 = grow(&oak, &mc, 1001, 25);
        assert!(t25.alive);
        for i in 0..t25.arena.segs.len() {
            let mut seen = HashSet::new();
            for c in t25.arena.seg_cohorts(i) {
                assert!(seen.insert(c.birth_year), "duplicate (bearer={i}, birth_year)");
            }
        }

        // (b) Off-main-stem deciduous branch with terminal_alive=false (zero living apex
        // in subtree): survives 6 sunlit years via a_above_summer, then sheds 2 bare years
        // after deep shading drops p_mid <= c_be_mid.
        let r_ls = 0.23;
        let n_sap = 16.0;
        let a_f = oak.fine_shoot_leaf_m2;
        let v_f = oak.fine_shoot_wood_vol(r_ls);
        let s_need = (4.0 * a_f) / (r_ls * 1e4);
        let mut arena = Arena {
            segs: vec![
                Segment {
                    parent: u32::MAX, key: 1, base: [0.0, 0.0, 0.0], tip: [0.0, 0.0, 2.0],
                    heading: [0.0, 0.0, 1.0], side: [1.0, 0.0, 0.0], length: 2.0, path_len: 2.0,
                    section: s_need * 4.0, sapwood: s_need * 4.0, pa: 0.0, peak_distal_leaf: 0.0,
                    dormant_buds: 0.0, cohort_start: 0, cohort_len: 1, birth_year: 0,
                    bare_years: 0, order: 0, flags: FLAG_ALIVE | FLAG_TERMINAL_ALIVE,
                },
                Segment {
                    parent: 0, key: 2, base: [0.0, 0.0, 1.0], tip: [0.5, 0.0, 1.0],
                    heading: [1.0, 0.0, 0.0], side: [0.0, 1.0, 0.0], length: 0.5, path_len: 1.5,
                    section: s_need, sapwood: s_need, pa: 0.9, peak_distal_leaf: 0.0,
                    dormant_buds: 0.0, cohort_start: 1, cohort_len: 1, birth_year: 0,
                    bare_years: 0, order: 1, flags: FLAG_ALIVE, // terminal_alive == false!
                },
            ],
            cohorts: vec![
                Cohort { birth_year: 0, shoot_count: 4, orig_leaf_area: 4.0 * a_f, leaf_area: 4.0 * a_f, wood_vol: 4.0 * v_f },
                Cohort { birth_year: 0, shoot_count: 4, orig_leaf_area: 4.0 * a_f, leaf_area: 4.0 * a_f, wood_vol: 4.0 * v_f },
            ],
        };
        let sun = LightField::build(&[], oak.extinction_k);
        for y in 1..=6u32 {
            let sum = run_pass2a_summer(&mut arena, &sun, 0.0, r_ls, n_sap, &oak, &mc);
            assert!(sum.a_above_summer[1] > 0.0);
            let mut p2b = run_pass2b_turnover(&mut arena, &sum, &sun, 0.0, r_ls, n_sap, y, &oak, &mc);
            assert!(arena.segs[1].alive(), "sunlit aborted branch shed at year {y}");
            assert_eq!(arena.segs[1].bare_years, 0);
            for i in 0..2 {
                if p2b.n_rep[i] > 0 {
                    merge_year_cohort(&mut p2b.per_seg_cohorts[i], y as u16, p2b.n_rep[i], a_f, v_f);
                }
            }
            arena.replace_all_cohorts(p2b.per_seg_cohorts);
        }
        // Deep shade above seg 1 (z=1.5, 2.0 across [-3, +3] m) with ground anchor so z=1.0 is inside lattice.
        let mut shade_dep = vec![([0.0, 0.0, 0.0], 0.001)];
        for ix in -6..=6 {
            for iy in -6..=6 {
                shade_dep.push(([ix as f64 * 0.5, iy as f64 * 0.5, 1.5], 100.0));
                shade_dep.push(([ix as f64 * 0.5, iy as f64 * 0.5, 2.0], 100.0));
            }
        }
        let shade = LightField::build(&shade_dep, oak.extinction_k);
        // Year 7: still had summer leaf from year 6, sheds it in Pass 2b with 0 replacement.
        let s7 = run_pass2a_summer(&mut arena, &shade, 0.0, r_ls, n_sap, &oak, &mc);
        let p7 = run_pass2b_turnover(&mut arena, &s7, &shade, 0.0, r_ls, n_sap, 7, &oak, &mc);
        assert_eq!(p7.n_rep[1], 0);
        assert!(arena.segs[1].alive());
        arena.replace_all_cohorts(p7.per_seg_cohorts);
        // Year 8: bare year 1 (still alive); Year 9: bare year 2 (sheds dead).
        let s8 = run_pass2a_summer(&mut arena, &shade, 0.0, r_ls, n_sap, &oak, &mc);
        let p8 = run_pass2b_turnover(&mut arena, &s8, &shade, 0.0, r_ls, n_sap, 8, &oak, &mc);
        assert!(arena.segs[1].alive() && arena.segs[1].bare_years == 1);
        arena.replace_all_cohorts(p8.per_seg_cohorts);
        let s9 = run_pass2a_summer(&mut arena, &shade, 0.0, r_ls, n_sap, &oak, &mc);
        let _p9 = run_pass2b_turnover(&mut arena, &s9, &shade, 0.0, r_ls, n_sap, 9, &oak, &mc);
        assert!(!arena.segs[1].alive(), "shaded aborted branch did not shed after 2 bare years");
        assert!(t25.sagged.tips.iter().all(|p| norm(*p).is_finite()));
    }

    /// R2 test 5: exact stock & flow conservation on oak 40, oak 300, forced deficit
    /// (explicitly asserting deficit_years > 0), and forced insolvency (alive == false).
    #[test]
    fn carbon_conservation_normal_deficit_and_insolvency() {
        let oak = Traits::oak();
        let mc = ModelConstants::default();

        let t40 = grow(&oak, &mc, 1001, 40);
        assert!(t40.alive);
        assert!(t40.max_eps_flow < 1e-6, "eps_flow={}", t40.max_eps_flow);
        assert!(t40.max_eps_stock < 1e-6, "eps_stock={}", t40.max_eps_stock);

        let t300 = grow(&oak, &mc, 1001, 300);
        assert!(t300.alive);
        assert!(t300.max_eps_flow < 1e-6, "eps_flow={}", t300.max_eps_flow);
        assert!(t300.max_eps_stock < 1e-6, "eps_stock={}", t300.max_eps_stock);

        // Forced deficit: falling R_LS with height (observed across several species per
        // Lehnebach et al. 2018) increases Pass 2 pipe replacement demand above c_pool.
        let mut def_tr = oak;
        def_tr.leaf_per_sapwood_lo = 0.45;
        def_tr.leaf_per_sapwood_hi = 0.002;
        def_tr.r_ls_h_lo = 1.0;
        def_tr.r_ls_h_hi = 2.5;
        def_tr.p_max = 0.90;
        let mut mc_def = mc;
        mc_def.seed_init_nsc = 0.0;
        let t_def = grow(&def_tr, &mc_def, 1001, 20);
        assert!(
            t_def.deficit_years > 0,
            "forced deficit test did not enter deficit branch (deficit_years=0)"
        );
        assert!(t_def.max_eps_flow < 1e-6);
        assert!(t_def.max_eps_stock < 1e-6);

        // Forced insolvency: drains NSC and halts cleanly.
        let mut dead_p = oak;
        dead_p.p_max = 0.001;
        let t_dead = grow(&dead_p, &mc, 1001, 15);
        assert!(!t_dead.alive, "expected insolvency halt at Pmax=0.001");
        assert!(t_dead.max_eps_flow < 1e-6);
        assert!(t_dead.max_eps_stock < 1e-6);
    }

    /// R2 test 6: smooth bark attenuation N_cap(d) declines monotonically with step <= 1,
    /// and mechanically-loaded limb yields strictly higher break_even_c than pipe-only.
    #[test]
    fn smooth_bark_attenuation_and_actual_sapwood_breakeven() {
        let oak = Traits::oak();
        let mc = ModelConstants::default();
        let mut prev = oak.bearer_n_cap(42, 0.25, 0.0, &mc);
        assert!(prev >= 1);
        for step in 1..=200 {
            let d = (step as f64) * 0.001; // 1 mm steps up to 20 cm
            let cur = oak.bearer_n_cap(42, 0.25, d, &mc);
            assert!(cur <= prev, "N_cap increased at d={d}: {cur} > {prev}");
            assert!(
                prev - cur <= 1,
                "N_cap jumped by more than 1 at d={d}: {prev} -> {cur}"
            );
            prev = cur;
        }
        assert_eq!(prev, 0, "thick 20 cm bough should carry 0 direct sprays");

        // Build two 2-segment arenas (pipe-only vs 3x mechanically-loaded sapwood), run
        // actual `run_pass2a_summer`, and verify higher ancestor path_sap and break_even_c.
        let r_ls = 0.37;
        let n_sap = 26.0;
        let leaf_a = 1.0;
        let s_pipe = leaf_a / (r_ls * 1e4);
        let make_arena = |sap_mult: f64| Arena {
            segs: vec![
                Segment {
                    parent: u32::MAX, key: 10, base: [0.0, 0.0, 0.0], tip: [0.0, 0.0, 6.0],
                    heading: [0.0, 0.0, 1.0], side: [1.0, 0.0, 0.0], length: 6.0, path_len: 6.0,
                    section: s_pipe * sap_mult, sapwood: s_pipe * sap_mult, pa: 0.0,
                    peak_distal_leaf: 0.0, dormant_buds: 0.0, cohort_start: 0, cohort_len: 0,
                    birth_year: 0, bare_years: 0, order: 0, flags: FLAG_ALIVE,
                },
                Segment {
                    parent: 0, key: 11, base: [0.0, 0.0, 6.0], tip: [8.0, 0.0, 6.0],
                    heading: [1.0, 0.0, 0.0], side: [0.0, 1.0, 0.0], length: 8.0, path_len: 14.0,
                    section: s_pipe * sap_mult, sapwood: s_pipe * sap_mult, pa: 0.2,
                    peak_distal_leaf: 0.0, dormant_buds: 0.0, cohort_start: 0, cohort_len: 1,
                    birth_year: 0, bare_years: 0, order: 1, flags: FLAG_ALIVE,
                },
            ],
            cohorts: vec![Cohort {
                birth_year: 0, shoot_count: 20, orig_leaf_area: leaf_a, leaf_area: leaf_a,
                wood_vol: 0.0,
            }],
        };
        let sun = LightField::build(&[], oak.extinction_k);
        let mut a_pipe = make_arena(1.0);
        let mut a_load = make_arena(3.0);
        let sum_pipe = run_pass2a_summer(&mut a_pipe, &sun, 0.0, r_ls, n_sap, &oak, &mc);
        let sum_load = run_pass2a_summer(&mut a_load, &sun, 0.0, r_ls, n_sap, &oak, &mc);
        assert!(sum_load.path_sap_mid[1] > 2.5 * sum_pipe.path_sap_mid[1]);
        assert!(sum_load.c_be_mid[1] > sum_pipe.c_be_mid[1]);

        // LightField sanity: wide canopy at z=2 m shades z=1 m below it while z=4 m stays unshaded.
        let mut dep = vec![([0.0, 0.0, 0.0], 0.01)];
        for ix in -4..=4 {
            for iy in -4..=4 {
                dep.push(([ix as f64 * 0.5, iy as f64 * 0.5, 2.0], 0.5));
            }
        }
        let lf = LightField::build(&dep, 0.5);
        assert!((lf.sample([0.0, 0.0, 4.0]) - 1.0).abs() < 1e-6);
        let l_under = lf.sample([0.0, 0.0, 1.0]);
        assert!(l_under > 0.0 && l_under < 0.85, "l_under={l_under}");
    }
}
