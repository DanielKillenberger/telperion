//! Closed-loop continuous trait wrapper (`GrowthTraits`) and flat runtime `Traits`.
use super::rng::{key_mix, unit_f64};
pub use super::traits_form::FormTraits;
pub use super::traits_roots::RootTraits;
pub use super::traits_wood::WoodTraits;
use crate::catalogue::{self, Site};
use crate::math::Transcendental;
use crate::Result;

pub const GRAVITY: f64 = 9.81;
const TAG_CAP: u64 = 0x4341_5055;

#[derive(Debug, Clone, Copy, PartialEq, Default)]
#[cfg_attr(feature = "json", derive(serde::Serialize, serde::Deserialize))]
pub struct GrowthTraits {
    pub wood: WoodTraits,
    pub form: FormTraits,
    #[cfg_attr(feature = "json", serde(default))]
    pub roots: RootTraits,
}

impl GrowthTraits {
    pub fn validate(&self) -> Result<()> {
        catalogue::check(WoodTraits::CHECKS, &self.wood, Site::Traits)?;
        catalogue::check(FormTraits::CHECKS, &self.form, Site::Traits)?;
        catalogue::check(RootTraits::CHECKS, &self.roots, Site::Traits)
    }

    pub fn to_traits(&self) -> Traits {
        let (w, f) = (&self.wood, &self.form);
        Traits {
            rho_dry: w.rho_dry,
            rho_green: w.rho_green,
            moe_gpa: w.moe_gpa,
            working_stress_mpa: w.working_stress_mpa,
            carbon_fraction: w.carbon_fraction,
            growth_resp: w.growth_resp,
            sapwood_resp: w.sapwood_resp,
            nsc_cap_frac: w.nsc_cap_frac,
            leaf_per_sapwood_lo: w.leaf_per_sapwood_lo,
            leaf_per_sapwood_hi: w.leaf_per_sapwood_hi,
            r_ls_h_lo: w.r_ls_h_lo,
            r_ls_h_hi: w.r_ls_h_hi,
            sapwood_rings_lo: w.sapwood_rings_lo,
            sapwood_rings_hi: w.sapwood_rings_hi,
            n_sap_y_lo: w.n_sap_y_lo,
            n_sap_y_hi: w.n_sap_y_hi,
            lma_c: w.lma_c,
            leaf_wet_kg_m2: w.leaf_wet_kg_m2,
            leaf_dark_resp_rate: w.leaf_dark_resp_rate,
            froot_maint_rate: w.froot_maint_rate,
            leaf_years: w.leaf_years,
            p_max: w.p_max,
            light_half: w.light_half,
            extinction_k: w.extinction_k,
            fine_root_ratio: w.fine_root_ratio,
            coarse_root_ratio: w.coarse_root_ratio,
            storage_parenchyma: w.storage_parenchyma,
            storage_focus: w.storage_focus,
            height_scale: f.height_scale,
            shoot_max_m: f.shoot_max_m,
            apical_control: f.apical_control,
            shade_lift: 0.,
            branch_readiness: f.branch_readiness,
            pa_step_branch: f.pa_step_branch,
            pa_aging_rate: f.pa_aging_rate,
            insertion_rad: f.insertion_rad,
            insertion_pa_slope: f.insertion_pa_slope,
            lateral_angle_target: f.lateral_angle_target,
            lateral_pitch_hi: f.lateral_pitch_hi,
            tropism: f.tropism,
            tropism_hi: f.tropism_hi,
            phototropism: f.phototropism,
            wander_rad_per_m: f.wander_rad_per_m,
            wander_hi: f.wander_hi,
            sympodial_abort: f.sympodial_abort,
            phyllotaxis_rad: f.phyllotaxis_rad,
            acrotony_start: f.acrotony_start,
            whorl_strength: f.whorl_strength,
            lateral_planarity: f.lateral_planarity,
            bough_upturn: f.bough_upturn,
            upturn_half_m: f.upturn_half_m,
            twig_radial_scale: f.twig_radial_scale,
            neighbour_closeness: f.neighbour_closeness,
            neighbour_height: f.neighbour_height,
            primary_radius_m: f.primary_radius_m,
            secondary_growth: f.secondary_growth,
            cauline_frac: f.cauline_frac,
            rosette_leaf_cap: f.rosette_leaf_cap,
            bud_stock_per_m: f.bud_stock_per_m,
            bud_decay_rate: f.bud_decay_rate,
            fine_shoot_len_m: f.fine_shoot_len_m,
            fine_shoot_leaf_m2: f.fine_shoot_leaf_m2,
            twig_droop_lo: f.twig_droop_lo,
            twig_droop_hi: f.twig_droop_hi,
            twig_reach_m: f.twig_reach_m,
            twig_plagiotropy: f.twig_plagiotropy,
            twig_light_seek: f.twig_light_seek,
            twig_fork_prob: f.twig_fork_prob,
            apical_relax: f.apical_relax,
            apical_relax_height_m: f.apical_relax_height_m,
            sympodial_order_decay: f.sympodial_order_decay,
            opposite_branching: f.opposite_branching,
            basitony: f.basitony,
            basal_stool_spread: f.basal_stool_spread,
            basal_bud_release: f.basal_bud_release,
            basal_decumbency: f.basal_decumbency,
            shoot_orthotropy: f.shoot_orthotropy,
            twig_slenderness: f.twig_slenderness,
            shoot_hardening: f.shoot_hardening,
            thorn_length: f.thorn_length,
            prickle_density: f.prickle_density,
            prickle_length: f.prickle_length,
            prickle_hook: f.prickle_hook,
            prickle_life: f.prickle_life,
            dead_wood_years_per_cm: f.dead_wood_years_per_cm,
            limb_moe_share: w.limb_moe_share,
            creep_ratio: w.creep_ratio,
            reaction_strain: w.reaction_strain,
            crown_arrest: f.crown_arrest,
            roots: self.roots,
        }
    }
}

#[inline]
pub fn round_half_up_u32(x: f64) -> u32 {
    if x <= 0.0 {
        0
    } else {
        (x + 0.5).floor() as u32
    }
}

/// A share of whole shoots: the part of one is settled by the keyed `draw`.
#[inline]
pub fn whole_shoots(x: f64, draw: f64) -> u32 {
    let whole = x.floor();
    whole as u32 + u32::from(draw < x - whole)
}

#[derive(Debug, Clone, Copy)]
pub struct ModelConstants {
    pub alpha_p: f64,
    pub beta_hyd: f64,
    pub gamma: f64,
    pub r_wake: f64,
    /// Dormant buds a full wound wakes per metre of wood in a year (fn-16).
    pub r_release: f64,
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
    /// Years on end a side limb may fail to pay its way before it is shed.
    pub debt_shed_years: u8,
    pub seed_init_shoots: u32,
    /// Carbon in reserve beside the seedling's first leaves, kg: none, since
    /// a seed spends its own on them.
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
            r_release: 3.0,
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
            debt_shed_years: 2,
            seed_init_shoots: 3,
            seed_init_nsc: 0.0,
            fine_slot_salt: 0,
            wind_drag_pa: 30.0,
        }
    }
}

impl ModelConstants {
    /// The constants in a year in which what stands around took the share
    /// `taken` of the sky from the stem: it takes as much of the wind.
    pub(super) fn sheltered(&self, taken: f64) -> Self {
        Self {
            wind_drag_pa: self.wind_drag_pa * (1.0 - taken),
            ..*self
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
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
    pub storage_parenchyma: f64,
    pub storage_focus: f64,
    pub height_scale: f64,
    pub shoot_max_m: f64,
    pub apical_control: f64,
    /// What shade added to `apical_control` this year; nothing in the open.
    pub shade_lift: f64,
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
    pub whorl_strength: f64,
    pub lateral_planarity: f64,
    pub bough_upturn: f64,
    pub upturn_half_m: f64,
    pub twig_radial_scale: f64,
    pub neighbour_closeness: f64,
    pub neighbour_height: f64,
    pub primary_radius_m: f64,
    pub secondary_growth: f64,
    pub cauline_frac: f64,
    pub rosette_leaf_cap: f64,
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
    pub apical_relax: f64,
    pub apical_relax_height_m: f64,
    pub sympodial_order_decay: f64,
    pub opposite_branching: f64,
    pub basitony: f64,
    pub basal_stool_spread: f64,
    pub basal_bud_release: f64,
    pub basal_decumbency: f64,
    pub shoot_orthotropy: f64,
    pub twig_slenderness: f64,
    pub shoot_hardening: f64,
    pub thorn_length: f64,
    pub prickle_density: f64,
    pub prickle_length: f64,
    pub prickle_hook: f64,
    pub prickle_life: f64,
    pub dead_wood_years_per_cm: f64,
    pub limb_moe_share: f64,
    pub creep_ratio: f64,
    pub reaction_strain: f64,
    pub crown_arrest: f64,
    pub roots: RootTraits,
}

impl Traits {
    /// How closely the neighbours stood it grew up among, and how tall they
    /// are as a share of its own height.
    pub(super) fn neighbours(&self) -> [f64; 2] {
        [self.neighbour_closeness, self.neighbour_height]
    }

    pub(super) fn clearance_scale(&self) -> f64 {
        (self.height_scale / 2.).min(1.)
    }

    pub(super) fn emergence_tilt(draw: f64) -> f64 {
        (65. + 15. * draw).to_radians()
    }

    pub(super) fn establishment(&self, weight: f64) -> f64 {
        1. - 0.8 * self.basal_bud_release * weight
    }

    /// The seedling's first shoot: as long as the leaves its seed gave it
    /// dress, by the measure every later shoot is born with
    /// (`birth_n_init`), and never longer than its first year's shoot.
    pub(super) fn first_shoot_m(&self, mc: &ModelConstants) -> f64 {
        let year = self.shoot_max_m * self.establishment(1.);
        let shoots_per_m =
            self.cauline_frac * mc.init_fill_frac * mc.spray_pack / self.fine_shoot_len_m;
        let seedling = f64::from(mc.seed_init_shoots);
        if seedling < shoots_per_m * year {
            seedling / shoots_per_m
        } else {
            year
        }
    }

    #[inline]
    pub fn rho_c(&self) -> f64 {
        self.rho_dry * self.carbon_fraction
    }
    /// Carbon in a cubic metre of storage parenchyma.
    #[inline]
    pub fn rho_storage_c(&self) -> f64 {
        super::storage::PARENCHYMA_DRY_KG_M3 * self.carbon_fraction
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
    #[inline]
    pub fn vigor(&self, pa: f64, mc: &ModelConstants) -> f64 {
        let lam = self.lam_clamped(mc);
        let alpha = lam / (1.0 - lam);
        (1.0 - pa).max(0.0).powf_fixed(alpha)
    }
    /// The vigour of an axis aged `pa`, of which `own` is not a trunk's doing:
    /// shade weakens it for the rest of its age only.
    #[inline]
    pub fn vigor_held(&self, pa: f64, own: f64, mc: &ModelConstants) -> f64 {
        if own <= 0.0 || self.shade_lift <= 0.0 {
            return self.vigor(pa, mc);
        }
        let odds = |lam: f64| lam / (1.0 - lam);
        let unshaded =
            (self.apical_control - self.shade_lift).clamp(mc.lam_clamp_lo, mc.lam_clamp_hi);
        let (all, bare) = (odds(self.lam_clamped(mc)), odds(unshaded));
        let by_trunk = (1.0 - (pa - own).max(0.0)).max(0.0);
        (1.0 - pa).max(0.0).powf_fixed(bare) * by_trunk.powf_fixed(all - bare)
    }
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
    #[inline]
    pub fn break_even_c(&self, path_sap: f64, r_ls: f64, n_sap: f64) -> f64 {
        let v_over_a = self.fine_shoot_len_m / (r_ls * 1e4);
        let leaf_plus_fine = (self.c_leaf() * (1.0 + self.fine_root_ratio)
            + v_over_a * self.c_wood_cr())
            / self.leaf_years
            + self.leaf_maint_m2()
            + v_over_a * self.rho_c() * self.sapwood_resp;
        leaf_plus_fine + path_sap * self.path_unit_cost(n_sap)
    }
    /// The share of its shed leaves a bearer renews, from what a square metre
    /// of them `earned` in the year and its break-even `cost`. The cost is
    /// the leaves' own and that of the wood that carries them, `path_sap`
    /// deep. A bearer that earns both renews all, one that does not earn its
    /// leaves' own part renews none, and between the two it renews the share
    /// of the wood's part it pays.
    pub fn renewed_share(
        &self,
        earned: f64,
        cost: f64,
        path_sap: f64,
        r_ls: f64,
        n_sap: f64,
    ) -> f64 {
        if earned >= cost {
            return 1.0;
        }
        let leaves = self.break_even_c(0.0, r_ls, n_sap);
        let wood = path_sap * self.path_unit_cost(n_sap);
        // `cost` may be lowered by a credit, which falls on both parts alike.
        let own = cost * leaves / (leaves + wood);
        ((earned - own) / (cost - own)).clamp(0.0, 1.0)
    }
    /// The share of its empty room a bearer opens new shoots in: none at
    /// break-even, where it renews all, and all from twice the cost up. A
    /// square metre of leaves costs `cost` to grow and keep for a year, so
    /// from there each one's surplus pays for a whole new one beside it.
    pub fn opened_share(&self, earned: f64, cost: f64) -> f64 {
        if earned >= 2.0 * cost {
            return 1.0;
        }
        (earned / cost - 1.0).max(0.0)
    }
    #[inline]
    pub fn primary_section_floor(&self) -> f64 {
        let m = (1.0 - self.secondary_growth).clamp(0.0, 1.0);
        if m <= 0.0 {
            0.0
        } else {
            m * std::f64::consts::PI * self.primary_radius_m * self.primary_radius_m
        }
    }
    /// The radius of a fine shoot before it thickens, in metres.
    #[inline]
    pub(super) fn first_radius_m(&self) -> f64 {
        0.4 * self.primary_radius_m
    }
    /// The square of the radius a shoot's first body adds to its wood in
    /// bending, m2. A stem's section holds the rest of it
    /// (`primary_section_floor`); a side shoot's holds none.
    #[inline]
    pub(super) fn first_body_m2(&self, order: u8) -> f64 {
        let share = if order == 0 {
            self.secondary_growth
        } else {
            1.0
        };
        share * self.first_radius_m().powi(2)
    }
    #[inline]
    pub fn bearer_n_cap(&self, seg_key: u64, length: f64, diam_m: f64, mc: &ModelConstants) -> u32 {
        self.bearer_n_cap_with_rosette(seg_key, length, diam_m, false, mc)
    }
    #[inline]
    pub fn rosette_share(
        &self,
        length: f64,
        diam_m: f64,
        is_stem_apex: bool,
        mc: &ModelConstants,
    ) -> f64 {
        if !is_stem_apex || self.rosette_leaf_cap <= 0.0 {
            return 0.0;
        }
        let x_caul = self.cauline_frac.clamp(0.0, 1.0)
            * mc.spray_pack
            * (length / self.fine_shoot_len_m)
            * (-diam_m / mc.d_bark_m).exp_fixed();
        let x_ros = self.rosette_leaf_cap / self.fine_shoot_leaf_m2.max(mc.eps_div);
        (x_ros / (x_caul + x_ros).max(mc.eps_div)).clamp(0.0, 1.0)
    }
    #[inline]
    pub fn bearer_n_cap_with_rosette(
        &self,
        seg_key: u64,
        length: f64,
        diam_m: f64,
        is_stem_apex: bool,
        mc: &ModelConstants,
    ) -> u32 {
        let x_cauline = self.cauline_frac.clamp(0.0, 1.0)
            * mc.spray_pack
            * (length / self.fine_shoot_len_m)
            * (-diam_m / mc.d_bark_m).exp_fixed();
        let x_ros = if is_stem_apex && self.rosette_leaf_cap > 0.0 {
            self.rosette_leaf_cap / self.fine_shoot_leaf_m2.max(mc.eps_div)
        } else {
            0.0
        };
        let x = x_cauline + x_ros;
        if x <= 0.0 {
            return 0;
        }
        let u = unit_f64(key_mix(seg_key, TAG_CAP, mc.fine_slot_salt, 0));
        let fl = x.floor();
        (fl as u32) + u32::from(u < (x - fl))
    }
    #[inline]
    pub fn birth_n_init(&self, seg_key: u64, length: f64, mc: &ModelConstants) -> u32 {
        let n0 = self.bearer_n_cap(seg_key, length, 0.0, mc);
        round_half_up_u32(mc.init_fill_frac * f64::from(n0))
    }
}
