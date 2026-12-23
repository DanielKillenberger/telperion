// Preserve the historical flat proxy at zero. Apply the same per-blade sheet,
// curl, pose, and chirality offsets as the depth and lit stages before light-space LOD scaling.
fn caster_position(
    p: vec3f,
    n: vec3f,
    face: vec3f,
    coord: vec2f,
    sheet: vec4f,
    pivot: vec4f,
    id: u32,
    form: vec2f,
    pose: vec2f,
    sky: f32,
    spray_up: vec3f,
    fold: f32,
    chir: f32,
) -> vec3f {
    if (form.y < 0.0) { return p; }
    var out_p = p;
    if (coord.x > 0.0) {
        let seed = blade_seed(sheet, pivot, vary_ch(id, 0u), 0u);
        out_p = p + leaf_offset(sheet, n, coord.x, seed, form.y);
        out_p += sheet_face(face, n) * leaf_surface_curl(coord, seed, form.x, form.y, length(sheet.xyz), fold,
            vec2f(leaf_half_width(sheet, coord.y), 0.0)).x;
        if (form.y > 0.0 && sheet.w < 1024.0) {
            let q = leaf_blade_pose(
                sheet,
                blade_seed(sheet, pivot, vary_ch(id, 1u), 1u),
                blade_seed(sheet, pivot, vary_ch(id, 2u), 2u),
                sky,
                form.x,
                form.y,
                pose.x,
                pose.y,
                spray_up,
                chir,
            );
            out_p = pivot.xyz + leaf_qrot(q, out_p - pivot.xyz);
        }
    }
    out_p.x *= chir;
    return out_p;
}
