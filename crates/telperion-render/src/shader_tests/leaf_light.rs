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
    let access = leaf_sky(shade, 0.5, vec3f(0.2), 1.0, true, vec3f(0.0), 1.0, 1.0, 1.0).access;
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

#[test]
fn scattered_sky_and_crown_fill_share_one_opening() {
    let Ok(gpu) = pollster::block_on(crate::Gpu::request(None)) else {
        return;
    };
    let probe = r#"
@group(0) @binding(0) var<storage, read_write> result: array<vec4f>;
@compute @workgroup_size(2)
fn probe(@builtin(global_invocation_id) id: vec3u) {
    let wrap = f32(id.x);
    let z = vec3f(0.0);
    let colour = vec3f(0.9);
    let shade = leaf_shade(0.8, 0.67, vec2f(0.0), 1.0);
    let sky = vec3f(shade.ambient);
    let bounce = leaf_bounce(colour, wrap, LEAF_TISSUE);
    let budget = leaf_sky(shade, 0.67, bounce, 1.0, true, z, 1.0, 1.0, sky_request(1.0, wrap, 0.0));
    let cube = leaf_diffuse(vec3f(1.0), z, 1.0, budget.access);
    let above = leaf_open_light(shade, LeafLight(z,z,0.0), cube, budget.access, 1.0, wrap, 0.0);
    let neighbours = budget.neighbours;
    let fill = crown_return(sky, 1.0, z, z, bounce, shade.exposed, colour, 0.0, budget.share);
    let returned = (above + neighbours) * colour + fill;
    result[id.x] = vec4f(above.g - 0.8, neighbours.g, fill.g / colour.g, returned.g);
}
"#;
    let raw = super::compute_probe(&gpu, crate::shaders::foliage() + probe, 1, 2);
    let rows: &[[f32; 4]] = bytemuck::cast_slice(&raw);
    let [scatter, neighbours, fill, returned] = rows[0];
    assert!(rows[1][3] <= 1.0, "wrapped sky returned {}", rows[1][3]);
    assert!((rows[1][3] - 0.9).abs() < 1e-6, "{rows:?}");
    let shares = [scatter, neighbours, fill];
    assert!(returned <= 1.0, "{returned}");
    // The requests exceed 0.2, so the full blocked share is spoken for.
    assert!(
        (scatter + neighbours + fill - 0.2).abs() < 1e-6,
        "{shares:?}"
    );
    // Independent maxima before sharing, from the unit-sky case.
    for (share, alone) in shares.into_iter().zip([0.0464, 0.029649, 0.269194]) {
        assert!(share > 0.0 && share <= alone + 1e-6, "{shares:?}");
    }
}

#[test]
fn downward_leaf_shares_indirect_sky_but_keeps_ground_light() {
    let Ok(gpu) = pollster::block_on(crate::Gpu::request(None)) else {
        return;
    };
    let probe = r#"
@group(0) @binding(0) var<storage, read_write> result: array<vec4f>;
@compute @workgroup_size(2)
fn probe(@builtin(global_invocation_id) id: vec3u) {
    let z = vec3f(0.0);
    let colour = vec3f(0.9);
    let ground = vec3f(0.3 * f32(id.x));
    let shade = leaf_shade(0.75, 0.5875, vec2f(0.0), 1.0);
    let sky = vec3f(shade.ambient);
    let bounce = leaf_bounce(colour, 1.0, LEAF_TISSUE);
    let light = leaf_light(sky, ground, bounce, shade.interior, shade.exposed, z);
    let budget = leaf_sky(shade, 0.5875, bounce, 1.0, true, z, 1.0, -1.0, sky_request(-1.0, 1.0, 0.5));
    let cube = leaf_diffuse(ground, ground, -1.0, budget.access);
    let open = leaf_open_light(shade, light, cube, budget.access, -1.0, 1.0, 0.5);
    let fill = crown_return(sky, 1.0, z, ground, bounce, shade.exposed, colour, 0.0, budget.share);
    let returned = leaf_ambient_fill(open, vec3f(1.0), budget, 1.0) * colour + fill;
    let floor = leaf_light_over(sky * ground, z, z, shade.interior, shade.exposed);
    let floor_open = leaf_open_light(shade, floor, ground, z, -1.0, 0.0, 0.0);
    result[id.x] = vec4f(returned, (floor_open.g + sky.g * shade.exposed * ground.g) * colour.g);
}
"#;
    let raw = super::compute_probe(&gpu, crate::shaders::foliage() + probe, 1, 2);
    let rows: &[[f32; 4]] = bytemuck::cast_slice(&raw);
    for i in 0..3 {
        assert!(rows[0][i] <= 1.0, "{rows:?}");
        assert!((rows[0][i] - 0.9).abs() < 1e-6, "{rows:?}");
        assert!(
            (rows[1][i] - rows[0][i] - rows[1][3]).abs() < 1e-6,
            "{rows:?}"
        );
    }
}
