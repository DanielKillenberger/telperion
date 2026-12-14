use telperion_core::{foliage::Element, material::MaterialParams};

use crate::device::{RenderError, Result};
use std::hash::{DefaultHasher, Hash, Hasher};

#[derive(Default, Debug, PartialEq, Clone, Copy)]
pub(crate) struct Anatomy {
    pub(crate) span: [f32; 4],
    pub(crate) outline: [f32; 8],
    pub(crate) geometry: u64,
}

/// Blade dimensions in metres, excluding the connector and independent of
/// the simplification ladder. Hand-authored elements may have no connector.
pub(crate) fn anatomy(element: &Element) -> Result<Anatomy> {
    let mut key = DefaultHasher::new();
    let mut vertices = 0..element.positions.len();
    let mut indices = 0..element.indices.len();
    if let Some(a) = &element.anatomy {
        vertices = a.vertices.clone();
        indices = a.indices.clone();
        (a.unit as u8).hash(&mut key);
        a.sections.hash(&mut key);
    }
    let invalid = || RenderError::InvalidInput("leaf anatomy outside element".into());
    let blade = element
        .positions
        .get(vertices.clone())
        .ok_or_else(invalid)?;
    element
        .indices
        .get(indices)
        .ok_or_else(invalid)?
        .hash(&mut key);
    if !element.coords.is_empty() {
        let coords = element
            .coords
            .get(2 * vertices.start..2 * vertices.end)
            .ok_or_else(invalid)?;
        bytemuck::cast_slice::<f32, u8>(coords).hash(&mut key);
    }
    let mut span = [0.; 3];
    if let Some(first) = blade.first() {
        let (mut lo, mut hi) = (*first, *first);
        for &p in blade {
            [p.x, p.y, p.z].map(f64::to_bits).hash(&mut key);
            lo.x = lo.x.min(p.x);
            lo.y = lo.y.min(p.y);
            lo.z = lo.z.min(p.z);
            hi.x = hi.x.max(p.x);
            hi.y = hi.y.max(p.y);
            hi.z = hi.z.max(p.z);
        }
        let size = hi - lo;
        span = [size.y, size.x, size.z];
    }
    Ok(Anatomy {
        outline: element.anatomy.as_ref().map_or([0.; 8], |a| a.outline),
        geometry: key.finish(),
        span: [span[0], span[1], span[2], element.section_roundness].map(|x| x as f32),
    })
}

pub(super) fn inputs(m: &MaterialParams, anatomy: Anatomy) -> super::Inputs<20> {
    let mut values = [0.; 20];
    values[..8].copy_from_slice(
        &[
            m.vein_scale,
            m.vein_contrast,
            m.thickness,
            0., // Gloss is applied to the filtered roughness variation at draw time.
            m.blade_grain_scale,
            m.blade_grain_strength,
            m.margin_width,
            m.blade_mottle_scale,
        ]
        .map(|x| x as f32),
    );
    values[8..12].copy_from_slice(&anatomy.span);
    values[12..].copy_from_slice(&anatomy.outline);
    super::Inputs {
        values,
        geometry: anatomy.geometry,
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
        let source = include_str!("../shaders/transmission.wgsl").to_owned()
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
        light[i] = leaf_scatter(n,eye,-n,vec3f(1),vec3f(0),vec4f(1),shape.zw,diffuse,1.0).g;
    }
    // At level eight reserve the diagnostic light channels for a sweep
    // across all seven rays and down a line crossing the oak's sinuses.
    if (mip == 8) {
        let index = (min(f32(id.x),12.0)-6.0)*0.5;
        let angle = index*0.47;
        let radius = 0.67-0.032*index*index;
        let arc = vec2f(0.085+radius*cos(angle),0.5+radius*sin(angle)/1.22);
        let axial = vec2f((f32(id.x)+0.5)/32.0,0.735);
        light = vec4f(textureLoad(b,vec2i(1024.0*arc),i32(id.z),0).z,
                          textureLoad(b,vec2i(1024.0*axial),i32(id.z),0).z,0,0);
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
        let cache = Cache::<20>::new(&gpu, shaders::leaf_bake(), wgpu::AddressMode::ClampToEdge);
        let pair = Pair::new(&gpu, 26);
        let base = [
            7., 0.55, 0.6, 0.25, 90., 0.32, 0.05, 5., 0.12, 0.034, 0.016, 0.12, 0., 0., 0., 0., 0.,
            0., 0., 0.,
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

    #[test]
    fn signed_coverage_resolves_maple_rays_oak_lobes_and_opaque_needles() {
        use telperion_core::presets::Preset;
        let Some(gpu) = super::super::test_gpu() else {
            return;
        };
        let cache = Cache::<20>::new(&gpu, shaders::leaf_bake(), wgpu::AddressMode::ClampToEdge);
        let pair = Pair::new(&gpu, 3);
        assert_eq!(pair.layer_bytes(), 11_184_808);
        for (layer, id) in ["japanese-maple", "oregon-white-oak", "norway-spruce"]
            .iter()
            .enumerate()
        {
            let f = Preset::from_id(id).unwrap().parameters();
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
        m.transmission_strength = 0.45;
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
