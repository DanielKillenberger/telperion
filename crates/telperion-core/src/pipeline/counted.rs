//! The leaf a grower counts, and what it covers.
use super::{
    foliage::{self, CanopyParams, ElementParams},
    grow::{build_composite_spray, Traits},
};
use crate::Result;
use std::{
    collections::VecDeque,
    sync::{Mutex, PoisonError},
};

/// The leaf or needle shoot a grower counts: whole, without the blades a flush
/// adds, and meshed alike in every tree, so that how finely a leaf is drawn
/// changes no tree.
#[derive(Clone, Copy, PartialEq)]
pub(super) struct Counted {
    leaf: ElementParams,
    canopy: CanopyParams,
    traits: Traits,
    /// The leaflets of a leaf the canopy groups, on a shoot of `target` area.
    leaflets: Option<usize>,
    target: f64,
    grouping: Option<f64>,
}

/// How many species are remembered. One more is measured again when it returns.
const KEPT: usize = 64;

impl Counted {
    pub(super) fn new(
        leaf: ElementParams,
        canopy: CanopyParams,
        traits: Traits,
        leaflets: Option<usize>,
        (target, grouping): (f64, Option<f64>),
    ) -> Self {
        Self {
            leaf: ElementParams {
                axial_segments: 12,
                cross_segments: 4,
                ..leaf
            },
            canopy,
            traits,
            leaflets,
            target,
            grouping,
        }
    }

    /// `foliage::cover` of it. The trees of a species share one shoot, so it is
    /// built and looked at once for all of them.
    pub(super) fn cover(self) -> Result<f64> {
        static SEEN: Mutex<VecDeque<(Counted, f64)>> = Mutex::new(VecDeque::new());
        let seen = || SEEN.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(&(_, cover)) = seen().iter().find(|(other, _)| *other == self) {
            return Ok(cover);
        }
        let cover = foliage::cover(&self.build()?);
        let mut seen = seen();
        if seen.len() == KEPT {
            seen.pop_front();
        }
        seen.push_back((self, cover));
        Ok(cover)
    }

    fn build(&self) -> Result<foliage::Element> {
        let mut leaf = foliage::build_element(self.leaf)?;
        if let Some(count) = self.leaflets {
            leaf = foliage::compound(leaf, &self.leaf, &self.canopy, count)?;
        }
        let (traits, canopy) = (&self.traits, &self.canopy);
        let (shoot, _) =
            build_composite_spray(leaf, self.target, traits, &self.leaf, canopy, self.grouping)?;
        Ok(shoot)
    }
}
