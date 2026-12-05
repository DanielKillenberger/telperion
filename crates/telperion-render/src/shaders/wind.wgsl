// Shared hierarchical wind field (fn-388): one pure function of world seat
// position, consumer wind control, and core MotionRig constants, linked into
// both lit passes (wood, foliage, depth prepass) and the shadow pass so wood,
// foliage, flowers, and cast shadows stay in exact lockstep at every seat.
// Strictly returns zero when `wind.z <= 0.0`.
fn wind_offset(
    pos: vec3<f32>,
    wind: vec4<f32>,
    motion_trunk: vec4<f32>,
    motion_branch: vec4<f32>,
    motion_gust: vec4<f32>,
) -> vec3<f32> {
    let strength = wind.z;
    if (strength <= 0.0) { return vec3<f32>(0.0); }
    let dir = vec2<f32>(wind.x, wind.y);
    let perp = vec2<f32>(-dir.y, dir.x);
    let t = wind.w;
    let h = max(motion_trunk.x, 0.5);
    let gust_amp = motion_trunk.w;
    let wl = max(motion_gust.x, 1.0);

    // Level 1: whole-tree Euler-Bernoulli cantilever mode `(y / H)^2`.
    let y_norm = clamp(pos.y / h, 0.0, 1.35);
    let trunk_mode = y_norm * y_norm;
    let gust_wave = 0.5 + 0.5 * sin(t * 0.65 + dot(pos.xz, dir) / (wl * 1.8));
    let gust = 1.0 + gust_amp * (2.0 * gust_wave - 1.0);
    let trunk_osc = 0.35 + 0.65 * sin(t * motion_trunk.z)
        * (0.75 + 0.25 * cos(t * motion_trunk.z * 0.43 + 1.1));
    let trunk_cross = 0.24 * sin(t * motion_trunk.z * 0.77 + 1.9);
    let d_trunk = (dir * trunk_osc + perp * trunk_cross)
        * (motion_trunk.y * strength * gust * trunk_mode);

    // Level 2: coherent 3D travelling gust over outer limbs, twigs, and leader tip.
    // Pure spatial flexibility (no per-vertex radius mismatch) guarantees that any
    // foliage or flower seated on wood at `pos` moves by the exact same vector.
    let y_w = smoothstep(0.0, 0.22 * h, pos.y);
    let crown_reach = smoothstep(0.08 * wl, 0.75 * wl, length(pos.xz));
    let top_reach = smoothstep(0.55 * h, 0.98 * h, pos.y);
    let flex = y_w * max(crown_reach, top_reach);

    let phase = dot(pos.xz, dir) / wl * 6.2831853 + pos.y * 0.45;
    let phase_c = dot(pos.xz, perp) / (wl * 0.85) * 6.2831853 + pos.y * 0.31;
    let b_along = sin(t * motion_branch.y - phase)
        + 0.35 * sin(t * motion_branch.y * 1.73 - phase * 1.4 + 0.7);
    let b_side = 0.55 * sin(t * motion_branch.y * 0.89 - phase_c + 1.3);
    let b_vert = -0.28 * abs(b_along) * strength;
    let b_scale = motion_branch.x * strength * gust * flex;
    let d_branch = vec3<f32>(
        (dir.x * b_along + perp.x * b_side) * b_scale,
        b_vert * b_scale,
        (dir.y * b_along + perp.y * b_side) * b_scale,
    );
    return vec3<f32>(d_trunk.x, -0.15 * length(d_trunk) * y_norm, d_trunk.y) + d_branch;
}

/// Shared Level 3 petiole-anchored leaf flutter, evaluated identically by
/// camera foliage and shadow foliage passes using the placement's own `id`.
/// Strictly returns zero when `wind.z <= 0.0`.
fn leaf_flutter(
    local_pos: vec3<f32>,
    seat: vec3<f32>,
    id: u32,
    wind: vec4<f32>,
    motion_branch: vec4<f32>,
) -> vec3<f32> {
    if (wind.z <= 0.0) { return vec3<f32>(0.0); }
    let tip_w = clamp(length(local_pos) * 5.0, 0.0, 1.0);
    let f_phase = wind.w * 7.5 + f32(id & 1023u) * 0.0061359
        + dot(seat.xz, vec2<f32>(1.7, 2.3));
    let amp = motion_branch.z * wind.z
        * (0.65 + 0.35 * sin(wind.w * 1.9 + seat.y)) * tip_w;
    return vec3<f32>(
        sin(f_phase) * amp,
        cos(f_phase * 1.31) * amp * 0.6,
        sin(f_phase * 0.87 + 1.1) * amp,
    );
}
