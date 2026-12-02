//! Rung 1A focused unit tests (`fn-381`): PA-continuous curves, lower-bole self-pruning
//! dormancy, spruce leader anti-hook stiffness, multi-order structure, beech conservation,
//! exact `fn-360` girth easing, basal flare, subdivided bearer attachment, and optical leaf packing.

#[cfg(test)]
mod tests_r1a {
    use crate::grow::grow;
    use crate::traits::{ModelConstants, Traits};

    #[test]
    fn pa_continuous_curves_interpolate_smoothly_and_clamp() {
        let birch = Traits::birch();
        assert!((birch.insertion_at(0.0) - birch.insertion_rad).abs() < 1e-12);
        assert!(birch.insertion_at(1.0) > birch.insertion_at(0.0));
        assert!((birch.lateral_pitch_at(0.0) - birch.lateral_angle_target).abs() < 1e-12);
        assert!((birch.lateral_pitch_at(1.0) - birch.lateral_pitch_hi).abs() < 1e-12);
        assert!(birch.lateral_pitch_at(0.0) > birch.lateral_pitch_at(1.0) && birch.lateral_pitch_at(1.0) > 0.0);
        let spruce = Traits::spruce();
        assert_eq!(spruce.planarity_at(0.0), 0.0);
        assert!((spruce.planarity_at(0.5) - spruce.lateral_planarity).abs() < 1e-12);
        assert!(spruce.bough_pitch_at(0.2, 3.0) > spruce.bough_pitch_at(0.2, 0.1) + 0.25);
        assert!((birch.bough_pitch_at(0.2, 3.0) - birch.lateral_pitch_at(0.2)).abs() < 1e-12);
        assert!(birch.tropism_at(1.0) < birch.tropism_at(0.0));
        assert!(birch.wander_at(1.0) > birch.wander_at(0.0));
        assert!(birch.twig_droop_at(1.0) > birch.twig_droop_at(0.0));
        assert!((birch.twig_droop_at(-0.5) - birch.twig_droop_lo).abs() < 1e-12);
        assert!((birch.twig_droop_at(1.5) - birch.twig_droop_hi).abs() < 1e-12);
    }

    #[test]
    fn crown_clear_penalty_is_dormant_at_zero_and_smooth_below_bole() {
        let spruce = Traits::spruce();
        assert_eq!(spruce.crown_clear_frac, 0.0);
        assert_eq!(spruce.clear_be_mult(0.1, 14.0, false), 1.0);
        assert_eq!(spruce.clear_be_mult(1.0, 14.0, true), 1.0);

        let oak = Traits::oak();
        assert_eq!(oak.clear_be_mult(0.5, 14.0, true), 1.0);
        assert_eq!(oak.clear_be_mult(5.0, 14.0, false), 1.0);
        let low = oak.clear_be_mult(0.5, 14.0, false);
        let mid = oak.clear_be_mult(1.5, 14.0, false);
        assert!(low > mid && mid > 1.0, "expected monotone bole penalty: low={low} mid={mid}");
    }

    #[test]
    fn whorl_strength_dormant_at_zero_and_emits_radial_whorl_at_one() {
        let mc = ModelConstants::default();
        let oak = Traits::oak();
        assert_eq!(oak.whorl_strength, 0.0);
        let (m0, l0, t0) = oak.lateral_burst(0.05, 0.25, 0.50, 0.9, &mc);
        assert_eq!(t0, oak.acrotony_start);
        assert!(m0 > 0.0 && l0 > 0.0);

        let spruce = Traits::spruce();
        assert_eq!(spruce.whorl_strength, 1.0);
        // Monotone in l_new and fires a 4-5 branch radial whorl even on scarce leader flushes.
        let (ma, la, ta) = spruce.lateral_burst(0.05, 0.15, spruce.shoot_max_m, 0.95, &mc);
        let (mb, lb, tb) = spruce.lateral_burst(0.05, 0.45 * spruce.shoot_max_m, spruce.shoot_max_m, 0.95, &mc);
        assert!(mb >= ma && lb >= la, "lateral_burst must be monotone in l_new");
        assert!(la >= mc.min_flush_m, "scarce spruce whorl should not skip below min_flush_m");
        assert!(mb >= 4.0 && ta > spruce.acrotony_start && tb == ta);

        // Grown age-40 spruce trunk must carry >= 15 multi-branch whorl tiers (>= 3 children on leader segs).
        let t = grow(&spruce, &mc, 1007, 40);
        let mut lat_children = vec![0u32; t.arena.segs.len()];
        for s in &t.arena.segs {
            if s.alive() && s.order == 1 && s.parent != u32::MAX {
                lat_children[s.parent as usize] += 1;
            }
        }
        let multi_whorls = t
            .arena
            .segs
            .iter()
            .enumerate()
            .filter(|(i, s)| s.alive() && s.order == 0 && lat_children[*i] >= 3)
            .count();
        assert!(multi_whorls >= 15, "spruce seed 1007 has only {multi_whorls} multi-branch whorls");
    }

    #[test]
    fn spruce_leader_tip_stays_upright_without_candy_cane_hook() {
        let spruce = Traits::spruce();
        let mc = ModelConstants::default();
        let t = grow(&spruce, &mc, 1001, 40);
        assert!(t.alive);
        let top_idx = t
            .arena
            .segs
            .iter()
            .enumerate()
            .filter(|(_, s)| s.alive() && s.order == 0)
            .max_by(|(i, _), (j, _)| t.sagged.tips[*i][2].total_cmp(&t.sagged.tips[*j][2]))
            .map(|(i, _)| i)
            .expect("living spruce leader segments");
        let hz = t.sagged.headings[top_idx][2];
        assert!(
            hz > 0.90,
            "spruce topmost leader heading z={hz:.3} should stay upright (>0.90, no tip hook)"
        );
    }

    #[test]
    fn beech_age40_alive_conserves_carbon_and_all_four_species_reach_order_3() {
        let mc = ModelConstants::default();
        for (name, tr) in [
            ("oak", Traits::oak()),
            ("spruce", Traits::spruce()),
            ("birch", Traits::birch()),
            ("beech", Traits::beech()),
        ] {
            let t = grow(&tr, &mc, 1001, 40);
            assert!(t.alive, "{name} should stay alive at age 40");
            assert!(t.max_eps_flow < 1e-6, "{name} eps_flow={}", t.max_eps_flow);
            assert!(t.max_eps_stock < 1e-6, "{name} eps_stock={}", t.max_eps_stock);
            let max_ord = t
                .arena
                .segs
                .iter()
                .filter(|s| s.alive())
                .map(|s| s.order)
                .max()
                .unwrap_or(0);
            assert!(
                max_ord >= 3,
                "{name} reached max structural order {max_ord}, expected >= 3"
            );
            if name == "birch" {
                let alive_segs = t.arena.segs.iter().filter(|s| s.alive()).count();
                let h = t.sagged.tips.iter().enumerate()
                    .filter(|(i, _)| t.arena.segs[*i].alive())
                    .map(|(_, p)| p[2])
                    .fold(0.0_f64, f64::max);
                assert!(alive_segs >= 2500, "birch alive segs={alive_segs} < 2500");
                assert!(h >= 14.0, "birch height={h:.2} m < 14.0 m");
            }
        }
    }

    #[cfg(feature = "stills")]
    mod stills_tests {
        use telperion_core::math::Vec3;
        use telperion_core::surface::CurvePoint;

        use crate::adapter::render_stills::{
            build_tree_mesh, load_preset_surface_and_element, SurfaceCfg,
        };
        use crate::curve_ops::ops::{ease_run_girth, subdivide_run_into, SegSpan};
        use crate::grow::grow;
        use crate::traits::{ModelConstants, Traits};
        use crate::twigs::realize::{element_optical_area, steer_step, MAX_INSTANCES};

        fn pt(y: f64, r: f64) -> CurvePoint {
            CurvePoint {
                centre: Vec3::new(0.0, y, 0.0),
                radius: r,
                along: y,
                normal: Vec3::new(1.0, 0.0, 0.0),
                binormal: Vec3::new(0.0, 0.0, 1.0),
            }
        }

        #[test]
        fn fn360_girth_easing_matches_short_shoot_expired_hold_and_overlapping_forks() {
            let mut scratch = Vec::new();
            // Short final span (0.2 m): 227 mm -> 3 mm hits 1-in-1 floor at 27 mm.
            let mut short = vec![pt(0.0, 0.227), pt(0.2, 0.003)];
            ease_run_girth(&mut short, &mut scratch);
            assert!((short[1].radius - 0.027).abs() < 1e-9, "got {}", short[1].radius);

            // Expired hold (0.6 m > 2 * 0.200): 200 mm -> 3 mm ends at exact 3 mm.
            let mut expired = vec![pt(0.0, 0.200), pt(0.6, 0.003)];
            ease_run_girth(&mut expired, &mut scratch);
            assert!((expired[1].radius - 0.003).abs() < 1e-9, "got {}", expired[1].radius);

            // Overlapping forks 0.3 m apart (fn-360 ease_tests.rs case): no ledge, exact end radius.
            let mut stem: Vec<CurvePoint> = (0..=70)
                .map(|k| {
                    let y = 0.05 * (k as f64);
                    let r = if y <= 1.0 + 1e-9 {
                        0.64
                    } else if y <= 1.3 + 1e-9 {
                        0.47
                    } else {
                        0.34
                    };
                    pt(y, r)
                })
                .collect();
            ease_run_girth(&mut stem, &mut scratch);
            let mut steepest = 0.0_f64;
            for w in stem.windows(2) {
                steepest = steepest.max((w[0].radius - w[1].radius) / (w[1].along - w[0].along));
                assert!(w[1].radius <= w[0].radius + 1e-12, "girth rose at {}", w[1].along);
            }
            assert!(steepest < 0.9, "steepest slope={steepest}");
            assert!((stem.last().unwrap().radius - 0.34).abs() < 1e-9);
        }

        #[test]
        fn basal_flare_widens_trunk_base_and_decays_up_bole() {
            let oak = Traits::oak();
            let mc = ModelConstants::default();
            let tree = grow(&oak, &mc, 1001, 40);
            let (_, mut surf_no_flare, elem) =
                load_preset_surface_and_element("oregon-white-oak", &oak).unwrap();
            surf_no_flare.flare_radius = 1.0;
            let surf_flared = SurfaceCfg {
                flare_radius: 1.8,
                flare_falloff: 0.03,
                ..surf_no_flare
            };
            let (m0, _) = build_tree_mesh(&tree, &oak, &surf_no_flare, elem.clone(), false);
            let (m1, _) = build_tree_mesh(&tree, &oak, &surf_flared, elem, false);
            let r0_base = m0.curve.points[0].radius;
            let r1_base = m1.curve.points[0].radius;
            let ratio = r1_base / r0_base;
            assert!((ratio - 1.8).abs() < 0.05, "expected ~1.8x root flare, got {ratio:.3}");
            let hi_idx = m0.curve.points.iter().position(|p| p.centre.y > 4.0).unwrap();
            let hi_ratio = m1.curve.points[hi_idx].radius / m0.curve.points[hi_idx].radius;
            assert!((hi_ratio - 1.0).abs() < 0.01, "upper bole should not flare: {hi_ratio:.4}");
        }

        #[test]
        fn pa_continuous_twig_droop_changes_gravity_steering_with_pa() {
            let birch = Traits::birch();
            let dir = [1.0, 0.0, 0.0];
            let d_young = steer_step(dir, [0.0; 3], 0.3, 0.5, 0.1, &birch, 42, 1.0);
            let d_old = steer_step(dir, [0.0; 3], 0.3, 0.5, 0.9, &birch, 42, 1.0);
            assert!(
                d_old[2] < d_young[2] - 0.1,
                "high-PA shoot should droop more than low-PA shoot: old_z={} young_z={}",
                d_old[2],
                d_young[2]
            );
        }

        #[test]
        fn subdivided_bearer_span_attaches_twigs_without_detachment() {
            let raw = vec![
                CurvePoint {
                    centre: Vec3::new(0.0, 0.0, 0.0),
                    radius: 0.01,
                    along: 0.0,
                    normal: Vec3::new(0.0, 1.0, 0.0),
                    binormal: Vec3::new(0.0, 0.0, 1.0),
                },
                CurvePoint {
                    centre: Vec3::new(0.5, 0.0, 0.0),
                    radius: 0.01,
                    along: 0.5,
                    normal: Vec3::new(0.0, 1.0, 0.0),
                    binormal: Vec3::new(0.0, 0.0, 1.0),
                },
                CurvePoint {
                    centre: Vec3::new(0.5, 0.5, 0.0),
                    radius: 0.01,
                    along: 1.0,
                    normal: Vec3::new(1.0, 0.0, 0.0),
                    binormal: Vec3::new(0.0, 0.0, 1.0),
                },
            ];
            let mut smooth = Vec::new();
            subdivide_run_into(&raw, &mut smooth);
            let span = SegSpan {
                p0: [smooth[0].centre.x, -smooth[0].centre.z, smooth[0].centre.y],
                pm: [smooth[1].centre.x, -smooth[1].centre.z, smooth[1].centre.y],
                p1: [smooth[2].centre.x, -smooth[2].centre.z, smooth[2].centre.y],
            };
            // Verify Catmull-Rom midpoint shifted 31.25 mm off straight chord, and SegSpan matches it exactly.
            let chord_mid_y = 0.0;
            assert!((smooth[1].centre.y - chord_mid_y).abs() > 0.03);
            let (pos, _) = span.sample(0.5, [1.0, 0.0, 0.0]);
            let dx = pos[0] - smooth[1].centre.x;
            let dy = pos[2] - smooth[1].centre.y;
            let dz = -pos[1] - smooth[1].centre.z;
            assert!((dx * dx + dy * dy + dz * dz).sqrt() < 1e-12);
        }

        #[test]
        fn optical_leaf_packing_caps_instances_and_conserves_area() {
            let mc = ModelConstants::default();
            for (preset, tr) in [
                ("norway-spruce", Traits::spruce()),
                ("oregon-white-oak", Traits::oak()),
                ("silver-birch", Traits::birch()),
                ("european-beech", Traits::beech()),
            ] {
                let tree = grow(&tr, &mc, 1007, 40);
                let (_, surf, elem) = load_preset_surface_and_element(preset, &tr).unwrap();
                let modeled: f64 = (0..tree.arena.segs.len())
                    .filter(|&i| tree.arena.segs[i].alive())
                    .map(|i| tree.arena.seg_leaf_area(i))
                    .sum();
                let (mesh, _) = build_tree_mesh(&tree, &tr, &surf, elem, true);
                let elem_area = element_optical_area(&mesh.foliage.element);
                let n_inst = mesh.foliage.instances.len();
                assert!(n_inst <= MAX_INSTANCES, "{preset} emitted {n_inst} > {MAX_INSTANCES}");
                let mut emitted_area = 0.0_f64;
                let mut scales = Vec::with_capacity(n_inst);
                for m in mesh.foliage.instances.matrices() {
                    let s2 = (m[0] * m[0] + m[1] * m[1] + m[2] * m[2]) as f64;
                    emitted_area += elem_area * s2;
                    scales.push(s2.sqrt());
                }
                scales.sort_by(|a, b| a.total_cmp(b));
                let med_sc = scales[scales.len() / 2];
                assert!(
                    med_sc <= 1.85,
                    "{preset} median instance scale {med_sc:.2}x > 1.85x (oversized foliage)"
                );
                let rel_err = (emitted_area - modeled).abs() / modeled.max(1e-6);
                assert!(
                    rel_err < 0.03,
                    "{preset} optical leaf area mismatch: emitted={emitted_area:.2} modeled={modeled:.2} err={:.2}%",
                    rel_err * 100.0
                );
            }
        }
    }
}
