//! Live skeleton parameters (seed, supernatural writhe bias, leaf-station twig
//! anatomy) and stem leaf-base clothing.
mod fibre;
mod lattice;
mod leaf_bases;

use crate::catalogue::{Blend, Bounds, Dial};
use crate::{
    pipeline::bias::BiasParams, pipeline::radius::RadiusParams, pipeline::twigs::TwigParams, Result,
};

#[cfg(test)]
pub use leaf_bases::leaf_bases;
#[cfg(test)]
pub(crate) use leaf_bases::room;
pub(crate) use leaf_bases::{along, coats, polyline};
pub use leaf_bases::{clothe, LeafBase, MAX_LEAF_BASES};

crate::catalogue::rows! {
    #[derive(Debug, Clone)]
    #[cfg_attr(feature = "json", derive(serde::Serialize, serde::Deserialize))]
    pub struct SkeletonParams in "/skeleton" {
        /// The specimen: every stage keys its random stream by it, so another
        /// seed draws another tree of the same family.
        pub seed: u32 = "seed" "-" Bounds::closed(0.0, 4294967295.0) => [Grow, Plan, Expand] {
            wire: 2,
            note: "Any u32 is a seed; nothing checks it.",
            blend: Blend::Kept,
            dial: Dial::Excluded("Identity: the seed names which tree is drawn, and the protocol \
                fixes it. Stepping it is not a tuning move."),
        },
        pub bias: BiasParams,
        pub twigs: TwigParams,
    }
}

impl Default for SkeletonParams {
    fn default() -> Self {
        Self {
            seed: 42,
            bias: BiasParams::default(),
            twigs: TwigParams::default(),
        }
    }
}

pub(crate) fn validate_skeleton(params: &SkeletonParams, radii: RadiusParams) -> Result<()> {
    params.bias.validate()?;
    radii.resolved()?;
    params.twigs.resolved()?;
    Ok(())
}
