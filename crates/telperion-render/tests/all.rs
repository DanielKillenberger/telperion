//! Every test of this crate that stands outside it, in one program: linking one
//! for each file took most of the time these tests had on GitHub.
#[path = "common/bole.rs"]
mod bole;
mod common;
#[path = "../../telperion-core/tests/shoot_controls/mod.rs"]
mod controls;
#[path = "common/face.rs"]
mod face;
#[path = "common/olive.rs"]
mod olive;
#[path = "common/ramp.rs"]
mod ramp;
#[path = "common/resolution.rs"]
mod resolution;
#[path = "common/trunk.rs"]
mod trunk;

mod axillary_gallery;
mod backlit_season;
mod bark_depth;
mod bark_detail;
mod bark_displacement;
mod bark_distance;
mod bark_evidence;
mod bark_marks;
mod bark_moss;
mod bark_occlusion;
mod bark_parallax;
mod bark_plates;
mod bark_relief;
mod bark_resolution;
mod bark_score;
mod bark_structure_colour;
mod bark_sweep_evidence;
mod basitony_multistem_gallery;
mod blade_colour;
mod bloom_form;
mod bloom_light;
mod cambial_parenchyma_gallery;
mod canopy_light;
mod canopy_terms;
mod colour_cavity;
mod concurrent_request;
mod conformance;
mod conifer_sweep;
mod curve;
mod cut_rings;
mod element_steps;
mod environment;
mod evergreen;
mod forest;
mod forest_continuity;
mod grain;
mod headless;
mod headless_family;
mod height_bark;
mod inside_of_wood;
mod inspect;
mod leaf_detail;
mod leaf_felt;
mod leaf_hinge;
mod leaf_mirrors;
mod leaf_points;
mod leaf_tip;
mod leaf_tone;
mod leaf_whole;
mod lobe_shade;
mod look;
mod mature_bark;
mod neutral_light;
mod opposite_attachment_gallery;
mod organ_coverage;
mod organic_cambial_fluting_gallery;
mod path_b_parity;
mod person_frame;
mod petal_white;
mod prefix_lod;
mod prickles;
mod rim_at_distance;
mod rosemary;
mod shadow;
mod shoot_colour;
mod shot;
mod smooth_bark;
mod smooth_means;
mod socket_cavity;
mod submit;
mod sun_cache;
mod thinning;
mod timing;
mod transmission;
mod trunk_carving;
mod twig_coverage;
mod umbellate_crown_release_gallery;
mod volumetric_sky;
mod walk;
mod wind_motion;

/// A file nobody names here is never built, and its tests never run.
#[test]
fn every_file_of_tests_is_named_here() {
    let here = include_str!("all.rs");
    let files = std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/tests")).unwrap();
    for file in files.map(|file| file.unwrap().path()) {
        let name = file.file_stem().unwrap().to_str().unwrap();
        if file.extension().is_some_and(|kind| kind == "rs") && name != "all" {
            assert!(here.contains(&format!("\nmod {name};\n")), "{name}.rs");
        }
    }
}
