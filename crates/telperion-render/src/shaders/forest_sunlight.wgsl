fn forest_shadow_tap(uv: vec2<f32>, z: f32) -> f32 {
    if (any(uv < vec2<f32>(0.0)) || any(uv > vec2<f32>(1.0))) {
        return 1.0;
    }
    return textureSampleCompareLevel(shadow_map, shadow_sampler, uv, z);
}

fn forest_wide_sunlight(world: vec3f, normal: vec3f, incidence: f32) -> f32 {
    let receiver = world + normal * (u.shadow_offset.x * (1.0 - 0.55 * incidence));
    let position = u.light_view_projection * vec4<f32>(receiver, 1.0);
    let ndc = position.xyz / position.w;
    let uv = vec2<f32>(0.5 + 0.5 * ndc.x, 0.5 - 0.5 * ndc.y);
    if (ndc.z < 0.0 || ndc.z > 1.0) {
        return 1.0;
    }
    if (u.shadow_filter.x <= 0.0) {
        return forest_shadow_tap(uv, ndc.z);
    }
    let step = u.shadow_filter.y * max(u.shadow_filter.x * 0.5, 0.5);
    let o0 = vec2<f32>(0.75, 0.25) * step;
    let o1 = vec2<f32>(-0.25, 0.75) * step;
    return 0.25 * (
        forest_shadow_tap(uv + o0, ndc.z)
        + forest_shadow_tap(uv + o1, ndc.z)
        + forest_shadow_tap(uv - o0, ndc.z)
        + forest_shadow_tap(uv - o1, ndc.z)
    );
}

fn forest_near_tap(uv: vec2<f32>, z: f32) -> f32 {
    return textureSampleCompareLevel(near_shadow_map, shadow_sampler, uv, z);
}

// Keep the search and comparison disks in light space. Rotating them
// independently at every screen pixel stipples the moving penumbra.
fn forest_near_pcss(uv: vec2f, z: f32) -> f32 {
    let dims = vec2<i32>(textureDimensions(near_shadow_map, 0));
    let dims_f = vec2<f32>(dims);
    let angle = 0.37;
    let rot0 = vec2<f32>(cos(angle), sin(angle));
    let texel_inv = near_cascade.params.y;
    let filter_scale = max(near_cascade.params.w * 0.5, 0.25);
    let search_rot = rot0 * (clamp(5.0 * filter_scale, 2.0, 8.0) * texel_inv);
    var blocker_sum = 0.0;
    var blocker_count = 0.0;
    for (var i = 0u; i < 6u; i++) {
        let tap_uv = uv + vogel_rot(VOGEL_6[i], search_rot);
        // Keep independent depth loads in flight. A tap off the map
        // contributes neither depth nor weight, including at its rim.
        let px=clamp(vec2i(tap_uv*dims_f),vec2i(0),dims-vec2i(1));
        let d=textureLoad(near_shadow_map,px,0);
        let inside=all(tap_uv>=vec2f(0.0)) && all(tap_uv<=vec2f(1.0));
        let blocked=inside && d<z-0.00015;
        blocker_sum+=select(0.0,d,blocked);
        blocker_count+=select(0.0,1.0,blocked);
    }
    if (blocker_count < 0.5) {
        return 1.0;
    }
    let avg_blocker = blocker_sum / blocker_count;
    let m = near_cascade.matrix;
    let dz_per_m = length(vec3<f32>(m[0].z, m[1].z, m[2].z));
    let du_per_m = 0.5 * length(vec3<f32>(m[0].x, m[1].x, m[2].x));
    let blocker_m = max(z - avg_blocker, 0.0) / max(dz_per_m, 1e-6);
    let penumbra_uv = clamp(
        blocker_m * 0.015 * du_per_m,
        0.50 * texel_inv,
        clamp(6.0 * filter_scale, 2.0, 9.0) * texel_inv,
    );
    let pcf_rot = vogel_rot(rot0, VOGEL_STEP_ROT) * penumbra_uv;
    var sum = 0.0;
    for (var i = 0u; i < 8u; i++) {
        let tap = uv + vogel_rot(VOGEL_8[i], pcf_rot);
        sum += forest_near_tap(clamp(tap, vec2<f32>(0.0), vec2<f32>(1.0)), z);
    }
    return sum / 8.0;
}

fn forest_shadow(world: vec3f, normal: vec3f, incidence: f32) -> f32 {
    if (near_cascade.params.x > 0.5) {
        let near_recv = world + normal * (near_cascade.params.z * (1.0 - 0.65 * incidence));
        let near_pos = near_cascade.matrix * vec4<f32>(near_recv, 1.0);
        let near_ndc = near_pos.xyz / near_pos.w;
        let near_uv = vec2<f32>(0.5 + 0.5 * near_ndc.x, 0.5 - 0.5 * near_ndc.y);
        let edge = min(min(near_uv.x, 1.0 - near_uv.x), min(near_uv.y, 1.0 - near_uv.y));
        if (edge > 0.02 && near_ndc.z >= 0.0 && near_ndc.z <= 1.0) {
            let near_val = forest_near_pcss(near_uv, near_ndc.z);
            if (edge >= 0.14) {
                return near_val;
            }
            return mix(forest_wide_sunlight(world, normal, incidence), near_val, smoothstep(0.02, 0.14, edge));
        }
    }
    return forest_wide_sunlight(world, normal, incidence);
}

// The canopy receives the full offset. Ground and ground plants need
// less separation at normal incidence, in both cascades.
fn forest_sunlight(world: vec3f, normal: vec3f, screen_xy: vec2f) -> f32 {
    return forest_shadow(world, normal, 0.0);
}

fn floor_sunlight(world: vec3f, normal: vec3f) -> f32 {
    return forest_shadow(world, normal, clamp(dot(normal, u.sun_direction.xyz), 0.0, 1.0));
}

// The opening over the stream is a second source of sky in the deep
// wood. The opposite bank returns warmer light to surfaces facing it.
// Both vanish in contact shadows. Neither depends on direct visibility
// of the sun from this point.
fn bank_fill(world: vec3f, n: vec3f, open: f32) -> vec3f {
    if (u.ground_colour.w == 0.0) { return vec3f(0.0); }
    let near = 1.0 - smoothstep(12.0, 22.0, distance(world, u.eye.xyz));
    let facing = saturate(0.5 - 0.5 * u.ground_colour.w * n.x);
    let sky = u.sky_horizon.rgb * (0.26 + 0.24 * n.y + 0.16 * facing);
    let bank = u.sun.rgb * vec3f(1.0, 0.86, 0.55) * (0.012 + 0.021 * facing);
    return (sky + bank) * (near * open * smoothstep(0.08, 0.62, open));
}
