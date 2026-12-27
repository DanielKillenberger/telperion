//! Continuous surface root, flare ridge, and buttress traits (`/traits/roots/*`).
use crate::catalogue::{value, Blend, Bounds, Dial, Growth, Site};

const TRAIT: Dial =
    Dial::Excluded("Root architecture species trait calibrated from botanical sources.");

#[cfg(feature = "json")]
fn neutral_response() -> f64 {
    0.5
}

crate::catalogue::rows! {
    #[derive(Debug, Clone, Copy, PartialEq)]
    #[cfg_attr(feature = "json", derive(serde::Serialize, serde::Deserialize))]
    pub struct RootTraits in "/traits/roots" {
        /// Share of stem bending capacity the species strives to carry on surface lateral roots; dormant at zero. A tree whose `coarseRootRatio` cannot pay for it gets the share its wood affords, and its measures say how much is missing.
        pub plate: f64 = "plate" "-" Bounds::closed(0.0, 1.0) => [Grow] {
            wire: 374, check: value(Site::Traits, 0, "plate"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Real-valued count of major surface lateral roots leaving the collar.
        pub count: f64 = "count" "-" Bounds::closed(0.0, 16.0) => [Grow] {
            wire: 375, check: value(Site::Traits, 1, "count"), growth: Growth::Same,
            applies: "`plate` above zero",
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Section height-over-width ratio at the trunk collar minus one (0 round, >0 fluted buttress).
        pub buttress: f64 = "buttress" "-" Bounds::closed(0.0, 30.0) => [Grow] {
            wire: 376, check: value(Site::Traits, 2, "buttress"), growth: Growth::Same,
            applies: "`plate` above zero",
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Surface root exposure along the lateral outside the collar (0 buried past collar, 1 high riding); collar buttress stays anchored 0.6a below ground per the emitter rule.
        pub exposure: f64 = "exposure" "-" Bounds::closed(0.0, 1.0) => [Grow] {
            wire: 377, check: value(Site::Traits, 3, "exposure"), growth: Growth::Same,
            applies: "`plate` above zero",
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Nominal lateral length from the collar in radii of the collar's structural wood, which is the whole collar where it holds no storage parenchyma. Each root enters the soil before its tip.
        pub reach: f64 = "reach" "collar radii" Bounds::closed(0.0, 40.0) => [Grow] {
            wire: 378, check: value(Site::Traits, 4, "reach"), growth: Growth::Same,
            applies: "`plate` above zero",
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Horizontal heading wander amplitude and gentle vertical undulation along surface roots.
        pub sinuosity: f64 = "sinuosity" "rad" Bounds::closed(0.0, 1.5) => [Grow] {
            wire: 379, check: value(Site::Traits, 5, "sinuosity"), growth: Growth::Same,
            applies: "`plate` above zero",
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Expected area-conserving fork sites per 1.2 metres of surface root run.
        pub forking: f64 = "forking" "1/1.2m" Bounds::closed(0.0, 3.0) => [Grow] {
            wire: 380, check: value(Site::Traits, 6, "forking"), growth: Growth::Same,
            applies: "`plate` above zero",
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Propensity of mature stem and limb tissue to initiate roots above ground, dormant at zero.
        #[cfg_attr(feature = "json", serde(default))]
        pub adventitious_rooting: f64 = "adventitiousRooting" "-" Bounds::closed(0.0, 1.0) => [Grow] {
            wire: 427, check: value(Site::Traits, 7, "adventitiousRooting"), growth: Growth::Same,
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Tolerance of drying that sustains root initiation farther from soil and on higher orders.
        #[cfg_attr(feature = "json", serde(default = "neutral_response"))]
        pub aerial_persistence: f64 = "aerialPersistence" "-" Bounds::closed(0.0, 1.0) => [Grow] {
            wire: 428, check: value(Site::Traits, 8, "aerialPersistence"), growth: Growth::Same,
            applies: "`adventitiousRooting` above zero",
            blend: Blend::Linear, dial: TRAIT,
        },
        /// Strength of downward turning as an emerging root grows away from its bearer.
        #[cfg_attr(feature = "json", serde(default = "neutral_response"))]
        pub root_gravitropism: f64 = "rootGravitropism" "-" Bounds::closed(0.0, 1.0) => [Grow] {
            wire: 429, check: value(Site::Traits, 9, "rootGravitropism"), growth: Growth::Same,
            applies: "`adventitiousRooting` above zero",
            blend: Blend::Linear, dial: TRAIT,
        },
    }
}

impl Default for RootTraits {
    /// Catalogue default: dormant at `plate = 0` so unspecified families and monocots stay byte-identical.
    fn default() -> Self {
        Self {
            adventitious_rooting: 0.0,
            aerial_persistence: 0.5,
            root_gravitropism: 0.5,
            plate: 0.0,
            count: 6.5,
            buttress: 1.0,
            exposure: 0.5,
            reach: 7.0,
            sinuosity: 0.35,
            forking: 0.6,
        }
    }
}
