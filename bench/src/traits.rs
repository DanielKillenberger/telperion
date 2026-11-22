//! Continuous species trait vector and shared model constants (`BENCH-DESIGN.md` §2).
//! Zero species enums or conditional branches exist anywhere in the bench.

pub const GRAVITY: f64 = 9.81;

#[derive(Debug, Clone, Copy)]
pub struct ModelConstants {
    /// Primary 1.3x perturbation parameter: hydraulic path-length weight.
    pub alpha_p: f64,
    /// Primary 1.3x perturbation parameter: per-sink efficiency exponent.
    pub gamma: f64,
    /// Primary 1.3x perturbation parameter: epicormic release rate (yr^-1).
    pub r_wake: f64,
    /// Minimum committed structural flush length (m).
    pub min_flush_m: f64,
    /// Initial lateral flush length as share of parent flush.
    pub lat_flush_ratio: f64,
    /// Distal acrotony attachment start fraction along parent flush.
    pub acrotony_start: f64,
    /// Minimum height before sympodial_abort can fire (m).
    pub abort_min_h: f64,
    /// Blend toward +Z for released epicormic shoots.
    pub epicormic_up_blend: f64,
    /// Consecutive bare years before non-main-stem shedding.
    pub bare_shed_years: u8,
    /// Initial seedling fine shoots at y = 0.
    pub seed_init_shoots: u32,
    /// Initial seedling NSC reserve at y = 0 (kg C).
    pub seed_init_nsc: f64,
    /// Slot salt for Stage 2 null-noise control (0 default).
    pub fine_slot_salt: u64,
}

impl Default for ModelConstants {
    fn default() -> Self {
        Self {
            alpha_p: 0.50,
            gamma: 0.75,
            r_wake: 0.08,
            min_flush_m: 0.01,
            lat_flush_ratio: 0.50,
            acrotony_start: 0.75,
            abort_min_h: 3.5,
            epicormic_up_blend: 0.70,
            bare_shed_years: 2,
            seed_init_shoots: 5,
            seed_init_nsc: 0.05,
            fine_slot_salt: 0,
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
    pub leaf_resp_m2: f64,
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
    pub insertion_rad: f64,
    pub lateral_angle_target: f64,
    pub tropism: f64,
    pub phototropism: f64,
    pub wander_rad_per_m: f64,
    pub sympodial_abort: f64,
    pub phyllotaxis_rad: f64,
    pub bud_stock_per_m: f64,
    pub bud_decay_rate: f64,
    pub fine_shoot_len_m: f64,
    pub fine_shoot_leaf_m2: f64,
}

impl Traits {
    /// Oregon white oak (*Quercus garryana*, with tagged congeners per `BENCH-SOURCES.md`).
    pub fn oak() -> Self {
        Self {
            rho_dry: 600.0,
            rho_green: 1000.0,
            moe_gpa: 8.6,
            working_stress_mpa: 12.7,
            carbon_fraction: 0.472,
            growth_resp: 0.25,
            sapwood_resp: 0.022,
            nsc_cap_frac: 0.08,
            leaf_per_sapwood_lo: 0.23,
            leaf_per_sapwood_hi: 0.37,
            r_ls_h_lo: 10.0,
            r_ls_h_hi: 25.0,
            sapwood_rings_lo: 16.0,
            sapwood_rings_hi: 26.0,
            n_sap_y_lo: 40.0,
            n_sap_y_hi: 250.0,
            lma_c: 0.0298,
            leaf_wet_kg_m2: 0.18,
            // Nighttime leaf dark resp (0.042 from PMC6980561 Rd=0.46) + 24h fine-root maint
            // (~0.083): average 0.0625 kg C/m^2/yr per unit (1 + fine_root_ratio) = 0.125 total.
            leaf_resp_m2: 0.0625,
            leaf_years: 1.0,
            p_max: 0.90,
            light_half: 0.13,
            extinction_k: 0.50,
            fine_root_ratio: 1.0,
            coarse_root_ratio: 0.30,
            height_scale: 34.8,
            shoot_max_m: 0.30,
            apical_control: 0.585,
            branch_readiness: 1.6,
            insertion_rad: 0.80,
            lateral_angle_target: 0.45,
            tropism: 0.30,
            phototropism: 0.16,
            wander_rad_per_m: 0.38,
            sympodial_abort: 0.04,
            phyllotaxis_rad: 2.399_963_23,
            bud_stock_per_m: 60.0,
            bud_decay_rate: 0.025,
            fine_shoot_len_m: 0.08,
            fine_shoot_leaf_m2: 0.0090,
        }
    }

    /// Norway spruce (*Picea abies*, per `BENCH-SOURCES.md`).
    #[allow(dead_code)]
    pub fn spruce() -> Self {
        Self {
            rho_dry: 351.4,
            rho_green: 960.0,
            moe_gpa: 6.2,
            working_stress_mpa: 9.0,
            carbon_fraction: 0.492,
            growth_resp: 0.25,
            sapwood_resp: 0.022,
            nsc_cap_frac: 0.08,
            leaf_per_sapwood_lo: 0.36,
            leaf_per_sapwood_hi: 0.36,
            r_ls_h_lo: 10.0,
            r_ls_h_hi: 25.0,
            sapwood_rings_lo: 30.0,
            sapwood_rings_hi: 30.0,
            n_sap_y_lo: 40.0,
            n_sap_y_hi: 250.0,
            lma_c: 0.090,
            leaf_wet_kg_m2: 0.40,
            leaf_resp_m2: 0.045,
            leaf_years: 6.0,
            p_max: 0.45,
            light_half: 0.12,
            extinction_k: 0.50,
            fine_root_ratio: 1.0,
            coarse_root_ratio: 0.30,
            height_scale: 61.0,
            shoot_max_m: 0.40,
            apical_control: 0.75,
            branch_readiness: 10.0,
            insertion_rad: 1.15,
            lateral_angle_target: -0.05,
            tropism: 0.45,
            phototropism: 0.15,
            wander_rad_per_m: 0.08,
            sympodial_abort: 0.0,
            phyllotaxis_rad: 1.256_637_06,
            bud_stock_per_m: 10.0,
            bud_decay_rate: 0.08,
            fine_shoot_len_m: 0.048,
            fine_shoot_leaf_m2: 0.00134,
        }
    }

    #[inline]
    pub fn rho_c(&self) -> f64 {
        self.rho_dry * self.carbon_fraction
    }

    #[inline]
    pub fn c_wood(&self) -> f64 {
        self.rho_c() * (1.0 + self.growth_resp)
    }

    #[inline]
    pub fn c_leaf(&self) -> f64 {
        self.lma_c * (1.0 + self.growth_resp)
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
    pub fn rho_lat(&self) -> f64 {
        let lam = self.apical_control.clamp(0.05, 0.95);
        (1.0 - lam) / lam
    }

    #[inline]
    pub fn r_ls(&self, h_tree: f64) -> f64 {
        let span = (self.r_ls_h_hi - self.r_ls_h_lo).max(1e-6);
        let u = ((h_tree - self.r_ls_h_lo) / span).clamp(0.0, 1.0);
        self.leaf_per_sapwood_lo + (self.leaf_per_sapwood_hi - self.leaf_per_sapwood_lo) * u
    }

    #[inline]
    pub fn n_sap(&self, year: u32) -> f64 {
        let span = (self.n_sap_y_hi - self.n_sap_y_lo).max(1e-6);
        let u = ((f64::from(year) - self.n_sap_y_lo) / span).clamp(0.0, 1.0);
        self.sapwood_rings_lo + (self.sapwood_rings_hi - self.sapwood_rings_lo) * u
    }

    #[inline]
    pub fn fine_shoot_wood_vol(&self, r_ls: f64) -> f64 {
        let pipe_area = self.fine_shoot_leaf_m2 / (r_ls * 1e4);
        pipe_area * self.fine_shoot_len_m
    }

    #[inline]
    pub fn fine_shoot_build_cost(&self, r_ls: f64) -> f64 {
        let leaf_c = self.fine_shoot_leaf_m2 * self.c_leaf() * (1.0 + self.fine_root_ratio);
        let wood_c =
            self.fine_shoot_wood_vol(r_ls) * self.c_wood() * (1.0 + self.coarse_root_ratio);
        leaf_c + wood_c
    }

    #[inline]
    pub fn hydraulic_g(&self, z: f64, path_len: f64, alpha_p: f64) -> f64 {
        let z_pos = z.max(0.0);
        let q = (z_pos + alpha_p * path_len) / self.height_scale;
        1.0 / (1.0 + q * q)
    }

    #[inline]
    pub fn gross_per_m2(&self, light: f64, z: f64, path_len: f64, alpha_p: f64) -> f64 {
        let f_l = light / (light + self.light_half);
        self.p_max * f_l * self.hydraulic_g(z, path_len, alpha_p)
    }

    /// Branch-level full path-cost break-even cost per m^2 leaf per year (`BENCH-DESIGN.md` Pass 2).
    #[inline]
    pub fn break_even_c(&self, path_len: f64, r_ls: f64, n_sap: f64) -> f64 {
        let v_over_a = self.fine_shoot_len_m / (r_ls * 1e4);
        let c_wood_cr = self.c_wood() * (1.0 + self.coarse_root_ratio);
        let leaf_maint = self.leaf_resp_m2 * (1.0 + self.fine_root_ratio);
        let leaf_plus_fine =
            (self.c_leaf() * (1.0 + self.fine_root_ratio) + v_over_a * c_wood_cr) / self.leaf_years
                + leaf_maint
                + v_over_a * self.rho_c() * self.sapwood_resp;
        let path_pipe = (path_len / (r_ls * 1e4))
            * (c_wood_cr / n_sap + self.rho_c() * self.sapwood_resp);
        leaf_plus_fine + path_pipe
    }
}
