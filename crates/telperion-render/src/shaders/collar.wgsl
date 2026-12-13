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
