use super::pair::Pair;
use crate::{
    device::Gpu,
    later::{Later, Module},
};
use telperion_core::material::MaterialParams;
use wgpu::util::DeviceExt;

pub(super) struct Graph {
    curvature: Later<wgpu::ComputePipeline>,
    surface: Later<wgpu::ComputePipeline>,
    mip: Later<wgpu::ComputePipeline>,
}

impl Graph {
    pub(super) fn new(gpu: &Gpu, module: &Module) -> Self {
        let make = |entry| super::baking(gpu, module, entry);
        Self {
            curvature: make("bake_curvature"),
            surface: make("bake_surface"),
            mip: make("bake_mip"),
        }
    }

    #[cfg(any(test, target_arch = "wasm32"))]
    pub(super) fn programs(&self) -> [&dyn crate::later::Needed; 3] {
        [&self.curvature, &self.surface, &self.mip]
    }

    pub(super) fn bake<const N: usize>(
        &self,
        gpu: &Gpu,
        height: &wgpu::ComputePipeline,
        pair: &Pair,
        layers: &[(u32, [f32; N])],
    ) {
        let edge = pair.edge();
        // Submissions on this queue are ordered. Each layer overwrites the
        // two scratch maps before sampling them.
        let scratch = |label| {
            let tex = gpu.device.create_texture(&wgpu::TextureDescriptor {
                label: Some(label),
                size: wgpu::Extent3d {
                    width: edge,
                    height: edge,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba16Float,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::STORAGE_BINDING,
                view_formats: &[],
            });
            let view = tex.create_view(&Default::default());
            (tex, view)
        };
        let (height_tex, height_view) = scratch("bark bake height scratch");
        let (curv_tex, curv_view) = scratch("bark bake curvature scratch");

        for &(layer, inputs) in layers {
            self.bake_layer(gpu, height, pair, &height_view, &curv_view, layer, &inputs);
        }
        height_tex.destroy();
        curv_tex.destroy();
    }

    #[allow(clippy::too_many_arguments)]
    fn bake_layer(
        &self,
        gpu: &Gpu,
        height: &wgpu::ComputePipeline,
        pair: &Pair,
        height_view: &wgpu::TextureView,
        curv_view: &wgpu::TextureView,
        layer: u32,
        inputs: &[f32],
    ) {
        let edge = pair.edge();
        let groups = edge.div_ceil(8);
        let uniform = gpu
            .device
            .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("bark bake inputs"),
                contents: bytemuck::cast_slice(inputs),
                usage: wgpu::BufferUsages::UNIFORM,
            });
        let mut encoder = gpu.encoder(&Default::default());

        // Pass 1: fracture-mechanics height + fibres + plate tone + flecking.
        {
            let g0 = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("bark height g0"),
                layout: &height.get_bind_group_layout(0),
                entries: &[wgpu::BindGroupEntry {
                    binding: 0,
                    resource: uniform.as_entire_binding(),
                }],
            });
            let g1 = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("bark height g1"),
                layout: &height.get_bind_group_layout(1),
                entries: &[wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(height_view),
                }],
            });
            let mut pass = encoder.begin_compute_pass(&Default::default());
            pass.set_pipeline(height);
            pass.set_bind_group(0, &g0, &[]);
            pass.set_bind_group(1, &g1, &[]);
            pass.dispatch_workgroups(groups, groups, 1);
        }

        // Pass 2: directional slope-blur erosion, multi-scale curvature, and horizon cavity AO.
        {
            let g0 = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("bark curvature g0"),
                layout: &self.curvature.get_bind_group_layout(0),
                entries: &[wgpu::BindGroupEntry {
                    binding: 0,
                    resource: uniform.as_entire_binding(),
                }],
            });
            let g1 = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("bark curvature g1"),
                layout: &self.curvature.get_bind_group_layout(1),
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(curv_view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::TextureView(height_view),
                    },
                ],
            });
            let mut pass = encoder.begin_compute_pass(&Default::default());
            pass.set_pipeline(&self.curvature);
            pass.set_bind_group(0, &g0, &[]);
            pass.set_bind_group(1, &g1, &[]);
            pass.dispatch_workgroups(groups, groups, 1);
        }

        // Pass 3: mip 0 Scharr normal, eroded height, cavity, roughness, lichen rosettes, detail.
        let mut prev_views = pair.mip_views(layer, 0);
        {
            let g0 = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("bark surface g0"),
                layout: &self.surface.get_bind_group_layout(0),
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: uniform.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::TextureView(&prev_views[0]),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: wgpu::BindingResource::TextureView(&prev_views[1]),
                    },
                ],
            });
            let g1 = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("bark surface g1"),
                layout: &self.surface.get_bind_group_layout(1),
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::TextureView(height_view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: wgpu::BindingResource::TextureView(curv_view),
                    },
                ],
            });
            let mut pass = encoder.begin_compute_pass(&Default::default());
            pass.set_pipeline(&self.surface);
            pass.set_bind_group(0, &g0, &[]);
            pass.set_bind_group(1, &g1, &[]);
            pass.dispatch_workgroups(groups, groups, 1);
        }

        // Pass 4: exact 2x2 hierarchical mip chain with Toksvig normal-variance roughness.
        let mip_g0_layout = self.mip.get_bind_group_layout(0);
        let mip_g1_layout = self.mip.get_bind_group_layout(1);
        for mip in 1..pair.mip_count() {
            let dst_views = pair.mip_views(layer, mip);
            let g0 = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("bark mip g0"),
                layout: &mip_g0_layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::TextureView(&dst_views[0]),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: wgpu::BindingResource::TextureView(&dst_views[1]),
                    },
                ],
            });
            let g1 = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("bark mip g1"),
                layout: &mip_g1_layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 3,
                        resource: wgpu::BindingResource::TextureView(&prev_views[0]),
                    },
                    wgpu::BindGroupEntry {
                        binding: 4,
                        resource: wgpu::BindingResource::TextureView(&prev_views[1]),
                    },
                ],
            });
            let mut pass = encoder.begin_compute_pass(&Default::default());
            pass.set_pipeline(&self.mip);
            pass.set_bind_group(0, &g0, &[]);
            pass.set_bind_group(1, &g1, &[]);
            let n = (edge >> mip).div_ceil(8);
            pass.dispatch_workgroups(n, n, 1);
            prev_views = dst_views;
        }

        gpu.submit([encoder.finish()]);
    }
}

pub(super) fn inputs(m: &MaterialParams) -> super::Inputs {
    super::Inputs {
        geometry: 0,
        values: telperion_materials::BarkBakeInputs::from_material(m).values,
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use crate::{
        buffer,
        device::Gpu,
        material_atlas::{Anatomy, MaterialAtlas, Pair},
        shaders,
    };

    fn material() -> MaterialParams {
        MaterialParams {
            ridge_scale: 0.03,
            plate_scale: 0.055,
            furrow_strength: 0.55,
            mature_radius: 0.12,
            mature_furrow_strength: 0.73,
            bark_roughness: 0.65,
            roughness_detail: 0.18,
            cavity_strength: 0.7,
            bark_grain_scale: 0.003,
            bark_grain_strength: 0.28,
            lichen_scale: 0.03,
            lichen_coverage: 0.43,
            bark_mottle_scale: 0.16,
            ..Default::default()
        }
    }

    #[test]
    fn pores_do_not_activate_plates_or_curls_without_ridges() {
        let Some(gpu) = super::super::test_gpu() else {
            return;
        };
        let mut atlas = MaterialAtlas::new(&gpu);
        let mut m = MaterialParams {
            ridge_scale: 0.0,
            lenticel_strength: 0.5,
            lenticel_length: 0.01,
            lenticel_density: 10.0,
            peel_curl: 0.6,
            ..material()
        };
        atlas.hero(&gpu, &m, Anatomy::default());
        atlas.bake(&gpu);
        let smooth = texels(&gpu, &atlas.bark.pair, 0);
        m.plate_scale = 0.0;
        m.peel_curl = 0.0;
        atlas.hero(&gpu, &m, Anatomy::default());
        atlas.bake(&gpu);
        assert!(smooth == texels(&gpu, &atlas.bark.pair, 0));
    }

    // The production pair has no COPY_SRC usage. Sample a 32² grid of
    // fixed UVs at every mip through the same views the draw binds.
    fn texels(gpu: &Gpu, pair: &Pair, layer: u32) -> Vec<u8> {
        probe(gpu, pair, layer, false)
    }

    fn probe_source(layer: u32, young: bool) -> String {
        let hero = shaders::wood(true);
        let roughness = hero
            .split_once("fn bark_roughness(")
            .unwrap()
            .1
            .split_once("fn bark_mesh_lift(")
            .unwrap()
            .0;
        let math = telperion_materials::wgsl::MATERIAL_MATH;
        format!(
            r#"{math}
struct BarkSample {{ normal: vec3f, height: f32, cavity: f32, detail: vec4f }}
fn bark_roughness({roughness}
@group(0) @binding(0) var a: texture_2d_array<f32>;
@group(0) @binding(1) var b: texture_2d_array<f32>;
@group(0) @binding(2) var<storage,read_write> result: array<vec2u>;
@compute @workgroup_size(8,8)
fn probe(@builtin(global_invocation_id) id: vec3u) {{
    let p = vec2i((id.xy * 32u + 15u) >> vec2u(id.z));
    let first = textureLoad(a, p, {layer}, i32(id.z));
    var second = textureLoad(b, p, {layer}, i32(id.z));
    if ({young}) {{
        let sample = BarkSample(vec3f(0,0,1), first.z - 128.0 / 255.0, first.w,
            vec4f(second.xy, 2.0 * (second.zw - 128.0 / 255.0)));
        // A 5 cm branch below the 12 cm mature threshold.
        second.x = bark_roughness(sample, 0.65, 0.18, 0.55,
            smoothstep(0.12f, 0.2f, 0.05f), 0.0, 0.0);
    }}
    result[id.x + 32u * id.y + 1024u * id.z] = vec2u(pack4x8unorm(first), pack4x8unorm(second));
}}"#
        )
    }

    fn probe(gpu: &Gpu, pair: &Pair, layer: u32, young: bool) -> Vec<u8> {
        let shader = shaders::module(gpu, "bark probe", probe_source(layer, young));
        let pipeline = gpu
            .device
            .create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                label: Some("bark probe"),
                layout: None,
                module: &shader,
                entry_point: Some("probe"),
                compilation_options: Default::default(),
                cache: None,
            });
        let mut held = None;
        buffer::reserve(
            gpu,
            &mut held,
            "bark probe",
            wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
            1024 * 8 * 11,
        );
        let output = held.unwrap();
        let group = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("bark probe"),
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
            pass.dispatch_workgroups(4, 4, 11);
        }
        gpu.submit([encoder.finish()]);
        buffer::read(gpu, &output).unwrap()
    }

    #[test]
    fn mixed_forest_storage_scales_with_materials_not_tree_count() {
        let Some(gpu) = super::super::test_gpu() else {
            return;
        };
        let mut atlas = MaterialAtlas::new(&gpu);
        assert_eq!(atlas.bytes(), 22_369_616);
        for i in 0..1024 {
            let mut m = material();
            m.ridge_scale += f64::from(i % 4) * 0.001;
            m.vein_scale += f64::from(i % 4) * 0.001;
            let a = atlas.assign(&gpu, &m, Anatomy::default(), None).unwrap();
            atlas.commit(&gpu, a);
            atlas.bake(&gpu);
        }
        assert_eq!(atlas.live_layers(), [4, 4]);
        assert_eq!(atlas.bytes(), 89_478_464);
    }

    #[test]
    fn same_bark_in_hero_and_nonzero_forest_slot() {
        let Some(gpu) = super::super::test_gpu() else {
            return;
        };
        let mut hero = MaterialAtlas::new(&gpu);
        let mut forest = MaterialAtlas::new(&gpu);
        let blade = Anatomy::default();
        hero.hero(&gpu, &material(), blade);
        hero.bake(&gpu);
        for (index, m) in [MaterialParams::default(), material()]
            .into_iter()
            .enumerate()
        {
            let assignment = forest.assign(&gpu, &m, blade, None).unwrap();
            assert_eq!(assignment.layers[0], index as u32);
            forest.commit(&gpu, assignment);
        }
        forest.bake(&gpu);
        let expected = texels(&gpu, &hero.bark.pair, 0);
        assert!(expected == texels(&gpu, &forest.bark.pair, 1));
        assert!(expected != texels(&gpu, &forest.bark.pair, 0));
        assert_eq!(forest.bytes(), 2 * 11_184_808 + 11_184_808);
    }

    #[test]
    fn mature_endpoint_only_changes_roughness_and_dormant_grain_changes_nothing() {
        let Some(gpu) = super::super::test_gpu() else {
            return;
        };
        let mut atlas = MaterialAtlas::new(&gpu);
        let mut m = MaterialParams {
            mature_radius: 0.12,
            bark_grain_strength: 0.0,
            ..material()
        };
        atlas.hero(&gpu, &m, Anatomy::default());
        atlas.bake(&gpu);
        let expected = texels(&gpu, &atlas.bark.pair, 0);
        m.bark_grain_scale = 0.018;
        atlas.hero(&gpu, &m, Anatomy::default());
        atlas.bake(&gpu);
        assert!(expected == texels(&gpu, &atlas.bark.pair, 0));
        let young = probe(&gpu, &atlas.bark.pair, 0, true);
        m.mature_furrow_strength = 0.95;
        atlas.hero(&gpu, &m, Anatomy::default());
        atlas.bake(&gpu);
        let mature = texels(&gpu, &atlas.bark.pair, 0);
        assert!(expected != mature);
        assert!(young == probe(&gpu, &atlas.bark.pair, 0, true));

        // Zero grain scale must keep grain strength completely dormant (including oak_furrow).
        let mut zero_scale = MaterialParams {
            plate_scale: 0.05,
            bark_grain_scale: 0.0,
            bark_grain_strength: 0.0,
            ..material()
        };
        atlas.hero(&gpu, &zero_scale, Anatomy::default());
        atlas.bake(&gpu);
        let base_zero = texels(&gpu, &atlas.bark.pair, 0);
        zero_scale.bark_grain_strength = 0.25;
        atlas.hero(&gpu, &zero_scale, Anatomy::default());
        atlas.bake(&gpu);
        assert!(
            base_zero == texels(&gpu, &atlas.bark.pair, 0),
            "bark_grain_strength must remain dormant when bark_grain_scale == 0"
        );
    }

    #[test]
    fn fixed_uv_walk_preserves_detail_across_every_bake_dial() {
        let Some(gpu) = super::super::test_gpu() else {
            return;
        };
        let mut atlas = MaterialAtlas::new(&gpu);
        let mut bake = |values| {
            atlas.bark.restate(0, values);
            atlas.bake(&gpu);
            texels(&gpu, &atlas.bark.pair, 0)
        };
        let values = inputs(&material()).values;
        let a = bake(values);
        let normals = |image: &[u8]| {
            image
                .chunks_exact(8)
                .map(|v| v[0].abs_diff(128) as usize + v[1].abs_diff(128) as usize)
                .sum::<usize>()
        };
        assert!(normals(&a[..8192]) > 1024 * 10);
        assert_eq!(normals(&a[8192 * 9..]), 0);
        // The last three only fill the vector.
        for i in 0..13 {
            let mut next = values;
            next[i] += 0.01;
            let b = bake(next);
            let mut worst_mean = 0.0_f32;
            for (left, right) in a.chunks_exact(8192).zip(b.chunks_exact(8192)) {
                for channel in 0..8 {
                    let mad = left
                        .iter()
                        .zip(right)
                        .skip(channel)
                        .step_by(8)
                        .map(|(x, y)| x.abs_diff(*y) as f32)
                        .sum::<f32>()
                        / 1024.;
                    worst_mean = worst_mean.max(mad);
                }
            }
            assert!(
                worst_mean > 0.0 && worst_mean < 16.0,
                "dial {i} moved a channel by {worst_mean}/255"
            );
        }
    }

    #[test]
    fn lichen_fades_to_its_resolved_mean() {
        crate::shader_tests::check("lichen probe", &probe_source(0, false)).unwrap();
        let Some(gpu) = super::super::test_gpu() else {
            return;
        };
        let mut atlas = MaterialAtlas::new(&gpu);
        let mut worst = 0.0_f64;
        for scale in [0.015, 0.04, 1.0] {
            for share in [0.25, 0.5, 0.75, 1.0] {
                let m = MaterialParams {
                    lichen_scale: scale,
                    lichen_coverage: share,
                    ..material()
                };
                atlas.hero(&gpu, &m, Anatomy::default());
                atlas.bake(&gpu);
                let bytes = texels(&gpu, &atlas.bark.pair, 0);
                let mean = |mip: usize| {
                    bytes
                        .chunks_exact(8192)
                        .nth(mip)
                        .unwrap()
                        .chunks_exact(8)
                        .map(|v| f64::from(v[5]))
                        .sum::<f64>()
                        / (1024.0 * 255.0)
                };
                let (near, far) = (mean(0), mean(10));
                eprintln!("lichen {scale} {share}: {near:.4} -> {far:.4}");
                assert!(near > 0.0);
                worst = worst.max((near - far).abs());
            }
        }
        assert!(worst <= 0.015, "lichen mean shifted by {worst}");
    }

    #[test]
    fn both_draws_use_the_same_uv_projection_and_normal_decode() {
        let hero = shaders::wood(true);
        let forest = shaders::forest_wood();
        fn sampler(src: &str) -> &str {
            src.split_once("struct BarkSample")
                .unwrap()
                .1
                .split_once("fn bark_mesh_lift(")
                .unwrap()
                .0
        }
        assert_eq!(sampler(&hero), sampler(&forest));
        assert!(hero.contains("i32(u.atlas_layers.x)"));
        assert!(forest.contains("i32(mat.atlas_layers.x)"));
    }

    #[test]
    fn baked_atlas_is_periodic_across_both_tile_boundaries() {
        let Some(gpu) = super::super::test_gpu() else {
            return;
        };
        let mut atlas = MaterialAtlas::new(&gpu);
        atlas.hero(&gpu, &material(), Anatomy::default());
        atlas.bake(&gpu);
        let src = format!(
            "{}\n{}",
            shaders::bark_bake(),
            r#"
@group(0) @binding(3) var<storage, read_write> probe_out: array<vec4f>;
@compute @workgroup_size(64)
fn seam_direct(@builtin(global_invocation_id) id: vec3u) {
    let k = id.x;
    if (k >= 1024u) { return; }
    let t = (f32(k) + 0.5) / 1024.0;
    let px = vec2f(1.0 / 1024.0);
    let a = synthesize_height(vec2f(0.0005, t), px, params);
    let b = synthesize_height(vec2f(1.0005, t), px, params);
    let c = synthesize_height(vec2f(t, 0.0005), px, params);
    let d = synthesize_height(vec2f(t, 1.0005), px, params);
    probe_out[k] = vec4f(abs(a.x - b.x), abs(a.y - b.y), abs(c.x - d.x), abs(c.y - d.y));
}"#
        );
        let module = shaders::module(&gpu, "seam direct", src);
        let pipe = gpu
            .device
            .create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                label: Some("seam direct"),
                layout: None,
                module: &module,
                entry_point: Some("seam_direct"),
                compilation_options: Default::default(),
                cache: None,
            });
        let uniform = gpu
            .device
            .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("seam inputs"),
                contents: bytemuck::bytes_of(&inputs(&material()).values),
                usage: wgpu::BufferUsages::UNIFORM,
            });
        let mut held = None;
        buffer::reserve(
            &gpu,
            &mut held,
            "seam direct",
            wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
            1024 * 16,
        );
        let out = held.unwrap();
        let bg = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &pipe.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: uniform.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: out.buffer().as_entire_binding(),
                },
            ],
        });
        let mut enc = gpu.encoder(&Default::default());
        {
            let mut pass = enc.begin_compute_pass(&Default::default());
            pass.set_pipeline(&pipe);
            pass.set_bind_group(0, &bg, &[]);
            pass.dispatch_workgroups(16, 1, 1);
        }
        gpu.submit([enc.finish()]);
        let raw = buffer::read(&gpu, &out).unwrap();
        let rows: &[[f32; 4]] = bytemuck::cast_slice(&raw);
        let max_c = |c: usize| rows.iter().map(|r| r[c]).fold(0.0f32, f32::max);
        let (dx_h, dx_f, dy_h, dy_f) = (max_c(0), max_c(1), max_c(2), max_c(3));
        eprintln!(
            "direct periodicity max diff: x=(h:{dx_h:.6}, f:{dx_f:.6}) y=(h:{dy_h:.6}, f:{dy_f:.6})"
        );
        assert!(
            dx_h < 1e-4 && dx_f < 1e-4 && dy_h < 1e-4 && dy_f < 1e-4,
            "synthesize_height broke periodicity: x=({dx_h},{dx_f}) y=({dy_h},{dy_f})"
        );
    }

    #[test]
    fn cpu_bark_bake_matches_gpu_atlas_across_mips() {
        let Some(gpu) = super::super::test_gpu() else {
            return;
        };
        let oak = telperion_core::presets::Preset::from_id("oregon-white-oak")
            .unwrap()
            .parameters()
            .material;
        let mut torn = oak;
        torn.bark_fibre = 1.0;
        torn.ridge_scale = 0.06;
        let mut half_papery = torn;
        half_papery.peel_curl = 0.04;
        let mut layered = oak;
        layered.bark_shedding = 0.27;
        layered.plate_cell_scale = 0.04;
        layered.mature_furrow_strength = 0.6;
        let mut half_layered = layered;
        half_layered.furrow_strength = 0.19;
        half_layered.mature_furrow_strength = 0.19;
        let share = telperion_materials::BarkBakeInputs::from_material(&half_layered).values[14];
        assert!((0.4..0.6).contains(&share), "half layered: {share}");
        for material in [oak, torn, half_papery, layered, half_layered] {
            cpu_matches_gpu(&gpu, &material);
        }
    }

    fn cpu_matches_gpu(gpu: &Gpu, material: &MaterialParams) {
        let mut atlas = MaterialAtlas::new(gpu);
        atlas.hero(gpu, material, Anatomy::default());
        atlas.bake(gpu);
        let gpu_bytes = texels(gpu, &atlas.bark.pair, 0);

        let inputs = telperion_materials::BarkBakeInputs::from_material(material);
        let cpu = telperion_materials::cpu::bake_bark_maps(&inputs, 1024, true);

        let mut max_mip_mad = 0.0f32;
        for mip in 0..11u32 {
            let edge = 1024usize >> mip;
            let cpu_a = cpu.mip_a(mip).unwrap();
            let cpu_b = cpu.mip_b(mip).unwrap();
            let gpu_slice = &gpu_bytes[(mip as usize) * 8192..(mip as usize + 1) * 8192];
            let mut sum = 0.0f32;
            for py in 0..32u32 {
                for px in 0..32u32 {
                    let gx = ((px * 32 + 15) >> mip) as usize;
                    let gy = ((py * 32 + 15) >> mip) as usize;
                    let c_off = (gy * edge + gx) * 4;
                    let g_off = ((py * 32 + px) * 8) as usize;
                    for c in 0..4 {
                        sum += gpu_slice[g_off + c].abs_diff(cpu_a[c_off + c]) as f32;
                        sum += gpu_slice[g_off + 4 + c].abs_diff(cpu_b[c_off + c]) as f32;
                    }
                }
            }
            let mad = sum / (1024.0 * 8.0);
            max_mip_mad = max_mip_mad.max(mad);
            assert!(
                mad < 1.5,
                "CPU vs GPU bark atlas diverged at mip {mip}: MAD = {mad:.3}/255"
            );
        }
        eprintln!("CPU vs GPU bark atlas max mip MAD: {max_mip_mad:.4}/255");
    }
}

// These contracts need the private production bake and its texture views.
#[cfg(all(test, not(target_arch = "wasm32")))]
#[path = "../../tests/bark/live.rs"]
mod live;

#[cfg(all(test, not(target_arch = "wasm32")))]
#[path = "gallery.rs"]
mod gallery;
