//! Multi-tree forest placement, tier classification, and shared-pass rendering.
pub(crate) mod arena;
mod batch;
mod carving;
mod contact;
#[cfg(all(test, not(target_arch = "wasm32")))]
mod cost_tests;
mod csm;
mod curve_arena;
#[cfg(test)]
mod far_cover;
mod felling;
mod foliage_select;
mod gpu_table;
mod hero_detail;
mod hero_pool;
pub mod landscape;
mod near_pack;
mod near_wind;
#[cfg(any(test, target_arch = "wasm32"))]
pub(crate) mod pace;
mod pack_cache;
mod passes;
mod placement;
mod post;
mod reflection;
mod renderer;
mod shadow_pack;
mod sky;
mod slot_edge;
mod streaming;
#[cfg(test)]
mod tally;
mod terrain;
mod tier;
mod tree;
mod undergrowth;
mod wind_pool;
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
pub(crate) mod wire;

pub use felling::{
    FellCut, FellSphere, FellState, FellingSummary, GroundHeight, TreeFell, TreePick,
    DEFAULT_CUT_HEIGHT_M,
};
pub use hero_pool::HeroMesh;
pub use near_wind::NearWindSolvers;
pub use placement::TreePlacement;
pub use renderer::{ForestMemory, ForestRenderer, ForestStats};
pub use terrain::TerrainMesh;
pub use tier::{ForestTier, TierPolicy};
pub use undergrowth::{UndergrowthData, UndergrowthInstance};
