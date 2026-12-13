//! Surface roots, flare ridges, and buttress side table (`Tree::roots`).
//! Kept outside `Tree::nodes` so clump, stem, flare, and foliage readers are unaffected.
use crate::math::Vec3;

/// One ring station along a surface root run.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RootSample {
    /// Ring centre in tree-local Y-up metres.
    pub position: Vec3,
    /// Vertical half-height `b` in metres (stored as the curve point's radius;
    /// root-flagged ring emitters recover half-width `a` from `(b, y)`).
    pub radius: f64,
    /// Cumulative arc-length distance along the wood from the trunk collar (metres).
    pub along: f64,
}

impl RootSample {
    pub fn is_finite(&self) -> bool {
        self.position.is_finite()
            && self.radius.is_finite()
            && self.radius > 0.0
            && self.along.is_finite()
            && self.along >= 0.0
    }
}

/// One swept lateral or forked root run.
#[derive(Debug, Clone, PartialEq)]
pub struct RootRun {
    /// Parent root run index in `Tree::roots`, or `None` for a primary lateral leaving the trunk.
    pub parent: Option<u32>,
    /// Ordered ring samples from inside the trunk (or parent fork) to the buried tip.
    pub samples: Vec<RootSample>,
}

impl RootRun {
    pub fn is_valid(&self, index: usize) -> bool {
        self.samples.len() >= 2
            && self.parent.is_none_or(|p| (p as usize) < index)
            && self.samples.iter().all(RootSample::is_finite)
    }
}
