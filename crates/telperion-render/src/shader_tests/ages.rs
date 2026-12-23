use telperion_core::surface::BarkAges;

/// The ages the core writes on a vertex are the ones the shaders draw, over
/// every mix of dormant and active rows.
#[test]
fn the_core_reads_a_barks_age_as_the_shader_does() {
    let Ok(gpu) = pollster::block_on(crate::Gpu::request(None)) else {
        return;
    };
    let probe = r#"
@group(0) @binding(0) var<storage,read_write> result: array<vec4f>;
@compute @workgroup_size(64)
fn probe(@builtin(global_invocation_id) id: vec3u) {
    let active = vec3f((vec3u(id.x) >> vec3u(0u,1u,2u)) & vec3u(1u));
    let radius = f32((id.x >> 3u) & 31u) * 0.01;
    let height = f32(id.x >> 8u) * 1.5 - 1.0;
    result[id.x] = vec4f(
        bark_age_eval(radius, height, 0.06 * active.x, 0.1, 2.0 * active.y, 3.0),
        bark_youth(radius, 0.05 * active.z), 0.0, 0.0);
}
"#;
    let source = [telperion_materials::wgsl::MATERIAL_MATH, probe].join("\n");
    let raw = super::compute_probe(&gpu, source, 32, 2048);
    let rows: &[[f32; 4]] = bytemuck::cast_slice(&raw);
    let mut seen = [false; 2];
    for (id, &[mature, youth, ..]) in rows.iter().enumerate() {
        let active = |bit: usize| f64::from((id >> bit & 1) as u32);
        let (radius, height) = ((id >> 3 & 31) as f64 * 0.01, (id >> 8) as f64 * 1.5 - 1.0);
        let ages = BarkAges {
            mature_radius: 0.06 * active(0),
            mature_span: 0.1,
            upper_height: 2.0 * active(1),
            upper_span: 3.0,
            shoot_radius: 0.05 * active(2),
        };
        assert!(
            (ages.mature(radius, height) - f64::from(mature)).abs() < 1e-4,
            "{ages:?} {radius} {height}"
        );
        assert!(
            (ages.shoot(radius) - f64::from(youth)).abs() < 1e-4,
            "{ages:?} {radius}"
        );
        seen = [
            seen[0] | (0.2..0.8).contains(&mature),
            seen[1] | (0.2..0.8).contains(&youth),
        ];
    }
    assert_eq!(seen, [true; 2]);
}
