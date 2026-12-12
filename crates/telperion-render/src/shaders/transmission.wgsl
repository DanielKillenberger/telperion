// Slab refraction (index 1.4) bounds optical path length at grazing.
// Forward phase is Henyey–Greenstein with g=0.35, scaled to one on axis.
fn transmitted(normal: vec3f, to_eye: vec3f, to_sun: vec3f,
    tint: vec3f, strength: f32, thickness: f32, visibility: f32) -> vec3f {
    let back = max(dot(-normal,to_sun), 0.0);
    let path = inverseSqrt(1.0 - (1.0 - back*back)/1.96);
    let cos_theta = dot(to_eye, -to_sun);
    let ratio = 0.4225 / (1.1225 - 0.7*cos_theta);
    return tint * (strength * exp(-thickness*path) * visibility * back * ratio * sqrt(ratio));
}

// The atlas stores mean optical depth t as t/(1+t). The extra path
// through a raised ridge is longest where its vascular bundle is thick.
fn leaf_scatter(n: vec3f, eye: vec3f, sun: vec3f, incident: vec3f, behind: vec3f,
    row: vec4f, relief_depth: vec2f, diffuse: f32, shell: f32) -> vec3f {
    let depth = relief_depth.y / max(1.0-relief_depth.y, 0.001) * (1.0 + relief_depth.x);
    let beam = transmitted(n,eye,sun,row.rgb,row.w,depth,1.0);
    let broad = row.rgb * (row.w * diffuse * exp(-depth));
    let warm = 1.0 + vec3f(0.44,0.17,-0.16)*shell;
    return incident * warm * (beam*(1.0-0.82*diffuse) + broad*max(dot(-n,sun),0.0))
        + behind*broad;
}
