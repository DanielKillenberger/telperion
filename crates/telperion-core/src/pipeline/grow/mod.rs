//! Closed-loop carbon, hydraulic, and mechanical tree grower (`fn-384` Rung 2B).
#![allow(dead_code)]

/// Whether a growing tree can be cut in this build. What follows a cut asks
/// this first, so a build without cuts keeps none of it. The tests have it always.
pub(crate) const CUTS: bool = cfg!(any(test, feature = "cuts"));

pub(crate) mod arena;
pub(crate) mod autumn;
mod bloom_light;
mod bough;
mod budburst;
#[allow(unused_imports)]
pub(crate) mod carry;
mod competition;
pub use competition::{CrownSummary, ExternalCanopy};
pub(crate) mod convert;
mod damage;
mod dead;
#[cfg(all(test, feature = "geometry"))]
mod dead_tests;
pub use damage::CutOutcome;
mod deficit;
pub(crate) mod engine;
pub(crate) mod foliage_pack;
mod lean_year;
pub(crate) mod light;
mod limb_account;
mod limb_ends;
mod mechanics;
mod pass2;
mod prickles;
mod propose;
mod rest;
#[allow(unused_imports)]
pub(crate) use rest::Small;
#[cfg(all(feature = "geometry", any(test, feature = "cuts")))]
pub(crate) use rings::Outline;
pub(crate) mod rings;
pub(crate) mod rng;
pub(crate) mod sag;
mod setting;
#[cfg(any(test, feature = "geometry"))]
pub(crate) use setting::Setting;
mod shoot;
mod shorn;
mod sinks;
mod solid;
pub use solid::{Occluder, Solid};
mod solver;
#[cfg(feature = "geometry")]
pub(crate) mod spray;
#[cfg(feature = "geometry")]
mod spray_lod;
#[cfg(feature = "geometry")]
mod spray_sparse;
pub(crate) mod stance;
mod storage;
mod strength;
mod thorn;
mod trait_curves;
mod traits;
mod traits_form;
mod traits_roots;
mod traits_wood;
pub(crate) mod trim;
mod twig_steer;
pub(crate) mod twigs;
pub(crate) mod unfolded;
mod whole;
mod wood;
mod wood_buds;

#[cfg(all(test, feature = "geometry"))]
mod cut_tests;
#[cfg(all(test, feature = "geometry"))]
mod cut_twig_tests;
#[cfg(all(test, feature = "geometry"))]
mod cut_years_tests;
#[cfg(all(test, feature = "geometry"))]
mod environment_tests;
#[cfg(all(test, feature = "geometry"))]
mod spray_lod_tests;
#[cfg(all(test, feature = "geometry"))]
mod spray_sparse_tests;
#[cfg(all(test, feature = "geometry"))]
mod stub_leaf_tests;
#[cfg(test)]
mod tests;
#[cfg(all(test, feature = "geometry"))]
mod uncapped_tests;

#[cfg(test)]
pub(crate) use budburst::opening;
#[cfg(feature = "geometry")]
pub(crate) use budburst::{dated, flowered};
pub(crate) use budburst::{flowers, remember, springs};
#[cfg(feature = "geometry")]
pub(crate) use convert::flowering_share;
#[cfg(feature = "geometry")]
pub(crate) use convert::tree_from_parts_with_env;
pub(crate) use convert::{grow, tree_with_owners, SeasonPose};
#[allow(unused_imports)]
pub(crate) use engine::{grow_closed_loop, GrownTree, GrowthSession};
#[cfg(feature = "geometry")]
pub(crate) use foliage_pack::place_carried_sprays;
#[allow(unused_imports)]
pub(crate) use foliage_pack::CarriedCrown;
pub(crate) use prickles::Prickles;
#[cfg(feature = "geometry")]
pub(crate) use prickles::FOOT as PRICKLE_FOOT;
#[cfg(feature = "geometry")]
pub(crate) use spray::{build_composite_spray, SHOOTLET_TARGET_AREA};
#[allow(unused_imports)]
pub use traits::{FormTraits, GrowthTraits, ModelConstants, RootTraits, Traits, WoodTraits};
#[cfg(feature = "geometry")]
pub(crate) use wood_buds::left_by_the_saws;
pub(crate) use wood_buds::{go_with_the_bark, seat, Buds};

#[cfg(all(test, feature = "geometry"))]
mod attachment_tests;
#[cfg(all(test, feature = "geometry"))]
mod twig_shape_tests;

#[cfg(test)]
mod across_seed_diversity_tests;
#[cfg(test)]
mod basitony_tests;
#[cfg(test)]
mod bloom_light_tests;
#[cfg(test)]
mod crown_tests;
#[cfg(test)]
mod leaf_shares_tests;
#[cfg(test)]
mod lean_year_tests;
#[cfg(test)]
mod limb_account_tests;
#[cfg(all(test, feature = "geometry"))]
mod opposite_attachment_tests;
#[cfg(test)]
mod parenchyma_tests;
#[cfg(all(test, feature = "geometry"))]
mod rings_tests;
#[cfg(test)]
mod side_light_tests;
#[cfg(all(test, feature = "geometry"))]
mod sky_visibility_tests;
#[cfg(all(test, feature = "geometry"))]
mod stand_tests;
#[cfg(all(test, feature = "geometry"))]
mod stool_tests;
#[cfg(test)]
mod subshrub_tests;
#[cfg(test)]
mod umbellate_tests;
#[cfg(test)]
mod young_tree_tests;
