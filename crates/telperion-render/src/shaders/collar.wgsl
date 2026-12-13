// Only shade the root's junction with the first exposed trunk segment.
// The root's own normal takes over across one section radius.
fn collar_normal(pos: vec3f, n: vec3f, radius: f32, collar: vec2f) -> vec3f {
    let d = length(pos.xz);
    let gap = abs(d + collar.y * max(pos.y, 0.0) - collar.x);
    if (d > 0.0 && collar.x > 0.0 && gap < radius) {
        let wall = normalize(vec3f(pos.x, d * collar.y, pos.z));
        let blended = mix(wall, n, smoothstep(0.0, radius, gap));
        if (dot(blended, blended) > 0.0) { return normalize(blended); }
    }
    return n;
}

// Carry the stem's angle and bark age round the bend. Extend the
// height coordinate outwards only once past the foot of the flare.
fn collar_bark(pos: vec3f, foot: f32, local: vec3f, lobes: u32, depth: f32, twist: f32) -> vec3f {
    let d = length(pos.xz);
    let angle = atan2(-pos.z, pos.x);
    let flute = depth * mix(smoothstep(0.028, 0.115, d), 1.0, smoothstep(0.075, 0.15, depth));
    let profile = select(1.0, 1.0 + flute * cos(f32(lobes) * (angle + twist * pos.y)), lobes > 0u);
    // Blend by arc length through the bend. Keep the angle wrap on
    // the underside, opposite the crest, and run down from the stem.
    let gap = max(0.0, d - foot);
    let t = smoothstep(0.0, 0.75 * foot, gap);
    let along = mix(pos.y - gap, foot - local.x, t);
    let radius = mix(min(foot, d / profile), local.z, t);
    return vec3f(along, angle - local.y * (local.z * t / radius), radius);
}
