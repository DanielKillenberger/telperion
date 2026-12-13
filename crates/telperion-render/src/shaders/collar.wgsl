// Shared trunk-to-root buttress rib helpers, mirrored from
// telperion_core::pipeline::surface::buttress.
// Each collar is vec4(dir_x, dir_z, sharpness, amplitude) paired with rise.

fn buttress_vertical(y: f32, rise: f32) -> vec2<f32> {
    if (rise <= 0.0 || y >= rise) { return vec2<f32>(0.0, 0.0); }
    let t = clamp(y / rise, 0.0, 1.0);
    let om = 1.0 - t;
    let v = om * om;
    let below = smoothstep(-0.02 * rise, 0.0, y);
    let dv_dy = -2.0 * om / rise * below;
    return vec2<f32>(v, dv_dy);
}

fn buttress_accum(
    acc: vec3<f32>,
    collar: vec4<f32>,
    rise: f32,
    y: f32,
    hx: f32,
    hz: f32,
    ha: f32,
    inv_h: f32,
    around_xz: vec2<f32>,
) -> vec3<f32> {
    let amp = collar.w;
    if (amp <= 0.0 || rise <= 0.0 || y >= rise) { return acc; }
    let vd = buttress_vertical(y, rise);
    let cos_d = clamp(hx * collar.x + hz * collar.y, -1.0, 1.0);
    let d_cos = (around_xz.x * collar.x + around_xz.y * collar.y - cos_d * ha) * inv_h;
    let k = collar.z;
    let arg = k * (cos_d - 1.0);
    if (arg < -30.0) { return acc; }
    let g = exp(arg);
    let u = amp * vd.x * g;
    let u2 = u * u;
    return vec3<f32>(
        acc.x + u2,
        acc.y + u2 * k * d_cos,
        acc.z + u * (amp * vd.y * g),
    );
}

fn buttress_finish(acc: vec3<f32>) -> vec3<f32> {
    if (acc.x <= 1e-18) { return vec3<f32>(0.0, 0.0, 0.0); }
    let m = sqrt(acc.x);
    let inv_m = 1.0 / m;
    return vec3<f32>(m, acc.y * inv_m, acc.z * inv_m);
}

fn buttress_sag_term(amp: f32, rise: f32, lo: f32, hi: f32) -> f32 {
    if (amp <= 0.0 || rise <= 0.0 || lo >= rise || hi <= 0.0) { return 0.0; }
    let y_start = max(lo, 0.0);
    let y_end = min(hi, rise);
    let span = y_end - y_start;
    if (span <= 0.0) { return 0.0; }
    let second_deriv = 2.0 * amp / (rise * rise);
    return span * span * second_deriv;
}
