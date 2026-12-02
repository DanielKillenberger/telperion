//! Rung 1B (`fn-382`) unit & regression tests: monocot palm bounds, Rung 1A dormancy,
//! and fixed-seed parameter walk endpoint convergence & interior smoothness.

#[cfg(test)]
mod tests_r1b {
    use crate::grow::grow;
    use crate::metrics::{measure, run_suite, SEEDS_12};
    use crate::traits::{ModelConstants, Traits};
    use crate::walk::{eval_walk_point, rel_diff};

    #[test]
    fn palm_age40_12seed_unbranched_columnar_and_within_sourced_bounds() {
        let mc = ModelConstants::default();
        let palm = Traits::palm();
        let sum = run_suite(&palm, &mc, &SEEDS_12, 40);
        let max_eps = sum.max_eps_flow.max(sum.max_eps_stock);
        assert_eq!(sum.collapsed_count, 0, "palm must have 0/12 collapses");
        assert!(max_eps < 1e-5, "palm carbon conservation violated: {max_eps:.2e}");
        assert!(
            (12.0..=18.0).contains(&sum.med_h),
            "palm age-40 stem height {:.2} m outside 12..=18 m (A1 30-45 cm/yr)",
            sum.med_h
        );
        assert!(
            (52.0..=65.0).contains(&sum.med_dbh),
            "palm age-40 DBH {:.1} cm outside 52..=65 cm (P7 columnar stem)",
            sum.med_dbh
        );
        assert!(
            (80.0..=150.0).contains(&sum.med_leaf),
            "palm age-40 leaf area {:.1} m2 outside 80..=150 m2 (Zaid & de Wet 2002)",
            sum.med_leaf
        );
        let t0 = grow(&palm, &mc, 1001, 40);
        let lat_count = t0.arena.segs.iter().filter(|s| s.alive() && s.order > 0).count();
        assert_eq!(lat_count, 0, "Corner's model palm must emit 0 lateral branches");
        let base_r = (t0.arena.segs[0].section / std::f64::consts::PI).sqrt();
        assert!(
            (base_r - palm.primary_radius_m).abs() < 1e-4,
            "columnar palm base radius {base_r:.4} m diverged from primary_radius_m"
        );
    }

    #[test]
    fn rung1a_woody_species_remain_dormant_under_monocot_fields() {
        let mc = ModelConstants::default();
        for (name, tr) in [
            ("oak", Traits::oak()),
            ("spruce", Traits::spruce()),
            ("birch", Traits::birch()),
            ("beech", Traits::beech()),
        ] {
            assert_eq!(tr.secondary_growth, 1.0, "{name} secondary_growth");
            assert_eq!(tr.cauline_frac, 1.0, "{name} cauline_frac");
            assert_eq!(tr.rosette_leaf_cap, 0.0, "{name} rosette_leaf_cap");
            assert_eq!(tr.primary_section_floor(), 0.0, "{name} primary_section_floor");
            let tree = grow(&tr, &mc, 1001, 40);
            let m = measure(&tree, 1001);
            assert!(tree.alive, "{name} alive");
            assert!(
                tree.max_eps_flow < 1e-5 && tree.max_eps_stock < 1e-5,
                "{name} conservation"
            );
            assert!(m.height_m > 8.0 && m.leaf_area_m2 > 80.0, "{name} healthy");
        }
    }

    #[test]
    fn fixed_seed_walks_converge_at_both_ends_and_survive_interior() {
        let mc = ModelConstants::default();
        let pairs = [
            ("oak->spruce", Traits::oak(), Traits::spruce()),
            ("oak->birch", Traits::oak(), Traits::birch()),
            ("beech->spruce", Traits::beech(), Traits::spruce()),
            ("oak->palm", Traits::oak(), Traits::palm()),
        ];
        let interior = [0.125, 0.25, 0.375, 0.5, 0.625, 0.75, 0.875];
        for (name, a, b) in pairs {
            let p0 = eval_walk_point(&a, &b, 0.0, &mc, 1001, 40);
            let p0p = eval_walk_point(&a, &b, 1e-6, &mc, 1001, 40);
            let p1m = eval_walk_point(&a, &b, 1.0 - 1e-6, &mc, 1001, 40);
            let p1 = eval_walk_point(&a, &b, 1.0, &mc, 1001, 40);

            for (side, p, base) in [("0+", p0p, p0), ("1-", p1m, p1)] {
                assert!(p.alive, "{name} {side} collapsed");
                assert!(p.max_eps < 1e-5, "{name} {side} conservation {:.2e}", p.max_eps);
                assert!(
                    rel_diff(p.height_m, base.height_m, 0.5) <= 0.02,
                    "{name} {side} H jump: {:.3} vs {:.3}",
                    p.height_m,
                    base.height_m
                );
                assert!(
                    rel_diff(p.dbh_cm, base.dbh_cm, 1.0) <= 0.02,
                    "{name} {side} DBH jump: {:.2} vs {:.2}",
                    p.dbh_cm,
                    base.dbh_cm
                );
                assert!(
                    rel_diff(p.spread_m, base.spread_m, 0.5) <= 0.02,
                    "{name} {side} Sprd jump: {:.3} vs {:.3}",
                    p.spread_m,
                    base.spread_m
                );
                assert!(
                    rel_diff(p.leaf_m2, base.leaf_m2, 5.0) <= 0.02,
                    "{name} {side} Leaf jump: {:.2} vs {:.2}",
                    p.leaf_m2,
                    base.leaf_m2
                );
                assert!(
                    rel_diff(p.segs as f64, base.segs as f64, 5.0) <= 0.02,
                    "{name} {side} Segs jump: {} vs {}",
                    p.segs,
                    base.segs
                );
            }

            for &t in &interior {
                let p = eval_walk_point(&a, &b, t, &mc, 1001, 40);
                assert!(p.alive, "{name} t={t} collapsed");
                assert!(p.max_eps < 1e-5, "{name} t={t} conservation {:.2e}", p.max_eps);
                assert!(
                    p.height_m.is_finite() && p.height_m > 3.0 && p.leaf_m2 > 20.0,
                    "{name} t={t} degenerate: H={:.2}, Leaf={:.1}",
                    p.height_m,
                    p.leaf_m2
                );
            }
        }
    }

    #[cfg(feature = "stills")]
    #[test]
    fn palm_realizes_rosette_and_diamond_leaf_bases_cleanly() {
        use crate::adapter::render_stills::{build_full_tree_mesh, load_preset_surface_and_element};
        let mc = ModelConstants::default();
        let palm = Traits::palm();
        let tree = grow(&palm, &mc, 1001, 40);
        let (family, surface, element) =
            load_preset_surface_and_element("date-palm", &palm).expect("load date-palm");
        let (mesh, ms) = build_full_tree_mesh(&tree, &palm, &family, &surface, element, true)
            .expect("build palm mesh");
        assert!(!mesh.curve.sections.is_empty(), "palm must emit diamond leaf-base sections");
        assert!(
            mesh.foliage.instances.len() >= 3000,
            "palm rosette must emit pinnate leaflets, got {}",
            mesh.foliage.instances.len()
        );
        assert!(ms < 40.0, "palm single-threaded realization {ms:.1} ms exceeded guardrail");
    }

    #[cfg(feature = "stills")]
    #[test]
    fn hybrid_oak_palm_and_oak_spruce_walks_realize_smoothly() {
        use crate::adapter::render_stills::build_full_tree_mesh;
        use crate::foliage_pack::pack::{build_composite_spray, MAX_INSTANCES};
        use crate::walk::walk_stills::{blend_visual_family, surface_of};
        let mc = ModelConstants::default();
        for (id_a, tr_a, id_b, tr_b) in [
            ("oregon-white-oak", Traits::oak(), "date-palm", Traits::palm()),
            ("oregon-white-oak", Traits::oak(), "norway-spruce", Traits::spruce()),
        ] {
            for t in [0.0_f64, 0.25, 0.50, 0.75, 1.0] {
                let tr = Traits::lerp(&tr_a, &tr_b, t);
                let tree = grow(&tr, &mc, 1001, 40);
                let fam = blend_visual_family(id_a, id_b, t).expect("blend family");
                let raw = telperion_core::pipeline::executor::element(fam.element).expect("elem");
                let elem = build_composite_spray(raw, 240.0 / (MAX_INSTANCES as f64), &tr);
                let (mesh, ms) = build_full_tree_mesh(&tree, &tr, &fam, &surface_of(&fam), elem, true)
                    .expect("build hybrid mesh");
                assert!(!mesh.curve.points.is_empty(), "{id_a}->{id_b} t={t} empty curve");
                assert!(!mesh.foliage.instances.is_empty(), "{id_a}->{id_b} t={t} empty foliage");
                assert!(ms < 60.0, "{id_a}->{id_b} t={t} realize {ms:.1} ms too slow");
            }
        }
    }
}
