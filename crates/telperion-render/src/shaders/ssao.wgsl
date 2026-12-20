// Half-resolution Ground-Truth Ambient Occlusion (GTAO, Jimenez 2016) and
// short screen-space sun-ray contact shadows, followed by a separable
// depth-aware cross-bilateral filter. Shared by Studio and Forest.
//
// Reads the frame block (`@group(0) @binding(0)`) from the prelude.
// Output `.r` = GTAO indirect ambient visibility in `[0, 1]` (never applied to
// direct sunlight); `.g` = screen-space sun contact shadow visibility in `[0, 1]`
// (applied strictly to direct sunlight); `.b` = half-res linear view-space depth
// in metres (`0.0` for sky); `.a` = `1.0` when active.

@group(1) @binding(0) var depth_single_tex: texture_depth_2d;
@group(1) @binding(1) var depth_half_out: texture_storage_2d<r32float, write>;
@group(1) @binding(2) var half_in: texture_2d<f32>;
@group(1) @binding(3) var ao_out: texture_storage_2d<rgba16float, write>;
@group(1) @binding(4) var depth_msaa_tex: texture_depth_multisampled_2d;

const SSAO_PI: f32 = 3.14159265;
const SSAO_HALF_PI: f32 = 1.57079633;

/// Deterministic interleaved gradient noise in `[0, 1)` (Jimenez 2014).
fn ssao_ign(p: vec2<f32>) -> f32 {
    return fract(52.9829189 * fract(dot(p, vec2<f32>(0.06711056, 0.00583715))));
}

/// WebGPU `[0, 1]` perspective depth to positive linear view-space depth along
/// `ray_forward` (metres), or `0.0` on the sky plane.
fn ssao_linear_z(d: f32) -> f32 {
    let near = u.ray_right.w;
    let far = u.ray_up.w;
    if (d >= 0.99999 || near <= 0.0 || far <= near) {
        return 0.0;
    }
    return (near * far) / max(far - d * (far - near), 1e-6);
}

/// View-space position (`+X` right, `+Y` up, `+Z` forward) for half-res texel `hp`.
fn ssao_view_pos(hp: vec2<i32>, z: f32, tan_xy: vec2<f32>) -> vec3<f32> {
    let uv = (vec2<f32>(f32(hp.x * 2), f32(hp.y * 2)) + 0.5) * u.shadow_offset.yz;
    let ndc = vec2<f32>(2.0 * uv.x - 1.0, 1.0 - 2.0 * uv.y);
    return vec3<f32>(ndc.x * tan_xy.x * z, ndc.y * tan_xy.y * z, z);
}

/// World-space position for half-res texel `hp` at linear depth `z`.
fn ssao_world_pos(hp: vec2<i32>, z: f32) -> vec3<f32> {
    let uv = (vec2<f32>(f32(hp.x * 2), f32(hp.y * 2)) + 0.5) * u.shadow_offset.yz;
    let ndc = vec2<f32>(2.0 * uv.x - 1.0, 1.0 - 2.0 * uv.y);
    let ray = u.ray_forward.xyz + ndc.x * u.ray_right.xyz + ndc.y * u.ray_up.xyz;
    return u.eye.xyz + ray * z;
}

fn ssao_load_half_z(hp: vec2<i32>, half_size: vec2<i32>) -> f32 {
    let c = clamp(hp, vec2<i32>(0), half_size - vec2<i32>(1));
    return textureLoad(half_in, c, 0).x;
}

/// Jimenez (2016) cosine-weighted horizon arc integral from `0` to `h` (`h >= 0`).
fn ssao_arc(h: f32, n: f32) -> f32 {
    return 0.25 * (-cos(2.0 * h - n) + cos(n) + 2.0 * h * sin(n));
}

/// Shared GTAO + screen-space normal & depth-slope reconstruction from half-res linear depth.
struct GtaoSample {
    ao: f32,
    world_normal: vec3<f32>,
    depth_slope: f32,
};

fn eval_gtao(hp: vec2<i32>, half_size: vec2<i32>, z0: f32) -> GtaoSample {
    let tan_xy = vec2<f32>(length(u.ray_right.xyz), length(u.ray_up.xyz));
    let vpos = ssao_view_pos(hp, z0, tan_xy);
    let view_dir = normalize(-vpos);

    // Best-fit view-space normal from closest horizontal & vertical neighbors so
    // depth discontinuities at silhouettes never tilt the normal artificially.
    let z_l = ssao_load_half_z(hp + vec2<i32>(-1, 0), half_size);
    let z_r = ssao_load_half_z(hp + vec2<i32>(1, 0), half_size);
    let z_u = ssao_load_half_z(hp + vec2<i32>(0, -1), half_size);
    let z_d = ssao_load_half_z(hp + vec2<i32>(0, 1), half_size);

    let use_l = z_l > 0.0 && (z_r <= 0.0 || abs(z_l - z0) < abs(z_r - z0));
    let use_u = z_u > 0.0 && (z_d <= 0.0 || abs(z_u - z0) < abs(z_d - z0));
    var dx = vec3<f32>(1.0, 0.0, 0.0);
    if (use_l) {
        dx = vpos - ssao_view_pos(hp + vec2<i32>(-1, 0), z_l, tan_xy);
    } else if (z_r > 0.0) {
        dx = ssao_view_pos(hp + vec2<i32>(1, 0), z_r, tan_xy) - vpos;
    }
    var dy = vec3<f32>(0.0, 1.0, 0.0);
    if (use_u) {
        dy = ssao_view_pos(hp + vec2<i32>(0, -1), z_u, tan_xy) - vpos;
    } else if (z_d > 0.0) {
        dy = vpos - ssao_view_pos(hp + vec2<i32>(0, 1), z_d, tan_xy);
    }
    var vn = cross(dy, dx);
    let vn_len2 = dot(vn, vn);
    if (vn_len2 > 1e-12) {
        vn *= inverseSqrt(vn_len2);
    } else {
        vn = view_dir;
    }
    if (dot(vn, view_dir) < 0.0) {
        vn = -vn;
    }

    // World-space normal (for sun backface check on contact shadows).
    let cam_r = u.ray_right.xyz / max(tan_xy.x, 1e-6);
    let cam_u = u.ray_up.xyz / max(tan_xy.y, 1e-6);
    let world_n = normalize(vn.x * cam_r + vn.y * cam_u + vn.z * u.ray_forward.xyz);

    // Physical world-space AO radius: tight (~0.24 m) for close bark/root creases,
    // expanding smoothly to ~2.0 m for whole-tree canopy/fork darkening.
    // Cap proportionally to viewport height so world-space AO radius is
    // resolution-invariant under half-resolution box reductions.
    let radius_m = clamp(0.14 * z0, 0.24, 2.00);
    let max_px = max(3.0, min(32.0, 0.064 * f32(half_size.y)));
    let radius_px = clamp(radius_m * (0.5 * u.eye.w) / max(z0, 0.05), 3.0, max_px);
    let base_angle = ssao_ign(vec2<f32>(hp)) * SSAO_PI;
    let jitter = ssao_ign(vec2<f32>(hp) + vec2<f32>(17.0, 31.0));

    var sum_ao = 0.0;
    for (var s = 0u; s < 2u; s++) {
        let phi = base_angle + f32(s) * SSAO_HALF_PI;
        let dir_px = vec2<f32>(cos(phi), sin(phi));
        let slice_v = normalize(vec3<f32>(dir_px.x, -dir_px.y, 0.0));
        let ortho_raw = slice_v - view_dir * dot(slice_v, view_dir);
        let ortho_len2 = dot(ortho_raw, ortho_raw);
        let ortho = select(vec3<f32>(1.0, 0.0, 0.0), ortho_raw * inverseSqrt(ortho_len2), ortho_len2 > 1e-8);
        let axis = normalize(cross(ortho, view_dir));
        let proj_n = vn - axis * dot(vn, axis);
        let proj_len = max(length(proj_n), 1e-5);
        let cos_n = clamp(dot(proj_n, view_dir) / proj_len, -1.0, 1.0);
        let sign_n = select(-1.0, 1.0, dot(ortho, proj_n) >= 0.0);
        let n_ang = clamp(sign_n * acos(cos_n), -SSAO_HALF_PI + 0.01, SSAO_HALF_PI - 0.01);

        var cos_pos = -1.0;
        var cos_neg = -1.0;
        for (var k = 0u; k < 4u; k++) {
            let t = (f32(k) + 0.14 + 0.86 * jitter) / 4.0;
            let step_px = max(1.0, radius_px * t * t);
            let off = vec2<i32>(round(dir_px * step_px));

            let p_pos = hp + off;
            let z_pos = ssao_load_half_z(p_pos, half_size);
            if (z_pos > 0.0) {
                let d_vec = ssao_view_pos(p_pos, z_pos, tan_xy) - vpos;
                let dist = length(d_vec);
                if (dist > 1e-4 && dot(d_vec, vn) > 0.035 * dist) {
                    let fall = saturate((radius_m - dist) / (0.65 * radius_m));
                    let h = mix(-1.0, dot(d_vec, view_dir) / dist, fall);
                    cos_pos = max(cos_pos, h);
                }
            }

            let p_neg = hp - off;
            let z_neg = ssao_load_half_z(p_neg, half_size);
            if (z_neg > 0.0) {
                let d_vec = ssao_view_pos(p_neg, z_neg, tan_xy) - vpos;
                let dist = length(d_vec);
                if (dist > 1e-4 && dot(d_vec, vn) > 0.035 * dist) {
                    let fall = saturate((radius_m - dist) / (0.65 * radius_m));
                    let h = mix(-1.0, dot(d_vec, view_dir) / dist, fall);
                    cos_neg = max(cos_neg, h);
                }
            }
        }

        // Clamp horizon angles against the tangent plane on each side and
        // normalize by the slice's unoccluded flat-plane integral so flat
        // grazing floors return exact 1.000.
        let h_pos = min(acos(clamp(cos_pos, -1.0, 1.0)), SSAO_HALF_PI + n_ang);
        let h_neg = min(acos(clamp(cos_neg, -1.0, 1.0)), SSAO_HALF_PI - n_ang);
        let occ = ssao_arc(h_pos, n_ang) + ssao_arc(h_neg, -n_ang);
        let unocc = max(cos(n_ang) + n_ang * sin(n_ang), 1e-4);
        sum_ao += clamp(occ / unocc, 0.0, 1.0);
    }

    // Grounded contact occlusion in root-ground creases, forks and canopy interiors
    // with multi-bounce floor so crevices never crush to pure pitch black.
    let raw = clamp(sum_ao * 0.5, 0.0, 1.0);
    let ao = clamp(pow(raw, 1.50), 0.10, 1.0);
    let slope_x = select(0.0, abs(z_r - z0), z_r > 0.0);
    let slope_lx = select(0.0, abs(z_l - z0), z_l > 0.0);
    let slope_y = select(0.0, abs(z_d - z0), z_d > 0.0);
    let slope_uy = select(0.0, abs(z_u - z0), z_u > 0.0);
    let depth_slope = max(min(slope_x, slope_lx), min(slope_y, slope_uy));
    return GtaoSample(ao, world_n, depth_slope);
}

/// Short 8-step screen-space sun-ray contact shadow against full-res single-sample depth.
fn eval_contact_single(
    hp: vec2<i32>,
    world_p: vec3<f32>,
    z0: f32,
    world_n: vec3<f32>,
    depth_slope: f32,
    full_size: vec2<i32>,
) -> f32 {
    let sun_dir = u.sun_direction.xyz;
    let fade = 1.0 - smoothstep(14.0, 26.0, z0);
    let view_facing = smoothstep(0.14, 0.45, dot(world_n, normalize(u.eye.xyz - world_p)));
    let strength = fade * view_facing;
    if (strength <= 0.0 || dot(world_n, sun_dir) < -0.05) {
        return 1.0;
    }
    let origin_px = vec2<f32>(f32(hp.x * 2), f32(hp.y * 2)) + 0.5;
    let march_m = clamp(0.085 * z0, 0.085, 0.55);
    let thickness = clamp(0.024 * z0, 0.014, 0.16);
    let start_bias = max(clamp(0.005 * z0, 0.003, 0.028), 0.90 * depth_slope);
    let origin = world_p + world_n * start_bias;
    let ray_vec = sun_dir * march_m;
    let clip0 = u.view_projection * vec4<f32>(origin, 1.0);
    let clip_d = u.view_projection * vec4<f32>(ray_vec, 0.0);
    let z_ray0 = dot(origin - u.eye.xyz, u.ray_forward.xyz);
    let z_ray_d = dot(ray_vec, u.ray_forward.xyz);

    var shadow = 1.0;
    for (var i = 1u; i <= 8u; i++) {
        let t = (f32(i) - 0.35) / 8.0;
        let clip = clip0 + clip_d * t;
        if (clip.w <= 1e-5) {
            continue;
        }
        let ndc = clip.xyz / clip.w;
        if (ndc.z <= 0.0 || ndc.z >= 1.0 || abs(ndc.x) > 1.0 || abs(ndc.y) > 1.0) {
            continue;
        }
        let uv = vec2<f32>(0.5 + 0.5 * ndc.x, 0.5 - 0.5 * ndc.y);
        let fpx = uv * vec2<f32>(full_size);
        let dpx = fpx - origin_px;
        if (dot(dpx, dpx) < 2.25) {
            continue;
        }
        let px = clamp(vec2<i32>(fpx), vec2<i32>(0), full_size - vec2<i32>(1));
        let z_buf = ssao_linear_z(textureLoad(depth_single_tex, px, 0));
        if (z_buf <= 0.0) {
            continue;
        }
        let z_ray = z_ray0 + z_ray_d * t;
        let delta = z_ray - z_buf;
        if (delta > start_bias && delta < start_bias + thickness) {
            let edge = 1.0 - smoothstep(0.65, 1.0, t);
            let slab = 1.0 - smoothstep(0.50 * thickness, thickness, delta - start_bias);
            shadow = min(shadow, 1.0 - 0.72 * strength * edge * slab);
        }
    }
    return shadow;
}

/// Short 8-step screen-space sun-ray contact shadow against full-res MSAA depth (sample 0).
fn eval_contact_msaa(
    hp: vec2<i32>,
    world_p: vec3<f32>,
    z0: f32,
    world_n: vec3<f32>,
    depth_slope: f32,
    full_size: vec2<i32>,
) -> f32 {
    let sun_dir = u.sun_direction.xyz;
    let fade = 1.0 - smoothstep(14.0, 26.0, z0);
    let view_facing = smoothstep(0.14, 0.45, dot(world_n, normalize(u.eye.xyz - world_p)));
    let strength = fade * view_facing;
    if (strength <= 0.0 || dot(world_n, sun_dir) < -0.05) {
        return 1.0;
    }
    let origin_px = vec2<f32>(f32(hp.x * 2), f32(hp.y * 2)) + 0.5;
    let march_m = clamp(0.085 * z0, 0.085, 0.55);
    let thickness = clamp(0.024 * z0, 0.014, 0.16);
    let start_bias = max(clamp(0.005 * z0, 0.003, 0.028), 0.90 * depth_slope);
    let origin = world_p + world_n * start_bias;
    let ray_vec = sun_dir * march_m;
    let clip0 = u.view_projection * vec4<f32>(origin, 1.0);
    let clip_d = u.view_projection * vec4<f32>(ray_vec, 0.0);
    let z_ray0 = dot(origin - u.eye.xyz, u.ray_forward.xyz);
    let z_ray_d = dot(ray_vec, u.ray_forward.xyz);

    var shadow = 1.0;
    for (var i = 1u; i <= 8u; i++) {
        let t = (f32(i) - 0.35) / 8.0;
        let clip = clip0 + clip_d * t;
        if (clip.w <= 1e-5) {
            continue;
        }
        let ndc = clip.xyz / clip.w;
        if (ndc.z <= 0.0 || ndc.z >= 1.0 || abs(ndc.x) > 1.0 || abs(ndc.y) > 1.0) {
            continue;
        }
        let uv = vec2<f32>(0.5 + 0.5 * ndc.x, 0.5 - 0.5 * ndc.y);
        let fpx = uv * vec2<f32>(full_size);
        let dpx = fpx - origin_px;
        if (dot(dpx, dpx) < 2.25) {
            continue;
        }
        let px = clamp(vec2<i32>(fpx), vec2<i32>(0), full_size - vec2<i32>(1));
        let z_buf = ssao_linear_z(textureLoad(depth_msaa_tex, px, 0));
        if (z_buf <= 0.0) {
            continue;
        }
        let z_ray = z_ray0 + z_ray_d * t;
        let delta = z_ray - z_buf;
        if (delta > start_bias && delta < start_bias + thickness) {
            let edge = 1.0 - smoothstep(0.65, 1.0, t);
            let slab = 1.0 - smoothstep(0.50 * thickness, thickness, delta - start_bias);
            shadow = min(shadow, 1.0 - 0.72 * strength * edge * slab);
        }
    }
    return shadow;
}

@compute @workgroup_size(8, 8, 1)
fn depth_single(@builtin(global_invocation_id) gid: vec3<u32>) {
    let half_size = textureDimensions(depth_half_out);
    if (any(gid.xy >= half_size)) {
        return;
    }
    let full_size = vec2<i32>(textureDimensions(depth_single_tex, 0));
    let px = clamp(vec2<i32>(gid.xy * 2u), vec2<i32>(0), full_size - vec2<i32>(1));
    let d = textureLoad(depth_single_tex, px, 0);
    textureStore(depth_half_out, vec2<i32>(gid.xy), vec4<f32>(ssao_linear_z(d), 0.0, 0.0, 0.0));
}

@compute @workgroup_size(8, 8, 1)
fn depth_msaa(@builtin(global_invocation_id) gid: vec3<u32>) {
    let half_size = textureDimensions(depth_half_out);
    if (any(gid.xy >= half_size)) {
        return;
    }
    let full_size = vec2<i32>(textureDimensions(depth_msaa_tex));
    let px = clamp(vec2<i32>(gid.xy * 2u), vec2<i32>(0), full_size - vec2<i32>(1));
    let d0 = textureLoad(depth_msaa_tex, px, 0);
    let d1 = textureLoad(depth_msaa_tex, px, 1);
    let d2 = textureLoad(depth_msaa_tex, px, 2);
    let d3 = textureLoad(depth_msaa_tex, px, 3);
    let d = min(min(d0, d1), min(d2, d3));
    textureStore(depth_half_out, vec2<i32>(gid.xy), vec4<f32>(ssao_linear_z(d), 0.0, 0.0, 0.0));
}

@compute @workgroup_size(8, 8, 1)
fn trace_single(@builtin(global_invocation_id) gid: vec3<u32>) {
    let half_size = vec2<i32>(textureDimensions(ao_out));
    let hp = vec2<i32>(gid.xy);
    if (hp.x >= half_size.x || hp.y >= half_size.y) {
        return;
    }
    let z0 = ssao_load_half_z(hp, half_size);
    if (z0 <= 0.0) {
        textureStore(ao_out, hp, vec4<f32>(1.0, 1.0, 0.0, 1.0));
        return;
    }
    let gtao = eval_gtao(hp, half_size, z0);
    let world_p = ssao_world_pos(hp, z0);
    let full_size = vec2<i32>(textureDimensions(depth_single_tex, 0));
    let contact = eval_contact_single(hp, world_p, z0, gtao.world_normal, gtao.depth_slope, full_size);
    textureStore(ao_out, hp, vec4<f32>(gtao.ao, contact, z0, 1.0));
}

@compute @workgroup_size(8, 8, 1)
fn trace_msaa(@builtin(global_invocation_id) gid: vec3<u32>) {
    let half_size = vec2<i32>(textureDimensions(ao_out));
    let hp = vec2<i32>(gid.xy);
    if (hp.x >= half_size.x || hp.y >= half_size.y) {
        return;
    }
    let z0 = ssao_load_half_z(hp, half_size);
    if (z0 <= 0.0) {
        textureStore(ao_out, hp, vec4<f32>(1.0, 1.0, 0.0, 1.0));
        return;
    }
    let gtao = eval_gtao(hp, half_size, z0);
    let world_p = ssao_world_pos(hp, z0);
    let full_size = vec2<i32>(textureDimensions(depth_msaa_tex));
    let contact = eval_contact_msaa(hp, world_p, z0, gtao.world_normal, gtao.depth_slope, full_size);
    textureStore(ao_out, hp, vec4<f32>(gtao.ao, contact, z0, 1.0));
}

fn bilateral_blur(gid: vec3<u32>, axis: vec2<i32>) {
    let size = vec2<i32>(textureDimensions(ao_out));
    let hp = vec2<i32>(gid.xy);
    if (hp.x >= size.x || hp.y >= size.y) {
        return;
    }
    let center = textureLoad(half_in, hp, 0);
    let z0 = center.b;
    if (z0 <= 0.0) {
        textureStore(ao_out, hp, vec4<f32>(1.0, 1.0, 0.0, 1.0));
        return;
    }
    let inv_sigma = 1.0 / max(0.032 * z0, 0.004);
    let weights = array<f32, 3>(0.36, 0.24, 0.08);
    var sum = center.rg * weights[0];
    var total = weights[0];
    for (var i = 1; i <= 2; i++) {
        let sw = weights[i];
        let p_a = clamp(hp + axis * i, vec2<i32>(0), size - vec2<i32>(1));
        let t_a = textureLoad(half_in, p_a, 0);
        if (t_a.b > 0.0) {
            let dw = exp(-abs(t_a.b - z0) * inv_sigma);
            let w = sw * dw;
            sum += t_a.rg * w;
            total += w;
        }
        let p_b = clamp(hp - axis * i, vec2<i32>(0), size - vec2<i32>(1));
        let t_b = textureLoad(half_in, p_b, 0);
        if (t_b.b > 0.0) {
            let dw = exp(-abs(t_b.b - z0) * inv_sigma);
            let w = sw * dw;
            sum += t_b.rg * w;
            total += w;
        }
    }
    textureStore(ao_out, hp, vec4<f32>(sum / max(total, 1e-5), z0, 1.0));
}

@compute @workgroup_size(8, 8, 1)
fn blur_h(@builtin(global_invocation_id) gid: vec3<u32>) {
    bilateral_blur(gid, vec2<i32>(1, 0));
}

@compute @workgroup_size(8, 8, 1)
fn blur_v(@builtin(global_invocation_id) gid: vec3<u32>) {
    bilateral_blur(gid, vec2<i32>(0, 1));
}
