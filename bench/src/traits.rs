//! Continuous species trait vector and shared model constants (`BENCH-V2-DESIGN.md` §3).
//! Zero species enums or conditional branches exist anywhere in the bench.

use crate::rng::{key_mix, unit_f64};

pub const GRAVITY: f64 = 9.81;
const TAG_CAP: u64 = 0x4341_5055;

#[inline]
pub fn round_half_up_u32(x: f64) -> u32 {
    if x <= 0.0 {
        0
    } else {
        (x + 0.5).floor() as u32
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ModelConstants {
    pub alpha_p: f64,
    pub beta_hyd: f64,
    pub gamma: f64,
    pub r_wake: f64,
    pub pa_step_mult: f64,
    pub pa_rate_mult: f64,
    pub relay_pa_frac: f64,
    pub min_flush_m: f64,
    pub lat_flush_ratio: f64,
    pub acrotony_start: f64,
    pub abort_min_h: f64,
    pub relay_pa_max: f64,
    pub relay_dom_angle_frac: f64,
    pub relay_sis_angle_frac: f64,
    pub pa_age_base: f64,
    pub pa_age_slope: f64,
    pub epi_pa_floor: f64,
    pub epi_pa_cap: f64,
    pub epicormic_up_blend: f64,
    pub spray_pack: f64,
    pub init_fill_frac: f64,
    pub d_bark_m: f64,
    pub theta_relax_frac: f64,
    pub g_light_half: f64,
    pub lam_clamp_lo: f64,
    pub lam_clamp_hi: f64,
    pub eps_vec: f64,
    pub eps_div: f64,
    pub solver_max_probes: usize,
    pub solver_bracket_grow: f64,
    pub bare_shed_years: u8,
    pub seed_init_shoots: u32,
    pub seed_init_nsc: f64,
    pub fine_slot_salt: u64,
    pub wind_drag_pa: f64,
}

impl Default for ModelConstants {
    fn default() -> Self {
        Self {
            alpha_p: 2.0,
            beta_hyd: 1.10,
            gamma: 0.75,
            r_wake: 0.08,
            pa_step_mult: 1.0,
            pa_rate_mult: 1.0,
            relay_pa_frac: 0.36,
            min_flush_m: 0.01,
            lat_flush_ratio: 0.50,
            acrotony_start: 0.75,
            abort_min_h: 3.4,
            relay_pa_max: 0.75,
            relay_dom_angle_frac: 0.34,
            relay_sis_angle_frac: 0.74,
            pa_age_base: 0.25,
            pa_age_slope: 1.50,
            epi_pa_floor: 0.35,
            epi_pa_cap: 0.85,
            epicormic_up_blend: 0.35,
            spray_pack: 4.6,
            init_fill_frac: 0.50,
            d_bark_m: 0.060,
            theta_relax_frac: 0.98,
            g_light_half: 0.15,
            lam_clamp_lo: 0.05,
            lam_clamp_hi: 0.95,
            eps_vec: 1e-6,
            eps_div: 1e-9,
            solver_max_probes: 8,
            solver_bracket_grow: 2.0,
            bare_shed_years: 2,
            seed_init_shoots: 3,
            seed_init_nsc: 0.05,
            fine_slot_salt: 0,
            wind_drag_pa: 30.0,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Traits {
    pub rho_dry: f64,
    pub rho_green: f64,
    pub moe_gpa: f64,
    pub working_stress_mpa: f64,
    pub carbon_fraction: f64,
    pub growth_resp: f64,
    pub sapwood_resp: f64,
    pub nsc_cap_frac: f64,
    pub leaf_per_sapwood_lo: f64,
    pub leaf_per_sapwood_hi: f64,
    pub r_ls_h_lo: f64,
    pub r_ls_h_hi: f64,
    pub sapwood_rings_lo: f64,
    pub sapwood_rings_hi: f64,
    pub n_sap_y_lo: f64,
    pub n_sap_y_hi: f64,
    pub lma_c: f64,
    pub leaf_wet_kg_m2: f64,
    pub leaf_dark_resp_rate: f64,
    pub froot_maint_rate: f64,
    pub leaf_years: f64,
    pub p_max: f64,
    pub light_half: f64,
    pub extinction_k: f64,
    pub fine_root_ratio: f64,
    pub coarse_root_ratio: f64,
    pub height_scale: f64,
    pub shoot_max_m: f64,
    pub apical_control: f64,
    pub branch_readiness: f64,
    pub pa_step_branch: f64,
    pub pa_aging_rate: f64,
    pub insertion_rad: f64,
    pub insertion_pa_slope: f64,
    pub lateral_angle_target: f64,
    pub lateral_pitch_hi: f64,
    pub tropism: f64,
    pub tropism_hi: f64,
    pub phototropism: f64,
    pub wander_rad_per_m: f64,
    pub wander_hi: f64,
    pub sympodial_abort: f64,
    pub phyllotaxis_rad: f64,
    pub acrotony_start: f64,
    /// Radial whorl clustering strength (`0.0` = alternate spiral, `1.0` = full conifer whorl ring on low-PA leaders).
    pub whorl_strength: f64,
    pub crown_clear_frac: f64,
    pub primary_radius_m: f64,
    pub bud_stock_per_m: f64,
    pub bud_decay_rate: f64,
    pub fine_shoot_len_m: f64,
    pub fine_shoot_leaf_m2: f64,
    pub twig_droop_lo: f64,
    pub twig_droop_hi: f64,
    pub twig_reach_m: f64,
    pub twig_plagiotropy: f64,
    pub twig_light_seek: f64,
    pub twig_fork_prob: f64,
}

impl Traits {
    #[inline]
    pub fn rho_c(&self) -> f64 {
        self.rho_dry * self.carbon_fraction
    }

    #[inline]
    pub fn c_wood(&self) -> f64 {
        self.rho_c() * (1.0 + self.growth_resp)
    }

    #[inline]
    pub fn c_wood_cr(&self) -> f64 {
        self.c_wood() * (1.0 + self.coarse_root_ratio)
    }

    #[inline]
    pub fn c_leaf(&self) -> f64 {
        self.lma_c * (1.0 + self.growth_resp)
    }

    #[inline]
    pub fn leaf_maint_m2(&self) -> f64 {
        self.lma_c * (self.leaf_dark_resp_rate + self.fine_root_ratio * self.froot_maint_rate)
    }

    #[inline]
    pub fn sigma_work_pa(&self) -> f64 {
        self.working_stress_mpa * 1e6
    }

    #[inline]
    pub fn moe_pa(&self) -> f64 {
        self.moe_gpa * 1e9
    }

    #[inline]
    pub fn r_ls(&self, h_tree: f64, mc: &ModelConstants) -> f64 {
        let span = (self.r_ls_h_hi - self.r_ls_h_lo).max(mc.eps_vec);
        let u = ((h_tree - self.r_ls_h_lo) / span).clamp(0.0, 1.0);
        self.leaf_per_sapwood_lo + (self.leaf_per_sapwood_hi - self.leaf_per_sapwood_lo) * u
    }

    #[inline]
    pub fn n_sap(&self, year: u32, mc: &ModelConstants) -> f64 {
        let span = (self.n_sap_y_hi - self.n_sap_y_lo).max(mc.eps_vec);
        let u = ((f64::from(year) - self.n_sap_y_lo) / span).clamp(0.0, 1.0);
        self.sapwood_rings_lo + (self.sapwood_rings_hi - self.sapwood_rings_lo) * u
    }

    #[inline]
    pub fn fine_shoot_wood_vol(&self, r_ls: f64) -> f64 {
        (self.fine_shoot_leaf_m2 / (r_ls * 1e4)) * self.fine_shoot_len_m
    }

    #[inline]
    pub fn fine_shoot_build_cost(&self, r_ls: f64) -> f64 {
        let leaf_c = self.fine_shoot_leaf_m2 * self.c_leaf() * (1.0 + self.fine_root_ratio);
        let wood_c = self.fine_shoot_wood_vol(r_ls) * self.c_wood_cr();
        leaf_c + wood_c
    }

    #[inline]
    pub fn hydraulic_g(&self, z: f64, path_len: f64, mc: &ModelConstants) -> f64 {
        let q = (z.max(0.0) + mc.alpha_p * path_len)
            / ((1.0 + mc.alpha_p) * mc.beta_hyd * self.height_scale);
        1.0 / (1.0 + q * q)
    }

    #[inline]
    pub fn gross_per_m2(&self, light: f64, z: f64, path_len: f64, mc: &ModelConstants) -> f64 {
        let f_l = light / (light + self.light_half);
        self.p_max * f_l * self.hydraulic_g(z, path_len, mc)
    }

    #[inline]
    pub fn lam_clamped(&self, mc: &ModelConstants) -> f64 {
        self.apical_control.clamp(mc.lam_clamp_lo, mc.lam_clamp_hi)
    }

    /// Unified continuous vigor `v(pa, lambda) = (1 - pa)^(lambda / (1 - lambda))`.
    #[inline]
    pub fn vigor(&self, pa: f64, mc: &ModelConstants) -> f64 {
        let lam = self.lam_clamped(mc);
        let alpha = lam / (1.0 - lam);
        (1.0 - pa).max(0.0).powf(alpha)
    }

    /// Per-committed-flush physiological aging (`BENCH-V2-DESIGN.md` §5.1).
    #[inline]
    pub fn pa_step_yr(&self, pa: f64, mc: &ModelConstants) -> f64 {
        let rate = self.pa_aging_rate * mc.pa_rate_mult;
        (pa + rate * (mc.pa_age_base + mc.pa_age_slope * pa)).min(1.0)
    }

    #[inline]
    pub fn pa_step_eff(&self, mc: &ModelConstants) -> f64 {
        self.pa_step_branch * mc.pa_step_mult
    }

    #[inline]
    pub fn path_unit_cost(&self, n_sap: f64) -> f64 {
        self.c_wood_cr() / n_sap + self.rho_c() * self.sapwood_resp
    }

    /// Full path-cost break-even using actual ancestor sapwood burden `path_sap` (m^3/m^2).
    #[inline]
    pub fn break_even_c(&self, path_sap: f64, r_ls: f64, n_sap: f64) -> f64 {
        let v_over_a = self.fine_shoot_len_m / (r_ls * 1e4);
        let leaf_plus_fine =
            (self.c_leaf() * (1.0 + self.fine_root_ratio) + v_over_a * self.c_wood_cr())
                / self.leaf_years
                + self.leaf_maint_m2()
                + v_over_a * self.rho_c() * self.sapwood_resp;
        leaf_plus_fine + path_sap * self.path_unit_cost(n_sap)
    }

    /// Unified stochastic bearer fine-twig capacity with smooth exponential bark attenuation.
    #[inline]
    pub fn bearer_n_cap(&self, seg_key: u64, length: f64, diam_m: f64, mc: &ModelConstants) -> u32 {
        let x = mc.spray_pack * (length / self.fine_shoot_len_m) * (-diam_m / mc.d_bark_m).exp();
        if x <= 0.0 {
            return 0;
        }
        let u = unit_f64(key_mix(seg_key, TAG_CAP, mc.fine_slot_salt, 0));
        let fl = x.floor();
        (fl as u32) + u32::from(u < (x - fl))
    }

    /// Initial birth sprays on a new structural segment (`d = 0`, monotone in `length`).
    #[inline]
    pub fn birth_n_init(&self, seg_key: u64, length: f64, mc: &ModelConstants) -> u32 {
        let n0 = self.bearer_n_cap(seg_key, length, 0.0, mc);
        round_half_up_u32(mc.init_fill_frac * f64::from(n0))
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

    /// Continuous lateral burst `(m_exp, l_lat, t_attach_start)` for an apex flush.
    /// Dormant (`whorl_strength <= 0`): exact alternate spiral branching.
    /// Active (`whorl_strength > 0`): smoothly blends low-PA leaders (`pa < 0.35`) into radial
    /// annual whorls of `round(2*pi / phyllotaxis_rad)` branches clustered at the flush apex,
    /// strictly monotone non-decreasing in `l_new`.
    #[inline]
    pub fn lateral_burst(
        &self,
        pa: f64,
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
        let l_alt = mc.lat_flush_ratio
            * self.shoot_max_m
            * v_lat
            * g_val
            * (l_new / l_cap.max(mc.eps_div));
        let m_alt = self.branch_readiness * (l_new / self.shoot_max_m) * v_lat;
        if self.whorl_strength <= 0.0 {
            return (m_alt, l_alt, self.acrotony_start);
        }
        let pa_band = self.pa_step_branch.max(0.10);
        let u = (pa / pa_band).clamp(0.0, 1.0);
        let w = self.whorl_strength.clamp(0.0, 1.0) * (1.0 - u * u * u);
        if w <= 0.0 {
            return (m_alt, l_alt, self.acrotony_start);
        }
        let ring_n = (std::f64::consts::TAU / self.phyllotaxis_rad.max(0.5))
            .round()
            .clamp(3.0, 6.0);
        let l_lat = l_alt.max(w * (mc.min_flush_m * 1.15).min(0.85 * l_new));
        let m_whorl = ring_n * (l_new / (0.38 * self.shoot_max_m)).clamp(0.0, 1.0);
        let m_exp = m_alt + w * (m_whorl - m_alt).max(0.0);
        let t_start = self.acrotony_start + w * (0.94 - self.acrotony_start);
        (m_exp, l_lat, t_start)
    }

    /// Continuous lower-bole self-pruning multiplier on break-even cost for non-main-stem
    /// branches below `crown_clear_frac * h_tree`. Dormant (`1.0`) when `crown_clear_frac <= 0`.
    #[inline]
    pub fn clear_be_mult(&self, z: f64, h_tree: f64, is_main: bool) -> f64 {
        if is_main || self.crown_clear_frac <= 0.0 {
            return 1.0;
        }
        let z_clear = (self.crown_clear_frac * h_tree).min(4.2);
        if z_clear <= 0.25 || z >= z_clear {
            return 1.0;
        }
        let u = (1.0 - (z.max(0.0) / z_clear)).clamp(0.0, 1.0);
        1.0 + 3.0 * u * u
    }
}
