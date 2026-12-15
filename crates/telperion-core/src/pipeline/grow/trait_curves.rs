//! Continuous PA- and radius-dependent architectural curve evaluators on `Traits` (`fn-381`).
//! Every parameter acts by degree and is dormant at `0.0`; zero species branches.

use super::arena::Segment;
use super::rng::{key_mix, unit_f64};
use super::traits::{ModelConstants, Traits};
use crate::math::Transcendental;

/// The buds the fork zone releases on the first stem at full `stem_fork`.
const STEM_FORK_BUDS: f64 = 4.0;
/// How far a tree's own fork height may stand from its species', in spreads.
const FORK_HEIGHT_DRIFT: f64 = 0.6;
/// The spreads from a tree's fork height at which its bell ends: past them
/// no bud is released and none is a stem, so a fork a tree never reaches
/// leaves it the tree it was.
const FORK_REACH: f64 = 6.0;
/// The normal bell's height at `FORK_REACH`, taken off it so it ends at zero.
const FORK_FLOOR: f64 = 1.522_997_974_471_262_8e-8;
/// The likelihood over which a bud's stem share rises from none to whole.
const FORK_DRAW_SOFT: f64 = 0.3;
/// The spread of a bell whose every lucky bud forks. A wider bell passes as
/// many buds over more trunk, each by a lot as much harder to draw.
const FORK_DENSE_M: f64 = 0.5;
const TAG_FORK: u64 = 0x464F_524B;

/// The share of a normal bell below `u` spreads from its middle, for `u`
/// within `FORK_REACH`: the normal distribution by Abramowitz and Stegun's
/// 7.1.26, within 1e-7 of it, less what lies beyond the reach, as a share
/// of what lies within it.
fn normal_below(u: f64) -> f64 {
    let whole = |u: f64| {
        let x = u.abs() * std::f64::consts::FRAC_1_SQRT_2;
        let t = 1.0 / (1.0 + 0.327_591_1 * x);
        let poly = t
            * (0.254_829_592
                + t * (-0.284_496_736
                    + t * (1.421_413_741 + t * (-1.453_152_027 + t * 1.061_405_429))));
        let tail = 0.5 * poly * (-x * x).exp_fixed();
        if u < 0.0 {
            tail
        } else {
            1.0 - tail
        }
    };
    let beyond = whole(-FORK_REACH);
    ((whole(u) - beyond) / (1.0 - 2.0 * beyond)).clamp(0.0, 1.0)
}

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

    /// One tree's fork bell, its height and its spread in metres: the
    /// species' favoured height (`stem_fork_height_m`) and spread
    /// (`stem_fork_spread_m`), each moved by a draw of the tree's `root`
    /// key, so two seeds of one species fork at different heights over
    /// different depths. A fork at the ground stays there.
    pub fn stem_fork_zone(&self, root: u64) -> (f64, f64) {
        let spread = self.stem_fork_spread_m;
        let reach = self.stem_fork_height_m.min(FORK_HEIGHT_DRIFT * spread);
        let drift = 2.0 * unit_f64(key_mix(root, TAG_FORK, 1, 0)) - 1.0;
        let width = 0.75 + 0.5 * unit_f64(key_mix(root, TAG_FORK, 2, 0));
        (self.stem_fork_height_m + drift * reach, spread * width)
    }

    /// How far `z` is from the tree's fork height, in its spreads, no
    /// further than the bell reaches.
    #[inline]
    fn stem_fork_offset(&self, z: f64, root: u64) -> f64 {
        let (height, spread) = self.stem_fork_zone(root);
        ((z - height) / spread).clamp(-FORK_REACH, FORK_REACH)
    }

    /// How likely a bud at height `z` is to grow as a stem: `stem_fork` at
    /// the tree's fork height, falling as a normal bell with the distance
    /// from it, to exactly nothing `FORK_REACH` spreads away.
    #[inline]
    pub fn stem_fork_at(&self, z: f64, root: u64) -> f64 {
        if self.stem_fork <= 0.0 {
            return 0.0;
        }
        let u = self.stem_fork_offset(z, root);
        let bell = ((-0.5 * u * u).exp_fixed() - FORK_FLOOR) / (1.0 - FORK_FLOOR);
        self.stem_fork * bell.max(0.0)
    }

    /// How much of a stem `parent` hands on to the shoots born on it: all
    /// of its own share, halved with each order, so a reiterated stem
    /// reiterates less than the one it left and an ordinary branch not at
    /// all.
    #[inline]
    fn stem_lineage(parent: &Segment) -> f64 {
        f64::from(parent.stem_share) * 0.5_f64.powi(i32::from(parent.order))
    }

    /// The stem share of the shoot `key` born at height `z` on `parent`
    /// (`Segment::stem_share`). Each bud draws its own lot against the
    /// fork's likelihood there: a bud whose draw the likelihood passes
    /// grows as a stem by its parent's lineage, one it does not reach stays
    /// a branch, and between them the share rises over `FORK_DRAW_SOFT` of
    /// likelihood, so a fixed seed moves without a jump as a row is
    /// dragged while two seeds pick different buds. Zero wherever
    /// `stem_fork` is. Under a bell no wider than `FORK_DENSE_M` every bud
    /// takes its whole lineage at a likelihood of one; under a wider one a
    /// bud's lot is harder by the bell's width, and the unlucky stay
    /// branches even at its peak. `collar` is whether the bud is of the
    /// collar's own flush.
    #[inline]
    pub fn stem_share_born(
        &self,
        z: f64,
        parent: &Segment,
        (root, key): (u64, u64),
        collar: bool,
    ) -> f64 {
        let likely = self.stem_fork_at(z, root);
        if likely <= 0.0 {
            return 0.0;
        }
        // A bell wider than `FORK_DENSE_M` holds more buds, so each needs a
        // luckier lot: the stems it bears stay as many, further apart. The
        // collar's buds stand for the bell the ground cut off, gathered
        // on them, and are spared by that share of it.
        let wide = (FORK_DENSE_M / self.stem_fork_zone(root).1).min(1.0);
        let under = if collar {
            normal_below(self.stem_fork_offset(0.0, root))
        } else {
            0.0
        };
        let dense = wide + (1.0 - wide) * under;
        let lot = unit_f64(key_mix(key, TAG_FORK, 3, 0)) / dense;
        let from = (1.0 - FORK_DRAW_SOFT) * lot;
        smoothstep(from, from + FORK_DRAW_SOFT, likely) * Self::stem_lineage(parent)
    }

    /// The buds a flush of `parent` releases beside its own between heights
    /// `lo` and `hi`, where the fork lifts the leader's hold on them: the
    /// bell's share between those heights, `STEM_FORK_BUDS` in all for a
    /// first stem that climbs through the whole of it at full `stem_fork`,
    /// however many flushes it takes and however wide the bell is. A flush
    /// from the collar has no `lo`: it releases what the ground cut off.
    #[inline]
    pub fn stem_buds_released(&self, lo: Option<f64>, hi: f64, parent: &Segment, root: u64) -> f64 {
        if self.stem_fork <= 0.0 {
            return 0.0;
        }
        // Below the bell and under the ground are the same offset, so a
        // bell a flush never reaches releases exactly nothing.
        let from = lo.map_or(-FORK_REACH, |z| self.stem_fork_offset(z, root));
        let span = (normal_below(self.stem_fork_offset(hi, root)) - normal_below(from)).max(0.0);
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
