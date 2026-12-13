// Slab refraction (index 1.44) bounds optical path length at grazing.
// Forward phase is Henyey–Greenstein with g=0.45, scaled to one on axis.
fn transmitted(normal: vec3f, to_eye: vec3f, to_sun: vec3f,
    tint: vec3f, strength: f32, thickness: f32, visibility: f32) -> vec3f {
    let back = max(dot(-normal,to_sun), 0.0);
    let exit = saturate(abs(dot(normal,to_eye)));
    let path = inverseSqrt(1.0 - (1.0 - back*back)/2.0736);
    let out_path = inverseSqrt(1.0 - (1.0 - exit*exit)/2.0736);
    let forward = normalize(-to_sun + normal * (0.44 * (1.0-back)));
    let ratio = 0.3025 / (1.2025 - 0.9*dot(to_eye,forward));
    let edge = 1.0 - exit;
    let escape = 1.0 - edge*edge*edge*edge*edge;
    let beam = strength * exp(-0.5*thickness*(path+out_path)) * visibility * back;
    return tint * (beam * escape * ratio * sqrt(ratio));
}

// The atlas stores mean optical depth t as t/(1+t). The extra path
// through a raised ridge is longest where its vascular bundle is thick.
fn leaf_scatter(n: vec3f, eye: vec3f, sun: vec3f, incident: vec3f, behind: vec3f,
    row: vec4f, relief_depth: vec2f, diffuse: f32, shell: f32) -> vec3f {
    let depth = relief_depth.y / max(1.0-relief_depth.y, 0.001) * (1.0 + relief_depth.x);
    // Extra red/blue absorption follows the material's own green bias.
    let green = saturate(row.g - 0.5*(row.r+row.b));
    let absorption = green * saturate(depth) * (0.4 + 0.6*relief_depth.x);
    let tint = row.rgb * (1.0 - absorption * vec3f(0.58,0.0,0.84));
    var beam = vec3f(0.0);
    if (dot(n,sun) < 0.0 && diffuse < 1.0) {
        beam = transmitted(n,eye,sun,tint,row.w,depth,1.0);
    }
    let broad = tint * (row.w * diffuse * exp(-depth));
    // Thin, exposed tissue receives the strongest forward illumination.
    // Keep the diffuse endpoint independent of view and the veins dense.
    let leaf = saturate(3.0*green)*shell;
    let scatter = leaf*(1.0-0.75*relief_depth.x);
    let warm = 1.0 + vec3f(0.35,0.08,-0.18)*shell
        + scatter*vec3f(1.65,0.87,0.08);
    // A narrow, warm single-scatter lobe over the broad tissue phase.
    // Scale only the directional component, preserving diffuse endpoints.
    let alignment = saturate(dot(-sun, eye));
    let lobe = alignment * alignment;
    let forward = lobe * lobe * lobe * shell;
    let glow = beam * (vec3f(1.0) + vec3f(0.82, 0.38, 0.09) * forward);
    return incident * warm * (glow*(1.0-diffuse) + broad*max(dot(-n,sun),0.0))
        + behind*broad*(1.0 + scatter*vec3f(0.85,0.68,0.04));
}
