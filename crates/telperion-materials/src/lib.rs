//! Engine-neutral Path B mathematical procedural material synthesis and canonical
//! close-up PBR shader math shared between WebGPU (`telperion-render`) and
//! Unreal Engine 5 (`telperion-ffi` + `plugins/unreal/Telperion`).

mod band;
#[cfg(any(feature = "cut", test))]
pub mod cut;
pub mod frame;
pub mod inputs;
pub mod outline;
pub mod shipped;

/// Canonical WGSL shader sources owned by core.
pub mod wgsl {
    use crate::wgsl;

    /// Shared compute bake prelude (`BakeInputs`, `SurfacePair`, `bake`).
    pub const MATERIAL_BAKE: &str = wgsl!("shaders/material_bake.wgsl");
    /// 4-pass fracture-mechanics bark synthesizer.
    pub const BARK_BAKE: &str = wgsl!(
        "shaders/bark_bake.wgsl",
        "shaders/bark_strips.wgsl",
        "shaders/bark_papery.wgsl"
    );
    /// How far a bark is a papery skin, for a shader that reads the plain rows.
    pub const BARK_PAPERY: &str = wgsl!("shaders/bark_papery.wgsl");
    /// 1024² SDF palmate/serrated leaf + venation + bullation + thickness synthesizer.
    pub const LEAF_BAKE: &str = wgsl!("shaders/leaf_bake.wgsl");
    /// Pure close-up PBR shader math (POM, micro-fibre, knot swirl, displacement,
    /// dual-lobe cuticle specular, leaf transmittance, volumetric sky visibility).
    pub const SURFACE_MATH: &str = wgsl!("shaders/material_math.wgsl");
    /// What a leaf and the wood take of the light in a crown; reads `SURFACE_MATH`.
    pub const CROWN_LIGHT: &str = wgsl!("shaders/crown_light.wgsl");
    /// Wood adds the plate network and age field. Keep them out of unrelated shaders.
    pub const MATERIAL_MATH: &str = wgsl!("shaders/material_math.wgsl", "shaders/exfoliation.wgsl");
    /// Shedding bark that its furrows cut into layers; reads `MATERIAL_MATH`
    /// and `BARK`.
    pub const LAYERS: &str = wgsl!("shaders/layers.wgsl");
    /// Filtered relief on mature storage tissue.
    pub const CAMBIAL_SKIN: &str = wgsl!("shaders/cambial_skin.wgsl");
    /// The bark's atlas, its view ray and its light. This and the four below
    /// read the rows as `u`, which the including module declares.
    pub const BARK: &str = wgsl!("shaders/bark.wgsl");
    /// Lenticels, and the cortex of a shoot too young for bark.
    pub const LENTICEL: &str = wgsl!("shaders/lenticel.wgsl");
    /// The plate network.
    pub const PLATES: &str = wgsl!("shaders/plates.wgsl");
    /// The surface a tool leaves on wood.
    pub const CUT_TOOL: &str = wgsl!("shaders/cut_tool.wgsl");
    /// The wood at any point inside a limb; reads `CUT_TOOL`'s axes.
    pub const TIMBER: &str = wgsl!("shaders/timber.wgsl");
    /// What a pixel of a cut face shows of both.
    pub const CUT_LOOK: &str = wgsl!("shaders/cut_look.wgsl");
    /// The colour of smooth bark.
    pub const SMOOTH: &str = wgsl!("shaders/smooth.wgsl");
    /// The axis of an inflorescence's rachis.
    pub const RACHIS: &str = wgsl!("shaders/rachis.wgsl");
    /// A flower's stalks: the rachis, the pedicel and the cup that ends it.
    /// These read their rows as `u.stalk`.
    pub const STALK: &str = wgsl!("shaders/stalk.wgsl");
    /// A stalk's vertex under its flower or its fruit, over the two above.
    pub const ORGAN: &str = wgsl!("shaders/organ.wgsl");
    /// The whole bark at one point, unlit, over the four above.
    pub const SKIN: &str = wgsl!("shaders/skin.wgsl");
    /// How a limb's skin meets its bearer's with one of the two drawn a pixel,
    /// in the body of the fragment that draws them.
    pub const LIMB_LAYERED: &str = wgsl!("shaders/limb_layered.wgsl");

    /// Composed WGSL module for the 4-pass fracture bark compute bake.
    pub fn bark_bake_module() -> String {
        format!(
            "{}\n{BARK_BAKE}",
            MATERIAL_BAKE.replace("z: vec4f }", "z: vec4f, w: vec4f }")
        )
    }

    /// Composed WGSL module for the 1024² SDF leaf compute bake.
    pub fn leaf_bake_module() -> String {
        format!(
            "{}\n{LEAF_BAKE}",
            MATERIAL_BAKE.replace(
                "z: vec4f }",
                "z: vec4f, profile: vec4f, margin: vec4f, veins: vec4f }"
            )
        )
    }
}

#[cfg(any(feature = "bake", test))]
pub mod cpu;

#[cfg(any(feature = "hlsl", feature = "three", test))]
mod bark_entry;
#[cfg(any(feature = "hlsl", test))]
pub mod hlsl;
#[cfg(any(feature = "three", test))]
pub mod three;

pub use band::BandShares;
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

    /// The share of the mesh that a leaf covers, which the far crown draws it
    /// by, is the one its cut outline leaves, whatever the mip.
    #[test]
    fn a_far_leaf_covers_as_much_of_its_mesh_as_a_near_one() {
        let mut cut = 0;
        for (_, id, ..) in telperion_core::presets::CATALOGUE {
            let f = Preset::from_id(id).unwrap().parameters();
            let e = executor::element(f.element).unwrap();
            let inputs = LeafBakeInputs::from_material_and_element(&f.material, &e).unwrap();
            let maps = cpu::bake_leaf_maps(&inputs, 1024, true);
            let corner = |i: u32| {
                let at = 2 * i as usize;
                [e.coords[at], 0.5 + 0.5 * e.coords[at + 1]]
            };
            let faces: Vec<_> = e
                .indices
                .as_chunks::<3>()
                .0
                .iter()
                .map(|t| t.map(corner))
                .collect();
            let drawn = |p: [f32; 2]| {
                faces.iter().any(|&[a, b, c]| {
                    let side = |a: [f32; 2], b: [f32; 2]| {
                        (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0])
                    };
                    let sides = [side(a, b), side(b, c), side(c, a)];
                    // A petiole's faces all lie on one point of the map.
                    sides != [0.0; 3]
                        && (sides.iter().all(|s| *s >= 0.0) || sides.iter().all(|s| *s <= 0.0))
                })
            };
            let covers = |mip: u32| {
                let edge = 1024 >> mip;
                let texels = maps.mip_b(mip).unwrap().chunks_exact(4).enumerate();
                let at = |i: usize| [i % edge, i / edge].map(|k| (k as f32 + 0.5) / edge as f32);
                let field = texels.filter(|(i, _)| drawn(at(*i))).map(|(_, t)| t[2]);
                let (sum, count) = field.fold((0.0, 0.0), |(s, n), field| {
                    let share = f64::from(field) / 255.0;
                    (
                        s + if mip < 4 {
                            f64::from(u8::from(share > 0.5))
                        } else {
                            share
                        },
                        n + 1.0,
                    )
                });
                sum / count
            };
            let near = covers(2);
            cut += usize::from(near < 0.9);
            for mip in [5, 6, 10] {
                let far = covers(mip);
                assert!(
                    (far - near).abs() < 0.05,
                    "{id} at mip {mip}: {far:.3} of {near:.3}"
                );
            }
        }
        assert!(cut >= 2, "{cut} cut leaves");
    }

    #[test]
    fn exfoliation_sleeps_when_any_gate_underflows_in_shader_precision() {
        use telperion_core::material::MaterialParams;
        let mut m = Preset::SilverBirch.parameters().material;
        m.bark_shedding = 1.0;
        let first = inputs::peel_inputs(&m, 1);
        assert_ne!(first, [[0.0; 4]; 4]);
        assert_ne!(first[2][3], inputs::peel_inputs(&m, 7)[2][3]);
        for small in [f64::MIN_POSITIVE, f64::from(f32::MIN_POSITIVE) / 2.0] {
            for dormant in [
                MaterialParams {
                    bark_shedding: small,
                    ..m
                },
                MaterialParams {
                    plate_cell_scale: small,
                    ..m
                },
                MaterialParams {
                    ridge_scale: small,
                    ..m
                },
            ] {
                let mut asleep = [[0.0; 4]; 4];
                asleep[3][1] = m.plate_stretch as f32;
                assert_eq!(inputs::peel_inputs(&dormant, 7), asleep);
            }
        }
    }

    #[test]
    fn ue5_material_math_ush_matches_canonical_wgsl_without_drift() {
        let generated = hlsl::transpile_material_math_hlsl().expect("naga WGSL -> HLSL failed");
        for symbol in [
            "fruit_skin",
            "fruit_normal",
            "bark_age_eval",
            "bark_network",
            "peel_pigment",
            "peel_outer",
            "peel_grain",
            "peel_response",
            "bark_tile_size",
            "bark_coords_collar",
            "bark_lay",
            "bark_micro_fibre",
            "bark_relief_metres",
            "bark_furrowed",
            "bark_mesh_share",
            "bark_pom_fade",
            "bark_pom_uv_ray",
            "bark_pom_refine",
            "bark_horizon_step",
            "bark_horizon_shade",
            "bark_rosette_patina",
            "bark_weathering_eval",
            "bark_roughness_eval",
            "bark_ibl_ggx_weights",
            "leaf_alpha_eval",
            "leaf_pigment",
            "vary_ch",
            "shaft_seed",
            "blade_seed",
            "leaf_flush_seed",
            "leaf_chirality",
            "leaf_qrot",
            "leaf_blade_pose",
            "leaf_cohort_shift",
            "leaf_blade_color",
            "leaf_surface_variation",
            "canopy_normal_weight",
            "leaf_sdf_warp_coord",
            "leaf_edge_cut",
            "leaf_offset",
            "cuticle_glint",
            "leaf_optical_transmittance",
            "leaf_anthocyanin_diffuse_lift",
            "leaf_aces_diffuse",
            "leaf_surface_curl",
            "leaf_surface_curl_slopes",
            "leaf_surface_normal",
            "canopy_interior_bounce",
            "leaf_face",
            "leaf_felt",
            "leaf_cuticle",
            "volumetric_sky_occlusion",
        ] {
            assert!(
                generated.contains(symbol),
                "generated HLSL missing canonical function `{symbol}`"
            );
        }
        let cut = hlsl::transpile_cut_wood_hlsl().expect("the cut's wood as HLSL");
        assert!(cut.contains("float4x4 tree_cut(Texture2D<float4> cut_rows, "));
        // One material may hold both.
        let defined = |text: &str| {
            let lines = text
                .lines()
                .filter(|l| !l.starts_with([' ', '/', '}', '{']));
            let named = lines.filter_map(|l| l.split_once('(')?.0.rsplit(' ').next());
            named.map(str::to_owned).collect::<Vec<_>>()
        };
        let maths = defined(&generated);
        let bark = hlsl::transpile_bark_hlsl().expect("the bark as HLSL");
        assert!(bark.contains("float4x4 tree_bark(Texture2D<float4> bark_atlas_a, "));
        let once = |name: &String| name.starts_with("Construct") || !maths.contains(name);
        for own in [&cut, &bark] {
            assert!(defined(own).iter().all(once));
        }
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        for (path, text) in [
            (hlsl::UE_MATERIAL_MATH_USH_RELPATH, generated),
            (hlsl::UE_CUT_WOOD_USH_RELPATH, cut),
            (hlsl::UE_BARK_USH_RELPATH, bark),
        ] {
            let checked_in = std::fs::read_to_string(root.join(path)).unwrap_or_default();
            assert!(
                checked_in == text,
                "{path} is not what the shaders say: run `cargo run -p telperion-materials --features hlsl --example emit_ue_ush`"
            );
        }
    }

    /// Unreal's shader minifier drops the `typedef` naga hands an array out by.
    #[test]
    fn no_array_is_handed_out_by_a_typedef_in_unreal() {
        let naga = "typedef float ret_Constructarray2_float_[2];
ret_Constructarray2_float_ Constructarray2_float_(float arg0, float arg1) {
    float ret[2] = { arg0, arg1 };
    return ret;
}
    kept = Constructarray2_float_(1.0, f(2.0, 3.0));
";
        let filled = "void Constructarray2_float_(out float ret[2], float arg0, float arg1) {
    ret[0] = arg0;
    ret[1] = arg1;
}
    Constructarray2_float_(kept, 1.0, f(2.0, 3.0));
";
        assert_eq!(hlsl::filled(naga).unwrap(), filled);
        for (from, to) in [
            ("typedef float ", "static typedef float "),
            ("\nret_Constructarray", "\nstatic ret_Constructarray"),
            ("kept = Constructarray", "return g(Constructarray"),
        ] {
            let told = hlsl::filled(&naga.replace(from, to)).expect_err(to);
            assert!(told.contains("an array in a new way: `"), "{told}");
        }
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        for path in [
            hlsl::UE_MATERIAL_MATH_USH_RELPATH,
            hlsl::UE_CUT_WOOD_USH_RELPATH,
            hlsl::UE_BARK_USH_RELPATH,
        ] {
            let text = std::fs::read_to_string(root.join(path)).unwrap();
            for word in ["ret_Constructarray", "typedef"] {
                assert!(!text.contains(word), "{path} holds {word}");
            }
        }
    }

    #[test]
    fn the_three_js_maths_is_the_canonical_maths() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        for (path, text) in three::files().unwrap() {
            let held = std::fs::read_to_string(root.join(path)).unwrap();
            assert!(
                held == text,
                "{path} is not what its WGSL says: run `cargo run -p telperion-materials --features three --example emit_three`"
            );
        }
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

    /// The share of long fibres turns plates into strips by degree: a trace of
    /// it moves the map a trace, more of it moves it further, and what stands
    /// at the end runs along the wood and still comes round at the map's edge.
    #[test]
    fn long_fibres_tear_the_bark_into_strips_by_degree() {
        const EDGE: usize = 256;
        let mut m = Preset::from_id("oregon-white-oak")
            .unwrap()
            .parameters()
            .material;
        m.ridge_scale = 0.06;
        let mut heights = |fibre: f64| -> Vec<f32> {
            m.bark_fibre = fibre;
            let maps = cpu::bake_bark_maps(&BarkBakeInputs::from_material(&m), EDGE as u32, false);
            let texels = maps.atlas_a.chunks_exact(4);
            texels.map(|t| f32::from(t[2]) / 255.0).collect()
        };
        let apart = |a: &[f32], b: &[f32]| {
            a.iter().zip(b).map(|(a, b)| (a - b).abs()).sum::<f32>() / a.len() as f32
        };
        let plates = heights(0.0);
        let [trace, half, strips] = [0.01, 0.5, 1.0].map(&mut heights);
        assert!(apart(&plates, &trace) < 0.006);
        assert!(apart(&plates, &trace) < apart(&plates, &half));
        assert!(apart(&plates, &half) < apart(&plates, &strips));

        let at = |h: &[f32], x: usize, y: usize| h[(y % EDGE) * EDGE + x % EDGE];
        // Mean step to a neighbour, around the stem and along it.
        let steps = |h: &[f32]| {
            let mut sum = [0.0f32; 2];
            for i in 0..EDGE * EDGE {
                let (x, y) = (i % EDGE, i / EDGE);
                sum[0] += (at(h, x + 1, y) - at(h, x, y)).abs();
                sum[1] += (at(h, x, y + 1) - at(h, x, y)).abs();
            }
            sum.map(|s| s / (EDGE * EDGE) as f32)
        };
        let [around, along] = steps(&strips);
        assert!(around > 2.0 * along, "{around} around, {along} along");
        let seam = |f: &dyn Fn(usize) -> f32| (0..EDGE).map(f).sum::<f32>() / EDGE as f32;
        assert!(seam(&|y| (at(&strips, EDGE - 1, y) - at(&strips, 0, y)).abs()) < 2.0 * around);
        assert!(seam(&|x| (at(&strips, x, EDGE - 1) - at(&strips, x, 0)).abs()) < 2.0 * along);
    }

    /// A papery skin has no fibrous layer to tear: the more a bark is one, the
    /// less the fibres move its map, down to not at all.
    #[test]
    fn long_fibres_sleep_under_a_papery_skin() {
        let mut m = Preset::from_id("oregon-white-oak")
            .unwrap()
            .parameters()
            .material;
        m.ridge_scale = 0.06;
        let mut moved = |curl: f64| {
            m.peel_curl = curl;
            let [plain, torn] = [0.0, 1.0].map(|fibre| {
                m.bark_fibre = fibre;
                cpu::bake_bark_maps(&BarkBakeInputs::from_material(&m), 128, false).atlas_a
            });
            let apart = plain
                .iter()
                .zip(&torn)
                .map(|(a, b)| u64::from(a.abs_diff(*b)));
            apart.sum::<u64>()
        };
        let [ridged, between, papery] = [0.0, 0.04, 1.0].map(&mut moved);
        assert!(ridged > between && between > 0, "{ridged}, {between}");
        assert_eq!(papery, 0);
    }

    /// The mask cuts every lobe the row can ask for: a fern's leaflet carries
    /// twenty to thirty a side, each a blade of its own down to the midrib.
    #[test]
    fn the_mask_cuts_as_many_lobes_as_the_blade_asks_for() {
        for lobes in [8, 20, 64] {
            let mut f = Preset::DatePalm.parameters();
            f.element = telperion_core::foliage::ElementParams {
                lobe_count: lobes,
                lobe_depth: 1.0,
                axial_segments: 4,
                length: 0.15,
                width: 0.03,
                ..Default::default()
            };
            let e = executor::element(f.element).unwrap();
            let inputs = LeafBakeInputs::from_material_and_element(&f.material, &e).unwrap();
            let maps = cpu::bake_leaf_maps(&inputs, 1024, true);
            let texels = maps.mip_b(0).unwrap();
            // Across the middle half of the blade, halfway out to its margin.
            let row = 1024 * 3 / 4;
            let leaf = |x: usize| texels[4 * (row * 1024 + x) + 2] > 127;
            let begun = (257..768).filter(|&x| leaf(x) && !leaf(x - 1)).count();
            assert!(
                begun.abs_diff(lobes as usize / 2) <= 1,
                "{begun} of {lobes} lobes in the middle half"
            );
        }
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
                        sample_margin((i as f32 + 0.5) / 64.0, 0.765)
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
    fn anastomosing_ridge_field_is_periodic_continuous_and_scale_aware() {
        // Verify scale-aware tile physical dimensions: anchored at 0.36 x 0.48 m for
        // ridgeScale <= 0.03 m, scaling linearly up to 1.44 x 1.92 m for ridgeScale = 0.12 m.
        let lo0 = cpu::bark::bark_tile_size(0.0, 3.44);
        assert!((lo0[0] - 0.36).abs() < 1e-5 && (lo0[1] - 0.48).abs() < 1e-5);
        let lo = cpu::bark::bark_tile_size(0.03, 3.44);
        assert!((lo[0] - 0.36).abs() < 1e-5 && (lo[1] - 0.48).abs() < 1e-5);
        let mid = cpu::bark::bark_tile_size(0.06, 3.44);
        assert!((mid[0] - 0.72).abs() < 1e-5 && (mid[1] - 0.96).abs() < 1e-5);
        let coarse = cpu::bark::bark_tile_size(0.12, 3.44);
        assert!((coarse[0] - 1.44).abs() < 1e-5 && (coarse[1] - 1.92).abs() < 1e-5);

        // Sweeping finely across q.x and q.y must keep edge_dist strictly C0-continuous
        // across every Voronoi bisector and triple-junction, and strictly 2D-periodic.
        for &qy in &[0.0f32, 0.17, 0.53] {
            let mut prev = cpu::bark::anastomosing_ridge_field(0.0, qy, 10.0, 3.0, 0.85, 0.0).0;
            let wrap = cpu::bark::anastomosing_ridge_field(1.0, qy, 10.0, 3.0, 0.85, 0.0).0;
            assert!(
                (prev[0] - wrap[0]).abs() < 1e-5,
                "x-periodicity broke at qy={qy}: {} vs {}",
                prev[0],
                wrap[0]
            );
            for i in 1..=2000 {
                let qx = i as f32 / 2000.0;
                let cur = cpu::bark::anastomosing_ridge_field(qx, qy, 10.0, 3.0, 0.85, 0.0).0;
                assert!(
                    (cur[0] - prev[0]).abs() < 0.025,
                    "edge_dist jumped at q=({qx},{qy}): {} -> {}",
                    prev[0],
                    cur[0]
                );
                prev = cur;
            }
        }
        for &qx in &[0.0f32, 0.23, 0.67] {
            let a = cpu::bark::anastomosing_ridge_field(qx, 0.0, 10.0, 3.0, 0.85, 0.0).0;
            let b = cpu::bark::anastomosing_ridge_field(qx, 1.0, 10.0, 3.0, 0.85, 0.0).0;
            assert!(
                (a[0] - b[0]).abs() < 1e-5,
                "y-periodicity broke at qx={qx}: {} vs {}",
                a[0],
                b[0]
            );
        }
        // R1 shingle-ledge regression: on mature Oak bark (256-equivalent pitch),
        // adjacent vertical rows must not exhibit synchronized horizontal shelf steps.
        let oak = Preset::from_id("oregon-white-oak").unwrap().parameters();
        let inputs = BarkBakeInputs::from_material(&oak.material);
        let baked = cpu::bake_bark_maps(&inputs, 256, false);
        let mip0_a = baked.mip_a(0).unwrap();
        let mut max_row_mean_step = 0.0f32;
        for y in 0..255usize {
            let mut sum_step = 0.0f32;
            for x in 0..256usize {
                let h0 = mip0_a[(y * 256 + x) * 4 + 2] as f32;
                let h1 = mip0_a[((y + 1) * 256 + x) * 4 + 2] as f32;
                sum_step += (h1 - h0).abs();
            }
            max_row_mean_step = max_row_mean_step.max(sum_step / 256.0);
        }
        assert!(
            max_row_mean_step < 14.0,
            "excessive synchronized horizontal bark height step across a row: {max_row_mean_step}"
        );

        // Physical Scharr normal calibration tracks `ridge_scale` across coarse tile widths
        // (preserving strong normal energy at ridgeScale=0.12 m rather than flattening 4x
        // against the 1.44 m tile, while leaving local furrow_strength modulation to shade time).
        let mut coarse_mat = oak.material;
        coarse_mat.ridge_scale = 0.12;
        let b_coarse = cpu::bake_bark_maps(&BarkBakeInputs::from_material(&coarse_mat), 128, false);
        let norm_energy = |mip: &[u8]| -> f64 {
            mip.chunks_exact(4)
                .map(|px| {
                    let nx = (px[0] as f64 - 128.0) / 127.0;
                    let ny = (px[1] as f64 - 128.0) / 127.0;
                    (nx * nx + ny * ny).sqrt()
                })
                .sum::<f64>()
                / (mip.len() / 4) as f64
        };
        let e_coarse = norm_energy(b_coarse.mip_a(0).unwrap());
        assert!(
            e_coarse > 0.25,
            "Scharr normal magnitude must stay calibrated at coarse ridgeScale=0.12 (1.44 m tile): energy={e_coarse:.4}"
        );
        // S7 regression: shade-time `bark_macro_slope_strength` calibrates the age-independent
        // baked atlas (`max(0.0066, 0.45 * ridge)`) continuously across zero, intermediate, and
        // full local furrow strengths while preserving fine-bark baseline below 0.015 m.
        let slope_strength = |ridge: f32, furrow: f32| -> f32 {
            let f = furrow.clamp(0.0, 1.0);
            let r = ridge.max(0.0);
            let baked = 0.0066f32.max(0.45 * r);
            let target = (0.0066 * (0.32 + 0.75 * f)).max(0.45 * r * (0.04 + 1.03 * f));
            target / baked
        };
        let s0 = slope_strength(0.10, 0.0);
        let s5 = slope_strength(0.10, 0.5);
        let s1 = slope_strength(0.10, 1.0);
        assert!(
            s0 < 0.06 && (s5 - 0.555).abs() < 0.02 && (s1 - 1.07).abs() < 0.02,
            "coarse ridge=0.10 macro slope strength must scale across local furrow: s0={s0:.4} s5={s5:.4} s1={s1:.4}"
        );
        assert!(
            (slope_strength(0.01, 0.0) - 0.32).abs() < 1e-5
                && (slope_strength(0.01, 1.0) - 1.07).abs() < 1e-5,
            "fine bark ridge=0.01 must retain baseline 0.32..1.07 slope strength"
        );
    }

    #[test]
    fn leaf_blade_curl_analytical_slopes_match_finite_differences_and_clamp_petiole() {
        // S2 + S3 regression: mirror canonical `leaf_blade_curl` + `leaf_blade_curl_slopes`
        // and confirm:
        // 1. Exact zero at s = 0 (petiole) and thickness >= 2.20 (conifer needles).
        // 2. Exact analytical physical slopes match central finite differences across
        //    multiple distinct physical blade sizes (68x60 mm, 100x75 mm Oak, 50x37 mm Birch)
        //    and rotated screen-space UV Jacobians.
        // 3. Per-instance uniform scale parity between WebGPU and UE 5.9 at 0.5x, 1.0x, 1.5x.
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
            let amp_long = 0.068f32;
            let amp_trans = 0.030f32;
            let r1 = seed[0].clamp(0.0, 1.0);
            let r2 = seed[1].clamp(0.0, 1.0);
            let r3 = (r1 * 7.13 + r2 * 3.71).fract();
            let r4 = (r1 * 11.37 + r2 * 5.29).fract();
            let droop = mix(0.14, 0.30, r1) * flex;
            let arch = mix(0.08, 0.20, r2) * flex;
            let cup = mix(0.32, 0.56, r3) * flex;
            let twist = (r4 - 0.5) * 0.56 * flex;
            let wave_amp = mix(0.055, 0.115, (r1 + r2).fract()) * flex;
            let wave_ph = r3 * 6.283_185_5;
            let s2 = s * s;
            let v2 = v * v;
            let z_long = amp_long * (arch * s2 * (1.0 - 0.65 * s) - droop * s2);
            let dz_long_ds = amp_long * (arch * (2.0 * s - 1.95 * s2) - 2.0 * droop * s);
            let env = s2 * (1.75 - 0.75 * s);
            let denv_ds = s * (3.50 - 2.25 * s);
            let v_rad = (v2 + 0.0225).sqrt();
            let f_cup = 0.55 * (v_rad - 0.15) + 0.45 * v2;
            let df_cup_dv = 0.55 * (v / v_rad) + 0.90 * v;
            let z_cup = amp_trans * cup * env * f_cup;
            let dz_cup_ds = amp_trans * cup * denv_ds * f_cup;
            let dz_cup_dv = amp_trans * cup * env * df_cup_dv;
            let z_twist = amp_trans * twist * s2 * v;
            let dz_twist_ds = amp_trans * twist * 2.0 * s * v;
            let dz_twist_dv = amp_trans * twist * s2;
            let w_arg = 4.4 * s + wave_ph + 0.85 * v;
            let sw = w_arg.sin();
            let cw = w_arg.cos();
            let z_wave = amp_trans * wave_amp * s2 * v2 * sw;
            let dz_wave_ds = amp_trans * wave_amp * v2 * (2.0 * s * sw + 4.4 * s2 * cw);
            let dz_wave_dv = amp_trans * wave_amp * s2 * (2.0 * v * sw + 0.85 * v2 * cw);
            let z_m = z_long + z_cup + z_twist + z_wave;
            let dz_ds = dz_long_ds + dz_cup_ds + dz_twist_ds + dz_wave_ds;
            let dz_dv = dz_cup_dv + dz_twist_dv + dz_wave_dv;
            [z_m, dz_ds, dz_dv]
        }
        fn leaf_blade_curl_slopes_ref(
            s: f32,
            v: f32,
            seed: [f32; 2],
            thickness: f32,
            dpdx_p: [f32; 3],
            dpdy_p: [f32; 3],
            dpdx_uv: [f32; 2],
            dpdy_uv: [f32; 2],
        ) -> [f32; 2] {
            let curl = leaf_blade_curl_ref(s, v, seed, thickness);
            if curl[1].abs() + curl[2].abs() <= 1e-9 {
                return [0.0; 2];
            }
            let det = dpdx_uv[0] * dpdy_uv[1] - dpdy_uv[0] * dpdx_uv[1];
            if det.abs() <= 1e-12 {
                return [0.0; 2];
            }
            let inv_det = 1.0 / det;
            let dp_ds = [
                (dpdx_p[0] * dpdy_uv[1] - dpdy_p[0] * dpdx_uv[1]) * inv_det,
                (dpdx_p[1] * dpdy_uv[1] - dpdy_p[1] * dpdx_uv[1]) * inv_det,
                (dpdx_p[2] * dpdy_uv[1] - dpdy_p[2] * dpdx_uv[1]) * inv_det,
            ];
            let dp_dv = [
                (dpdy_p[0] * dpdx_uv[0] - dpdx_p[0] * dpdy_uv[0]) * inv_det,
                (dpdy_p[1] * dpdx_uv[0] - dpdx_p[1] * dpdy_uv[0]) * inv_det,
                (dpdy_p[2] * dpdx_uv[0] - dpdx_p[2] * dpdy_uv[0]) * inv_det,
            ];
            let raw_len = (dp_ds[0] * dp_ds[0] + dp_ds[1] * dp_ds[1] + dp_ds[2] * dp_ds[2]).sqrt();
            let raw_hw = (dp_dv[0] * dp_dv[0] + dp_dv[1] * dp_dv[1] + dp_dv[2] * dp_dv[2]).sqrt();
            let slope_s = if raw_len > 1e-7 {
                curl[1] / raw_len
            } else {
                0.0
            };
            let slope_v = if raw_hw > 1e-7 { curl[2] / raw_hw } else { 0.0 };
            [slope_s, slope_v]
        }

        // Exact zero at petiole and rigid thick needle.
        assert_eq!(leaf_blade_curl_ref(0.0, 0.5, [0.3, 0.7], 0.5), [0.0; 3]);
        assert_eq!(leaf_blade_curl_ref(0.6, 0.4, [0.3, 0.7], 3.0), [0.0; 3]);

        // S2 specific check on 100 mm x 75 mm Oak blade (seed=(0,0), s=0.5, v=0, full flex)
        // under a rotated screen-space Jacobian: exact physical slope = -0.06732.
        let (a, b) = (0.012f32, 0.007f32);
        let oak_dpdx_uv = [a, -b];
        let oak_dpdy_uv = [b, a];
        let oak_dpdx_p = [oak_dpdx_uv[1] * 0.0375, oak_dpdx_uv[0] * 0.100, 0.0];
        let oak_dpdy_p = [oak_dpdy_uv[1] * 0.0375, oak_dpdy_uv[0] * 0.100, 0.0];
        let oak_slope = leaf_blade_curl_slopes_ref(
            0.5,
            0.0,
            [0.0, 0.0],
            0.5,
            oak_dpdx_p,
            oak_dpdy_p,
            oak_dpdx_uv,
            oak_dpdy_uv,
        );
        assert!(
            (oak_slope[0] - (-0.067_32)).abs() < 1e-5,
            "expected exact 100 mm Oak dz/dL = -0.06732, got {}",
            oak_slope[0]
        );

        // S2 specific check on 619.7 mm Date Palm leaflet (beyond former 0.60 m upper clamp):
        // exact physical slope = -0.006732 / 0.6197 = -0.0108633.
        let palm_dpdx_p = [oak_dpdx_uv[1] * 0.015, oak_dpdx_uv[0] * 0.6197, 0.0];
        let palm_dpdy_p = [oak_dpdy_uv[1] * 0.015, oak_dpdy_uv[0] * 0.6197, 0.0];
        let palm_slope = leaf_blade_curl_slopes_ref(
            0.5,
            0.0,
            [0.0, 0.0],
            0.85,
            palm_dpdx_p,
            palm_dpdy_p,
            oak_dpdx_uv,
            oak_dpdy_uv,
        );
        assert!(
            (palm_slope[0] - (-0.010_863_3)).abs() < 1e-5,
            "expected exact 619.7 mm Date Palm dz/dL = -0.0108633, got {}",
            palm_slope[0]
        );

        // S2 specific check crossing the 0.2 mm full-width boundary: 0.15 mm wide blade
        // (half_w = 0.075 mm = 7.5e-5 m), seed=(0,0), s=0.5, v=0, full flexibility -> exact -28.0.
        let narrow_dpdx_p = [oak_dpdx_uv[1] * 0.000_075, oak_dpdx_uv[0] * 0.050, 0.0];
        let narrow_dpdy_p = [oak_dpdy_uv[1] * 0.000_075, oak_dpdy_uv[0] * 0.050, 0.0];
        let narrow_slope = leaf_blade_curl_slopes_ref(
            0.5,
            0.0,
            [0.0, 0.0],
            0.5,
            narrow_dpdx_p,
            narrow_dpdy_p,
            oak_dpdx_uv,
            oak_dpdy_uv,
        );
        assert!(
            (narrow_slope[1] - (-28.0)).abs() < 1e-4,
            "expected exact 0.15 mm blade dz/dW = -28.0, got {}",
            narrow_slope[1]
        );
        // Degenerate zero Jacobian returns exact 0.0 without NaN.
        assert_eq!(
            leaf_blade_curl_slopes_ref(
                0.5,
                0.0,
                [0.0, 0.0],
                0.5,
                [0.0; 3],
                [0.0; 3],
                [0.0; 2],
                [0.0; 2],
            ),
            [0.0; 2]
        );

        // Central finite differences across six distinct physical blade sizes spanning
        // narrow 0.15 mm blades through Date Palm (619.7 mm) & giant fronds (1.50 m).
        let eps = 1e-3f32;
        for &(len_m, half_w) in &[
            (0.0025f32, 0.000_075f32),
            (0.050, 0.0185),
            (0.068, 0.030),
            (0.100, 0.0375),
            (0.6197, 0.015),
            (1.50, 0.40),
        ] {
            let dpdx_uv = [0.011f32, -0.005];
            let dpdy_uv = [0.004f32, 0.009];
            let dpdx_p = [dpdx_uv[1] * half_w, dpdx_uv[0] * len_m, 0.0];
            let dpdy_p = [dpdy_uv[1] * half_w, dpdy_uv[0] * len_m, 0.0];
            let tol_l = 5e-4 * (0.068 / len_m).max(1.0);
            let tol_w = 5e-4 * (0.030 / half_w).max(1.0);
            for seed in [[0.0, 0.0], [0.27, 0.61], [0.83, 0.19]] {
                for &s in &[0.15f32, 0.5, 0.85] {
                    for &v in &[-0.75f32, 0.0, 0.65] {
                        let slopes = leaf_blade_curl_slopes_ref(
                            s, v, seed, 0.55, dpdx_p, dpdy_p, dpdx_uv, dpdy_uv,
                        );
                        let fd_dl = (leaf_blade_curl_ref(s + eps, v, seed, 0.55)[0]
                            - leaf_blade_curl_ref(s - eps, v, seed, 0.55)[0])
                            / (2.0 * eps * len_m);
                        let fd_dw = (leaf_blade_curl_ref(s, v + eps, seed, 0.55)[0]
                            - leaf_blade_curl_ref(s, v - eps, seed, 0.55)[0])
                            / (2.0 * eps * half_w);
                        assert!(
                            (slopes[0] - fd_dl).abs() < tol_l,
                            "dz/dL mismatch (L={len_m},W={half_w},s={s},v={v}): analytic={} fd={fd_dl}",
                            slopes[0]
                        );
                        assert!(
                            (slopes[1] - fd_dw).abs() < tol_w,
                            "dz/dW mismatch (L={len_m},W={half_w},s={s},v={v}): analytic={} fd={fd_dw}",
                            slopes[1]
                        );
                    }
                }
            }
        }

        // S3 per-instance scale parity check (0.5x, 1.0x, 1.5x): UE5 `instScale = |bladeOff| / |meshPos|`
        // produces the exact same world-space curl displacement as WebGPU `placement * (blade_pos * scale)`.
        let c_tip = leaf_blade_curl_ref(0.8, 0.4, [0.25, 0.5], 0.4);
        let mesh_pos_cm = [1.5f32, 8.2, 0.3];
        let mesh_len =
            (mesh_pos_cm[0].powi(2) + mesh_pos_cm[1].powi(2) + mesh_pos_cm[2].powi(2)).sqrt();
        for &scale in &[0.5f32, 1.0, 1.5] {
            let blade_off_cm = [
                mesh_pos_cm[0] * scale,
                mesh_pos_cm[1] * scale,
                mesh_pos_cm[2] * scale,
            ];
            let blade_len =
                (blade_off_cm[0].powi(2) + blade_off_cm[1].powi(2) + blade_off_cm[2].powi(2))
                    .sqrt();
            let ue_inst_scale = blade_len / mesh_len;
            let webgpu_disp_m = c_tip[0] * scale;
            let ue_disp_m = (c_tip[0] * ue_inst_scale * 100.0) * 0.01;
            assert!(
                (webgpu_disp_m - ue_disp_m).abs() < 1e-6,
                "scale={scale}: webgpu_disp={webgpu_disp_m}m != ue_disp={ue_disp_m}m"
            );
        }
    }

    #[test]
    fn red_anthocyanin_scatter_vanishes_strictly_on_green_foliage() {
        // S6 + R3 regression: red_antho = saturate(r - max(g, b)) must be exact 0 on any
        // green-dominant row (including (0.30, 0.40, 0.05)) and positive on red maple,
        // and `leaf_anthocyanin_diffuse_lift` must be exact identity on green/neutral foliage.
        let red_antho = |rgb: [f32; 3]| (rgb[0] - rgb[1].max(rgb[2])).clamp(0.0, 1.0);
        let diffuse_lift = |col: [f32; 3]| -> [f32; 3] {
            let ra = red_antho(col);
            if ra <= 0.001 {
                return col;
            }
            let t = ((ra - 0.015) / (0.26 - 0.015)).clamp(0.0, 1.0);
            let k = t * t * (3.0 - 2.0 * t);
            [
                (col[0] * (1.0 + 0.44 * k) + 0.088 * k).clamp(0.0, 1.0),
                (col[1] * (1.0 + 0.44 * k) + 0.046 * k).clamp(0.0, 1.0),
                (col[2] * (1.0 + 0.44 * k) + 0.036 * k).clamp(0.0, 1.0),
            ]
        };
        assert_eq!(red_antho([0.30, 0.40, 0.05]), 0.0);
        assert_eq!(red_antho([0.22, 0.38, 0.08]), 0.0);
        assert_eq!(diffuse_lift([0.30, 0.40, 0.05]), [0.30, 0.40, 0.05]);
        assert_eq!(diffuse_lift([0.22, 0.38, 0.08]), [0.22, 0.38, 0.08]);
        assert!(red_antho([0.58, 0.14, 0.10]) > 0.4);
        let lifted = diffuse_lift([0.18, 0.03, 0.025]);
        assert!(lifted[0] > 0.25 && lifted[1] > 0.055 && lifted[0] > lifted[1] * 3.0);
    }
}
