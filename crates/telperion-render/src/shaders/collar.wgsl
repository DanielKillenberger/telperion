// Shared trunk-to-root buttress rib helpers, mirrored from
// telperion_core::pipeline::surface::buttress.
// Each collar is vec4(dir_x, dir_z, sharpness, amplitude) paired with rise.

fn buttress_vertical(y: f32, rise: f32) -> vec2<f32> {
    if (rise <= 0.0 || y >= rise) { return vec2<f32>(0.0, 0.0); }
    let t = clamp(y / rise, 0.0, 1.0);
    let om = 1.0 - t;
    let v = om * om;
    let dv_dy = select(0.0, -2.0 * om / rise, y >= 0.0);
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
    let dy = hi - lo;
    if (dy <= 0.0) { return 0.0; }
    let second_deriv = 2.0 * amp / (rise * rise);
    return dy * dy * second_deriv;
}

// Gentle collar-directed azimuth fanning pulling bark grain smoothly into root exits.
fn buttress_azimuth_fan(buttress_m: f32, buttress_dtheta: f32, r_eff: f32) -> f32 {
    let gate = smoothstep(0.01, 0.12, buttress_m);
    if (gate <= 0.0) { return 0.0; }
    return clamp(0.18 * (buttress_dtheta / max(r_eff, 0.05)), -0.22, 0.22) * gate;
}

// Continuous root-buttress valley concavity in [0, 1] (mirrored from buttress::valley_concavity).
fn buttress_valley_concavity(max_amp: f32, buttress_m: f32) -> f32 {
    if (max_amp <= 0.02) { return 0.0; }
    return smoothstep(0.02, 0.18, max_amp) * (1.0 - clamp(buttress_m / max(max_amp, 1e-4), 0.0, 1.0));
}

fn ellipse_gl4(upper: f32, a2: f32) -> f32 {
    let t0 = upper * 0.069431844;
    let t1 = upper * 0.330009478;
    let t2 = upper * 0.669990522;
    let t3 = upper * 0.930568156;
    let s0 = sin(t0); let c0 = cos(t0);
    let s1 = sin(t1); let c1 = cos(t1);
    let s2 = sin(t2); let c2 = cos(t2);
    let s3 = sin(t3); let c3 = cos(t3);
    let acc = 0.173927423 * sqrt(a2 * c0 * c0 + s0 * s0)
        + 0.326072577 * sqrt(a2 * c1 * c1 + s1 * s1)
        + 0.326072577 * sqrt(a2 * c2 * c2 + s2 * s2)
        + 0.173927423 * sqrt(a2 * c3 * c3 + s3 * s3);
    return upper * acc;
}

// Elliptical surface-root arc-length UV re-parameterization (mirrored from section::ellipse_arc_uv).
fn ellipse_arc_uv(angle: f32, load: f32, normal_y: f32, binormal_y: f32) -> vec2<f32> {
    let tilt = normal_y * normal_y + binormal_y * binormal_y;
    let e2 = load * tilt;
    if (e2 <= 1e-4) { return vec2<f32>(angle, 1.0); }
    let a2 = 1.0 / (1.0 + e2);
    let a = sqrt(a2);
    let phi_up = atan2(binormal_y, normal_y);
    let phi = angle - phi_up;
    let u = atan2(sin(phi), a * cos(phi));
    let half_pi = 1.57079632679;
    let pi = 3.14159265359;
    let total_q = ellipse_gl4(half_pi, a2);
    let abs_u = abs(u);
    var arc_abs = 0.0;
    if (abs_u <= half_pi) {
        arc_abs = half_pi * (ellipse_gl4(abs_u, a2) / max(total_q, 1e-9));
    } else {
        arc_abs = pi - half_pi * (ellipse_gl4(max(pi - abs_u, 0.0), a2) / max(total_q, 1e-9));
    }
    let arc_phi = select(arc_abs, -arc_abs, u < 0.0);
    let perim_scale = (4.0 * total_q) / 6.28318530718;
    return vec2<f32>(phi_up + arc_phi, perim_scale);
}

// Pack a share in seven low bits of a normal's component (survives FTZ and
// vertex fetch): in normal.y how much of the bark's relief the mesh leaves to
// the ray, in normal.z the root valley's depth.
fn pack_low(z: f32, v: f32) -> f32 {
    let safe = select(max(z, 0.0009765625), min(z, -0.0009765625), z < 0.0);
    return bitcast<f32>((bitcast<u32>(safe) & ~127u) | u32(round(127.0 * clamp(v, 0.0, 1.0))));
}

// A ribbon needs an across coordinate even at an end with zero excess.
// Code zero belongs to tubes. Split the other eight bits across the
// normal so that each component loses at most four more mantissa bits.
var<private> strip_lane: u32;

fn strip_code(across: f32) -> u32 {
    return u32(128.0 + round(127.0 * clamp(across, -1.0, 1.0)));
}

fn pack_section(yz: vec2f, held: f32, share: f32) -> vec2f {
    let words = bitcast<vec2u>(vec2f(pack_low(yz.x, held), pack_low(yz.y, abs(share))));
    let parts = vec2u(strip_lane & 15u, strip_lane >> 4u);
    return bitcast<vec2f>((words & vec2u(~1920u)) | (parts << vec2u(7u)));
}

// The radius dead wood carries to its bark (`chart.wgsl`): times 2^24, which
// loses none of it. One that holds two charts stays as it is.
fn dead_wood(radius: f32) -> f32 {
    return select(max(radius, 0.0001) * 16777216.0, radius, radius >= 8589934592.0);
}
