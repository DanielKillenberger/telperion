//! Multi-tree forest placement, tier classification, and shared-pass rendering.
mod arena;
mod batch;
mod gpu_table;
mod hero_pool;
mod pack_cache;
mod passes;
mod placement;
mod renderer;
mod shadow_pack;
mod tier;
mod tree;

pub use placement::TreePlacement;
pub use renderer::{ForestMemory, ForestRenderer, ForestStats};
pub use tier::{ForestTier, TierPolicy};
