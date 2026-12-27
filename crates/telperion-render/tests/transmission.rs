//! Evaluate the production blade term on the GPU with known directions and visibility.
use crate::common;

#[test]
fn shadow_blocks_transmission_and_a_lit_backface_obeys_the_row() {
    let Some(gpu) = common::gpu() else { return };
    let source = telperion_materials::wgsl::MATERIAL_MATH.to_owned()
        + telperion_materials::wgsl::CROWN_LIGHT
        + include_str!("../src/shaders/canopy.wgsl")
        + r#"
fn probe(n: vec3f, eye: vec3f, sun: vec3f, tint: vec3f, strength: f32, depth: f32, visibility: f32) -> vec4f {
    let t = leaf_optical_transmittance(vec4f(tint,strength), depth/(1.0+depth), 0.5, false, 0.0);
    return vec4f(leaf_scatter(n,eye,sun,vec3f(visibility),vec3f(0),t,0.0),0.0);
}
@group(0) @binding(0) var<storage, read_write> result: array<vec4<f32>>;
@compute @workgroup_size(1) fn main() {
    let n = vec3<f32>(0.0, 0.0, -1.0);
    let eye = n;
    let sun = -n;
    let tint = vec3<f32>(0.2, 0.6, 0.1);
    result[0] = probe(n, eye, sun, tint, 0.8, 0.5, 0.0);
    result[1] = probe(n, eye, sun, tint, 0.8, 0.5, 1.0);
    result[2] = probe(n, eye, sun, tint, 0.4, 0.5, 1.0);
    result[3] = probe(n, eye, sun, tint, 0.8, 1.0, 1.0);
    result[4] = probe(n, eye, -sun, tint, 0.8, 0.5, 1.0);
    result[5] = probe(n, eye, sun, tint, 0.8, 0.5, 0.5);
    result[6] = probe(n, eye, sun, tint, 0.0, 0.5, 1.0);
    let row = vec4f(tint,0.8);
    result[7] = vec4f(leaf_optical_transmittance(row,0.5,0.0,false,0.0),0.0);
    result[8] = vec4f(leaf_optical_transmittance(row,0.5,0.0,true,0.0),0.0);
    result[9] = vec4f(leaf_optical_transmittance(row,0.5,0.01,false,0.0),0.0);
    result[10] = vec4f(leaf_optical_transmittance(row,0.5,0.5,false,1.0),0.0);
    result[11] = vec4f(leaf_scatter(n,eye,sun,vec3f(0),vec3f(0),tint,1.0),0.0);

    let angles = array<vec2f,6>(vec2f(15,0),vec2f(30,0),vec2f(45,0),
        vec2f(0,45),vec2f(35,45),vec2f(75,75));
    for (var i=0u; i<6u; i++) {
        let a = radians(angles[i]);
        let v = vec3f(sin(a.x),0,-cos(a.x));
        let l = vec3f(-sin(a.y),0,cos(a.y));
        let t = leaf_scatter(n,v,l,vec3f(1),vec3f(0),vec3f(1),0.0);
        result[12u+i] = vec4f(t.x, -dot(n,l), -dot(v,l), 0.0);
    }

    let seed = vec2f(0.25, 0.625);
    for (var i=0u; i<4u; i++) {
        let pixel = select(0.002, 1.0, i == 3u);
        let radial = select(vec2f(1,0), vec2f(-1,0), i == 1u);
        let floret = select(seed, vec2f(0.86, 0.32), i == 2u);
        let p = petal_surface(vec2f(0.62,0.28), vec2f(pixel), floret, radial);
        result[36u+i] = vec4f(p.tint,p.thickness);
        result[40u+i] = vec4f(p.slope,p.nap,0.0);
    }
    let coord = vec2f(0.75, 0.25);
    for (var i=0u; i<3u; i++) {
        let amount = f32(i) * 0.5;
        let d = leaf_expansion(vec2f(0.02,0.08), coord.x, seed, amount);
        let c = leaf_flush(tint, coord, seed, 0.8, amount);
        let curl = leaf_surface_curl(coord, seed, 0.55, amount, 0.12, 0.0, vec2f(0.02, 0.0));
        let pivot = leaf_expansion(vec2f(0.02,0.08), 0.0, seed, amount);
        let slopes = leaf_surface_curl_slopes(coord, seed, 0.55, amount, 0.12, 0.0,
            vec3f(0,0.08,0), vec3f(0.02,0,0), vec2f(1,0), vec2f(0,1), vec2f(0,0.02));
        result[18u+i] = vec4f(d, pivot);
        result[21u+i] = vec4f(c, blade_flex(seed, amount));
        // A sheet rotated onto X should expand along X and sweep toward -Y.
        let axis = vec4f(0.08/coord.x, 0, 0, 0.02);
        let shift = leaf_offset(axis, vec3f(0,0,1), coord.x, seed, amount);
        let fixed = leaf_offset(axis, vec3f(0,0,1), 0.0, seed, amount);
        let palm = leaf_surface_curl(coord, seed, 0.55, amount, 0.62, 0.0, vec2f(0.02, 0.0));
        let tiny = leaf_surface_curl(coord, seed, 0.55, amount, 0.005, 0.0, vec2f(0.02/24.0, 0.0));
        let tilt = leaf_surface_curl_slopes(coord, seed, 0.55, amount, 0.005, 0.0,
            vec3f(0,0.08,0)/24.0, vec3f(0.02,0,0)/24.0, vec2f(1,0), vec2f(0,1), vec2f(0,0.02/24.0));
        result[44u+i] = vec4f(length(tiny*24.0-curl) + length(palm-curl), length(tilt-slopes), leaf_tint(vec4f(0.5, 0.0, 0.0, amount), amount, 0.25), tiny.x);
        result[24u+i] = vec4f(curl, length(fixed));
        result[27u+i] = vec4f(slopes, shift.xy);
        let shaft = vec4f(-0.009,0.016,0.002,1556);
        let local = shaft_seed(shaft, seed);
        let a = leaf_offset(shaft, vec3f(1,0,0), coord.x, seed, amount);
        let b = leaf_offset(shaft, vec3f(-1,0,0), coord.x, seed, amount);
        result[30u+i] = vec4f(a, length(b-a));
        result[33u+i] = vec4f(leaf_flush(tint,coord,local,0.8,amount),local.y);
    }
    // At rest, then crimson and gold, as the leaf shaders season the row.
    let progress = array<f32,3>(0.0, 0.55, 0.55);
    for (var i=0u; i<3u; i++) {
        let red = select(1.0, 0.0, i == 2u);
        let seasoned = leaf_season(row.rgb, vec3f(0.24,0.15,0.08), 1.0, red, progress[i], 0.0);
        result[47u+i] = vec4f(leaf_optical_transmittance(vec4f(seasoned,row.w),0.5,0.5,false,0.0),0.0);
    }
    result[50] = vec4f(leaf_optical_transmittance(row,0.5,0.5,false,0.0),0.0);
}
"#;
    let shader = gpu
        .device
        .create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("transmission contract"),
            source: wgpu::ShaderSource::Wgsl(source.into()),
        });
    let pipeline = gpu
        .device
        .create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("transmission contract"),
            layout: None,
            module: &shader,
            entry_point: Some("main"),
            compilation_options: Default::default(),
            cache: None,
        });
    let output = gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("transmission values"),
        size: 51 * 16,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: false,
    });
    let readback = gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("transmission readback"),
        size: 51 * 16,
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let group = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: &pipeline.get_bind_group_layout(0),
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: output.as_entire_binding(),
        }],
    });
    let mut encoder = gpu.encoder(&Default::default());
    {
        let mut pass = encoder.begin_compute_pass(&Default::default());
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &group, &[]);
        pass.dispatch_workgroups(1, 1, 1);
    }
    encoder.copy_buffer_to_buffer(&output, 0, &readback, 0, 51 * 16);
    gpu.submit([encoder.finish()]);
    let (send, recv) = std::sync::mpsc::channel();
    readback
        .slice(..)
        .map_async(wgpu::MapMode::Read, move |r| send.send(r).unwrap());
    gpu.device
        .poll(wgpu::PollType::wait_indefinitely())
        .unwrap();
    recv.recv().unwrap().unwrap();
    let mapped = readback.slice(..).get_mapped_range().unwrap();
    let rows: &[[f32; 4]] = bytemuck::cast_slice(&mapped);
    assert_eq!(rows[0], [0.0; 4], "shadowed fragment");
    assert_eq!(rows[4], [0.0; 4], "sun on the visible face");
    for i in [6, 7, 11] {
        assert_eq!(rows[i], [0.; 4], "disabled, connector or dark {i}");
    }
    assert_eq!(
        rows[47], rows[50],
        "a leaf at rest passes its own row exactly"
    );
    let ([r, g, _, _], [gr, gg, gb, _]) = (rows[48], rows[49]);
    assert!(r > 10.0 * g, "a crimson leaf passes {:?}", rows[48]);
    assert!(
        gr > gg && gg > 4.0 * gb,
        "a gold leaf passes {:?}",
        rows[49]
    );
    check_blades(rows);
    assert_eq!(rows[39], [1.; 4], "unresolved pigment and thickness");
    assert_eq!(rows[43], [0.; 4], "unresolved relief and nap");
    assert_ne!(rows[36][0], rows[37][0], "different petals");
    assert_ne!(rows[36][0], rows[38][0], "different florets");
    assert!((rows[36][3] - 1.).abs() > 0.01);
    assert!(rows[40][1].abs() > 0.001 && rows[40][2] > 0.4);
    // Compare per unit irradiance against UE 5.9 TwoSidedBxDF.
    let pi = std::f32::consts::PI;
    for &[web, back, forward, _] in &rows[12..18] {
        let ue = (back + 0.5) / 2.25 * 0.36 / (pi * (1.0 - 0.64 * forward.powi(2)).powi(2));
        assert!(
            (web / pi - ue).abs() < 1e-5,
            "WebGPU {} vs UE {ue}",
            web / pi
        );
    }
    let gain = 1.5 / 2.25 / 0.36;
    for (channel, tint) in [0.2, 0.6, 0.1].into_iter().enumerate() {
        assert!((rows[8][channel] - rows[3][channel] / gain).abs() < 1e-6);
        assert!((rows[9][channel] - 0.5 * rows[3][channel] / gain).abs() < 1e-6);
        assert!((rows[10][channel] - 0.25 * rows[3][channel] / gain).abs() < 1e-6);
        let expected = gain * tint / 0.6_f32.hypot(0.048) * 0.8 * (-0.5_f32).exp();
        assert!(
            (rows[1][channel] - expected).abs() < 1e-6,
            "lit backface tint {channel}"
        );
        assert!((rows[2][channel] - expected * 0.5).abs() < 1e-6, "strength");
        assert!(
            (rows[3][channel] - expected * (-0.5_f32).exp()).abs() < 1e-6,
            "thickness"
        );
        assert!(
            (rows[5][channel] - expected * 0.5).abs() < 1e-6,
            "filtered shadow"
        );
    }
}

fn check_blades(rows: &[[f32; 4]]) {
    for (i, row) in rows[44..47].iter().enumerate() {
        assert!(row[0] < 1e-6 && row[1] < 1e-6 && row[3].abs() < 0.005);
        let cpu =
            telperion_core::foliage::leaf_senescence(0.5, i as f32 * 0.5, 0.25, i as f32 * 0.5);
        assert!((row[2] - cpu).abs() < 1e-6);
    }
    use telperion_materials::cpu::variation::{expansion, flex, pigment};
    let seed = [0.25, 0.625];
    let tint = [0.2, 0.6, 0.1];
    assert_eq!(rows[18], [0.; 4]);
    assert_eq!(&rows[21][..3], &tint);
    assert_eq!(rows[21][3], 1.);
    for (i, amount) in [0., 0.5, 1.].into_iter().enumerate() {
        let delta = expansion([0.02, 0.08], 0.75, seed, amount);
        let color = pigment(tint, [0.75, 0.25], seed, 0.8, amount);
        let factor = flex(seed, amount);
        let near = |a: f32, b: f32| assert!((a - b).abs() < 1e-6, "{a} != {b}");
        assert_eq!(&rows[18 + i][2..], &[0.; 2]);
        assert_eq!(rows[24 + i][3], 0.);
        near(rows[27 + i][2], delta[1]);
        near(rows[27 + i][3], -delta[0]);
        for k in 0..2 {
            near(rows[18 + i][k], delta[k]);
            near(rows[27 + i][k], rows[24 + i][1 + k] / [0.08, 0.02][k]);
        }
        for k in 0..3 {
            near(rows[21 + i][k], color[k]);
            near(rows[24 + i][k], rows[24][k] * factor);
        }
        near(rows[21 + i][3], factor);
        use telperion_materials::cpu::variation::{shaft_offset, shaft_seed};
        let shaft = [-0.009, 0.016, 0.002, 1556.];
        let k = shaft_seed(shaft, seed);
        let d = shaft_offset(shaft, 0.75, seed, amount);
        let tint = pigment(tint, [0.75, 0.25], k, 0.8, amount);
        assert_eq!(rows[30 + i][3], 0.);
        near(rows[33 + i][3], k[1]);
        for j in 0..3 {
            near(rows[30 + i][j], d[j]);
            near(rows[33 + i][j], tint[j]);
        }
    }
    assert_ne!(rows[20], rows[18]);
    assert_ne!(rows[23], rows[21]);
}
