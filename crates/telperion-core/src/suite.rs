//! Tests of the stages' implementation. They name the crate as its consumers do
//! (`telperion_core::...`), through the stage contracts, which under `cfg(test)`
//! carry the whole stage; they compile only into the crate's own test binary.
//! Helpers the tests share are one module each.
#[path = "suite/establish.rs"]
mod establish;
#[path = "suite/fern_frond_tests.rs"]
mod fern_frond_tests;
#[path = "suite/fern_habit_tests.rs"]
mod fern_habit_tests;
#[path = "suite/field.rs"]
mod field;
#[path = "suite/field_fronds.rs"]
mod field_fronds;
#[path = "suite/field_plan.rs"]
mod field_plan;
#[path = "suite/field_still.rs"]
mod field_still;
#[path = "suite/flowers.rs"]
mod flowers;
#[path = "suite/foliage.rs"]
mod foliage;
#[path = "suite/foliage_reference.rs"]
mod foliage_reference;
#[path = "suite/frond_contact.rs"]
mod frond_contact;
#[path = "suite/generation_limits.rs"]
mod generation_limits;
#[path = "suite/geometry_benchmark.rs"]
mod geometry_benchmark;
#[path = "suite/joined_frond_tests.rs"]
mod joined_frond_tests;
#[path = "suite/leaf_base_lattice.rs"]
mod leaf_base_lattice;
#[path = "suite/leaf_bases.rs"]
mod leaf_bases;
#[path = "suite/limb_clumping.rs"]
mod limb_clumping;
#[path = "suite/mesh.rs"]
mod mesh;
#[path = "suite/organs.rs"]
mod organs;
#[path = "suite/packed_leaf.rs"]
mod packed_leaf;
#[path = "suite/palmate_frond_tests.rs"]
mod palmate_frond_tests;
#[path = "suite/rachis.rs"]
mod rachis;
#[path = "suite/rosette.rs"]
mod rosette;
#[path = "suite/skirt.rs"]
mod skirt;
#[path = "suite/species.rs"]
mod species;
#[path = "suite/species_metrics.rs"]
mod species_metrics;
#[path = "suite/stem_fibre_tests.rs"]
mod stem_fibre_tests;
#[path = "suite/surface.rs"]
mod surface;
#[path = "suite/surface_attachments.rs"]
mod surface_attachments;
#[path = "suite/surface_collapse.rs"]
mod surface_collapse;
#[path = "suite/surface_reference.rs"]
mod surface_reference;
#[path = "suite/sweep.rs"]
mod sweep;
#[path = "suite/twig_extent.rs"]
mod twig_extent;
