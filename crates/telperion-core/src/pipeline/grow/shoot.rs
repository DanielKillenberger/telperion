//! Shared shoot development in grower metres. The carbon solver supplies
//! annual vigour, while counted cohorts supply the stock of terminal buds.
use super::rng::{
    add, any_perp, cross, dot, norm, parallel_transport, rodrigues, scale, unit_or, V3,
};
use super::traits::Traits;
use crate::math::Transcendental;

impl Traits {
    pub(super) fn extension_m(&self, vigor: f64, light: f64) -> f64 {
        self.shoot_max_m * vigor * light
    }

    /// How far a standing axis grows in a year, as a share of what it could
    /// were nothing above it. The trunk's own is whole, as is that of a branch
    /// which has become (`reit` 1) a trunk itself.
    pub(super) fn axis_reach(&self, order: u8, reit: f64) -> f64 {
        if order == 0 {
            return 1.;
        }
        self.side_axis_reach + (1. - self.side_axis_reach) * reit
    }

    pub(super) fn lateral_buds(&self, length: f64, vigor: f64) -> f64 {
        self.branch_readiness * (length / self.shoot_max_m) * vigor
    }

    pub(super) fn fine_reach(&self) -> f64 {
        let persistence = (self.leaf_years - 1.).max(0.);
        self.extension_m(1. / (1. + 0.12 * persistence), self.twig_reach_m / 0.85)
    }

    pub(super) fn terminal_reach(&self, pa: f64) -> f64 {
        let vigor = 1. / (1. + pa * self.apical_control / self.leaf_years);
        self.extension_m(vigor, self.twig_reach_m / 0.85)
    }

    pub(super) fn fine_planarity(&self, pa: f64) -> f64 {
        let base = self.planarity_at(pa);
        let bias = self.twig_plagiotropy - 0.42;
        if bias < 0. {
            base * (1. + bias / 0.42)
        } else {
            base + (1. - base) * bias / 0.58
        }
    }

    pub(super) fn fine_seek(&self) -> f64 {
        self.light_seek(1) * (self.twig_light_seek / 0.55)
    }

    pub(super) fn fork_probability(&self, length: f64, pa: f64) -> f64 {
        let available = length * self.bud_stock_per_m;
        let vigor = 1. - pa * self.apical_control * (1. - self.sympodial_abort);
        let buds = self.lateral_buds(length, vigor).min(available);
        (buds / (1. + buds) * (self.twig_fork_prob / 0.82)).min(1.)
    }

    // Diameter ratios equal radius ratios. Keep signed response for
    // upward-curving wood, even though only positive loads make whips.
    pub(super) fn droop(&self, pa: f64, radius: f64) -> f64 {
        let ratio = radius / self.first_radius_m();
        (self.twig_droop_lo + (self.twig_droop_hi - self.twig_droop_lo) * pa.clamp(0., 1.))
            / (1. + ratio * ratio)
    }
}

/// The pull on a growing shoot, per metre of new wood: its righting toward
/// `target`, the light it seeks and its own weight. `course` follows it.
pub(super) fn pull(target: V3, tau: f64, ortho: f64, gradient: V3, seek: f64, droop: f64) -> V3 {
    let righting = scale(target, tau * (1. - ortho));
    let upright = [0., 0., 8. * ortho - droop];
    add(add(righting, upright), scale(gradient, seek))
}

/// Where a shoot of heading `h` points after `length` metres of growth under
/// a steady `pull`. The shoot rights itself all along its length, so the
/// heading obeys `h' = pull - (pull . h) h`, and this is that equation's exact
/// course: it nears the pull's own direction and never swings past it, however
/// long the year's shoot. A short or weakly pulled shoot turns by
/// `pull * length`.
pub(super) fn course(h: V3, pull: V3, length: f64) -> V3 {
    let k = norm(pull);
    let x = k * length;
    let left = (-x).exp_fixed();
    // The length the pull acts over, (1 - e^-kl) / k, which is `length` at
    // k = 0; the series holds where the quotient would lose its digits.
    let reach = if x < 1e-4 {
        length * (1. - x / 2. + x * x / 6.)
    } else {
        (1. - left) / k
    };
    let along = reach * (1. + left + dot(pull, h) * reach);
    let way = add(scale(h, 2. * left), scale(pull, along));
    // Against a strong pull both parts nearly cancel, and what is left still
    // points the right way down to here. A heading is stored in 32 bits, so
    // within 0.2 degrees of dead against a pull of `k * length` over 8, nearly
    // twice what a shipped species reaches, its rounding decides how far the
    // shoot turns that year.
    let size = norm(way);
    if size > 1e-15 {
        scale(way, 1. / size)
    } else {
        h
    }
}

pub(super) fn lateral_frame(h: V3, sd: V3, phi: f64, angle: f64, orthotropy: f64) -> (V3, V3) {
    let bn = unit_or(cross(h, sd), any_perp(h));
    let radial = add(scale(sd, phi.cos_fixed()), scale(bn, phi.sin_fixed()));
    let rot_ax = unit_or(cross(h, radial), bn);
    let h_out = unit_or(rodrigues(h, rot_ax, angle), h);
    // The upper side of a leaning parent favours upright growth.
    let w = 0.45 * orthotropy * radial[2].max(0.);
    let mut h_out = if w > 0. {
        unit_or(add(scale(h_out, 1. - w), [0., 0., w]), h_out)
    } else {
        h_out
    };
    // A bud on the underside of an arch sweeps outward before turning
    // upward. Attenuate its dive in the launch frame, before transport.
    if orthotropy > 0. && h_out[2] < 0. {
        h_out[2] *= 1. - orthotropy;
        h_out = unit_or(h_out, [0., 0., 1.]);
    }
    let s_out = parallel_transport(sd, h, h_out);
    (h_out, s_out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::presets::Preset;

    fn apart(a: V3, b: V3) -> f64 {
        norm(cross(a, b)).atan2(dot(a, b))
    }

    #[test]
    fn a_shoot_nears_its_pull_and_never_passes_it() {
        let up = [0., 0., 1.];
        for lean in [0.01_f64, 0.5, 1.5, 3.] {
            let h = [lean.sin(), 0., lean.cos()];
            let mut last = lean;
            for rate in [0.1, 1., 4.8, 40., 4000.] {
                let to = course(h, scale(up, rate), 0.9);
                // The angle's own exact law: tan(a / 2) falls as e^-kl.
                let exact = 2. * ((lean / 2.).tan() * (-0.9 * rate).exp()).atan();
                assert!((apart(to, up) - exact).abs() < 1e-7, "{lean} {rate}");
                assert!(to[0] >= 0. && apart(to, up) < last, "{lean} {rate}");
                last = apart(to, up);
            }
        }
    }

    #[test]
    fn a_shoot_all_but_against_its_pull_still_turns() {
        for (off, rate, length) in [(1e-6_f64, 8., 2.), (1e-6, 4., 4.), (1e-7, 4.8, 3.)] {
            let to = course([off.sin(), 0., -off.cos()], [0., 0., rate], length);
            let exact = 2. * ((-rate * length).exp() / (off / 2.).tan()).atan();
            let lean = apart(to, [0., 0., 1.]);
            assert!((lean - exact).abs() < 0.02, "{off}: {lean} {exact}");
        }
        assert_eq!(course([0., 0., -1.], [0., 0., 8.], 2.), [0., 0., -1.]);
    }

    #[test]
    fn a_shoot_grown_in_two_parts_points_where_one_grown_whole_does() {
        let (h, pull) = (unit_or([1., 0.2, 0.3], [1., 0., 0.]), [0.4, -1.3, 2.9]);
        let whole = course(h, pull, 0.8);
        let parts = course(course(h, pull, 0.3), pull, 0.5);
        assert!(apart(whole, parts) < 1e-7);
    }

    #[test]
    fn a_weak_pull_turns_a_shoot_by_its_length() {
        let h = [1., 0., 0.];
        assert_eq!(course(h, [0.; 3], 0.9), h);
        for rate in [1e-12, 1e-6, 0.9e-4 / 0.9, 1.1e-4 / 0.9, 1e-3] {
            let turned = course(h, [0., 0., rate], 0.9)[2] / rate;
            assert!((turned - 0.9).abs() < 1e-6, "{rate}: {turned}");
        }
    }

    #[test]
    fn self_weight_follows_diameter_through_the_reference_radius() {
        for preset in [
            Preset::WeepingWillow,
            Preset::SilverBirch,
            Preset::NorwaySpruce,
        ] {
            let t = preset.parameters().traits.to_traits();
            let r = t.first_radius_m();
            let load = t.droop(1., 0.);
            assert!(load > 0.);
            assert_eq!(t.droop(1., r), load * 0.5);
            assert!(t.droop(1., 100. * r) < load * 0.0001);
            assert!((t.droop(1., r * 1.00001) - t.droop(1., r * 0.99999)).abs() < 0.0001);
        }
    }

    #[test]
    fn terminal_modifiers_preserve_the_shared_response_at_default() {
        let mut t = Preset::Ordinary.parameters().traits.to_traits();
        t.leaf_years = 1.;
        t.lateral_planarity = 0.5;
        assert_eq!(t.fine_reach(), t.shoot_max_m);
        assert_eq!(t.fine_seek(), t.light_seek(1));
        assert_eq!(t.fine_planarity(1.), t.planarity_at(1.));
        assert!(t.fork_probability(0.5, 0.5) > 0.);
        t.twig_fork_prob = 0.;
        assert_eq!(t.fork_probability(0.5, 0.5), 0.);
        t.twig_droop_hi = -1.;
        assert!(t.droop(1., t.primary_radius_m) < 0.);
    }
}
