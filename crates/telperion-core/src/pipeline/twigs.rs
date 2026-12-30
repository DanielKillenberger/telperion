//! Live leaf-station twig anatomy (legacy scaffold twig-law rows retired).
use crate::catalogue::{bounded, value, Blend, Bounds, Site};
use crate::Result;

crate::catalogue::rows! {
    #[derive(Debug, Clone, Copy, PartialEq)]
    #[cfg_attr(feature = "json", derive(serde::Serialize, serde::Deserialize))]
    pub struct TwigAnatomy in "/skeleton/twigs/twig" {
        /// The leaf box's reach where foliage sits on twigs, as the thickness
        /// of the wood a leaf station is seated on, in metres; the engine
        /// sizes the grown wood itself (fn-198).
        pub diameter: f64 = "diameter" "m" Bounds::closed(1e-6, 1e6) => [Plan] {
            wire: 8,
            check: value(Site::Twig, 0, "twig diameter"),
            applies: "`canopy.shootRadius` above zero",
            label: "leaf box: twig thickness",
            note: "Sizes the leaf box where `canopy.shootRadius` is zero.",
            dial: bounded("twig_diameter", "the finished thickness of a twig, in metres",
                [0.001, 0.002]).span([0.0005, 0.0065]),
        },
        /// Metres between the joints of a shoot in the middle of a year's
        /// growth, where its leaves stand and leave their scars. Raising it
        /// spaces them further apart; short of 3 mm a shoot shows none.
        pub internode_length: f64 = "internodeLength" "m"
            Bounds::closed(1e-6, 1e6) => [Plan, Expand] {
            wire: 9,
            check: value(Site::Twig, 1, "twig internodeLength"),
            applies: "a crown of fronds (`rosetteFronds` above zero), and the shoots of a broadleaf",
            note: "The spacing of leaf stations; the canopy check bounds it again at [1e-6, \
                1e6] (`twig internode`).",
            dial: bounded("twig_internode_length", "metres between the joints of a \
                shoot, where its leaves stand", [0.015, 0.03]).span([1e-06, 0.08875]),
        },
        /// How many leaf stations sit at each joint, each turned its own share
        /// of a full turn around the shoot. Raising it crowds more leaves onto
        /// the same joints.
        pub stations_per_internode: u32 = "stationsPerInternode" "stations"
            Bounds::closed(1.0, 32.0) => [Plan, Expand] {
            wire: 10,
            check: value(Site::Twig, 2, "twig stationsPerInternode"),
            applies: "a crown of fronds (`rosetteFronds` above zero)",
            note: "Conflicting bounds: the canopy check admits 1 to 64 (`twig stations`), and \
                this check's 1 to 32 answers first. With `/traits/form/phyllotaxisRad` it \
                sets the phyllotaxis.",
            blend: Blend::Count,
            dial: bounded("twig_stations_per_internode", "leaf stations at each joint, spread \
                around the shoot", [1.0, 2.0]).span([1.0, 4.0]),
        },
    }
}

impl Default for TwigAnatomy {
    fn default() -> Self {
        Self {
            diameter: 0.005,
            internode_length: 0.02,
            stations_per_internode: 1,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
#[cfg_attr(feature = "json", derive(serde::Serialize, serde::Deserialize))]
pub struct TwigParams {
    pub twig: TwigAnatomy,
}

impl TwigParams {
    pub fn resolved(self) -> Result<Self> {
        crate::catalogue::check(TwigAnatomy::CHECKS, &self.twig, Site::Twig)?;
        Ok(self)
    }
}
