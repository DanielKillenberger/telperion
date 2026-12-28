//! Continuous wood, hydraulic, carbon, and leaf physiology traits (`/traits/wood/*`).
use crate::catalogue::{value, Blend, Bounds, Dial, Growth, Site};

const TRAIT: Dial =
    Dial::Excluded("Physiological species trait calibrated from botanical sources.");

crate::catalogue::rows! {
    #[derive(Debug, Clone, Copy, PartialEq)]
    #[cfg_attr(feature = "json", derive(serde::Serialize, serde::Deserialize))]
    pub struct WoodTraits in "/traits/wood" {
        /// Oven-dry wood density.
        pub rho_dry: f64 = "rhoDry" "kg/m3" Bounds::closed(50.0, 1500.0) => [Grow] {
            wire: 294, check: value(Site::Traits, 0, "rhoDry"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Green living wood density used for gravity sag.
        pub rho_green: f64 = "rhoGreen" "kg/m3" Bounds::closed(100.0, 2000.0) => [Grow] {
            wire: 295, check: value(Site::Traits, 1, "rhoGreen"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Green wood modulus of elasticity.
        pub moe_gpa: f64 = "moeGpa" "GPa" Bounds::closed(0.5, 40.0) => [Grow] {
            wire: 296, check: value(Site::Traits, 2, "moeGpa"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Working bending stress limit driving mechanical girth reinforcement.
        pub working_stress_mpa: f64 = "workingStressMpa" "MPa" Bounds::closed(1.0, 100.0) => [Grow] {
            wire: 297, check: value(Site::Traits, 3, "workingStressMpa"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Dry-mass carbon fraction of wood.
        pub carbon_fraction: f64 = "carbonFraction" "-" Bounds::closed(0.2, 0.7) => [Grow] {
            wire: 298, check: value(Site::Traits, 4, "carbonFraction"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Construction respiration overhead fraction per unit tissue carbon.
        pub growth_resp: f64 = "growthResp" "-" Bounds::closed(0.0, 1.0) => [Grow] {
            wire: 299, check: value(Site::Traits, 5, "growthResp"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Annual sapwood maintenance respiration rate.
        pub sapwood_resp: f64 = "sapwoodResp" "1/yr" Bounds::closed(0.0, 0.2) => [Grow] {
            wire: 300, check: value(Site::Traits, 6, "sapwoodResp"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Non-structural carbon reserve capacity as a share of sapwood carbon.
        pub nsc_cap_frac: f64 = "nscCapFrac" "-" Bounds::closed(0.01, 0.5) => [Grow] {
            wire: 301, check: value(Site::Traits, 7, "nscCapFrac"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Leaf-to-sapwood ratio at the lower height anchor.
        pub leaf_per_sapwood_lo: f64 = "leafPerSapwoodLo" "m2/cm2" Bounds::closed(0.05, 2.0) => [Grow] {
            wire: 302, check: value(Site::Traits, 8, "leafPerSapwoodLo"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Leaf-to-sapwood ratio at the upper height anchor.
        pub leaf_per_sapwood_hi: f64 = "leafPerSapwoodHi" "m2/cm2" Bounds::closed(0.05, 2.0) => [Grow] {
            wire: 303, check: value(Site::Traits, 9, "leafPerSapwoodHi"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Lower height anchor for leaf-to-sapwood interpolation.
        pub r_ls_h_lo: f64 = "rLsHLo" "m" Bounds::closed(0.0, 100.0) => [Grow] {
            wire: 304, check: value(Site::Traits, 10, "rLsHLo"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Upper height anchor for leaf-to-sapwood interpolation.
        pub r_ls_h_hi: f64 = "rLsHHi" "m" Bounds::closed(1.0, 200.0) => [Grow] {
            wire: 305, check: value(Site::Traits, 11, "rLsHHi"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Conducting sapwood ring lifespan at the young age anchor.
        pub sapwood_rings_lo: f64 = "sapwoodRingsLo" "yr" Bounds::closed(1.0, 500.0) => [Grow] {
            wire: 306, check: value(Site::Traits, 12, "sapwoodRingsLo"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Conducting sapwood ring lifespan at the old age anchor.
        pub sapwood_rings_hi: f64 = "sapwoodRingsHi" "yr" Bounds::closed(1.0, 500.0) => [Grow] {
            wire: 307, check: value(Site::Traits, 13, "sapwoodRingsHi"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Young age anchor for sapwood ring lifespan interpolation.
        pub n_sap_y_lo: f64 = "nSapYLo" "yr" Bounds::closed(0.0, 500.0) => [Grow] {
            wire: 308, check: value(Site::Traits, 14, "nSapYLo"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Old age anchor for sapwood ring lifespan interpolation.
        pub n_sap_y_hi: f64 = "nSapYHi" "yr" Bounds::closed(1.0, 1000.0) => [Grow] {
            wire: 309, check: value(Site::Traits, 15, "nSapYHi"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Leaf carbon mass per unit leaf area.
        pub lma_c: f64 = "lmaC" "kgC/m2" Bounds::closed(0.005, 0.5) => [Grow] {
            wire: 310, check: value(Site::Traits, 16, "lmaC"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Wet leaf mass per unit leaf area used in gravity sag.
        pub leaf_wet_kg_m2: f64 = "leafWetKgM2" "kg/m2" Bounds::closed(0.01, 2.0) => [Grow] {
            wire: 311, check: value(Site::Traits, 17, "leafWetKgM2"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Annual leaf dark respiration rate per unit leaf carbon.
        pub leaf_dark_resp_rate: f64 = "leafDarkRespRate" "1/yr" Bounds::closed(0.0, 5.0) => [Grow] {
            wire: 312, check: value(Site::Traits, 18, "leafDarkRespRate"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Annual fine-root maintenance respiration rate.
        pub froot_maint_rate: f64 = "frootMaintRate" "1/yr" Bounds::closed(0.0, 5.0) => [Grow] {
            wire: 313, check: value(Site::Traits, 19, "frootMaintRate"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Mean leaf/needle/frond lifespan in years (1 for deciduous, >1 evergreen).
        pub leaf_years: f64 = "leafYears" "yr" Bounds::closed(0.5, 30.0) => [Grow] {
            wire: 314, check: value(Site::Traits, 20, "leafYears"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Maximum sunlit gross carbon assimilation per unit leaf area per year.
        pub p_max: f64 = "pMax" "kgC/m2/yr" Bounds::closed(0.05, 5.0) => [Grow] {
            wire: 315, check: value(Site::Traits, 21, "pMax"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Michaelis-Menten half-saturation light level (shade tolerance).
        pub light_half: f64 = "lightHalf" "-" Bounds::closed(0.01, 1.0) => [Grow] {
            wire: 316, check: value(Site::Traits, 22, "lightHalf"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Beer-Lambert canopy light extinction coefficient.
        pub extinction_k: f64 = "extinctionK" "-" Bounds::closed(0.05, 2.0) => [Grow] {
            wire: 317, check: value(Site::Traits, 23, "extinctionK"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Fine-root carbon mass per unit leaf carbon mass.
        pub fine_root_ratio: f64 = "fineRootRatio" "-" Bounds::closed(0.0, 5.0) => [Grow] {
            wire: 318, check: value(Site::Traits, 24, "fineRootRatio"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Coarse-root carbon overhead per unit stem wood carbon. It bounds the volume of the drawn roots; at zero the tree has no wood for any root and stands without them.
        pub coarse_root_ratio: f64 = "coarseRootRatio" "-" Bounds::closed(0.0, 2.0) => [Grow] {
            wire: 319, check: value(Site::Traits, 25, "coarseRootRatio"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Water-storing parenchyma the cambium deposits each year, as cross-section
        /// per unit of the structural wood it lays down that year; dormant at zero.
        #[cfg_attr(feature = "json", serde(default))]
        pub storage_parenchyma: f64 = "storageParenchyma" "m2/m2" Bounds::closed(0.0, 12.0) => [Grow] {
            wire: 398, check: value(Site::Traits, 26, "storageParenchyma"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// How far along the water column the parenchyma deposit reaches: 0 holds it
        /// at the collar, 1 carries it up the stem and out along the scaffolds;
        /// dormant while storageParenchyma is zero.
        #[cfg_attr(feature = "json", serde(default = "crate::ranges::default_storage_focus"))]
        pub storage_focus: f64 = "storageFocus" "share" Bounds::closed(0.0, 1.0) => [Grow] {
            wire: 399, check: value(Site::Traits, 27, "storageFocus"), growth: Growth::Same,
            blend: Blend::Coupled, dial: TRAIT,
        },
        /// Stiffness of a limb's green wood along the grain, as a share of its stem's (`moeGpa`): compression wood and young rings make a conifer's limbs a third as stiff.
        #[cfg_attr(feature = "json", serde(default = "crate::ranges::default_limb_moe_share"))]
        pub limb_moe_share: f64 = "limbMoeShare" "share" Bounds::closed(0.05, 1.5) => [Grow] {
            wire: 499, check: value(Site::Traits, 28, "limbMoeShare"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// How much further green wood gives over the years under a load than it does at once: 1 doubles the bend.
        #[cfg_attr(feature = "json", serde(default = "crate::ranges::default_creep_ratio"))]
        pub creep_ratio: f64 = "creepRatio" "-" Bounds::closed(0.0, 10.0) => [Grow] {
            wire: 500, check: value(Site::Traits, 29, "creepRatio"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Difference in strain between the two sides of a new ring as its reaction wood matures, which turns wood that still widens back to the pitch it was laid at, and a stem upright; dormant at zero.
        #[cfg_attr(feature = "json", serde(default = "crate::ranges::default_reaction_strain"))]
        pub reaction_strain: f64 = "reactionStrain" "microstrain" Bounds::closed(0.0, 5000.0) => [Grow] {
            wire: 501, check: value(Site::Traits, 30, "reactionStrain"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
    }
}

impl Default for WoodTraits {
    /// Woody centroid across oak, spruce, birch, and beech (`ordinary`).
    fn default() -> Self {
        Self {
            rho_dry: 510.35,
            rho_green: 980.0,
            moe_gpa: 8.625,
            working_stress_mpa: 12.175,
            carbon_fraction: 0.477,
            growth_resp: 0.25,
            sapwood_resp: 0.022,
            nsc_cap_frac: 0.08,
            leaf_per_sapwood_lo: 0.2845,
            leaf_per_sapwood_hi: 0.3195,
            r_ls_h_lo: 10.0,
            r_ls_h_hi: 25.0,
            sapwood_rings_lo: 34.0,
            sapwood_rings_hi: 36.5,
            n_sap_y_lo: 40.0,
            n_sap_y_hi: 250.0,
            lma_c: 0.04615,
            leaf_wet_kg_m2: 0.2225,
            leaf_dark_resp_rate: 0.8125,
            froot_maint_rate: 0.885,
            leaf_years: 1.0,
            p_max: 0.47825,
            light_half: 0.11125,
            extinction_k: 0.505,
            fine_root_ratio: 1.0,
            coarse_root_ratio: 0.30,
            storage_parenchyma: 0.0,
            storage_focus: crate::ranges::default_storage_focus(),
            limb_moe_share: crate::ranges::default_limb_moe_share(),
            creep_ratio: crate::ranges::default_creep_ratio(),
            reaction_strain: crate::ranges::default_reaction_strain(),
        }
    }
}
