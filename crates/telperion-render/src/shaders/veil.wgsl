// Shadowed single scattering in the air between the eye and the first surface.
// The near matrix and its validity flag match forest::csm::NearCascadeUniform.
struct VeilCascade {
    matrix: mat4x4f,
    params: vec4f,
}
@group(0) @binding(4) var veil_depth: texture_depth_2d;
@group(0) @binding(5) var veil_samples: texture_depth_multisampled_2d;
@group(0) @binding(6) var wide_map: texture_depth_2d;
@group(0) @binding(7) var near_map: texture_depth_2d;
@group(0) @binding(8) var<uniform> cascade: VeilCascade;
@group(0) @binding(9) var veil_out: texture_storage_2d<rgba16float,write>;
@group(0) @binding(10) var veil_tex: texture_2d<f32>;
@group(0) @binding(11) var compare_sun: sampler_comparison;

fn veil_z(d: f32) -> f32 {
    let n = u.ray_right.w;
    let f = u.ray_up.w;
    return min(65000.0, n * f / max(n, f - d * (f - n)));
}

fn veil_visibility(p: vec3f) -> f32 {
    let uv_scale = vec2f(0.5, -0.5);
    if cascade.params.x > 0.0 {
        let q = (cascade.matrix * vec4f(p, 1)).xyz;
        if all(abs(q.xy) < vec2f(1)) && q.z >= 0.0 && q.z <= 1.0 {
            return textureSampleCompareLevel(near_map, compare_sun, q.xy * uv_scale + 0.5, q.z);
        }
    }
    let q = (u.light_view_projection * vec4f(p, 1)).xyz;
    if any(abs(q.xy) >= vec2f(1)) || q.z < 0.0 || q.z > 1.0 { return 1.0; }
    return textureSampleCompareLevel(wide_map, compare_sun, q.xy * uv_scale + 0.5, q.z);
}

fn veil_ray(uv: vec2f) -> vec3f {
    let ndc = (uv - 0.5) * vec2f(2, -2);
    return u.ray_forward.xyz + u.ray_right.xyz * ndc.x + u.ray_up.xyz * ndc.y;
}

// Fit a lone crown's air to its distance. The valley grades distant terrain
// separately with aerial perspective.
fn veil_reach() -> f32 {
    return select(64.0, clamp(distance(u.eye.xyz, u.crown_centre.xyz), 6.0, 64.0),
                  u.crown_centre.w > 0.0);
}

fn march(pixel: vec2u, z: f32) {
    let ray = veil_ray((vec2f(pixel) + 0.5) / vec2f(textureDimensions(veil_out)));
    let dir = normalize(ray);
    let g = u.volumetric.z;
    let mu = dot(dir, u.sun_direction.xyz);
    let phase = (1.0 - g*g) / (12.56637 * pow(max(0.001, 1.0 + g*g - 2.0*g*mu), 1.5));

    let step_m = min(z * length(ray), veil_reach()) / 24.0;
    // One sample per quarter of the interval across neighbouring rays.
    // Rotate each quartet independently: a regular gradient repeats on
    // screen when the distant shadows line up with the march steps.
    let tile = pixel / 2u;
    let rotation = vary(tile.x | (tile.y << 16u)).x;
    let lane = ((pixel.x ^ pixel.y) & 1u) * 2u + (pixel.y & 1u);
    let jitter = fract(rotation + 0.25 * f32(lane) + u.shadow_offset.w);
    var p = u.eye.xyz + dir * (0.5 * step_m);
    let offset = dir * ((jitter - 0.5) * step_m);
    let drift = vec3f(0.12, 0.0, -0.08) * u.wind.w;
    var transmission = 1.0;
    var direct = 0.0;
    for (var i = 0; i < 24; i++) {
        let v = (p + drift) * 0.075;
        let fbm = fruit_noise(v, 0.0) + 0.5 * fruit_noise(2.13*v, 0.0);
        let density = exp(-max(0.0, p.y) / u.volumetric.y) * (1.0 + 0.22 * fbm);
        let next = transmission * exp(-density * step_m * u.volumetric.x * 0.022);
        // A small gap in the bank canopy can fall between all 24 probes.
        // Split visibility alone into two strata and move the pair along
        // each successive interval. Keep the same density and extinction.
        var visible: f32;
        if (u.ground_colour.w != 0.0) {
            let phase_in_step = fract(jitter + f32(i) * 0.618034);
            let first = p + dir * ((phase_in_step - 1.0) * 0.5 * step_m);
            visible = 0.5 * (veil_visibility(first) + veil_visibility(first + dir * (0.5 * step_m)));
        } else {
            visible = veil_visibility(p + offset);
        }
        direct += (transmission - next) * visible;
        transmission = next;
        p += dir * step_m;
    }
    // Each step already weighted the light by its own shadow. A dark
    // stretch of the ray must not dim the light gathered elsewhere.
    let opacity = 1.0 - transmission;
    let shaft = direct * (phase / (1.0 + 0.55 * phase));
    textureStore(veil_out, pixel, vec4f(shaft, opacity, z, 0.0));
}

fn veil_pixel(pixel: vec2u, size: vec2u) -> vec2u {
    return vec2u((vec2f(pixel) + 0.5) * vec2f(size) / vec2f(textureDimensions(veil_out)));
}

@compute @workgroup_size(8,8)
fn march_single(@builtin(global_invocation_id) id: vec3u) {
    if all(id.xy < textureDimensions(veil_out)) {
        let p = veil_pixel(id.xy, textureDimensions(veil_depth));
        march(id.xy, veil_z(textureLoad(veil_depth, p, 0)));
    }
}

@compute @workgroup_size(8,8)
fn march_samples(@builtin(global_invocation_id) id: vec3u) {
    if all(id.xy < textureDimensions(veil_out)) {
        let p = veil_pixel(id.xy, textureDimensions(veil_samples));
        march(id.xy, veil_z(textureLoad(veil_samples, p, 0)));
    }
}

@vertex
fn veil_vertex(@builtin(vertex_index) index: u32) -> @builtin(position) vec4f {
    return vec4f(vec2f(f32((index << 1u) & 2u), f32(index & 2u)) * 2.0 - 1.0, 0, 1);
}

// When the march misses a thin surface, use the closest depth to estimate
// extinction per metre and integrate only to this sample's surface.
fn veil_estimate(uv: vec2f, z: f32, best: vec3f) -> vec2f {
    let scale = length(veil_ray(uv));
    let reach = veil_reach();
    let pixel_path = min(z * scale, reach);
    let tap_path = min(best.z * scale, reach);
    let ratio = clamp(pixel_path / max(tap_path, 1e-3), 0.0, 4.0);
    let transmission = clamp(1.0 - best.y, 1e-4, 1.0);
    let opacity = clamp(1.0 - pow(transmission, ratio), 0.0, 0.999);
    let shaft = best.x * min(opacity / max(best.y, 1e-6), ratio);
    return vec2f(shaft, opacity);
}

fn bilateral(pos: vec2f, z: f32) -> vec4f {
    let size = textureDimensions(veil_tex);
    let uv = pos * u.shadow_offset.yz;
    let q = uv * vec2f(size) - 0.5;
    // Quadratic B-spline support averages the stratified shadow samples
    // without folding distant sky into a leaf.
    let base = vec2i(round(q));
    let f = q - vec2f(base);
    let lo = 0.5 * (0.5 - f) * (0.5 - f);
    let hi = 0.5 * (0.5 + f) * (0.5 + f);
    let kernel = array<vec2f,3>(lo, 1.0 - lo - hi, hi);
    var sum = vec3f(0);
    var best = vec3f(0);
    var closest = 65504.0;
    for (var y = 0; y < 3; y++) {
        for (var x = 0; x < 3; x++) {
            let p = clamp(base + vec2i(x, y) - 1, vec2i(0), vec2i(size) - 1);
            let tap = textureLoad(veil_tex, p, 0).xyz;
            let delta = abs(tap.z - z);
            if delta < closest {
                best = tap;
                closest = delta;
            }
            let w = kernel[x].x * kernel[y].y * (1.0 - smoothstep(0.025, 0.12, delta / z));
            sum += vec3f(tap.xy, 1) * w;
        }
    }
    var light = sum.xy / max(sum.z, 1e-6);
    if sum.z < 0.02 {
        light = mix(veil_estimate(uv, z, best), light, smoothstep(0.0, 0.02, sum.z));
    }
    return vec4f(u.sun.rgb * light.x + 0.15 * u.sky_horizon.rgb * light.y, light.y);
}

@fragment
fn apply_single(@builtin(position) pos: vec4f) -> @location(0) vec4f {
    return bilateral(pos.xy, veil_z(textureLoad(veil_depth, vec2i(pos.xy), 0)));
}

@fragment
fn apply_samples(@builtin(position) pos: vec4f, @builtin(sample_index) i: u32) -> @location(0) vec4f {
    return bilateral(pos.xy, veil_z(textureLoad(veil_samples, vec2i(pos.xy), i)));
}
