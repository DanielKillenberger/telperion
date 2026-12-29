#[test]
fn sky_opening_changes_leaf_fill_only_from_above() {
    let Ok(gpu) = pollster::block_on(crate::Gpu::request(None)) else {
        return;
    };
    let probe = r#"
@group(0) @binding(0) var<storage, read_write> result: array<vec4f>;
@compute @workgroup_size(2)
fn probe(@builtin(global_invocation_id) id: vec3u) {
    let sky = f32(id.x);
    let shade = leaf_shade(sky, 0.5, vec2f(0.0), 1.0);
    let access = leaf_access(shade, 0.5, vec3f(0.2), 1.0, true);
    let ground = vec3f(0.3, 0.2, 0.1);
    let down = leaf_diffuse(ground, ground, -1.0, access);
    let up = leaf_diffuse(vec3f(1.0), ground, 1.0, access);
    // Isolate the cube term. Ground keeps the old exposure and ambient.
    let dark = LeafLight(vec3f(0.0), vec3f(0.0), 0.0);
    let fill = leaf_open_light(shade, dark, down, vec3f(0.0), -1.0, 0.0, 0.0);
    result[id.x] = vec4f(fill, up.g * shade.exposed * shade.ambient);
}
"#;
    let source = crate::shaders::foliage() + probe;
    let raw = super::compute_probe(&gpu, source, 1, 2);
    let rows: &[[f32; 4]] = bytemuck::cast_slice(&raw);
    for (row, ambient) in rows.iter().zip([0.48, 1.0]) {
        for (value, ground) in row.iter().zip([0.3, 0.2, 0.1]) {
            assert!((value - ground * 0.5 * ambient).abs() < 1e-6, "{rows:?}");
        }
    }
    assert!(rows[0][3] < rows[1][3], "open sky gives more: {rows:?}");
}
