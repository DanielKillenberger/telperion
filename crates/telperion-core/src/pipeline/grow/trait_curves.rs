//! Continuous PA- and radius-dependent architectural curve evaluators on `Traits` (`fn-381`).
//! Every parameter acts by degree and is dormant at `0.0`; zero species branches.

use super::arena::Segment;
use super::rng::V3;
use super::traits::{ModelConstants, Traits};

#[inline]
pub(super) fn smoothstep(edge0: f64, edge1: f64, x: f64) -> f64 {
    let t = ((x - edge0) / (edge1 - edge0).max(1e-9)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Traits {
    /// Ease branching effects out at the unbranched end of the space.
    pub fn branch_activity(&self) -> f64 {
        smoothstep(0.0, 1.0, self.branch_readiness)
    }

    /// How strongly a shoot of this order turns to the light it reads. A
    /// branch keeps a turn of its own where `phototropism` is zero.
    pub fn light_seek(&self, order: u8) -> f64 {
        self.phototropism + self.branch_seek(order) * (0.24 + 0.4 * self.phototropism)
    }

    /// The share of that turning `phototropism` adds: all of a stem's,
    /// none of any shoot's at zero.
    pub fn phototropic_share(&self, order: u8) -> f64 {
        let seek = self.light_seek(order);
        if seek > 0.0 {
            (seek - 0.24 * self.branch_seek(order)) / seek
        } else {
            0.0
        }
    }

    fn branch_seek(&self, order: u8) -> f64 {
        if order > 0 {
            self.branch_activity()
        } else {
            0.0
        }
    }

    /// PA-continuous insertion angle (rad) over `pa in [0, 1]`.
    #[inline]
    pub fn insertion_at(&self, pa: f64) -> f64 {
        let p = pa.clamp(0.0, 1.0);
        (self.insertion_rad + self.insertion_pa_slope * p).clamp(0.18, 2.20)
    }

    /// PA-continuous target elevation pitch (rad above horizontal) over `pa in [0, 1]`.
    #[inline]
    pub fn lateral_pitch_at(&self, pa: f64) -> f64 {
        let p = pa.clamp(0.0, 1.0);
        self.lateral_angle_target + (self.lateral_pitch_hi - self.lateral_angle_target) * p
    }

    /// The pitch the wood of segment `s` turns back to as it widens: upright
    /// for a stem and for a limb that has become one, its kind's own pitch for
    /// a limb. `at` is where it stands.
    pub(super) fn held_pitch(&self, s: &Segment, at: V3, reit: f64) -> f64 {
        let own = self.bough_pitch_at(s.pa, (at[0] * at[0] + at[1] * at[1]).sqrt());
        let (release, ceiling) = if self.crown_arrest > 0.0 {
            (self.crown_release_at(at[2]), self.crown_ceiling_at(at[2]))
        } else {
            (0.0, 0.0)
        };
        let limb = if own > 0.0 {
            own * (1.0 - ceiling)
        } else {
            own
        };
        let stem = if s.order == 0 {
            1.0
        } else {
            // Close to the collar a clump keeps the splay it grew with.
            let fade = smoothstep(0.5 * self.shoot_max_m, 2.5 * self.shoot_max_m, s.path_len);
            reit * fade
        } * (1.0 - release);
        limb + stem * (std::f64::consts::FRAC_PI_2 - limb)
    }

    /// Green stiffness along the grain, in pascals. A limb's wood is softer
    /// than its stem's, and a limb that has become a stem grows stem wood.
    pub(super) fn wood_pa(&self, order: u8, reit: f64) -> f64 {
        let stem = if order == 0 { 1.0 } else { reit };
        self.moe_pa() * (self.limb_moe_share + stem * (1.0 - self.limb_moe_share))
    }

    /// Bough elevation target including radial tip upturn (`bough_upturn * r_h / (r_h + upturn_half_m)`).
    /// Dormant (`== lateral_pitch_at(pa)`) when `bough_upturn == 0.0`.
    #[inline]
    pub fn bough_pitch_at(&self, pa: f64, r_h: f64) -> f64 {
        let base = self.lateral_pitch_at(pa);
        if self.bough_upturn.abs() <= 1e-9 {
            return base;
        }
        let half = self.upturn_half_m.max(0.1);
        base + self.bough_upturn * (r_h.max(0.0) / (r_h.max(0.0) + half))
    }

    /// PA-continuous tropism strength over `pa in [0, 1]`.
    #[inline]
    pub fn tropism_at(&self, pa: f64) -> f64 {
        let p = pa.clamp(0.0, 1.0);
        (self.tropism + (self.tropism_hi - self.tropism) * p).max(0.0)
    }

    /// PA-continuous branch crookedness (rad/m) over `pa in [0, 1]`.
    #[inline]
    pub fn wander_at(&self, pa: f64) -> f64 {
        let p = pa.clamp(0.0, 1.0);
        (self.wander_rad_per_m + (self.wander_hi - self.wander_rad_per_m) * p).max(0.0)
    }

    /// PA-continuous meso-twig droop / flexibility strength over `pa in [0, 1]`.
    #[inline]
    pub fn twig_droop_at(&self, pa: f64) -> f64 {
        let p = pa.clamp(0.0, 1.0);
        (self.twig_droop_lo + (self.twig_droop_hi - self.twig_droop_lo) * p).max(0.0)
    }

    /// Effective lateral planarity `P_eff in [0, 1]`: `0.0` on orthotropic trunk leaders
    /// (`pa <= 0.5 * pa_step_branch`) so radial whorls stay 3D, rising smoothly to
    /// `lateral_planarity` on side boughs (`pa >= pa_step_branch`). Dormant at `0.0`.
    #[inline]
    pub fn planarity_at(&self, pa: f64) -> f64 {
        if self.lateral_planarity <= 0.0 {
            return 0.0;
        }
        let e1 = self.pa_step_branch.max(0.08);
        let e0 = 0.5 * e1;
        self.lateral_planarity.clamp(0.0, 1.0) * smoothstep(e0, e1, pa)
    }

    /// A continuation keeps its axis identity even as its apex ages.
    /// Each lateral transition adds one architectural differentiation step.
    pub fn differentiation(&self, order: u8, mc: &ModelConstants) -> f64 {
        f64::from(order) * self.pa_step_eff(mc)
    }

    /// Continuous axis differentiation accounting for basal trunk reiteration
    /// (`reit == 0.0` is bit-identical to `differentiation`).
    #[inline]
    pub fn differentiation_eff(&self, order: u8, reit: f64, mc: &ModelConstants) -> f64 {
        if reit > 0.0 {
            f64::from(order) * (1.0 - reit) * self.pa_step_eff(mc)
        } else {
            self.differentiation(order, mc)
        }
    }

    pub fn whorl_at(&self, pa: f64) -> f64 {
        let pa_band = self.pa_step_branch.max(0.10);
        let u = (pa / pa_band).clamp(0.0, 1.0);
        self.branch_activity() * self.whorl_strength.clamp(0.0, 1.0) * (1.0 - u * u * u)
    }

    /// Continuous lateral burst `(m_exp, l_lat, t_attach_start)` for an apex flush.
    /// Dormant (`whorl_strength <= 0`): alternate spiral branching.
    /// Active (`whorl_strength > 0`): smoothly blends leaders (`axis < pa_step_branch`) into
    /// radial annual whorls clustered at the flush apex, strictly monotone non-decreasing in `l_new`.
    #[inline]
    pub fn lateral_burst(
        &self,
        pa: f64,
        axis: f64,
        l_new: f64,
        l_cap: f64,
        g_val: f64,
        mc: &ModelConstants,
    ) -> (f64, f64, f64) {
        self.lateral_burst_for_pa(pa + self.pa_step_eff(mc), axis, l_new, l_cap, g_val, mc)
    }

    #[inline]
    fn lateral_burst_for_pa(
        &self,
        pa_lat: f64,
        axis: f64,
        l_new: f64,
        l_cap: f64,
        g_val: f64,
        mc: &ModelConstants,
    ) -> (f64, f64, f64) {
        if pa_lat >= 1.0 {
            return (0.0, 0.0, self.acrotony_start);
        }
        let v_lat = self.vigor(pa_lat, mc);
        let l_alt =
            mc.lat_flush_ratio * self.shoot_max_m * v_lat * g_val * (l_new / l_cap.max(mc.eps_div));
        let m_alt = self.lateral_buds(l_new, v_lat);
        if self.whorl_strength <= 0.0 {
            return (m_alt, l_alt, self.acrotony_start);
        }
        let w = self.whorl_at(axis);
        if w <= 0.0 {
            return (m_alt, l_alt, self.acrotony_start);
        }
        let ring_n = (std::f64::consts::TAU / self.phyllotaxis_rad.max(0.5)).clamp(3.0, 6.0);
        let l_lat = l_alt.max(w * (mc.min_flush_m * 1.15).min(0.85 * l_new));
        // Main nodal whorl (`ring_n`) plus ~0.5 inter-whorl (internodal) branches per
        // vigorous annual leader flush (Colin & Houllier / Mäkinen et al., Picea abies).
        let m_whorl = (ring_n + 0.5) * (l_new / (0.38 * self.shoot_max_m)).clamp(0.0, 1.0);
        let m_exp = m_alt + w * (m_whorl - m_alt).max(0.0);
        let t_start = self.acrotony_start + w * (0.86 - self.acrotony_start);
        (m_exp, l_lat, t_start)
    }

    /// Effective crown-release height (m): `apical_relax_height_m` when positive, else `height_scale`.
    #[inline]
    pub fn release_height_m(&self) -> f64 {
        if self.apical_relax_height_m > 0.0 {
            self.apical_relax_height_m
        } else {
            self.height_scale
        }
    }

    /// Smooth arrest intensity curve `ca²` in `[0, 1]`: eases early walk steps
    /// (`0.00 -> 0.12 -> 0.25 -> 0.50`) gradually without front-loading height arrest
    /// while preserving full `1.0` arrest at `crown_arrest == 1.0`.
    #[inline]
    pub fn crown_arrest_eff(&self) -> f64 {
        let ca = self.crown_arrest.max(0.0);
        ca * ca
    }

    /// Upper crown-ceiling height (m) coupled smoothly to `release_height_m()` and `crown_arrest`.
    /// Descends smoothly from high above as `crown_arrest` increases from `0 -> 1` so early
    /// walk steps (`0.00 -> 0.25 -> 0.50`) arrest gradually instead of front-loading flattening.
    #[inline]
    pub fn crown_ceiling_m(&self) -> f64 {
        let rem = (1.0 - self.crown_arrest).max(0.0);
        self.release_height_m() * (1.20 + 1.15 * rem * rem)
    }

    /// Smooth tree-wide apical-control release progress in `[0, 1]` completing as
    /// `h_tree` approaches `release_height_m()`, keeping the lower bole excurrent
    /// while unlocking lateral vigor before terminal leader arrest locks in.
    /// Dormant (`0.0`) when `crown_arrest <= 0.0`.
    #[inline]
    pub fn crown_apical_release_at(&self, h_tree: f64) -> f64 {
        if self.crown_arrest <= 0.0 {
            return 0.0;
        }
        let h = self.release_height_m();
        self.crown_arrest_eff() * smoothstep(0.72 * h, 0.96 * h, h_tree)
    }

    /// Smooth summit crown-release progress in `[0, 1]` around `release_height_m()`.
    /// Dormant (`0.0`) when `crown_arrest <= 0.0`.
    #[inline]
    pub fn crown_release_at(&self, z: f64) -> f64 {
        if self.crown_arrest <= 0.0 {
            return 0.0;
        }
        let h = self.release_height_m();
        self.crown_arrest_eff() * smoothstep(0.78 * h, 1.02 * h, z)
    }

    /// Smooth upper crown-ceiling flattening strength in `[0, 1]`.
    /// Starts above the summit candelabra fork (`0.98 * H_r -> H_ceil` at full arrest,
    /// lifting smoothly with `(1 - crown_arrest)^2` at partial arrest) so primary summit
    /// limbs flare upward out of the trunk before flattening into a crisp table.
    /// Dormant (`0.0`) when `crown_arrest <= 0.0`.
    #[inline]
    pub fn crown_ceiling_at(&self, z: f64) -> f64 {
        if self.crown_arrest <= 0.0 {
            return 0.0;
        }
        let h = self.release_height_m();
        let rem = (1.0 - self.crown_arrest).max(0.0);
        let z0 = (0.98 + 0.35 * rem * rem) * h;
        self.crown_arrest_eff() * smoothstep(z0, self.crown_ceiling_m(), z)
    }

    /// Smooth ceiling-overshoot bow-back factor in `[0, 1]` above `crown_ceiling_m()`.
    /// Dormant (`0.0`) when `crown_arrest <= 0.0`.
    #[inline]
    pub fn crown_overshoot_at(&self, z: f64) -> f64 {
        if self.crown_arrest <= 0.0 {
            return 0.0;
        }
        let hc = self.crown_ceiling_m();
        self.crown_arrest_eff() * smoothstep(0.96 * hc, 1.12 * hc, z)
    }

    /// Physiological age of a lateral bud born at height `tip_z` on a stem with
    /// `stem_weight in [0, 1]` (`1.0` on `order == 0`, `reit` on basal stems).
    /// Blends smoothly toward codominant primary-bough PA (`relay_pa_frac * pa_step_eff`)
    /// inside the crown-release band; bit-identical to `pa + pa_step_eff` at `crown_arrest == 0.0`.
    #[inline]
    pub fn crown_lateral_pa(
        &self,
        pa: f64,
        stem_weight: f64,
        tip_z: f64,
        mc: &ModelConstants,
    ) -> f64 {
        let pa_step = self.pa_step_eff(mc);
        if self.crown_arrest > 0.0 && stem_weight > 0.0 {
            let rel = self.crown_release_at(tip_z) * stem_weight;
            pa + pa_step * (1.0 - rel * (1.0 - mc.relay_pa_frac))
        } else {
            pa + pa_step
        }
    }

    /// Smooth post-establishment lower-bole clearing sharpening factor in `[0, 1]`.
    /// Activates only once the summit umbrella crown has established (`0.92..1.12 H_r`),
    /// preserving juvenile photosynthetic foliage while climbing and then cleanly shedding
    /// sub-crown bole branches below `crown_clear_frac * h_tree`. Dormant at `0.0`.
    #[inline]
    pub fn crown_clear_sharp_at(&self, h_tree: f64) -> f64 {
        if self.crown_arrest <= 0.0 {
            return 0.0;
        }
        let h = self.release_height_m();
        self.crown_arrest_eff() * smoothstep(0.92 * h, 1.12 * h, h_tree)
    }

    /// Fraction of lateral buds retained alongside a sympodial relay `share`:
    /// normally `1 - share`; inside a crown-arrested summit release zone, keeps
    /// a balanced share of acrotonic buds so the summit radiates 360 degrees into
    /// stout candelabra limbs.
    #[inline]
    pub fn crown_lateral_keep(&self, share: f64, stem_weight: f64, tip_z: f64) -> f64 {
        if self.crown_arrest > 0.0 && stem_weight > 0.0 {
            let rel = self.crown_release_at(tip_z) * stem_weight;
            (1.0 - share) + rel * share * 0.55
        } else {
            1.0 - share
        }
    }

    /// Continuous lateral burst accounting for summit crown-arrest release.
    /// Bit-identical to `lateral_burst` whenever `crown_arrest <= 0.0` or `stem_weight <= 0.0`.
    #[allow(clippy::too_many_arguments)]
    #[inline]
    pub fn lateral_burst_crown(
        &self,
        pa: f64,
        axis: f64,
        stem_weight: f64,
        tip_z: f64,
        l_new: f64,
        l_cap: f64,
        g_val: f64,
        mc: &ModelConstants,
    ) -> (f64, f64, f64) {
        if self.crown_arrest <= 0.0 || stem_weight <= 0.0 {
            return self.lateral_burst(pa, axis, l_new, l_cap, g_val, mc);
        }
        let rel = self.crown_release_at(tip_z) * stem_weight;
        if rel <= 0.0 {
            return self.lateral_burst(pa, axis, l_new, l_cap, g_val, mc);
        }
        let pa_lat = self.crown_lateral_pa(pa, stem_weight, tip_z, mc);
        let (m_exp, mut l_lat, mut t_start) =
            self.lateral_burst_for_pa(pa_lat, axis, l_new, l_cap, g_val, mc);
        if m_exp <= 0.0 && l_lat <= 0.0 {
            return (m_exp, l_lat, t_start);
        }
        // Concentrating vigor into fewer, stouter primary candelabra limbs at the summit.
        let l_cand = (0.88 * l_new).max(l_lat);
        l_lat += rel * (l_cand - l_lat);
        t_start += rel * (0.76 - t_start).max(0.0);
        (m_exp, l_lat, t_start)
    }

    /// The traits a tree of height `h_tree` grows by this year: `apical_relax` of the
    /// way from its apical control to lateral parity (`lam_clamp_lo`), eased in as
    /// the height nears `apical_relax_height_m` (or `height_scale` when zero), and
    /// additionally relaxed in the summit release band when `crown_arrest > 0`.
    /// Dormant (`*self`) at `apical_relax == 0` and `crown_arrest == 0`.
    #[inline]
    pub fn matured(&self, h_tree: f64, mc: &ModelConstants) -> Traits {
        let h_relax = self.release_height_m();
        let relax_apical = self.apical_relax * smoothstep(0.0, h_relax, h_tree);
        let relax = if self.crown_arrest > 0.0 {
            let arrest_relax = self.crown_apical_release_at(h_tree);
            let delayed_legacy = relax_apical * (1.0 - self.crown_arrest_eff());
            delayed_legacy + arrest_relax
        } else {
            relax_apical
        };
        let lam = self.apical_control;
        Traits {
            apical_control: lam - relax * (lam - mc.lam_clamp_lo),
            ..*self
        }
    }

    /// Sympodial relay splitting probability for a tip of branch `order` and
    /// physiological age `pa`. Leaves the trunk (`order == 0`) untouched by
    /// `sympodial_order_decay` and attenuates higher orders by
    /// `(1 - sympodial_order_decay)^(order^2)` so primary scaffolds (`order == 1`)
    /// can still fork into muscular secondary boughs while `order >= 2` is strongly
    /// damped against runaway bush collapse; bit-identical when `sympodial_order_decay == 0`.
    #[inline]
    pub(crate) fn relay_prob(&self, h_ramp: f64, pa: f64, order: u8, mc: &ModelConstants) -> f64 {
        if h_ramp > 0.0 && pa < mc.relay_pa_max {
            let base = self.sympodial_abort * h_ramp * (1.0 - pa / mc.relay_pa_max);
            if self.sympodial_order_decay > 0.0 && order > 0 {
                let o = i32::from(order);
                base * (1.0 - self.sympodial_order_decay).powi(o * o)
            } else {
                base
            }
        } else {
            0.0
        }
    }

    /// Sympodial relay splitting probability accounting for basal reiteration
    /// (`reit == 0.0` is bit-identical to `relay_prob`; smooth across `reit in [0, 1]`
    /// even at `sympodial_order_decay == 1.0`).
    #[inline]
    pub(crate) fn relay_prob_eff(
        &self,
        h_ramp: f64,
        pa: f64,
        order: u8,
        reit: f64,
        mc: &ModelConstants,
    ) -> f64 {
        if reit <= 0.0 {
            return self.relay_prob(h_ramp, pa, order, mc);
        }
        if h_ramp > 0.0 && pa < mc.relay_pa_max {
            let base = self.sympodial_abort * h_ramp * (1.0 - pa / mc.relay_pa_max);
            if self.sympodial_order_decay > 0.0 && order > 0 {
                let o = i32::from(order);
                let d_order = (1.0 - self.sympodial_order_decay).powi(o * o);
                base * (d_order + reit * (1.0 - d_order))
            } else {
                base
            }
        } else {
            0.0
        }
    }

    /// Continuous lower-bole self-pruning multiplier on break-even cost for non-main-stem
    /// branches below `crown_clear_frac * h_tree`. Dormant (`1.0`) when `crown_clear_frac <= 0`.
    /// When `crown_arrest > 0` and the summit crown has released, sharpens the clearing
    /// transition below `z_clear` so open-grown clear trunks shed lower twigs cleanly while
    /// preserving lower tiers whenever `crown_clear_frac` is small (e.g. Cedar of Lebanon).
    #[inline]
    pub fn clear_be_mult(&self, z: f64, h_tree: f64, is_main: bool, drive: f32) -> f64 {
        if is_main || self.crown_clear_frac <= 0.0 {
            return 1.0;
        }
        let z_clear = self.crown_clear_frac * h_tree;
        if z_clear <= 0.25 || z >= z_clear {
            return 1.0;
        }
        let u = (1.0 - (z.max(0.0) / z_clear)).clamp(0.0, 1.0);
        let gain = 3.0 + self.crown_clear_strength;
        if self.crown_arrest > 0.0 {
            let sharp = self.crown_clear_sharp_at(h_tree);
            let u2 = u * u;
            let shape = u2 + sharp * (u.sqrt() - u2);
            1.0 + (gain - 1.2 * f64::from(drive) * self.branch_activity()) * shape
        } else {
            1.0 + (gain - 1.2 * f64::from(drive) * self.branch_activity()) * u * u
        }
    }
}
