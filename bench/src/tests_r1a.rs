//! Rung 1A focused unit tests (`fn-381`): PA-continuous curves, lower-bole self-pruning
//! dormancy, spruce leader anti-hook stiffness, multi-order structure, and beech conservation.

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
        assert!(birch.lateral_pitch_at(0.0) > 0.0 && birch.lateral_pitch_at(1.0) < 0.0);
        assert!(birch.tropism_at(1.0) < birch.tropism_at(0.0));
        assert!(birch.wander_at(1.0) > birch.wander_at(0.0));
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
    fn spruce_leader_tip_stays_upright_without_candy_cane_hook() {
        let spruce = Traits::spruce();
        let mc = ModelConstants::default();
        let t = grow(&spruce, &mc, 1001, 40);
        assert!(t.alive);
        // Find highest living order-0 leader segment and check its settled heading stays upright (z > 0.90).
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
        }
    }
}
