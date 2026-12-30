//! Continuous architectural, monocot/rosette, and meso-twig traits (`/traits/form/*`).
use crate::catalogue::{value, Blend, Bounds, Dial, Growth, Site};

const TRAIT: Dial =
    Dial::Excluded("Architectural species trait calibrated from botanical sources.");

crate::catalogue::rows! {
    #[derive(Debug, Clone, Copy, PartialEq)]
    #[cfg_attr(feature = "json", derive(serde::Serialize, serde::Deserialize))]
    pub struct FormTraits in "/traits/form" {
        /// Hydraulic potential height scale.
        pub height_scale: f64 = "heightScale" "m" Bounds::closed(0.25, 200.0) => [Grow] {
            wire: 320, check: value(Site::Traits, 0, "heightScale"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Maximum annual structural shoot elongation length.
        pub shoot_max_m: f64 = "shootMaxM" "m" Bounds::closed(0.05, 5.0) => [Grow] {
            wire: 321, check: value(Site::Traits, 1, "shootMaxM"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Apical control suppressing lateral vigor relative to leaders. Over 0.55 a wall also holds side branches short; it is a rule, not a cause, and goes once the Norway spruce holds its width without it.
        pub apical_control: f64 = "apicalControl" "-" Bounds::closed(0.05, 0.99) => [Grow] {
            wire: 322, check: value(Site::Traits, 2, "apicalControl"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Expected lateral structural buds released per sunlit leader flush.
        pub branch_readiness: f64 = "branchReadiness" "-" Bounds::closed(0.0, 20.0) => [Grow] {
            wire: 323, check: value(Site::Traits, 3, "branchReadiness"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Physiological age increment on branching to a daughter order.
        pub pa_step_branch: f64 = "paStepBranch" "-" Bounds::closed(0.01, 1.0) => [Grow] {
            wire: 324, check: value(Site::Traits, 4, "paStepBranch"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Annual physiological aging rate along committed flushes.
        pub pa_aging_rate: f64 = "paAgingRate" "1/yr" Bounds::closed(0.0, 0.2) => [Grow] {
            wire: 325, check: value(Site::Traits, 5, "paAgingRate"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Base lateral insertion angle off parent axis.
        pub insertion_rad: f64 = "insertionRad" "rad" Bounds::closed(0.05, 2.5) => [Grow] {
            wire: 326, check: value(Site::Traits, 6, "insertionRad"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Change in insertion angle across physiological age.
        pub insertion_pa_slope: f64 = "insertionPaSlope" "rad" Bounds::closed(-1.5, 1.5) => [Grow] {
            wire: 327, check: value(Site::Traits, 7, "insertionPaSlope"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Target elevation angle of young lateral shoots.
        pub lateral_angle_target: f64 = "lateralAngleTarget" "rad" Bounds::closed(-1.5, 1.5) => [Grow] {
            wire: 328, check: value(Site::Traits, 8, "lateralAngleTarget"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Target elevation angle of high-PA distal shoots.
        pub lateral_pitch_hi: f64 = "lateralPitchHi" "rad" Bounds::closed(-1.5, 1.5) => [Grow] {
            wire: 329, check: value(Site::Traits, 9, "lateralPitchHi"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Gravitropic steering strength on low-PA shoots.
        pub tropism: f64 = "tropism" "-" Bounds::closed(-2.0, 5.0) => [Grow] {
            wire: 330, check: value(Site::Traits, 10, "tropism"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Gravitropic steering strength on high-PA distal shoots.
        pub tropism_hi: f64 = "tropismHi" "-" Bounds::closed(-2.0, 5.0) => [Grow] {
            wire: 331, check: value(Site::Traits, 11, "tropismHi"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Phototropic steering toward the light gradient and the open side of the sky.
        pub phototropism: f64 = "phototropism" "-" Bounds::closed(0.0, 2.0) => [Grow] {
            wire: 332, check: value(Site::Traits, 12, "phototropism"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Stochastic angular wander rate on low-PA shoots.
        pub wander_rad_per_m: f64 = "wanderRadPerM" "rad/m" Bounds::closed(0.0, 4.0) => [Grow] {
            wire: 333, check: value(Site::Traits, 13, "wanderRadPerM"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Stochastic angular wander rate on high-PA shoots.
        pub wander_hi: f64 = "wanderHi" "rad/m" Bounds::closed(0.0, 4.0) => [Grow] {
            wire: 334, check: value(Site::Traits, 14, "wanderHi"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Annual probability of terminal bud sympodial abortion.
        pub sympodial_abort: f64 = "sympodialAbort" "-" Bounds::closed(0.0, 1.0) => [Grow] {
            wire: 335, check: value(Site::Traits, 15, "sympodialAbort"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Phyllotactic divergence angle between successive nodes.
        pub phyllotaxis_rad: f64 = "phyllotaxisRad" "rad" Bounds::closed(0.1, 6.2832) => [Grow] {
            wire: 336, check: value(Site::Traits, 16, "phyllotaxisRad"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Fractional position along parent flush where acrotonic laterals begin.
        pub acrotony_start: f64 = "acrotonyStart" "-" Bounds::closed(0.0, 1.0) => [Grow] {
            wire: 337, check: value(Site::Traits, 17, "acrotonyStart"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Radial whorl clustering on leaders (0 spiral, 1 conifer whorl).
        pub whorl_strength: f64 = "whorlStrength" "-" Bounds::closed(0.0, 1.0) => [Grow] {
            wire: 338, check: value(Site::Traits, 18, "whorlStrength"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Horizontal flank planarity on side boughs (0 3D, 1 bilateral fan).
        pub lateral_planarity: f64 = "lateralPlanarity" "-" Bounds::closed(0.0, 1.0) => [Grow] {
            wire: 339, check: value(Site::Traits, 19, "lateralPlanarity"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Radial bough-tip upturn angle; dormant at zero.
        pub bough_upturn: f64 = "boughUpturn" "rad" Bounds::closed(-1.5, 1.5) => [Grow] {
            wire: 340, check: value(Site::Traits, 20, "boughUpturn"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Half-saturation radius for bough-tip upturn.
        pub upturn_half_m: f64 = "upturnHalfM" "m" Bounds::closed(0.1, 20.0) => [Grow] {
            wire: 341, check: value(Site::Traits, 21, "upturnHalfM"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Radial scaling of draw-time twig reach with distance from trunk.
        pub twig_radial_scale: f64 = "twigRadialScale" "-" Bounds::closed(0.0, 2.0) => [Grow] {
            wire: 342, check: value(Site::Traits, 22, "twigRadialScale"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// How closely the tree grew up among neighbours: 0 in the open, 1 in a dense wood. The closer, the more of the light from the side is gone, so low limbs die and the trunk below the crown is bare.
        pub neighbour_closeness: f64 = "neighbourCloseness" "share" Bounds::closed(0.0, 1.0) => [Grow] {
            wire: 498, check: value(Site::Traits, 23, "neighbourCloseness"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// How tall the neighbours stand that `neighbourCloseness` sets round the tree, as a share of its own height, every year of its life. It describes the place and not the species: at 1 they reach the tree's own top, and a tree alone has none. The taller they are, the higher the light begins, so the higher the crown and the shorter the limbs under it.
        #[cfg_attr(feature = "json", serde(default = "crate::ranges::default_neighbour_height"))]
        pub neighbour_height: f64 = "neighbourHeight" "share" Bounds::closed(0.0, 1.0) => [Grow] {
            wire: 534, check: value(Site::Traits, 56, "neighbourHeight"), growth: Growth::Same,
            applies: "`neighbourCloseness` zero",
            blend: Blend::Linear,
            dial: Dial::Excluded("The place a tree grew up in, set by eye and not a species' trait."),
        },
        /// Primary shoot radius (and columnar monocot stem radius when secondaryGrowth is 0).
        pub primary_radius_m: f64 = "primaryRadiusM" "m" Bounds::closed(0.001, 1.0) => [Grow] {
            wire: 344, check: value(Site::Traits, 24, "primaryRadiusM"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Cambial secondary thickening share (1 woody, 0 columnar monocot).
        pub secondary_growth: f64 = "secondaryGrowth" "-" Bounds::closed(0.0, 1.0) => [Grow] {
            wire: 345, check: value(Site::Traits, 25, "secondaryGrowth"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Cauline fine-shoot share along wood (1 woody, 0 apical rosette only).
        pub cauline_frac: f64 = "caulineFrac" "-" Bounds::closed(0.0, 1.0) => [Grow, Expand] {
            wire: 346, check: value(Site::Traits, 26, "caulineFrac"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Apical rosette leaf-area capacity at a living stem apex; dormant at zero.
        pub rosette_leaf_cap: f64 = "rosetteLeafCap" "m2" Bounds::closed(0.0, 500.0) => [Grow] {
            wire: 347, check: value(Site::Traits, 27, "rosetteLeafCap"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Dormant epicormic bud stock per metre of structural stem.
        pub bud_stock_per_m: f64 = "budStockPerM" "1/m" Bounds::closed(0.0, 200.0) => [Grow] {
            wire: 348, check: value(Site::Traits, 28, "budStockPerM"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Annual exponential decay rate of dormant epicormic buds.
        pub bud_decay_rate: f64 = "budDecayRate" "1/yr" Bounds::closed(0.0, 1.0) => [Grow] {
            wire: 349, check: value(Site::Traits, 29, "budDecayRate"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Representative fine-shoot twig length.
        pub fine_shoot_len_m: f64 = "fineShootLenM" "m" Bounds::closed(0.01, 1.0) => [Grow, Expand] {
            wire: 350, check: value(Site::Traits, 30, "fineShootLenM"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// What the leaves of one fine shoot cover: their area, one side, without what lies behind
        /// other leaves of the shoot. The crown is counted, shaded, fed and paid by it, and as many
        /// leaves are drawn as cover it. Of a palm it is one frond's whole leaf.
        pub fine_shoot_leaf_m2: f64 = "fineShootLeafM2" "m2" Bounds::closed(0.001, 10.0) => [Grow, Expand] {
            wire: 351, check: value(Site::Traits, 31, "fineShootLeafM2"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// How far the shoots of vigorous axes hang under their own weight: raising it bends them
        /// down, 0.5 a droop, 3 a willow's long streamers, below zero they rise. `shootOrthotropy`
        /// works against it. Halved at 40%
        /// of primary diameter; read at low physiological age.
        pub twig_droop_lo: f64 = "twigDroopLo" "-" Bounds::closed(-2.0, 5.0) => [Grow, Expand] {
            wire: 352, check: value(Site::Traits, 32, "twigDroopLo"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// How far the shoots of old, slow axes hang under their own weight: raising it bends them
        /// down, 0.5 a droop, 3 a willow's long streamers, below zero they rise. `shootOrthotropy`
        /// works against it. Halved at 40%
        /// of primary diameter; read at high physiological age.
        pub twig_droop_hi: f64 = "twigDroopHi" "-" Bounds::closed(-2.0, 5.0) => [Grow, Expand] {
            wire: 353, check: value(Site::Traits, 33, "twigDroopHi"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Legacy terminal reach multiplier relative to 0.85 m, applied to shoot vigour and leaf persistence.
        pub twig_reach_m: f64 = "twigReachM" "m" Bounds::closed(0.05, 5.0) => [Expand] {
            wire: 354, check: value(Site::Traits, 34, "twigReachM"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Legacy bias around lateral planarity, neutral at 0.42.
        pub twig_plagiotropy: f64 = "twigPlagiotropy" "-" Bounds::closed(0.0, 1.0) => [Expand] {
            wire: 355, check: value(Site::Traits, 35, "twigPlagiotropy"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Legacy multiplier on terminal phototropism, neutral at 0.55.
        pub twig_light_seek: f64 = "twigLightSeek" "-" Bounds::closed(0.0, 1.0) => [Expand] {
            wire: 356, check: value(Site::Traits, 36, "twigLightSeek"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Legacy multiplier on terminal bud release, neutral at 0.82 and zero to suppress forks.
        pub twig_fork_prob: f64 = "twigForkProb" "-" Bounds::closed(0.0, 1.0) => [Expand] {
            wire: 357, check: value(Site::Traits, 37, "twigForkProb"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Share of apical control a tree gives up toward lateral parity as
        /// its height nears apicalRelaxHeightM (or heightScale when zero); dormant at zero.
        #[cfg_attr(feature = "json", serde(default))]
        pub apical_relax: f64 = "apicalRelax" "-" Bounds::closed(0.0, 1.0) => [Grow] {
            wire: 384, check: value(Site::Traits, 38, "apicalRelax"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Tree height at which apical relaxation completes; at zero, eases over heightScale.
        #[cfg_attr(feature = "json", serde(default))]
        pub apical_relax_height_m: f64 = "apicalRelaxHeightM" "m" Bounds::closed(0.0, 200.0) => [Grow] {
            wire: 388, check: value(Site::Traits, 39, "apicalRelaxHeightM"), growth: Growth::Same,
            blend: Blend::Coupled, dial: TRAIT,
        },
        /// Per-order attenuation of sympodial relay splitting above the trunk; dormant at zero.
        #[cfg_attr(feature = "json", serde(default))]
        pub sympodial_order_decay: f64 = "sympodialOrderDecay" "-" Bounds::closed(0.0, 1.0) => [Grow] {
            wire: 389, check: value(Site::Traits, 40, "sympodialOrderDecay"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Opposite-decussate lateral branch pairing share (0 alternate/spiral, 1 paired 180-degree laterals with 90-degree decussate twist); dormant at zero.
        #[cfg_attr(feature = "json", serde(default))]
        pub opposite_branching: f64 = "oppositeBranching" "share" Bounds::closed(0.0, 1.0) => [Grow] {
            wire: 396, check: value(Site::Traits, 41, "oppositeBranching"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Proximal collar bud release and reiterative basal multi-stem propensity (0 single-stem acrotonic trunk, 1 strong basal/coppice reiteration); dormant at zero.
        #[cfg_attr(feature = "json", serde(default))]
        pub basitony: f64 = "basitony" "share" Bounds::closed(0.0, 1.0) => [Grow] {
            wire: 400, check: value(Site::Traits, 42, "basitony"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Determinate flat-topped, umbrella, tabular, and candelabra crown arrest at release height (`apicalRelaxHeightM`, or `heightScale` when zero): arrests vertical central-leader elongation, releases stout radiating summit boughs, and flattens upper shoots into a horizontal umbrella canopy; dormant at zero.
        #[cfg_attr(feature = "json", serde(default))]
        pub crown_arrest: f64 = "crownArrest" "share" Bounds::closed(0.0, 1.0) => [Grow] {
            wire: 401, check: value(Site::Traits, 43, "crownArrest"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Share of basal renewal supported by the root crown. Raise with basitony to spread independently rooted canes across the soil.
        #[cfg_attr(feature = "json", serde(default))]
        pub basal_stool_spread: f64 = "basalStoolSpread" "share" Bounds::closed(0.0, 1.0) => [Grow] {
            wire: 430, check: value(Site::Traits, 44, "basalStoolSpread"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Early lateral bud release on the seedling and basal canes. Shortens the first flush as more buds share its vigour. Dormant at zero.
        #[cfg_attr(feature = "json", serde(default))]
        pub basal_bud_release: f64 = "basalBudRelease" "share" Bounds::closed(0.0, 1.0) => [Grow] {
            wire: 433, check: value(Site::Traits, 45, "basalBudRelease"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Outward growth at emergence of the seedling and basal canes before gravitropic recovery. Dormant at zero.
        #[cfg_attr(feature = "json", serde(default))]
        pub basal_decumbency: f64 = "basalDecumbency" "share" Bounds::closed(0.0, 1.0) => [Grow] {
            wire: 434, check: value(Site::Traits, 46, "basalDecumbency"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Tendency for upper lateral buds and extending shoots to turn toward the sky.
        #[cfg_attr(feature = "json", serde(default))]
        pub shoot_orthotropy: f64 = "shootOrthotropy" "share" Bounds::closed(0.0, 1.0) => [Grow] {
            wire: 441, check: value(Site::Traits, 47, "shootOrthotropy"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// How little wood a hanging shoot lays down for its length: the length over the diameter of one that hangs with all its weight. A shoot that holds itself up keeps 36, and one between takes its share. None is under 2 mm thick at its base, the girth of a living tip.
        #[cfg_attr(feature = "json", serde(default = "crate::ranges::default_twig_slenderness"))]
        pub twig_slenderness: f64 = "twigSlenderness" "length/diameter" Bounds::at_least(36.0) => [Grow] {
            wire: 497, check: value(Site::Traits, 48, "twigSlenderness"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// How readily a young shoot's tip dies back into a thorn: its bud gives up, the shoot stops short, and its last `thornLength` turns to bare wood that ends in a point. A short shoot, which had little growth left, hardens first and a long one last; at 1 every shoot ends so, and a limb runs out in a thorn too until its bud grows on. A twig's thorn stays for as long as the twig does. Dormant at zero.
        #[cfg_attr(feature = "json", serde(default))]
        pub shoot_hardening: f64 = "shootHardening" "share" Bounds::closed(0.0, 1.0) => [Expand] {
            wire: 515, check: value(Site::Traits, 49, "shootHardening"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// The length of a grown thorn, from its foot to its point. Read where `shootHardening` is above zero.
        #[cfg_attr(feature = "json", serde(default = "crate::ranges::default_thorn_length"))]
        pub thorn_length: f64 = "thornLength" "m" Bounds::at_least(crate::ranges::LEAST_THORN) => [Expand] {
            wire: 516, check: value(Site::Traits, 50, "thornLength"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// How many prickles young bark bears, each a cone of cork that stands on the bark alone, as on a kapok's trunk. A trunk's bark widens as it thickens, and only the bark a year adds brings prickles of its own, so those that stand there move apart: a slow old trunk ends up nearly bare. Dormant at zero.
        #[cfg_attr(feature = "json", serde(default))]
        pub prickle_density: f64 = "prickleDensity" "/m²" Bounds::at_least(0.0) => [Expand] {
            wire: 517, check: value(Site::Traits, 51, "prickleDensity"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// How far a prickle that grows fast stands out of the bark at the age of `prickleLife`. Each adds cork every year at a pace of its own, so the young stand small among the old. On wood thinner than its foot it is as narrow as the wood; one more than three limb radii long stays shorter. Read where `prickleDensity` is above zero.
        #[cfg_attr(feature = "json", serde(default = "crate::ranges::default_prickle_length"))]
        pub prickle_length: f64 = "prickleLength" "m" Bounds::at_least(crate::ranges::LEAST_THORN) => [Expand] {
            wire: 518, check: value(Site::Traits, 52, "prickleLength"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// How far a prickle's point bends back toward the foot of its limb: at 0 it stands straight out, at 1 it is a rose's hook. Read where `prickleDensity` is above zero.
        #[cfg_attr(feature = "json", serde(default))]
        pub prickle_hook: f64 = "prickleHook" "share" Bounds::closed(0.0, 1.0) => [Expand] {
            wire: 519, check: value(Site::Traits, 53, "prickleHook"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// How long a prickle lasts in the mean before the bark sheds it, wearing down over its last years. Each has its own span, from half of this to one and a half times it. Read where `prickleDensity` is above zero.
        #[cfg_attr(feature = "json", serde(default = "crate::ranges::default_prickle_life"))]
        pub prickle_life: f64 = "prickleLife" "yr" Bounds::at_least(0.0) => [Expand] {
            wire: 520, check: value(Site::Traits, 54, "prickleLife"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// How much of a prickle is a young shoot's own skin, which comes with the shoot and is full grown in its first season, as on a rose's cane; the rest is cork that each year adds, as on a kapok's trunk. At 1 the leafy shoots bear as many as `prickleDensity` says and later rings bring none, so those of a cane stay as they came; at 0 only limbs bear them. Read where `prickleDensity` is above zero.
        #[cfg_attr(feature = "json", serde(default))]
        pub prickle_early: f64 = "prickleEarly" "share" Bounds::closed(0.0, 1.0) => [Expand] {
            wire: 536, check: value(Site::Traits, 57, "prickleEarly"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// How long a dead limb stands before it falls, by its thickness: a piece 3 cm thick stands three times this many years, and falls with what bore it. A limb wears back from its thin ends, and a stub is the last to go. At zero a limb is gone the year it dies. That the time goes with the thickness is our reasoning and not taken from a source.
        #[cfg_attr(feature = "json", serde(default))]
        pub dead_wood_years_per_cm: f64 = "deadWoodYearsPerCm" "yr/cm" Bounds::at_least(0.0) => [Grow] {
            wire: 521, check: value(Site::Traits, 55, "deadWoodYearsPerCm"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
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
            neighbour_closeness: 0.1,
            neighbour_height: crate::ranges::default_neighbour_height(),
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
            apical_relax: 0.0,
            apical_relax_height_m: 0.0,
            sympodial_order_decay: 0.0,
            opposite_branching: 0.0,
            basitony: 0.0,
            basal_stool_spread: 0.0,
            basal_bud_release: 0.0,
            basal_decumbency: 0.0,
            shoot_orthotropy: 0.,
            twig_slenderness: crate::ranges::default_twig_slenderness(),
            shoot_hardening: 0.0,
            thorn_length: crate::ranges::default_thorn_length(),
            prickle_density: 0.0,
            prickle_length: crate::ranges::default_prickle_length(),
            prickle_hook: 0.0,
            prickle_life: crate::ranges::default_prickle_life(),
            prickle_early: 0.0,
            dead_wood_years_per_cm: 0.0,
            crown_arrest: 0.0,
        }
    }
}
