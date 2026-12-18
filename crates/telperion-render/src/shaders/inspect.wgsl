// Only composed for inspection pipelines. The scene's spare forward.w
// carries DiagnosticMode. Colours are linear, before the normal HDR pass.
fn tier_colour(tier: u32) -> vec3f {
    if (tier == 0u) { return vec3f(0.01, 1.0, 0.48); }
    if (tier == 1u) { return vec3f(1.35, 0.33, 0.008); }
    return vec3f(0.12, 0.08, 1.3);
}

fn heat(d: f32) -> vec3f {
    let t = clamp(log2(1.0 + 1000.0*d) / 9.0, 0.0, 1.0);
    let cool = mix(vec3f(0.013,0.015,0.18), vec3f(0.01,0.66,1.0), smoothstep(0.0,0.38,t));
    let hot = mix(vec3f(1.6,0.75,0.015), vec3f(1.5,0.015,0.005), smoothstep(0.68,1.0,t));
    return mix(cool,hot,smoothstep(0.38,0.68,t));
}

fn inspect_leaf(tier: u32, level: u32, cluster: u32, motion: f32) -> vec3f {
    if (u.ray_forward.w == 1.0) { return tier_colour(tier); }
    if (u.ray_forward.w == 3.0) { return heat(motion); }
    if (cluster == 1u) { return vec3f(0.65,0.015,1.0); }
    if (cluster == 2u) { return vec3f(1.0,0.035,0.32); }
    if (cluster == 3u) { return vec3f(1.3,0.18,0.01); }
    let palette = array<vec3f,6>(vec3f(0.035,0.12,1.0), vec3f(0.0,0.85,1.0),
        vec3f(0.02,1.0,0.18), vec3f(1.1,0.84,0.01), vec3f(1.0,0.45,0.06), vec3f(1.0,0.9,0.8));
    return palette[level % 6u];
}

fn inspect_wood(tier: u32, vertex_id: u32, along: f32, motion: f32) -> vec3f {
    if (u.ray_forward.w == 3.0) { return heat(motion); }
    if (u.ray_forward.w == 2.0) { return vec3f(0.052,0.062,0.085); }
    // Adjacent sides alternate in vertex order. Successive rings change
    // brightness at their actual axial coordinates, including on tapers.
    let ring = fract(sin(along * 153.7) * 437.0);
    let side = f32(vertex_id & 1u);
    return tier_colour(tier) * (0.08 + 0.54*side + 0.56*ring);
}
