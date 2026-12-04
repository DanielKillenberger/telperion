//! Closed-loop carbon, hydraulic, and mechanical tree grower (`fn-384` Rung 2B).
#![allow(dead_code)]

pub(crate) mod arena;
mod deficit;
pub(crate) mod engine;
pub(crate) mod light;
mod mechanics;
mod pass2;
mod propose;
pub(crate) mod rng;
pub(crate) mod sag;
mod sinks;
mod solver;
mod trait_curves;
mod traits;
mod traits_form;
mod traits_wood;

#[cfg(test)]
mod tests;

#[allow(unused_imports)]
pub(crate) use engine::{grow_closed_loop, GrownTree};
#[allow(unused_imports)]
pub use traits::{FormTraits, GrowthTraits, ModelConstants, Traits, WoodTraits};
