use telperion_core::{foliage::Element, material::MaterialParams};
use telperion_materials::{LeafAnatomy, LeafBakeInputs};

use crate::device::{RenderError, Result};

pub(crate) type Anatomy = LeafAnatomy;

/// Blade dimensions in metres, excluding the connector and independent of
/// the simplification ladder. Hand-authored elements may have no connector.
pub(crate) fn anatomy(element: &Element) -> Result<Anatomy> {
    LeafAnatomy::from_element(element).map_err(|msg| RenderError::InvalidInput(msg.into()))
}

pub(super) fn inputs(m: &MaterialParams, anatomy: Anatomy) -> super::Inputs<24> {
    let packed = LeafBakeInputs::from_material_and_anatomy(m, anatomy);
    super::Inputs {
        values: packed.values,
        geometry: packed.geometry,
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use crate::{
        buffer,
        device::Gpu,
        material_atlas::{Cache, Pair},
        shaders,
    };

    // Read real quantized atlas slices at fixed coordinates. Each row returns
    // shape, surface, then on-axis and off-axis transmission under white light.
    fn probe(gpu: &Gpu, pair: &Pair) -> Vec<[f32; 12]> {
        let source = telperion_materials::wgsl::MATERIAL_MATH.to_owned()
            + "\n"
            + telperion_materials::wgsl::CROWN_LIGHT
            + include_str!("../shaders/canopy.wgsl")
            + r#"
@group(0) @binding(0) var a: texture_2d_array<f32>;
@group(0) @binding(1) var b: texture_2d_array<f32>;
@group(0) @binding(2) var<storage,read_write> rows: array<vec4f>;
@compute @workgroup_size(32)
fn probe(@builtin(global_invocation_id) id: vec3u) {
    let mip = i32(id.y);
    let xy = vec2i(394, 512 + 16*i32(id.x)) >> vec2u(id.y);
    let shape = textureLoad(a,xy,i32(id.z),mip);
    let surface = textureLoad(b,xy,i32(id.z),mip);
    let at = 3u*(id.x + 32u*(id.y + 11u*id.z));
    rows[at] = shape;
    rows[at+1u] = surface;
    let n = vec3f(0,0,1);
    var light = vec4f(0);
    for (var i=0u;i<4u;i++) {
        let angle = f32(i)*0.15;
        let eye = vec3f(sin(angle),0,cos(angle));
        let diffuse = select(0.5,1.0,id.y == 1u);
        light[i] = leaf_scatter(n,eye,-n,vec3f(1),vec3f(0),leaf_optical_transmittance(vec4f(1),shape.w,0.5,false,0.0),diffuse).g;
    }
    // At level eight reserve the diagnostic light channels for a sweep
    // across all seven rays and down a line crossing the oak's sinuses.
    if (mip == 8) {
        let index = (min(f32(id.x),12.0)-6.0)*0.5;
        let angle = index*0.47;
        let radius = 0.67-0.032*index*index;
        let arc = vec2f(0.085+radius*cos(angle),0.5+radius*sin(angle)/1.22);
        let axial = vec2f((f32(id.x)+0.5)/32.0,0.765);
        light = vec4f(textureLoad(b,vec2i(1024.0*arc),i32(id.z),0).z,
                          textureLoad(b,vec2i(1024.0*axial),i32(id.z),0).z,0,0);
    }
    // At level nine a grid over the base of one half, where the stalk ends, and
    // at level seven one over its upper blade.
    if (mip == 9 || mip == 7) {
        for (var i=0u;i<4u;i++) {
            let down = 4u*(id.x/8u)+i;
            let base = vec2u(8u+18u*(id.x%8u),516u+22u*down);
            let place = select(base,vec2u(520u+62u*(id.x%8u),516u+11u*down),mip == 7);
            light[i] = textureLoad(b,vec2i(place),i32(id.z),0).z;
        }
    }
    // The last mip repeats one texel. Use those duplicate rays to sweep
    // from a resolved cuticle to the fully filtered endpoint.
    if (mip == 10) {
        let blur = f32(id.x) / 31.0;
        let rough = leaf_roughness(0.6,shape.z,0.0,surface.w,blur);
        let sun = vec3f(0.6,0.0,0.8);
        let spec = cuticle_glint(n,sun,reflect(-sun,n),0.04,rough,blur);
        let away = cuticle_glint(n,sun,sun,0.04,rough,blur);
        light = vec4f(spec,away);
    }
    rows[at+2u] = light;
}
"#;
        let module = shaders::module(gpu, "leaf probe", source);
        let pipeline = gpu
            .device
            .create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                label: None,
                layout: None,
                module: &module,
                entry_point: Some("probe"),
                compilation_options: Default::default(),
                cache: None,
            });
        let mut output = None;
        buffer::reserve(
            gpu,
            &mut output,
            "leaf probes",
            wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
            32 * 11 * 48 * u64::from(pair.layers()),
        );
        let output = output.unwrap();
        let group = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&pair.views[0]),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&pair.views[1]),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: output.buffer().as_entire_binding(),
                },
            ],
        });
        let mut encoder = gpu.encoder(&Default::default());
        {
            let mut pass = encoder.begin_compute_pass(&Default::default());
            pass.set_pipeline(&pipeline);
            pass.set_bind_group(0, &group, &[]);
            pass.dispatch_workgroups(1, 11, pair.layers());
        }
        gpu.submit([encoder.finish()]);
        bytemuck::cast_slice(&buffer::read(gpu, &output).unwrap()).to_vec()
    }

    #[test]
    fn leaf_optics_follow_the_row_and_never_the_slot() {
        let Some(gpu) = super::super::test_gpu() else {
            return;
        };
        let cache = Cache::<24>::new(&gpu, shaders::leaf_bake, wgpu::AddressMode::ClampToEdge);
        let pair = Pair::new(&gpu, 26);
        let base = [
            7., 0.55, 0.6, 0.25, 90., 0.32, 0.05, 5., 0.12, 0.034, 0.016, 0.12, 0., 0., 0., 0., 0.,
            0., 0., 0., 7., 0., 0., 0.,
        ];
        for layer in 0..pair.layers() {
            let mut p = base;
            if layer >= 2 {
                p[(layer as usize - 2) % 12] += if layer < 14 { 0.01 } else { -0.01 };
            }
            pair.bake(&gpu, &cache.pipeline, layer, &p);
        }
        let rows = probe(&gpu, &pair);
        let slots = rows.chunks_exact(352).collect::<Vec<_>>();
        assert_eq!(slots[0], slots[1]);
        for (dial, slot) in slots[2..].iter().enumerate() {
            // A narrow edge can cross one probe. The field away from it
            // cannot reseed as a result of either 0.01 step on each dial.
            let mean = (0..32)
                .map(|i| (0..8).map(|c| (slot[i][c] - rows[i][c]).abs()).sum::<f32>())
                .sum::<f32>()
                / 32.;
            assert!(mean < 0.12, "dial {dial} moved {mean} per texel");
        }
        let rib = rows[0];
        let flat = rows[13];
        assert!(rib[2] > flat[2] + 0.2 && rib[3] > flat[3]);
        assert!(rib[8] < flat[8] * 0.75);
        assert!(flat[8..]
            .windows(2)
            .all(|x| x[0] > x[1] && x[0] - x[1] < 0.1));
        // The second mip was probed at the fully diffuse endpoint.
        assert_eq!(rows[32][8], rows[32][11]);
        let thicker = slots[4][13][8];
        assert!(thicker < flat[8] && thicker > flat[8] * 0.95);
        assert_eq!(flat[7], 0.);
        let mirror = &rows[10 * 32..11 * 32];
        assert!(mirror[0][7] > 0.01);
        assert!(mirror[0][9] > 2.0 * mirror[0][11]);
        assert!(mirror[0][9] > mirror[31][9]);
        assert_eq!(mirror[31][8..], [0.04, 0.01, 0.04, 0.01]);
        assert!(mirror.iter().all(|r| r[8..].iter().all(|v| v.is_finite())));
    }

    use crate::{
        render, Camera, ForestRenderer, ForestTier, Renderer, SceneRow, TierPolicy, STILL_FORMAT,
    };
    use telperion_core::{
        foliage::{Instances, Reference},
        math::Vec3,
        mesh::{Foliage, TreeMesh},
        pipeline::executor,
        surface::Bounds,
        Family,
    };

    /// Shipped leaves, and made ones that ask the rest of the outline's law.
    fn leaves() -> Vec<(&'static str, Family)> {
        use telperion_core::presets::Preset;
        let of = |id| (id, Preset::from_id(id).unwrap().parameters());
        let hand = |name, [veins, depth, blunt, teeth]: [f64; 4]| {
            let mut f = Preset::JapaneseMaple.parameters();
            let e = &mut f.element;
            (e.main_veins, e.lobe_depth, e.lobe_bluntness) = (veins, depth, blunt);
            e.serration_count = teeth;
            (name, f)
        };
        let (_, mut red_oak) = of("oregon-white-oak");
        red_oak.element.lobe_bluntness = 0.0;
        let (_, mut pointed) = of("silver-birch");
        let e = &mut pointed.element;
        (e.widest_at, e.base_fullness, e.tip_sharpness) = (0.95, 8.0, 8.0);
        let (_, mut mixed) = hand("", [7.0, 1.0, 0.0, 0.0]);
        let e = &mut mixed.element;
        (e.widest_at, e.lobe_count, e.palmate) = (0.68, 1, 0.42);
        let heart = |name, (_, mut f): (_, Family), back| {
            f.element.cordation = back;
            (name, f)
        };
        let drip = |name, (_, mut f): (_, Family), long| {
            f.element.acumination = long;
            (name, f)
        };
        vec![
            of("japanese-maple"),
            of("oregon-white-oak"),
            of("norway-spruce"),
            of("silver-birch"),
            hand("a whole round leaf", [7.0, 0.0, 1.0, 0.0]),
            hand("a hand between five veins and seven", [5.6, 0.4, 0.5, 6.0]),
            ("a red oak", red_oak),
            heart("a birch with a notch", of("silver-birch"), 0.15),
            heart("a redbud", hand("", [7.0, 0.0, 1.0, 0.0]), 0.1),
            heart("a plane", hand("", [5.0, 0.33, 0.0, 5.0]), 0.02),
            heart("a divided leaf", hand("", [7.0, 1.0, 0.0, 0.0]), 0.03),
            heart("a divided leaf", hand("", [7.0, 1.0, 0.0, 0.0]), 0.05),
            heart("a pointed leaf", ("", pointed), 0.1),
            ("rays and a pointed lobe", mixed),
            drip("a birch's drip tip", of("silver-birch"), 0.12),
            drip("a sacred fig", heart("", of("european-beech"), 0.08), 0.3),
        ]
    }

    #[test]
    fn signed_coverage_resolves_maple_rays_oak_lobes_and_opaque_needles() {
        let Some(gpu) = super::super::test_gpu() else {
            return;
        };
        let cache = Cache::<24>::new(&gpu, shaders::leaf_bake, wgpu::AddressMode::ClampToEdge);
        let leaves = leaves();
        let pair = Pair::new(&gpu, leaves.len() as u32);
        assert_eq!(pair.layer_bytes(), 11_184_808);
        for (layer, (_, f)) in leaves.iter().enumerate() {
            let e = executor::element(f.element).unwrap();
            let inputs = super::inputs(&f.material, super::anatomy(&e).unwrap());
            pair.bake(&gpu, &cache.pipeline, layer as u32, &inputs.values);
        }
        let rows = probe(&gpu, &pair);
        let sweep = |layer: usize, channel: usize| {
            let at = (11 * layer + 8) * 32;
            rows[at..at + 32]
                .iter()
                .map(|row| row[channel] > 0.5)
                .collect::<Vec<_>>()
        };
        let islands = |bits: Vec<bool>| {
            usize::from(bits[0]) + bits.windows(2).filter(|w| !w[0] && w[1]).count()
        };
        assert_eq!(islands(sweep(0, 8)), 7);
        assert_eq!(islands(sweep(1, 9)), 5);
        assert!(sweep(2, 8).into_iter().all(|inside| inside));

        // Compare both packed maps at the same texel centres at every level.
        for (layer, (id, f)) in leaves.iter().enumerate() {
            let e = executor::element(f.element).unwrap();
            let cpu_in =
                telperion_materials::LeafBakeInputs::from_material_and_element(&f.material, &e)
                    .unwrap();
            let cpu = telperion_materials::cpu::bake_leaf_maps(&cpu_in, 1024, true);
            // The base, where the knob at a stalk or the notch behind it lies,
            // and the upper blade, where its tip runs out.
            let ends = [
                (9, [8, 18, 22], f.element.cordation),
                (7, [520, 62, 11], f.element.acumination),
            ];
            for (level, [from, along, across], grown) in ends {
                let (mut apart, mut on) = (0.0_f32, 0);
                for i in 0..128usize {
                    let down = 4 * (i / 32) + i % 4;
                    let (x, y) = (from + along * (i / 4 % 8), 516 + across * down);
                    let drawn = rows[(11 * layer + level) * 32 + i / 4][8 + i % 4] * 255.0;
                    let expected = f32::from(cpu.mip_b(0).unwrap()[(y * 1024 + x) * 4 + 2]);
                    apart = apart.max((drawn - expected).abs());
                    on += usize::from(expected > 127.0);
                }
                assert!(apart < 1.5, "{id}: {apart}/255 apart at row {level}");
                assert!(grown == 0.0 || (1..128).contains(&on), "{id}");
            }
            let m = &f.material;
            let peak = m
                .transmission_red
                .max(m.transmission_green)
                .max(m.transmission_blue);
            let peak = m.transmission_strength * peak / peak.hypot(0.12 * (1.0 - peak));
            let mut reference = 0.0;
            for mip in 0..11 {
                let a = cpu.mip_a(mip).unwrap();
                let b = cpu.mip_b(mip).unwrap();
                let mean = a
                    .chunks_exact(4)
                    .map(|pixel| {
                        let alpha = f64::from(pixel[3]);
                        peak * (-alpha / (255.0 - alpha)).exp()
                    })
                    .sum::<f64>()
                    / (a.len() / 4) as f64;
                if mip == 0 {
                    reference = mean;
                }
                let base = (11 * layer + mip as usize) * 32;
                let mut sum = 0.0;
                for i in 0..32usize {
                    let row = &rows[base + i];
                    let x = 394usize >> mip;
                    let y = (512 + 16 * i) >> mip;
                    let off = (y * (1024 >> mip) + x) * 4;
                    for c in 0..4 {
                        sum += ((row[c] * 255.0).round() - f32::from(a[off + c])).abs();
                        sum += ((row[c + 4] * 255.0).round() - f32::from(b[off + c])).abs();
                    }
                }
                let mad = sum / (32.0 * 8.0);
                eprintln!(
                    "{id} mip{mip} MAD {mad:.4}/255 bias {:.4}/255",
                    255.0 * (mean - reference)
                );
                assert!(mad < 1.5, "{id} mip {mip} atlas error {mad}/255");
                assert!(
                    (mean - reference).abs() < 1.5 / 255.0,
                    "{id} mip {mip} transmission bias"
                );
            }
        }
    }

    fn isolated_leaf(family: &Family) -> (TreeMesh, Camera) {
        let element = executor::element(family.element).unwrap();
        let min = Vec3::new(-0.1, 1., -0.1);
        let max = Vec3::new(0.1, 1.2, 0.1);
        let mut instances = Instances::new(Reference::spanning(min, max));
        instances.push(&[
            1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 0., 1., 0., 1.,
        ]);
        let tree = TreeMesh {
            wood: None,
            curve: Default::default(),
            foliage: Foliage { element, instances },
            organ: None,
            thorns: None,
            bounds: Bounds { min, max },
            motion: Default::default(),
        };
        let camera = Camera {
            position: Vec3::new(0., 1.055, 0.25),
            target: Vec3::new(0., 1.055, 0.),
            field_of_view: 38.,
            near: 0.001,
            far: 10.,
        };

        (tree, camera)
    }

    #[test]
    fn blade_grain_changes_albedo_without_mottle_in_both_draws() {
        let Some(gpu) = super::super::test_gpu() else {
            return;
        };
        let mut family = Family::default();
        let m = &mut family.material;
        m.blade_grain_scale = 32.;
        m.blade_mottle_strength = 0.;
        m.leaf_sheen = 0.;
        m.transmission_strength = 0.;
        m.interior_darkening = 0.;
        // Equal hemispheres and no sun isolate albedo from normal and gloss.
        let scene = SceneRow {
            sun_red: 0.,
            sun_green: 0.,
            sun_blue: 0.,
            ground_red: 1.,
            ground_green: 1.,
            ground_blue: 1.,
            ..Default::default()
        };
        let (tree, camera) = isolated_leaf(&family);
        let mut hero = Renderer::with_samples(gpu.clone(), STILL_FORMAT, 1);
        hero.submit(&tree).unwrap();
        hero.set_scene(scene);
        hero.set_figure(false);
        let mut forest = ForestRenderer::with_samples(gpu, STILL_FORMAT, 1);
        forest.set_scene(scene);
        forest.set_tier_policy(TierPolicy {
            forced: Some(ForestTier::Mid),
            ..Default::default()
        });
        let [plain, grain] = [0., 0.6].map(|strength| {
            family.material.blade_grain_strength = strength;
            hero.set_family(&family);
            forest.clear();
            forest.add_tree(&tree, &family, Default::default()).unwrap();
            let a = render(&mut hero, &camera, 256, 256).unwrap();
            let b = forest.render(&camera, 256, 256).unwrap();
            assert_eq!(forest.last_stats().mid_trees, 1);
            [a.rgba, b.rgba]
        });
        for (a, b) in plain.iter().zip(grain) {
            let changed = a
                .chunks_exact(4)
                .zip(b.chunks_exact(4))
                .filter(|(x, y)| x[1].abs_diff(y[1]) > 2)
                .count();
            assert!(changed > 500, "only {changed} pixels changed albedo");
        }
    }

    #[test]
    fn hero_and_batched_forest_light_the_same_isolated_element() {
        let Some(gpu) = super::super::test_gpu() else {
            return;
        };
        let mut family = Family::default();
        let m = &mut family.material;
        m.vein_contrast = 0.6;
        // Strong transmission gives the front/back comparison a distinct signal.
        m.transmission_strength = 0.85;
        m.diffuse_transmission = 0.5;
        m.blade_grain_scale = 64.;
        m.blade_grain_strength = 0.2;
        m.hue_range_low = 0.;
        m.hue_range_high = 0.;
        m.brightness_range_low = 0.;
        m.brightness_range_high = 0.;
        m.interior_darkening = 0.;
        let (tree, camera) = isolated_leaf(&family);
        let Bounds { min, max } = tree.bounds;
        let mut hero = Renderer::with_samples(gpu.clone(), STILL_FORMAT, 1);
        hero.submit(&tree).unwrap();
        hero.set_family(&family);
        hero.set_figure(false);
        let mut forest = ForestRenderer::with_samples(gpu, STILL_FORMAT, 1);
        forest.set_tier_policy(TierPolicy {
            forced: Some(ForestTier::Mid),
            ..Default::default()
        });
        // Occupy slot zero with another material outside the frustum.
        // The visible Mid draw must fetch layer one while Hero fetches zero.
        let mut other = family.clone();
        other.material.thickness = 8.;
        forest
            .add_tree(
                &tree,
                &other,
                crate::TreePlacement::new(Vec3::new(30., 0., 0.), 0.),
            )
            .unwrap();
        forest.add_tree(&tree, &family, Default::default()).unwrap();
        let mut levels = Vec::new();
        for azimuth in [15., 180.] {
            let scene = SceneRow {
                sun_azimuth: azimuth,
                sun_elevation: 15.,
                ..Default::default()
            };
            hero.set_scene(scene);
            forest.set_scene(scene);
            let a = render(&mut hero, &camera, 128, 128).unwrap();
            let b = forest.render(&camera, 128, 128).unwrap();
            assert!(a.rgba.chunks_exact(4).all(|pixel| pixel[3] == 255));
            assert_eq!(forest.last_stats().mid_trees, 1);
            assert_eq!(b.stats.instances, 1);
            // Avoid silhouette coverage, ground and sky. Compare the centre of
            // the actual leaf under identical light, allowing raster rounding.
            let mut error = 0.;
            let mut green = 0.;
            for y in 52..76 {
                for x in 56..72 {
                    let at = 4 * (128 * y + x);
                    green += f64::from(a.rgba[at + 1]);
                    for c in at..at + 3 {
                        error += f64::from(a.rgba[c].abs_diff(b.rgba[c]));
                    }
                }
            }
            levels.push(green / 384.);
            assert!(
                error / (384. * 3.) < 2.,
                "mean channel error {}",
                error / (384. * 3.)
            );
        }
        assert!((levels[0] - levels[1]).abs() > 10., "{levels:?}");

        // Put only the floret pass on stage. A leaf-only change must not
        // imprint the tree's venation or coloured margin on this organ.
        let mut flowers = tree;
        flowers.organ = Some(flowers.foliage.clone());
        flowers.foliage.instances = Instances::new(Reference::spanning(min, max));
        family.bloom.rachis = 0.;
        hero.submit(&flowers).unwrap();
        hero.set_family(&family);
        let plain = render(&mut hero, &camera, 128, 128).unwrap();
        assert!(plain.stats.instances > 0);
        family.material.vein_contrast = 0.;
        family.material.margin_width = 0.4;
        family.material.margin_red = 0.7;
        family.material.blade_grain_strength = 0.;
        hero.set_family(&family);
        let changed = render(&mut hero, &camera, 128, 128).unwrap();
        assert!(
            plain.rgba == changed.rgba,
            "leaf detail leaked into a floret"
        );
    }
}
