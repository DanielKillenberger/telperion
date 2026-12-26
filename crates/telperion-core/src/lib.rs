//! Renderer-independent tree generation. Coordinates and lengths are metres, Y is up.
// Without the geometry feature, helpers only leaf placement and the wood
// sweep call still compile, unused.
#![cfg_attr(not(feature = "geometry"), allow(dead_code))]
pub mod catalogue;
mod family;
pub use family::Family;

pub mod blend;
pub mod capability;
#[cfg(feature = "geometry")]
pub mod colliders;
pub mod envelope;
pub mod material;
pub mod math;
pub mod memory;
#[cfg(feature = "geometry")]
pub mod mesh;
pub mod motion;
pub mod noise;
#[cfg(feature = "json")]
pub mod params;
pub mod pipeline;
pub use pipeline::grow::{CrownSummary, CutOutcome, ExternalCanopy, Occluder, Solid};
/// Environment solids, occluders, and botanical cuts (`Cut = Solid`) for `GrowthSession`.
pub mod environment {
    pub use crate::pipeline::grow::{CrownSummary, CutOutcome, ExternalCanopy, Occluder, Solid};
    /// A convex cut region applied to `GrowthSession::cut` for pruning and felling regrowth.
    pub type Cut = Solid;
}
pub use pipeline::Detail;
// The stages' data contracts, at the paths consumers name them by.
#[cfg(all(test, feature = "geometry"))]
pub use pipeline::contract::footprint;
#[cfg(feature = "geometry")]
pub use pipeline::contract::steps;
pub use pipeline::contract::{bias, branching, field, foliage, radius, surface, twigs};
// The crate's own tests name it as its consumers do.
#[cfg(test)]
extern crate self as telperion_core;
pub mod presets;
pub mod ranges;
pub mod rng;
pub mod supernatural;
pub(crate) mod support;
pub mod tree;
#[cfg(feature = "geometry")]
pub mod wind;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    InvalidInput(&'static str),
    InvalidValue {
        field: &'static str,
        value: String,
    },
    ResourceLimit(&'static str),
    /// A store the machine did not give the memory it needs, refused as
    /// it is reserved: which store and the bytes it asked for (fn-369).
    Memory {
        store: &'static str,
        needed: u64,
    },
}
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidValue { field, value } => write!(f, "invalid input: {field} = {value}"),
            Self::InvalidInput(message) => write!(f, "invalid input: {message}"),
            Self::ResourceLimit(message) => write!(f, "resource limit: {message}"),
            Self::Memory { store, needed } => write!(
                f,
                "the {store} needs {needed} bytes and the machine did not give them"
            ),
        }
    }
}
impl std::error::Error for Error {}
pub type Result<T> = std::result::Result<T, Error>;

#[cfg(test)]
#[path = "../tests/shoot_controls/mod.rs"]
mod controls;
#[cfg(test)]
mod one_tree;
#[cfg(test)]
#[path = "../tests/over_seeds/mod.rs"]
mod over_seeds;
#[cfg(test)]
#[path = "../tests/pins/mod.rs"]
mod pins;
#[cfg(all(test, feature = "geometry", feature = "json"))]
mod suite;
