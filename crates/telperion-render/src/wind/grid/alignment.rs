//! The same shader the light, wood and leaf passes call. Compare a nested
//! collar from either side and a tip addressed through both page layouts.
use super::*;
use crate::wind::Limb;
use wgpu::util::DeviceExt;

const PROBE: &str = r#"
@group(0) @binding(0) var<storage, read> limbs: array<LimbPose>;
@group(0) @binding(1) var<storage, read_write> out: array<vec4f>;
fn twig_slot_count() -> u32 { return 0u; }
fn twig_slot(k: u32) -> mat3x4f { return mat3x4f(); }
@compute @workgroup_size(1)
fn check(@builtin(global_invocation_id) id: vec3u) {
    let frame = vec4f(-3,2,0.6,0.8);
    let sway = vec3f(0.03,-0.04,0.125);
    let descriptor = vec3f(0, 3, f32(id.x)*0.25);
    let collar = vec3f(0, 4, 0);
    let tip = vec3f(0, 6, 0);
    let parent = forest_wind(collar, frame, 8., sway, descriptor, 1u, BASE_OWNER, false);
    let child = forest_wind(collar, frame, 8., sway, descriptor, 2u, BASE_OWNER, false);
    let wood = forest_wind(tip, frame, 8., sway, descriptor, 1u, CURVE_OWNER, false);
    let leaf = forest_wind(tip, frame, 8., sway, descriptor, 1u, DETAIL_OWNER, true);
    let caster = forest_wind(tip, frame, 8., sway, descriptor, 2u, BASE_OWNER, true);
    let mid = forest_wind(tip, frame, 8., sway, vec3f(3,3,-1), 2u, BASE_OWNER, false);
    out[id.x] = vec4f(distance(parent.pos,child.pos), distance(wood.pos,leaf.pos),
        distance(caster.pos,wood.pos), distance(mid.pos,wood.pos));
}
"#;

#[test]
fn collar_and_page_owners_stay_locked_during_gust_and_glide() {
    let Ok(gpu) = pollster::block_on(Gpu::request(None)) else {
        return;
    };
    let mut grid = Grid::new(&gpu);
    let label = Some("wind alignment");
    let module = crate::shaders::module(
        &gpu,
        label.unwrap(),
        [
            include_str!("../../shaders/wind.wgsl"),
            include_str!("../../shaders/forest_wind.wgsl"),
            PROBE,
        ]
        .join("\n"),
    );
    let pipeline = gpu
        .device
        .create_compute_pipeline(&ComputePipelineDescriptor {
            label,
            layout: None,
            module: &module,
            entry_point: Some("check"),
            compilation_options: Default::default(),
            cache: None,
        });
    let mut limbs = [Limb::IDENTITY; 6];
    // Disjoint owner numbers exercise both directions of the page map.
    for (joint, hero) in [0, 2, 1].into_iter().enumerate() {
        limbs[hero].set_mid(joint as u32, 3.);
        let row = &mut limbs[3 + joint];
        row.pose.dir = [0., 1., 0., 0.];
        row.pose.base_rest = [0., joint as f32 * 2., 0., 0.04];
        row.pose.base_world[3] = [3., 0., 1.][joint];
        row.set_caster_owner(hero as u32);
    }
    Limb::set_mid_weight(&mut limbs[3..], 1.);
    let input = gpu.device.create_buffer_init(&util::BufferInitDescriptor {
        label,
        contents: bytemuck::cast_slice(&limbs),
        usage: BufferUsages::STORAGE,
    });
    let mut tree_words = [[0.0_f32; 4]; 13];
    tree_words[0] = [-3., 0., 2., 0.];
    tree_words[1] = [0.6, 0.8, 0., 8.];
    let trees_buf = gpu.device.create_buffer_init(&util::BufferInitDescriptor {
        label: Some("wind alignment trees"),
        contents: bytemuck::cast_slice(&tree_words),
        usage: BufferUsages::STORAGE,
    });
    let jobs_data: [[u32; 4]; 2] = [[1, 0, 0, 0], [3, 3, 0, 1.0_f32.to_bits()]];
    let jobs_buf = gpu.device.create_buffer_init(&util::BufferInitDescriptor {
        label: Some("wind alignment jobs"),
        contents: bytemuck::cast_slice(&jobs_data),
        usage: BufferUsages::STORAGE,
    });
    let mid_mod =
        crate::shaders::module(&gpu, "forest mid wind", crate::shaders::forest_mid_wind());
    let mid_pipe = gpu
        .device
        .create_compute_pipeline(&ComputePipelineDescriptor {
            label: Some("forest mid wind"),
            layout: None,
            module: &mid_mod,
            entry_point: Some("eval_mid_joints"),
            compilation_options: Default::default(),
            cache: None,
        });
    let mut held = None;
    crate::buffer::reserve(
        &gpu,
        &mut held,
        "joint distances",
        BufferUsages::STORAGE | BufferUsages::COPY_SRC,
        80,
    );
    let held = held.unwrap();
    let [domain, field, sampler] = grid.bindings.entries();
    let mid_group = gpu.device.create_bind_group(&BindGroupDescriptor {
        label: Some("wind alignment mid"),
        layout: &mid_pipe.get_bind_group_layout(0),
        entries: &[
            BindGroupEntry {
                binding: 0,
                resource: trees_buf.as_entire_binding(),
            },
            BindGroupEntry {
                binding: 1,
                resource: jobs_buf.as_entire_binding(),
            },
            BindGroupEntry {
                binding: 2,
                resource: input.as_entire_binding(),
            },
            domain,
            field,
            sampler,
        ],
    });
    let [domain, field, sampler] = grid.bindings.entries();
    let group = gpu.device.create_bind_group(&BindGroupDescriptor {
        label,
        layout: &pipeline.get_bind_group_layout(0),
        entries: &[
            BindGroupEntry {
                binding: 0,
                resource: input.as_entire_binding(),
            },
            BindGroupEntry {
                binding: 1,
                resource: held.buffer().as_entire_binding(),
            },
            domain,
            field,
            sampler,
        ],
    });
    let mut encoder = gpu.encoder(&Default::default());
    for _ in 0..8 {
        grid.pulse(-7., 2., 15., 8., 0.);
    }
    grid.record(&gpu, &mut encoder, &SceneRow::default(), 0.5, None);
    {
        let mut pass = encoder.begin_compute_pass(&Default::default());
        pass.set_pipeline(&mid_pipe);
        pass.set_bind_group(0, &mid_group, &[]);
        pass.dispatch_workgroups(1, 1, 1);
    }
    {
        let mut pass = encoder.begin_compute_pass(&Default::default());
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &group, &[]);
        pass.dispatch_workgroups(5, 1, 1);
    }
    gpu.submit([encoder.finish()]);
    let bytes = crate::buffer::read(&gpu, &held).unwrap();
    let distances: &[[f32; 4]] = bytemuck::cast_slice(&bytes[..80]);
    println!("collar, foliage, caster and Mid distances (m): {distances:?}");
    for sample in distances {
        assert_eq!(sample[..3], [0.; 3]);
    }
    assert_eq!(distances[0][3], 0.);
    assert!(distances[4][3] > 0.05);
}
