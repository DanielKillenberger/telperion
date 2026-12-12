// Neutral blade normal, no relief, unit thickness. Roughness, centred
// variation, no margin or normal variance.
fn evaluate(uv: vec2f, footprint: vec2f, p: BakeInputs) -> SurfacePair {
    return SurfacePair(vec4f(0.5, 0.5, 0.0, 1.0), vec4f(0.5, 0.5, 0.0, 0.0));
}
