//! Shared shoot development in grower metres. The carbon solver supplies
//! annual vigour, while counted cohorts supply the stock of terminal buds.
use super::rng::{
    add, any_perp, cross, dot, parallel_transport, rodrigues, scale, sub, unit_or, V3,
};
use super::traits::Traits;
use crate::math::Transcendental;

impl Traits {
    pub(super) fn extension_m(&self, vigor: f64, light: f64) -> f64 {
        self.shoot_max_m * vigor * light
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
        let ratio = radius / (0.4 * self.primary_radius_m);
        (self.twig_droop_lo + (self.twig_droop_hi - self.twig_droop_lo) * pa.clamp(0., 1.))
            / (1. + ratio * ratio)
    }
}

pub(super) fn steer(
    h: V3,
    target: V3,
    tau: f64,
    ortho: f64,
    gradient: V3,
    seek: f64,
    droop: f64,
) -> V3 {
    let up = sub([0., 0., 1.], scale(h, h[2]));
    let pull = scale(sub(target, scale(h, dot(target, h))), tau);
    let turn = add(pull, scale(sub(scale(up, 8.), pull), ortho));
    add(add(turn, scale(gradient, seek)), scale(up, -droop))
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
    use crate::presets::Preset;

    #[test]
    fn self_weight_follows_diameter_through_the_reference_radius() {
        for preset in [
            Preset::WeepingWillow,
            Preset::SilverBirch,
            Preset::NorwaySpruce,
        ] {
            let t = preset.parameters().traits.to_traits();
            let r = 0.4 * t.primary_radius_m;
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
