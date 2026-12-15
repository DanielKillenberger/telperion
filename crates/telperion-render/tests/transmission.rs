//! Evaluate the production blade term on the GPU with known directions and visibility.
mod common;

#[test]
fn shadow_blocks_transmission_and_a_lit_backface_obeys_the_row() {
    let Some(gpu) = common::gpu() else { return };
    let source = telperion_materials::wgsl::MATERIAL_MATH.to_owned()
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
        size: 18 * 16,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: false,
    });
    let readback = gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("transmission readback"),
        size: 18 * 16,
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
    encoder.copy_buffer_to_buffer(&output, 0, &readback, 0, 18 * 16);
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
    // UE 5.9 TwoSidedBxDF: wrap times D_GGX(0.36, -VoL), divided by
    // its on-axis peak. WebGPU is broader near normal and loses more
    // energy at grazing. Record the signed residuals of the retained lobe.
    let residuals = [0.0667, 0.1253, 0.1095, 0.0924, -0.0309, -0.3359];
    for (&[web, back, forward, _], delta) in rows[12..].iter().zip(residuals) {
        let ue = (back + 0.5) / 1.5 * (0.36 / (1.0 - 0.64 * forward.powi(2))).powi(2);
        assert!((web - ue - delta).abs() < 0.001, "WebGPU {web} vs UE {ue}");
    }
    for (channel, tint) in [0.2, 0.6, 0.1].into_iter().enumerate() {
        assert!((rows[8][channel] - rows[3][channel]).abs() < 1e-6);
        assert!((rows[9][channel] - 0.5 * rows[3][channel]).abs() < 1e-6);
        assert!((rows[10][channel] - 0.25 * rows[3][channel]).abs() < 1e-6);
        let expected = tint * 0.8 * (-0.5_f32).exp();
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
