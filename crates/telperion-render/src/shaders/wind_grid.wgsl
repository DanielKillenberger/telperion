// Evaluate at absolute world positions and time. Reframing the grid never
// restarts the front, and no previous frame or advection buffer is needed.
struct Weather {
    domain: vec4f, // world centre, reciprocal width, time
    wind: vec4f, // direction, strength, gust
    sources: array<vec4f, 8>, // expanding centre, radius, amplitude
};
@group(0) @binding(0) var<uniform> weather: Weather;
@group(0) @binding(1) var field: texture_storage_2d<rgba16float, write>;

@compute @workgroup_size(8, 8)
fn update(@builtin(global_invocation_id) id: vec3u) {
    let uv = (vec2f(id.xy) + 0.5) / vec2f(textureDimensions(field));
    let p = weather.domain.xy + (uv - 0.5) / weather.domain.z;
    let axis = weather.wind.xy;
    let side = vec2f(-axis.y, axis.x);
    let advected = p - axis * (8.0 * weather.domain.w);
    let along = dot(advected, axis);
    let across = dot(p, side);
    let phase = 0.105 * along + 0.52 * sin(0.09 * across);
    let crest = pow(0.5 + 0.5 * cos(phase), 3.0);
    // Curl of a travelling sinusoidal stream function.
    let a = 0.17 * along;
    let b = 0.17 * across;
    let curl = axis * sin(a) * cos(b) - side * cos(a) * sin(b);
    var v = weather.wind.z * (axis * (0.42 + (0.72 + weather.wind.w) * crest) + 0.18 * curl);
    for (var i=0u; i<8u; i++) {
        let source = weather.sources[i];
        if (source.w > 0.0) {
            let delta = p - source.xy;
            let r = length(delta) / source.z;
            v += source.w * (1.0 - smoothstep(0.0, 1.0, r)) *
                (axis + delta / max(source.z, 0.01));
        }
    }
    textureStore(field, id.xy, vec4f(v, length(v), crest));
}
