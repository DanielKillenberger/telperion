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

/// Collar geometry of a primary lateral root at the trunk wall (`parent == None`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RootCollar {
    /// Horizontal exit azimuth in radians (`cos` along +X, `sin` along +Z).
    pub azimuth: f64,
    /// Continuous presence in `[0, 1]` (`clamp(count - k, 0, 1)`).
    pub presence: f64,
    /// Collar horizontal half-width `a_k` in metres.
    pub width_a: f64,
    /// Collar vertical half-height `b_k` in metres.
    pub height_b: f64,
    /// Grown primary lateral reach beyond the collar, in metres.
    pub reach: f64,
    /// Structural wood collar radius `r_wood` (metres) used to size `width_a` and `height_b`
    /// (`== r0` when `storage_parenchyma == 0.0`).
    pub wood_radius: f64,
}

impl RootCollar {
    pub fn is_finite(&self) -> bool {
        self.azimuth.is_finite()
            && self.presence.is_finite()
            && (0.0..=1.0).contains(&self.presence)
            && self.width_a.is_finite()
            && self.width_a > 0.0
            && self.height_b.is_finite()
            && self.height_b > 0.0
            && self.reach.is_finite()
            && self.reach >= 0.0
            && self.wood_radius.is_finite()
            && self.wood_radius > 0.0
    }
}

/// One swept lateral or forked root run.
#[derive(Debug, Clone, PartialEq)]
pub struct RootRun {
    /// Parent root run index in `Tree::roots`, or `None` for a primary lateral leaving the trunk.
    pub parent: Option<u32>,
    /// Primary lateral collar dimensions at the trunk wall (`Some` when `parent.is_none()`).
    pub collar: Option<RootCollar>,
    /// Ordered ring samples from inside the trunk (or parent fork) to the buried tip.
    pub samples: Vec<RootSample>,
}

impl RootRun {
    pub fn is_valid(&self, index: usize) -> bool {
        self.samples.len() >= 2
            && self.parent.is_none_or(|p| (p as usize) < index)
            && self.collar.is_none_or(|c| c.is_finite())
            && self.samples.iter().all(RootSample::is_finite)
    }
}
