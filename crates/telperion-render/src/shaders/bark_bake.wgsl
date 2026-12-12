// Neutral tangent normal, centred height, open cavity. Roughness, lichen,
// centred grain and micro-variation.
fn evaluate(uv: vec2f, footprint: vec2f, p: BakeInputs) -> SurfacePair {
    return SurfacePair(vec4f(0.5, 0.5, 0.5, 1.0), vec4f(0.5, 0.0, 0.5, 0.5));
}
