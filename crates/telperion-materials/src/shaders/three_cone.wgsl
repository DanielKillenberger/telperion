// A cone's scale under Three.js (`packages/three/cone.ts`): how its vertices
// turn about the scale's foot, and the Studio's colours for its wood.

// `v` turned back about `turn`, an axis as long as the angle that shuts the
// scale, by the share it is not `open`.
fn tree_shut(v: vec3f, turn: vec3f, open: f32) -> vec3f {
    let angle = length(turn);
    let half = 0.5 * angle * (1.0 - open);
    let q = vec4f(turn * (sin(half) / max(angle, 1e-9)), cos(half));
    return v + 2.0 * cross(q.xyz, cross(q.xyz, v) + q.w * v);
}

// The colour of a scale of which `petals` is still a petal: `at` is its place
// on that petal, `open` how wide the scales stand and `inward` whether the eye
// sees the side that lies on the cone.
fn tree_scale(petal: vec3f, skin: vec3f, petals: f32, ripe: f32, at: vec2f, blur: f32, open: f32, inward: bool) -> vec3f {
    return scale_colour(petal, skin, petals, ripe) * mix(scale_shade(at, blur, open, inward), 1.0, petals);
}
