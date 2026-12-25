//! Multi-tree forest placement, tier classification, and shared-pass rendering.
mod arena;
mod batch;
mod carving;
mod contact;
mod csm;
mod curve_arena;
mod felling;
mod foliage_select;
mod gpu_table;
mod hero_pool;
mod hosted;
pub mod landscape;
mod near_pack;
mod pack_cache;
mod passes;
mod placement;
mod post;
mod reflection;
mod renderer;
/// The trees' sun shared with a host.
pub(crate) mod shade;
mod shadow_pack;
mod sky;
mod streaming;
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
pub use placement::TreePlacement;
pub use renderer::{ForestMemory, ForestRenderer, ForestStats};
pub use terrain::TerrainMesh;
pub use tier::{ForestTier, TierPolicy};
pub use undergrowth::{UndergrowthData, UndergrowthInstance};
