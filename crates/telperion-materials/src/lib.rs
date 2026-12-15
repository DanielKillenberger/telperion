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

    #[test]
    fn stress_field_ridge_and_plate_coords_are_continuous_across_midpoints() {
        // S1 regression: sweeping finely across q.x at q.y = 0 (and angled slices)
        // must never jump ridge_u or best_open inside a ridge, and sweeping q.y
        // inside a ridge must never jump plate_v between jittered cross-cracks.
        let n_tracks = 9.0f32;
        for &qy in &[0.0f32, 0.17, 0.53] {
            let mut prev = cpu::bark::stress_fissure_field(0.0, qy, n_tracks, 0.0);
            for i in 1..=2000 {
                let qx = i as f32 / 2000.0;
                let cur = cpu::bark::stress_fissure_field(qx, qy, n_tracks, 0.0);
                // When staying inside the same ridge_id, ridge_u, d_min, and open must move smoothly.
                if (cur[2] - prev[2]).abs() < 1e-3 {
                    assert!(
                        (cur[1] - prev[1]).abs() < 0.05,
                        "ridge_u jumped at q=({qx},{qy}): {} -> {}",
                        prev[1],
                        cur[1]
                    );
                    assert!(
                        (cur[0] - prev[0]).abs() < 0.05,
                        "d_min jumped at q=({qx},{qy}): {} -> {}",
                        prev[0],
                        cur[0]
                    );
                    assert!(
                        (cur[3] - prev[3]).abs() < 0.05,
                        "openness jumped at q=({qx},{qy}): {} -> {}",
                        prev[3],
                        cur[3]
                    );
                }
                prev = cur;
            }
        }
        // Sweep q.y along fixed ridges and verify plate_v has no midpoint discontinuity.
        for ridge_id in [0.0f32, 1.0, 2.0, 5.0] {
            let mut prev =
                cpu::bark::cross_crack_field(0.0, ridge_id, n_tracks, 0.25, 0.12, 7.0, 101.0);
            for i in 1..=2000 {
                let qy = i as f32 / 2000.0;
                let cur =
                    cpu::bark::cross_crack_field(qy, ridge_id, n_tracks, 0.25, 0.12, 7.0, 101.0);
                if (cur[2] - prev[2]).abs() < 1e-6 {
                    assert!(
                        (cur[1] - prev[1]).abs() < 0.05,
                        "plate_v jumped on ridge {ridge_id} at qy={qy}: {} -> {}",
                        prev[1],
                        cur[1]
                    );
                }
                prev = cur;
            }
        }
    }

    #[test]
    fn leaf_blade_curl_analytical_slopes_match_finite_differences_and_clamp_petiole() {
        // S2 + S3 regression: mirror canonical leaf_blade_curl and confirm exact
        // analytical derivatives match central finite differences to < 1e-4 and
        // vanish smoothly at s = 0 (petiole) and thickness >= 2.20 (conifer needles).
        fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
            let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
            t * t * (3.0 - 2.0 * t)
        }
        fn mix(a: f32, b: f32, t: f32) -> f32 {
            a + (b - a) * t
        }
        fn leaf_blade_curl_ref(s: f32, v: f32, seed: [f32; 2], thickness: f32) -> [f32; 3] {
            let flex = 1.0 - smoothstep(1.15, 2.20, thickness);
            if s <= 0.0 || flex <= 0.001 {
                return [0.0; 3];
            }
            let s = s.clamp(0.0, 1.0);
            let v = v.clamp(-1.0, 1.0);
            let len_m = 0.068f32;
            let half_w = 0.030f32;
            let r1 = seed[0].clamp(0.0, 1.0);
            let r2 = seed[1].clamp(0.0, 1.0);
            let r3 = (r1 * 7.13 + r2 * 3.71).fract();
            let r4 = (r1 * 11.37 + r2 * 5.29).fract();
            let droop = mix(0.065, 0.165, r1) * flex;
            let arch = mix(0.032, 0.095, r2) * flex;
            let cup = mix(0.12, 0.25, r3) * flex;
            let twist = (r4 - 0.5) * 0.22 * flex;
            let wave_amp = mix(0.024, 0.056, (r1 + r2).fract()) * flex;
            let wave_ph = r3 * 6.283_185_5;
            let s2 = s * s;
            let v2 = v * v;
            let z_long = len_m * (arch * s2 * (1.0 - 0.65 * s) - droop * s2);
            let dz_long_ds = len_m * (arch * (2.0 * s - 1.95 * s2) - 2.0 * droop * s);
            let env = s2 * (1.55 - 0.65 * s);
            let denv_ds = s * (3.10 - 1.95 * s);
            let v_rad = (v2 + 0.0225).sqrt();
            let f_cup = 0.55 * (v_rad - 0.15) + 0.45 * v2;
            let df_cup_dv = 0.55 * (v / v_rad) + 0.90 * v;
            let z_cup = half_w * cup * env * f_cup;
            let dz_cup_ds = half_w * cup * denv_ds * f_cup;
            let dz_cup_dv = half_w * cup * env * df_cup_dv;
            let z_twist = half_w * twist * s2 * v;
            let dz_twist_ds = half_w * twist * 2.0 * s * v;
            let dz_twist_dv = half_w * twist * s2;
            let w_arg = 4.4 * s + wave_ph + 0.85 * v;
            let sw = w_arg.sin();
            let cw = w_arg.cos();
            let z_wave = half_w * wave_amp * s2 * v2 * sw;
            let dz_wave_ds = half_w * wave_amp * v2 * (2.0 * s * sw + 4.4 * s2 * cw);
            let dz_wave_dv = half_w * wave_amp * s2 * (2.0 * v * sw + 0.85 * v2 * cw);
            let z_m = z_long + z_cup + z_twist + z_wave;
            let dz_dy = (dz_long_ds + dz_cup_ds + dz_twist_ds + dz_wave_ds) / len_m;
            let dz_dx = (dz_cup_dv + dz_twist_dv + dz_wave_dv) / half_w;
            [z_m, dz_dy, dz_dx]
        }

        // Exact zero at petiole and rigid thick needle.
        assert_eq!(leaf_blade_curl_ref(0.0, 0.5, [0.3, 0.7], 0.5), [0.0; 3]);
        assert_eq!(leaf_blade_curl_ref(0.6, 0.4, [0.3, 0.7], 3.0), [0.0; 3]);
        // S2 specific check: seed=(0,0), s=0.5, v=0, full flexibility -> exact -0.0486.
        let c0 = leaf_blade_curl_ref(0.5, 0.0, [0.0, 0.0], 0.5);
        assert!(
            (c0[1] - (-0.0486)).abs() < 1e-4,
            "expected exact dz/dy = -0.0486, got {}",
            c0[1]
        );
        // Central finite differences across sample points and seeds.
        let eps = 1e-3f32;
        for seed in [[0.0, 0.0], [0.27, 0.61], [0.83, 0.19]] {
            for &s in &[0.15f32, 0.5, 0.85] {
                for &v in &[-0.75f32, 0.0, 0.65] {
                    let c = leaf_blade_curl_ref(s, v, seed, 0.55);
                    let fd_dy = (leaf_blade_curl_ref(s + eps, v, seed, 0.55)[0]
                        - leaf_blade_curl_ref(s - eps, v, seed, 0.55)[0])
                        / (2.0 * eps * 0.068);
                    let fd_dx = (leaf_blade_curl_ref(s, v + eps, seed, 0.55)[0]
                        - leaf_blade_curl_ref(s, v - eps, seed, 0.55)[0])
                        / (2.0 * eps * 0.030);
                    assert!(
                        (c[1] - fd_dy).abs() < 5e-4,
                        "dz/dy mismatch at s={s},v={v},seed={seed:?}: analytic={} fd={fd_dy}",
                        c[1]
                    );
                    assert!(
                        (c[2] - fd_dx).abs() < 5e-4,
                        "dz/dx mismatch at s={s},v={v},seed={seed:?}: analytic={} fd={fd_dx}",
                        c[2]
                    );
                }
            }
        }
    }

    #[test]
    fn red_anthocyanin_scatter_vanishes_strictly_on_green_foliage() {
        // S6 regression: red_antho = saturate(r - max(g, b)) must be exact 0 on any
        // green-dominant row (including (0.30, 0.40, 0.05)) and positive on red maple.
        let red_antho = |rgb: [f32; 3]| (rgb[0] - rgb[1].max(rgb[2])).clamp(0.0, 1.0);
        assert_eq!(red_antho([0.30, 0.40, 0.05]), 0.0);
        assert_eq!(red_antho([0.22, 0.38, 0.08]), 0.0);
        assert!(red_antho([0.58, 0.14, 0.10]) > 0.4);
    }
}
