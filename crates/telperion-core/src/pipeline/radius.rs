//! Leaf-box trunk radius reference (legacy pipe-model rows retired).
use crate::catalogue::{tuned, value, Bounds, Site};
use crate::Result;

crate::catalogue::rows! {
    #[derive(Debug, Clone, Copy, PartialEq)]
    #[cfg_attr(feature = "json", derive(serde::Serialize, serde::Deserialize))]
    pub struct RadiusParams in "/radii" {
        /// The leaf box's reach where foliage sits on slender wood, as a
        /// trunk radius at the ground that is a share of the tree's height;
        /// the engine sizes the grown wood itself (fn-198).
        pub trunk_radius: f64 = "trunkRadius" "share of height"
            Bounds::closed(4e-6, f64::MAX) => [Plan] {
            wire: 11,
            check: value(Site::Radius, 0, "trunkRadius"),
            applies: "`canopy.shootRadius` zero",
            label: "leaf box: wood radius",
            note: "Also sizes the leaf box where `canopy.shootRadius` is above zero.",
            dial: tuned("trunk_radius", "the trunk's radius at the ground as a share of the \
                height",
                [4e-06, 0.023], [0.002, 0.004], "capped").span([0.011, 0.023])
                .cap("ceiling capped: the generator validates only a floor here (4e-6), so there \
                    is no validated ceiling to widen to; the ceiling stays at the preset span \
                    until the generator authors one"),
        },
    }
}

impl Default for RadiusParams {
    fn default() -> Self {
        Self { trunk_radius: 0.02 }
    }
}

impl RadiusParams {
    pub fn resolved(self) -> Result<Self> {
        crate::catalogue::check(Self::CHECKS, &self, Site::Radius)?;
        Ok(self)
    }
}
