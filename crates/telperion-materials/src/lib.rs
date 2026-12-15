//! Engine-neutral Path B mathematical procedural material synthesis and canonical
//! close-up PBR shader math shared between WebGPU (`telperion-render`) and
//! Unreal Engine 5 (`telperion-ffi` + `plugins/unreal/Telperion`).

pub mod inputs;

/// Canonical WGSL shader sources owned by core.
pub mod wgsl {
    /// Shared compute bake prelude (`BakeInputs`, `SurfacePair`, `bake`).
    pub const MATERIAL_BAKE: &str = include_str!("shaders/material_bake.wgsl");
    /// 4-pass fracture-mechanics bark synthesizer.
    pub const BARK_BAKE: &str = include_str!("shaders/bark_bake.wgsl");
    /// 1024² SDF palmate/serrated leaf + venation + bullation + thickness synthesizer.
    pub const LEAF_BAKE: &str = include_str!("shaders/leaf_bake.wgsl");
    /// Pure close-up PBR shader math (POM, micro-fibre, knot swirl, displacement,
    /// dual-lobe cuticle specular, slab-refraction SSS, volumetric sky visibility).
    pub const MATERIAL_MATH: &str = include_str!("shaders/material_math.wgsl");

    /// Composed WGSL module for the 4-pass fracture bark compute bake.
    pub fn bark_bake_module() -> String {
        format!("{MATERIAL_BAKE}\n{BARK_BAKE}")
    }

    /// Composed WGSL module for the 1024² SDF leaf compute bake.
    pub fn leaf_bake_module() -> String {
        format!(
            "{}\n{LEAF_BAKE}",
            MATERIAL_BAKE.replace("z: vec4f }", "z: vec4f, profile: vec4f, margin: vec4f }")
        )
    }
}

#[cfg(any(feature = "cpu", test))]
pub mod cpu;

#[cfg(any(feature = "hlsl", test))]
pub mod hlsl;

pub use inputs::{BarkBakeInputs, LeafAnatomy, LeafBakeInputs, CANONICAL_EDGE};

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;
    use telperion_core::{pipeline::executor, presets::Preset};

    #[test]
    fn canonical_wgsl_modules_parse_and_validate() {
        for (name, src) in [
            ("material_math", wgsl::MATERIAL_MATH.to_string()),
            ("bark_bake", wgsl::bark_bake_module()),
            ("leaf_bake", wgsl::leaf_bake_module()),
        ] {
            let module = naga::front::wgsl::parse_str(&src)
                .unwrap_or_else(|e| panic!("{name}: {}", e.emit_to_string(&src)));
            naga::valid::Validator::new(
                naga::valid::ValidationFlags::all(),
                naga::valid::Capabilities::empty(),
            )
            .validate(&module)
            .unwrap_or_else(|e| panic!("{name}: {}", e.emit_to_string(&src)));
        }
    }

    #[test]
    fn ue5_material_math_ush_matches_canonical_wgsl_without_drift() {
        let generated = hlsl::transpile_material_math_hlsl().expect("naga WGSL -> HLSL failed");
        for symbol in [
            "bark_age_eval",
            "bark_coords_collar",
            "bark_micro_fibre",
            "bark_displacement_offset",
            "bark_pom_uv_ray",
            "bark_pom_refine",
            "bark_horizon_step",
            "bark_horizon_shade",
            "bark_rosette_patina",
            "bark_roughness_eval",
            "bark_ibl_ggx_weights",
            "leaf_alpha_eval",
            "leaf_pigment",
            "cuticle_glint",
            "leaf_transmittance_albedo",
            "leaf_blade_curl",
            "canopy_interior_bounce",
            "leaf_scatter",
            "volumetric_sky_occlusion",
        ] {
            assert!(
                generated.contains(symbol),
                "generated HLSL missing canonical function `{symbol}`"
            );
        }
        let repo_root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap();
        let ush_path = repo_root.join(hlsl::UE_MATERIAL_MATH_USH_RELPATH);
        let checked_in = std::fs::read_to_string(&ush_path).unwrap_or_else(|e| {
            panic!(
                "missing checked-in {}: {e}. Run `cargo run -p telperion-materials --features hlsl --example emit_ue_ush`",
                ush_path.display()
            )
        });
        assert_eq!(
            checked_in, generated,
            "DRIFT DETECTED: {} diverged from canonical crates/telperion-materials/src/shaders/material_math.wgsl! Regenerate with `cargo run -p telperion-materials --features hlsl --example emit_ue_ush`.",
            hlsl::UE_MATERIAL_MATH_USH_RELPATH
        );
    }

    #[test]
    fn cpu_bark_bake_is_deterministic_periodic_and_preserves_relief() {
        let oak = Preset::from_id("oregon-white-oak").unwrap().parameters();
        let inputs = BarkBakeInputs::from_material(&oak.material);
        let a = cpu::bake_bark_maps(&inputs, 128, true);
        let b = cpu::bake_bark_maps(&inputs, 128, true);
        assert_eq!(a.param_hash, b.param_hash);
        assert_eq!(a.atlas_a, b.atlas_a);
        assert_eq!(a.atlas_b, b.atlas_b);
        assert_eq!(a.mip_count, 8);
        let mip0_a = a.mip_a(0).unwrap();
        let normal_energy: usize = mip0_a
            .chunks_exact(4)
            .map(|p| p[0].abs_diff(128) as usize + p[1].abs_diff(128) as usize)
            .sum();
        assert!(
            normal_energy > 128 * 128 * 10,
            "oak bark mip0 normal relief too flat: {normal_energy}"
        );
        // 2x2 and 1x1 mips must settle normals flat (128, 128).
        let mip_last = a.mip_a(a.mip_count - 1).unwrap();
        assert_eq!(&mip_last[0..2], &[128, 128]);
    }

    #[test]
    fn cpu_leaf_bake_resolves_maple_7_rays_oak_5_lobes_and_opaque_spruce() {
        for (preset_id, expected_islands, sweep_mode) in [
            ("japanese-maple", 7usize, 0usize),
            ("oregon-white-oak", 5usize, 1usize),
            ("norway-spruce", 1usize, 0usize),
        ] {
            let f = Preset::from_id(preset_id).unwrap().parameters();
            let elem = executor::element(f.element).unwrap();
            let inputs = LeafBakeInputs::from_material_and_element(&f.material, &elem).unwrap();
            let maps = cpu::bake_leaf_maps(&inputs, 512, true);
            assert_eq!(maps.mip_count, 10);
            let mip0_b = maps.mip_b(0).unwrap();
            let sample_margin = |ux: f32, uy: f32| -> bool {
                let x = ((ux * 512.0) as usize).min(511);
                let y = ((uy * 512.0) as usize).min(511);
                mip0_b[(y * 512 + x) * 4 + 2] > 128
            };
            let bits: Vec<bool> = (0..64)
                .map(|i| {
                    if sweep_mode == 0 {
                        let index = ((i as f32 * 12.0 / 63.0) - 6.0) * 0.5;
                        let angle = index * 0.47;
                        let radius = 0.67 - 0.032 * index * index;
                        sample_margin(
                            0.085 + radius * angle.cos(),
                            0.5 + radius * angle.sin() / 1.22,
                        )
                    } else {
                        sample_margin((i as f32 + 0.5) / 64.0, 0.735)
                    }
                })
                .collect();
            let islands = usize::from(bits[0]) + bits.windows(2).filter(|w| !w[0] && w[1]).count();
            assert_eq!(
                islands, expected_islands,
                "{preset_id} SDF island count mismatch (got {islands}, expected {expected_islands})"
            );
        }
    }
}
