//! Multi-tree forest placement, tier classification, and shared-pass rendering.
mod arena;
mod batch;
mod csm;
mod gpu_table;
mod hero_pool;
pub mod landscape;
mod near_pack;
mod pack_cache;
mod passes;
mod placement;
mod post;
mod reflection;
mod renderer;
mod shadow_pack;
mod sky;
mod terrain;
mod tier;
mod tree;
mod undergrowth;

pub use placement::TreePlacement;
pub use renderer::{ForestMemory, ForestRenderer, ForestStats};
pub use terrain::TerrainMesh;
pub use tier::{ForestTier, TierPolicy};
pub use undergrowth::{UndergrowthData, UndergrowthInstance};
