//! Multi-tree forest placement, tier classification, and shared-pass rendering.
mod passes;
mod placement;
mod renderer;
mod tier;
mod tree;

pub use placement::TreePlacement;
pub use renderer::{ForestRenderer, ForestStats};
pub use tier::{ForestTier, TierPolicy};
