//! Continuous PA- and radius-dependent architectural curve evaluators on `Traits` (`fn-381`).
//! Every parameter acts by degree and is dormant at `0.0`; zero species branches.

use super::arena::Segment;
use super::traits::{ModelConstants, Traits};

/// The buds the fork zone releases on the first stem at full `stem_fork`.
const STEM_FORK_BUDS: f64 = 4.0;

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
        let pa_lat = pa + self.pa_step_eff(mc);
        if pa_lat >= 1.0 {
            return (0.0, 0.0, self.acrotony_start);
        }
        let v_lat = self.vigor(pa_lat, mc);
        let l_alt =
            mc.lat_flush_ratio * self.shoot_max_m * v_lat * g_val * (l_new / l_cap.max(mc.eps_div));
        let m_alt = self.branch_readiness * (l_new / self.shoot_max_m) * v_lat;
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

    /// The traits a tree of height `h_tree` grows by this year: `apical_relax` of the
    /// way from its apical control to lateral parity (`lam_clamp_lo`), eased in as
    /// the height nears `apical_relax_height_m` (or `height_scale` when zero).
    /// Dormant (`*self`) at `apical_relax == 0`.
    #[inline]
    pub fn matured(&self, h_tree: f64, mc: &ModelConstants) -> Traits {
        let h_relax = if self.apical_relax_height_m > 0.0 {
            self.apical_relax_height_m
        } else {
            self.height_scale
        };
        let relax = self.apical_relax * smoothstep(0.0, h_relax, h_tree);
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

    /// How far `z` is from the fork height, in bands: the fork zone reaches
    /// one band above and below `stem_fork_height_m`, a metre at the ground
    /// and gently wider with the height.
    #[inline]
    fn stem_fork_offset(&self, z: f64) -> f64 {
        let band = 1.0 + 0.125 * self.stem_fork_height_m;
        ((z - self.stem_fork_height_m) / band).clamp(-1.0, 1.0)
    }

    /// How strongly stems fork at height `z`: `stem_fork` at
    /// `stem_fork_height_m`, easing to nothing a band above and below it.
    #[inline]
    pub fn stem_fork_at(&self, z: f64) -> f64 {
        if self.stem_fork <= 0.0 {
            return 0.0;
        }
        let u = self.stem_fork_offset(z);
        let near = 1.0 - u * u;
        self.stem_fork * near * near
    }

    /// How much of a stem `parent` hands on to the shoots born on it: all
    /// of its own share, halved with each order, so a reiterated stem
    /// reiterates less than the one it left and an ordinary branch not at
    /// all.
    #[inline]
    fn stem_lineage(parent: &Segment) -> f64 {
        f64::from(parent.stem_share) * 0.5_f64.powi(i32::from(parent.order))
    }

    /// The stem share of a shoot born at height `z` on `parent`
    /// (`Segment::stem_share`): the fork's strength there by its parent's
    /// lineage. Zero wherever `stem_fork` is.
    #[inline]
    pub fn stem_share_born(&self, z: f64, parent: &Segment) -> f64 {
        self.stem_fork_at(z) * Self::stem_lineage(parent)
    }

    /// The buds a flush of `parent` releases beside its own between heights
    /// `lo` and `hi`, where the fork lifts the leader's hold on them: the
    /// fork's strength summed over that height, `STEM_FORK_BUDS` in all for
    /// a first stem that climbs through the whole zone at full `stem_fork`,
    /// however many flushes it takes. A flush from the collar has no `lo`:
    /// it releases what the ground cut off.
    #[inline]
    pub fn stem_buds_released(&self, lo: Option<f64>, hi: f64, parent: &Segment) -> f64 {
        if self.stem_fork <= 0.0 {
            return 0.0;
        }
        // The fork's strength summed from below the zone up to the offset
        // `u`, as a share of the whole. Below the zone and under the ground
        // are the same offset, so a zone a flush never reaches releases
        // exactly nothing.
        let below = |u: f64| {
            let u2 = u * u;
            0.5 + 0.9375 * u * (1.0 - u2 * (2.0 / 3.0 - 0.2 * u2))
        };
        let from = lo.map_or(-1.0, |z| self.stem_fork_offset(z));
        let span = (below(self.stem_fork_offset(hi)) - below(from)).max(0.0);
        STEM_FORK_BUDS * self.stem_fork * span * Self::stem_lineage(parent)
    }

    /// Continuous lower-bole self-pruning multiplier on break-even cost for non-main-stem
    /// branches below `crown_clear_frac * h_tree`, eased off a branch by its share of a
    /// stem (`stem`). Dormant (`1.0`) when `crown_clear_frac <= 0`.
    #[inline]
    pub fn clear_be_mult(&self, z: f64, h_tree: f64, is_main: bool, stem: f64, drive: f32) -> f64 {
        if is_main || self.crown_clear_frac <= 0.0 {
            return 1.0;
        }
        let z_clear = self.crown_clear_frac * h_tree;
        if z_clear <= 0.25 || z >= z_clear {
            return 1.0;
        }
        let u = (1.0 - (z.max(0.0) / z_clear)).clamp(0.0, 1.0);
        let gain = 3.0 + self.crown_clear_strength;
        1.0 + (1.0 - stem) * ((gain - 1.2 * f64::from(drive) * self.branch_activity()) * u * u)
    }
}
