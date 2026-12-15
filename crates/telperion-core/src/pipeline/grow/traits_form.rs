//! Continuous architectural, monocot/rosette, and meso-twig traits (`/traits/form/*`).
use crate::catalogue::{value, Blend, Bounds, Dial, Growth, Site};

const TRAIT: Dial =
    Dial::Excluded("Architectural species trait calibrated from botanical sources.");

crate::catalogue::rows! {
    #[derive(Debug, Clone, Copy, PartialEq)]
    #[cfg_attr(feature = "json", derive(serde::Serialize, serde::Deserialize))]
    pub struct FormTraits in "/traits/form" {
        /// Hydraulic potential height scale.
        pub height_scale: f64 = "heightScale" "m" Bounds::closed(2.0, 200.0) => [Grow] {
            wire: 395, check: value(Site::Traits, 0, "heightScale"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Maximum annual structural shoot elongation length.
        pub shoot_max_m: f64 = "shootMaxM" "m" Bounds::closed(0.05, 5.0) => [Grow] {
            wire: 396, check: value(Site::Traits, 1, "shootMaxM"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Apical control suppressing lateral vigor relative to leaders.
        pub apical_control: f64 = "apicalControl" "-" Bounds::closed(0.05, 0.99) => [Grow] {
            wire: 397, check: value(Site::Traits, 2, "apicalControl"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Expected lateral structural buds released per sunlit leader flush.
        pub branch_readiness: f64 = "branchReadiness" "-" Bounds::closed(0.0, 20.0) => [Grow] {
            wire: 398, check: value(Site::Traits, 3, "branchReadiness"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Physiological age increment on branching to a daughter order.
        pub pa_step_branch: f64 = "paStepBranch" "-" Bounds::closed(0.01, 1.0) => [Grow] {
            wire: 399, check: value(Site::Traits, 4, "paStepBranch"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Annual physiological aging rate along committed flushes.
        pub pa_aging_rate: f64 = "paAgingRate" "1/yr" Bounds::closed(0.0, 0.2) => [Grow] {
            wire: 400, check: value(Site::Traits, 5, "paAgingRate"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Base lateral insertion angle off parent axis.
        pub insertion_rad: f64 = "insertionRad" "rad" Bounds::closed(0.05, 2.5) => [Grow] {
            wire: 401, check: value(Site::Traits, 6, "insertionRad"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Change in insertion angle across physiological age.
        pub insertion_pa_slope: f64 = "insertionPaSlope" "rad" Bounds::closed(-1.5, 1.5) => [Grow] {
            wire: 402, check: value(Site::Traits, 7, "insertionPaSlope"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Target elevation angle of young lateral shoots.
        pub lateral_angle_target: f64 = "lateralAngleTarget" "rad" Bounds::closed(-1.5, 1.5) => [Grow] {
            wire: 403, check: value(Site::Traits, 8, "lateralAngleTarget"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Target elevation angle of high-PA distal shoots.
        pub lateral_pitch_hi: f64 = "lateralPitchHi" "rad" Bounds::closed(-1.5, 1.5) => [Grow] {
            wire: 404, check: value(Site::Traits, 9, "lateralPitchHi"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Gravitropic steering strength on low-PA shoots.
        pub tropism: f64 = "tropism" "-" Bounds::closed(-2.0, 5.0) => [Grow] {
            wire: 405, check: value(Site::Traits, 10, "tropism"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Gravitropic steering strength on high-PA distal shoots.
        pub tropism_hi: f64 = "tropismHi" "-" Bounds::closed(-2.0, 5.0) => [Grow] {
            wire: 406, check: value(Site::Traits, 11, "tropismHi"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Phototropic steering toward the light gradient and the open side of the sky.
        pub phototropism: f64 = "phototropism" "-" Bounds::closed(0.0, 2.0) => [Grow] {
            wire: 407, check: value(Site::Traits, 12, "phototropism"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Stochastic angular wander rate on low-PA shoots.
        pub wander_rad_per_m: f64 = "wanderRadPerM" "rad/m" Bounds::closed(0.0, 4.0) => [Grow] {
            wire: 408, check: value(Site::Traits, 13, "wanderRadPerM"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Stochastic angular wander rate on high-PA shoots.
        pub wander_hi: f64 = "wanderHi" "rad/m" Bounds::closed(0.0, 4.0) => [Grow] {
            wire: 409, check: value(Site::Traits, 14, "wanderHi"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Annual probability of terminal bud sympodial abortion.
        pub sympodial_abort: f64 = "sympodialAbort" "-" Bounds::closed(0.0, 1.0) => [Grow] {
            wire: 410, check: value(Site::Traits, 15, "sympodialAbort"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Phyllotactic divergence angle between successive nodes.
        pub phyllotaxis_rad: f64 = "phyllotaxisRad" "rad" Bounds::closed(0.1, 6.2832) => [Grow] {
            wire: 411, check: value(Site::Traits, 16, "phyllotaxisRad"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Fractional position along parent flush where acrotonic laterals begin.
        pub acrotony_start: f64 = "acrotonyStart" "-" Bounds::closed(0.0, 1.0) => [Grow] {
            wire: 412, check: value(Site::Traits, 17, "acrotonyStart"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Radial whorl clustering on leaders (0 spiral, 1 conifer whorl).
        pub whorl_strength: f64 = "whorlStrength" "-" Bounds::closed(0.0, 1.0) => [Grow] {
            wire: 413, check: value(Site::Traits, 18, "whorlStrength"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Horizontal flank planarity on side boughs (0 3D, 1 bilateral fan).
        pub lateral_planarity: f64 = "lateralPlanarity" "-" Bounds::closed(0.0, 1.0) => [Grow] {
            wire: 414, check: value(Site::Traits, 19, "lateralPlanarity"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Radial bough-tip upturn angle; dormant at zero.
        pub bough_upturn: f64 = "boughUpturn" "rad" Bounds::closed(-1.5, 1.5) => [Grow] {
            wire: 415, check: value(Site::Traits, 20, "boughUpturn"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Half-saturation radius for bough-tip upturn.
        pub upturn_half_m: f64 = "upturnHalfM" "m" Bounds::closed(0.1, 20.0) => [Grow] {
            wire: 416, check: value(Site::Traits, 21, "upturnHalfM"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Radial scaling of draw-time twig reach with distance from trunk.
        pub twig_radial_scale: f64 = "twigRadialScale" "-" Bounds::closed(0.0, 2.0) => [Grow] {
            wire: 417, check: value(Site::Traits, 22, "twigRadialScale"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Lower-bole self-pruning clear-trunk share of tree height.
        pub crown_clear_frac: f64 = "crownClearFrac" "-" Bounds::closed(0.0, 0.8) => [Grow] {
            wire: 418, check: value(Site::Traits, 23, "crownClearFrac"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Primary shoot radius (and columnar monocot stem radius when secondaryGrowth is 0).
        pub primary_radius_m: f64 = "primaryRadiusM" "m" Bounds::closed(0.001, 1.0) => [Grow] {
            wire: 419, check: value(Site::Traits, 24, "primaryRadiusM"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Cambial secondary thickening share (1 woody, 0 columnar monocot).
        pub secondary_growth: f64 = "secondaryGrowth" "-" Bounds::closed(0.0, 1.0) => [Grow] {
            wire: 420, check: value(Site::Traits, 25, "secondaryGrowth"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Cauline fine-shoot share along wood (1 woody, 0 apical rosette only).
        pub cauline_frac: f64 = "caulineFrac" "-" Bounds::closed(0.0, 1.0) => [Grow, Expand] {
            wire: 421, check: value(Site::Traits, 26, "caulineFrac"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Apical rosette leaf-area capacity at a living stem apex; dormant at zero.
        pub rosette_leaf_cap: f64 = "rosetteLeafCap" "m2" Bounds::closed(0.0, 500.0) => [Grow] {
            wire: 422, check: value(Site::Traits, 27, "rosetteLeafCap"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Dormant epicormic bud stock per metre of structural stem.
        pub bud_stock_per_m: f64 = "budStockPerM" "1/m" Bounds::closed(0.0, 200.0) => [Grow] {
            wire: 423, check: value(Site::Traits, 28, "budStockPerM"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Annual exponential decay rate of dormant epicormic buds.
        pub bud_decay_rate: f64 = "budDecayRate" "1/yr" Bounds::closed(0.0, 1.0) => [Grow] {
            wire: 424, check: value(Site::Traits, 29, "budDecayRate"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Representative fine-shoot twig length.
        pub fine_shoot_len_m: f64 = "fineShootLenM" "m" Bounds::closed(0.01, 1.0) => [Grow, Expand] {
            wire: 425, check: value(Site::Traits, 30, "fineShootLenM"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Leaf area carried by one fine shoot or rosette frond.
        pub fine_shoot_leaf_m2: f64 = "fineShootLeafM2" "m2" Bounds::closed(0.001, 10.0) => [Grow, Expand] {
            wire: 426, check: value(Site::Traits, 31, "fineShootLeafM2"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Meso-twig gravity droop strength at low physiological age.
        pub twig_droop_lo: f64 = "twigDroopLo" "-" Bounds::closed(-2.0, 5.0) => [Expand] {
            wire: 427, check: value(Site::Traits, 32, "twigDroopLo"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Meso-twig gravity droop strength at high physiological age.
        pub twig_droop_hi: f64 = "twigDroopHi" "-" Bounds::closed(-2.0, 5.0) => [Expand] {
            wire: 428, check: value(Site::Traits, 33, "twigDroopHi"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Draw-time light-guided meso-twig reach.
        pub twig_reach_m: f64 = "twigReachM" "m" Bounds::closed(0.05, 5.0) => [Expand] {
            wire: 429, check: value(Site::Traits, 34, "twigReachM"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Horizontal flattening of realized meso-twigs.
        pub twig_plagiotropy: f64 = "twigPlagiotropy" "-" Bounds::closed(0.0, 1.0) => [Expand] {
            wire: 430, check: value(Site::Traits, 35, "twigPlagiotropy"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Strength with which realized meso-twigs bend toward the local light gradient.
        pub twig_light_seek: f64 = "twigLightSeek" "-" Bounds::closed(0.0, 1.0) => [Expand] {
            wire: 431, check: value(Site::Traits, 36, "twigLightSeek"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Probability that a realized meso-twig forks into a sub-twig pair.
        pub twig_fork_prob: f64 = "twigForkProb" "-" Bounds::closed(0.0, 1.0) => [Expand] {
            wire: 432, check: value(Site::Traits, 37, "twigForkProb"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Annual recovery toward the lateral pitch in shade, in radians
        /// per unit of vertical direction deficit on young lateral wood.
        #[cfg_attr(feature = "json", serde(default))]
        pub limb_lift: f64 = "limbLift" "rad" Bounds::closed(0.0, 0.25) => [Grow] {
            wire: 446, check: value(Site::Traits, 38, "limbLift"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Share of apical control a tree gives up toward lateral parity as
        /// its height nears apicalRelaxHeightM (or heightScale when zero); dormant at zero.
        #[cfg_attr(feature = "json", serde(default))]
        pub apical_relax: f64 = "apicalRelax" "-" Bounds::closed(0.0, 1.0) => [Grow] {
            wire: 459, check: value(Site::Traits, 39, "apicalRelax"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Tree height at which apical relaxation completes; at zero, eases over heightScale.
        #[cfg_attr(feature = "json", serde(default))]
        pub apical_relax_height_m: f64 = "apicalRelaxHeightM" "m" Bounds::closed(0.0, 60.0) => [Grow] {
            wire: 463, check: value(Site::Traits, 40, "apicalRelaxHeightM"), growth: Growth::Same,
            blend: Blend::Coupled, dial: TRAIT,
        },
        /// Per-order attenuation of sympodial relay splitting above the trunk; dormant at zero.
        #[cfg_attr(feature = "json", serde(default))]
        pub sympodial_order_decay: f64 = "sympodialOrderDecay" "-" Bounds::closed(0.0, 1.0) => [Grow] {
            wire: 464, check: value(Site::Traits, 41, "sympodialOrderDecay"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Extra lower-bole break-even cost multiplier below crownClearFrac; dormant at zero.
        #[cfg_attr(feature = "json", serde(default))]
        pub crown_clear_strength: f64 = "crownClearStrength" "-" Bounds::closed(0.0, 12.0) => [Grow] {
            wire: 465, check: value(Site::Traits, 42, "crownClearStrength"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Codominant stem reiteration: how likely a branch or fork born on
        /// a stem in the fork zone is to keep the leader's vigour, its
        /// youth and its upright growth, and so thicken into a stem of its
        /// own beside it. Each bud draws its own lot, so seeds of one
        /// species bear different numbers of stems; dormant at zero.
        #[cfg_attr(feature = "json", serde(default))]
        pub stem_fork: f64 = "stemFork" "-" Bounds::closed(0.0, 1.0) => [Grow] {
            wire: 471, check: value(Site::Traits, 43, "stemFork"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Height on the trunk the species favours for its fork: stemFork
        /// peaks near it and falls away above and below over
        /// stemForkSpreadM, and each tree draws its own height about it,
        /// so seeds fork at different heights. The ground for a coppice
        /// clump on one collar, a metre or two for a low multi-trunk tree,
        /// higher for codominant leaders on a clear bole; dormant while
        /// stemFork is zero.
        #[cfg_attr(feature = "json", serde(default))]
        pub stem_fork_height_m: f64 = "stemForkHeightM" "m" Bounds::closed(0.0, 20.0) => [Grow] {
            wire: 472, check: value(Site::Traits, 44, "stemForkHeightM"), growth: Growth::Same,
            blend: Blend::Coupled, dial: TRAIT,
        },
        /// How far above and below stemForkHeightM the species forks: the
        /// standard deviation of the bell stemFork follows along the trunk.
        /// The buds the fork releases are the same in number however wide
        /// it is, so a narrow spread gathers the stems at one height and a
        /// wide one staggers them up the trunk; each tree draws its own
        /// spread about it. Dormant while stemFork is zero.
        #[cfg_attr(feature = "json", serde(default = "crate::ranges::default_stem_fork_spread"))]
        pub stem_fork_spread_m: f64 = "stemForkSpreadM" "m" Bounds::closed(0.3, 12.0) => [Grow] {
            wire: 473, check: value(Site::Traits, 45, "stemForkSpreadM"), growth: Growth::Same,
            blend: Blend::Coupled, dial: TRAIT,
        },
        /// Pachycaul swelling of each stem's clear bole: the bole's radius
        /// grows by this multiple at trunkSwellAt, stands on a foot seven
        /// tenths as swollen with the root and its roots as much wider, and
        /// eases back to its own at the crown's base; dormant at zero.
        #[cfg_attr(feature = "json", serde(default))]
        pub trunk_swell: f64 = "trunkSwell" "multiple" Bounds::closed(0.0, 3.0) => [Grow] {
            wire: 474, check: value(Site::Traits, 46, "trunkSwell"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Where along the clear bole trunkSwell peaks; dormant while
        /// trunkSwell is zero.
        #[cfg_attr(feature = "json", serde(default = "crate::ranges::default_trunk_swell_at"))]
        pub trunk_swell_at: f64 = "trunkSwellAt" "share of bole" Bounds::closed(0.1, 0.85) => [Grow] {
            wire: 475, check: value(Site::Traits, 47, "trunkSwellAt"), growth: Growth::Same,
            blend: Blend::Coupled, dial: TRAIT,
        },
    }
}

impl Default for FormTraits {
    /// Balanced broadleaf woody centroid (`ordinary`).
    fn default() -> Self {
        Self {
            height_scale: 35.5,
            shoot_max_m: 0.68,
            apical_control: 0.56,
            branch_readiness: 2.3,
            pa_step_branch: 0.24,
            pa_aging_rate: 0.0048,
            insertion_rad: 0.66,
            insertion_pa_slope: 0.20,
            lateral_angle_target: 0.68,
            lateral_pitch_hi: 0.14,
            tropism: 0.56,
            tropism_hi: 0.18,
            phototropism: 0.24,
            wander_rad_per_m: 0.24,
            wander_hi: 0.62,
            sympodial_abort: 0.11,
            phyllotaxis_rad: 2.399_963_23,
            acrotony_start: 0.48,
            whorl_strength: 0.0,
            lateral_planarity: 0.28,
            bough_upturn: 0.0,
            upturn_half_m: 1.0,
            twig_radial_scale: 0.0,
            crown_clear_frac: 0.21,
            primary_radius_m: 0.006,
            secondary_growth: 1.0,
            cauline_frac: 1.0,
            rosette_leaf_cap: 0.0,
            bud_stock_per_m: 40.0,
            bud_decay_rate: 0.032,
            fine_shoot_len_m: 0.08,
            fine_shoot_leaf_m2: 0.040,
            twig_droop_lo: 0.12,
            twig_droop_hi: 0.32,
            twig_reach_m: 0.85,
            twig_plagiotropy: 0.42,
            twig_light_seek: 0.55,
            twig_fork_prob: 0.82,
            limb_lift: 0.0,
            apical_relax: 0.0,
            apical_relax_height_m: 0.0,
            sympodial_order_decay: 0.0,
            crown_clear_strength: 0.0,
            stem_fork: 0.0,
            stem_fork_height_m: 0.0,
            stem_fork_spread_m: crate::ranges::default_stem_fork_spread(),
            trunk_swell: 0.0,
            trunk_swell_at: crate::ranges::default_trunk_swell_at(),
        }
    }
}
