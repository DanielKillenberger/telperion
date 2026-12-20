// Preserve the historical flat proxy at zero. Apply the same sheet and
// curl offsets as the depth and lit stages before light-space LOD scaling.
fn caster_position(p: vec3f, n: vec3f, coord: vec2f, sheet: vec4f, id: u32, form: vec2f) -> vec3f {
    if (form.y <= 0.0 || coord.x <= 0.0) { return p; }
    let seed = vary(id);
    let expanded = p + leaf_offset(sheet, n, coord.x, seed, form.y);
    return expanded + normalize(n) * leaf_surface_curl(coord, seed, form.x, form.y, length(sheet.xyz), 0.0).x;
}
