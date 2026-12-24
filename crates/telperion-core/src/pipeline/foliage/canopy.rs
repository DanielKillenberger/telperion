//! The canopy's value table and the twig layer's spacing, shared by the leaf
//! plan, the station preparation and the placement itself. No placement code
//! lives here, so the plan can be built with the placement compiled out.
mod params;
use super::{range, rosette};
use crate::{catalogue::Site, envelope::Envelope, tree::Tree, Error, Result};
pub use params::CanopyParams;

/// The golden angle in radians, which leaves with no phyllotaxis row turn by.
pub(super) const GOLDEN_TURN: f64 = 2.399_963_23;

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "json", derive(serde::Serialize, serde::Deserialize))]
pub struct TwigPlacement {
    /// Metres between the leaf stations along a twig, copied from the twig
    /// layer's own internode length. Raising it spaces the leaves further
    /// apart along the shoot.
    pub internode_length: f64,
    /// How many leaf stations sit at each of those joints, spread around
    /// the shoot. Raising it crowds more leaves onto each joint.
    pub stations_per_internode: u32,
    /// Radians each joint is turned from the one before it: the species' own
    /// phyllotaxis, the angle every shoot of a grown tree turns by.
    pub turn: f64,
}
impl Default for TwigPlacement {
    fn default() -> Self {
        Self {
            internode_length: 0.02,
            stations_per_internode: 1,
            turn: GOLDEN_TURN,
        }
    }
}
impl TwigPlacement {
    /// The rows a family's own twig table states, resolved: what a caller
    /// clothing that family hands `place`, and what the prediction counts by.
    pub(crate) fn of(family: &crate::presets::Family) -> Result<Self> {
        let twig = family.skeleton.twigs.resolved()?.twig;
        Ok(Self {
            internode_length: twig.internode_length,
            stations_per_internode: twig.stations_per_internode,
            turn: family.traits.form.phyllotaxis_rad,
        })
    }
}

/// Every row on its rail, each refused by its own name, and the tree and
/// shell they are read against.
pub(super) fn validate(
    tree: &Tree,
    envelope: Envelope,
    p: CanopyParams,
    twig: Option<TwigPlacement>,
) -> Result<()> {
    tree.validate_solved()?;
    envelope.validate()?;
    rows(p, twig)
}

/// Every row on its rail, each refused by its own name, with no tree to read
/// them against.
pub(crate) fn rows(p: CanopyParams, twig: Option<TwigPlacement>) -> Result<()> {
    crate::catalogue::check(CanopyParams::CHECKS, &p, Site::Canopy)?;
    crate::catalogue::check(CanopyParams::CHECKS, &p, Site::Clumping)?;
    rosette::validate(&p)?;
    if let Some(t) = twig {
        range(t.internode_length, 1e-6, 1e6, "twig internode")?;
        if !(1..=64).contains(&t.stations_per_internode) {
            return Err(Error::InvalidInput("twig stations"));
        }
    }
    Ok(())
}

#[cfg(all(test, feature = "geometry"))]
mod row_tests;
