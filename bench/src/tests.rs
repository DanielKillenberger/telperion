//! Stage 1 R2 unit tests: carbon conservation, exact cantilever sag, safeguarded
//! opposing-moment mechanical solver, non-compounding subdivision invariance,
//! disjoint same-year cohort slots, and summer-leaf bare-limb shedding.

#[cfg(test)]
mod tests {
    use crate::grow::grow;
    use crate::mechanics::{
        sag_tree, settle_fall, solve_mechanical_section, Segment, FLAG_ALIVE,
    };
    use crate::propose::merge_year_cohort;
    use crate::rng::norm;
    use crate::traits::{ModelConstants, Traits, GRAVITY};

    #[test]
    fn carbon_conservation_oak_40_and_insolvency_and_deficit() {
        let oak = Traits::oak();
        let mc = ModelConstants::default();

        // 1. Normal oak age 40
        let t40 = grow(&oak, &mc, 1001, 40);
        assert!(t40.alive);
        assert!(t40.max_eps_flow < 1e-6, "eps_flow={}", t40.max_eps_flow);
        assert!(t40.max_eps_stock < 1e-6, "eps_stock={}", t40.max_eps_stock);

        // 2. Forced deficit (low Pmax triggers integer replacement deficit path)
        let mut low_p = oak;
        low_p.p_max = 0.25;
        let t_def = grow(&low_p, &mc, 1001, 25);
        assert!(t_def.max_eps_flow < 1e-6);
        assert!(t_def.max_eps_stock < 1e-6);

        // 3. Forced insolvency (Pmax = 0.001 drains NSC and dies cleanly)
        let mut dead_p = oak;
        dead_p.p_max = 0.001;
        let t_dead = grow(&dead_p, &mc, 1001, 15);
        assert!(!t_dead.alive, "expected insolvency death at Pmax=0.001");
        assert!(t_dead.max_eps_flow < 1e-6);
        assert!(t_dead.max_eps_stock < 1e-6);
    }

    #[test]
    fn carbon_conservation_oak_300() {
        let oak = Traits::oak();
        let mc = ModelConstants::default();
        let t300 = grow(&oak, &mc, 1001, 300);
        assert!(t300.alive);
        assert!(t300.max_eps_flow < 1e-6, "eps_flow={}", t300.max_eps_flow);
        assert!(t300.max_eps_stock < 1e-6, "eps_stock={}", t300.max_eps_stock);
    }

    #[test]
    fn cantilever_sag_matches_closed_form_tip_and_uniform_loads() {
        // Horizontal 1-segment cantilever along +X, small deflection regime (high E).
        let mut tr = Traits::oak();
        tr.moe_gpa = 1000.0; // stiff so small-angle Euler-Bernoulli holds to < 1%
        tr.rho_green = 1000.0;
        tr.leaf_wet_kg_m2 = 1.0;

        let len = 2.0;
        let radius = 0.10;
        let sec = std::f64::consts::PI * radius * radius;
        let inertia = (sec * sec) / (4.0 * std::f64::consts::PI);
        let e_pa = tr.moe_pa();

        // Case A: Uniform self-weight only (zero tip load): tip slope = w * L^3 / (6 * E * I)
        let seg_uniform = Segment {
            parent: u32::MAX,
            key: 1,
            base: [0.0, 0.0, 5.0],
            tip: [len, 0.0, 5.0],
            heading: [1.0, 0.0, 0.0],
            side: [0.0, 1.0, 0.0],
            length: len,
            path_len: len,
            section: sec,
            sapwood: sec,
            cohorts: vec![],
            peak_distal_leaf: 0.0,
            dormant_buds: 0.0,
            bare_years: 0,
            birth_year: 0,
            order: 1,
            flags: FLAG_ALIVE,
        };
        let pose_u = sag_tree(&[seg_uniform.clone()], &tr);
        let slope_u = (-pose_u.headings[0][2]).atan2(pose_u.headings[0][0]);
        let w_per_m = tr.rho_green * sec * GRAVITY;
        let exact_u = (w_per_m * len.powi(3)) / (6.0 * e_pa * inertia);
        assert!(
            ((slope_u - exact_u) / exact_u).abs() < 0.01,
            "uniform cantilever mismatch: got {slope_u:.6e}, exact {exact_u:.6e}"
        );

        // Case B: Tip point force F (zero own density on beam, heavy mass at tip via tiny child)
        let mut tr_tip = tr;
        tr_tip.rho_green = 0.0;
        let mut tip_child = seg_uniform.clone();
        tip_child.parent = 0;
        tip_child.base = [len, 0.0, 5.0];
        tip_child.tip = [len + 1e-6, 0.0, 5.0];
        tip_child.length = 1e-6;
        // 50 kg leaf mass at tip
        tip_child.cohorts.push(crate::mechanics::Cohort {
            birth_year: 0,
            shoot_count: 1,
            orig_leaf_area: 50.0,
            leaf_area: 50.0,
            wood_vol: 0.0,
        });
        let pose_t = sag_tree(&[seg_uniform, tip_child], &tr_tip);
        let slope_t = (-pose_t.headings[0][2]).atan2(pose_t.headings[0][0]);
        let f_tip = 50.0 * GRAVITY;
        let exact_t = (f_tip * len * len) / (2.0 * e_pa * inertia);
        assert!(
            ((slope_t - exact_t) / exact_t).abs() < 0.01,
            "tip-load cantilever mismatch: got {slope_t:.6e}, exact {exact_t:.6e}"
        );

        // Case C: Hanging settle monotonicity (never swings past vertical fall = 0).
        let f_huge = settle_fall(std::f64::consts::FRAC_PI_2, 100.0);
        assert!(f_huge >= 0.0 && f_huge < 1e-10);
        let f_up = settle_fall(std::f64::consts::PI, 10.0);
        assert!((f_up - std::f64::consts::PI).abs() < 1e-12);
    }

    #[test]
    fn safeguarded_mechanical_solver_handles_opposing_moments() {
        let sigma_pa = 12.7e6;
        // Distal moment pushes -X (-5000 kg*m); own wood pulls +X (+800 * T kg*m).
        let (t_sol, bound) = solve_mechanical_section(0.001, [-5000.0, 0.0], [800.0, 0.0], sigma_pa);
        assert!(bound);
        assert!(t_sol > 0.001);
        let q = -5000.0 + 800.0 * t_sol;
        let m = GRAVITY * q.abs();
        let r = (t_sol / std::f64::consts::PI).sqrt();
        let stress = (4.0 * m) / (std::f64::consts::PI * r * r * r);
        assert!(stress <= 1.001 * sigma_pa);
    }

    #[test]
    fn disjoint_same_year_cohort_slots_and_deciduous_no_false_shed() {
        let mut cohorts = Vec::new();
        merge_year_cohort(&mut cohorts, 5, 3, 0.009, 1e-6);
        merge_year_cohort(&mut cohorts, 5, 4, 0.009, 1e-6);
        assert_eq!(cohorts.len(), 1, "at most one cohort per (bearer, birth_year)");
        assert_eq!(cohorts[0].shoot_count, 7);
        assert!((cohorts[0].leaf_area - 7.0 * 0.009).abs() < 1e-12);

        // Verify deciduous oak with high sympodial_abort keeps leafy aborted branches alive
        // (regression guard for Fable R2 finding: bare shedding reads A_above_summer before litterfall).
        let mut oak_abort = Traits::oak();
        oak_abort.sympodial_abort = 0.50;
        let mc = ModelConstants::default();
        let t = grow(&oak_abort, &mc, 1001, 20);
        assert!(t.alive);
        let leaf: f64 = t.segs.iter().filter(|s| s.alive()).map(|s| s.total_leaf_area()).sum();
        let aborted_leafy = t
            .segs
            .iter()
            .filter(|s| s.alive() && !s.terminal_alive() && s.total_leaf_area() > 0.0)
            .count();
        assert!(
            leaf > 1.0 && aborted_leafy > 0,
            "deciduous oak lost crown under high sympodial_abort: leaf={leaf}, aborted_leafy={aborted_leafy}"
        );
        // Check sagged tips stay finite
        assert!(t.sagged.tips.iter().all(|p| norm(*p).is_finite()));
    }

    #[test]
    fn non_compounding_sink_weights_are_subdivision_invariant() {
        use crate::light::LightField;
        use crate::mechanics::{FLAG_TERMINAL_ALIVE};
        use crate::propose::{build_sink_candidates, SinkKind};

        let oak = Traits::oak();
        let mc = ModelConstants::default();
        let light = LightField::build(&[], 0.0); // uniform light = 1.0

        // Build two trees with identical sinks (1 trunk tip at z=10m + 10 order-1 laterals):
        // tree_a has 10 trunk segments (length 1.0 m each), tree_b subdivides each trunk
        // segment into 2 (20 trunk segments, length 0.5 m each).
        let make_tree = |subdiv: usize| -> Vec<Segment> {
            let mut segs = Vec::new();
            let mut parent = u32::MAX;
            let n_steps = 10 * subdiv;
            let dz = 10.0 / (n_steps as f64);
            for k in 0..n_steps {
                let z0 = (k as f64) * dz;
                let z1 = z0 + dz;
                let is_tip = k + 1 == n_steps;
                let idx = segs.len() as u32;
                segs.push(Segment {
                    parent,
                    key: 100 + idx as u64,
                    base: [0.0, 0.0, z0],
                    tip: [0.0, 0.0, z1],
                    heading: [0.0, 0.0, 1.0],
                    side: [1.0, 0.0, 0.0],
                    length: dz,
                    path_len: z1,
                    section: 0.01,
                    sapwood: 0.01,
                    cohorts: vec![],
                    peak_distal_leaf: 0.0,
                    dormant_buds: 0.0,
                    bare_years: 0,
                    birth_year: 0,
                    order: 0,
                    flags: FLAG_ALIVE | if is_tip { FLAG_TERMINAL_ALIVE } else { 0 },
                });
                parent = idx;
                if (k + 1) % subdiv == 0 {
                    let lat_idx = segs.len() as u32;
                    segs.push(Segment {
                        parent: idx,
                        key: 10_000 + lat_idx as u64,
                        base: [0.0, 0.0, z1],
                        tip: [0.5, 0.0, z1],
                        heading: [1.0, 0.0, 0.0],
                        side: [0.0, 1.0, 0.0],
                        length: 0.5,
                        path_len: z1 + 0.5,
                        section: 0.002,
                        sapwood: 0.002,
                        cohorts: vec![],
                        peak_distal_leaf: 0.0,
                        dormant_buds: 0.0,
                        bare_years: 0,
                        birth_year: 0,
                        order: 1,
                        flags: FLAG_ALIVE | FLAG_TERMINAL_ALIVE,
                    });
                }
            }
            segs
        };

        let a = make_tree(1);
        let b = make_tree(2);
        let cands_a = build_sink_candidates(&a, &vec![0.0; a.len()], &light, 0.23, 16.0, 10, 10.0, &oak, &mc);
        let cands_b = build_sink_candidates(&b, &vec![0.0; b.len()], &light, 0.23, 16.0, 10, 10.0, &oak, &mc);

        // Compare leader apex share relative to total apex shares (excluding bearer room which scales with segment count).
        let apex_ratio = |cands: &[crate::propose::SinkCandidate], segs: &[Segment]| -> f64 {
            let leader = cands
                .iter()
                .find(|c| c.kind == SinkKind::Apex && segs[c.seg_idx].order == 0)
                .unwrap()
                .ref_share;
            let lat_sum: f64 = cands
                .iter()
                .filter(|c| c.kind == SinkKind::Apex && segs[c.seg_idx].order == 1)
                .map(|c| c.ref_share)
                .sum();
            leader / lat_sum
        };
        let ra = apex_ratio(&cands_a, &a);
        let rb = apex_ratio(&cands_b, &b);
        assert!(
            (ra - rb).abs() < 1e-12,
            "subdivision altered leader/lateral allocation ratio: {ra} vs {rb}"
        );
    }
}
