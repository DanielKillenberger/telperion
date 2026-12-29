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

// What `stalk.wgsl` reads of the Studio's uniforms.
struct Uniforms { stalk: vec4f, eye: vec4f };
var<private> u: Uniforms;

// How far a vertex of a flower's stalk moves where the flower is a cone, in the
// tree's own space: `tree_stalk`'s own arguments, `share` having emerged.
fn tree_cone_stalk(coord: vec2f, placed: mat4x4f, share: f32, rows: vec4f) -> vec3f {
    if (coord.x < -1.5) { return vec3f(0.0); }
    u = Uniforms(rows, vec4f(0.0));
    let frame = mat3x3f(normalize(placed[0].xyz), normalize(placed[1].xyz), normalize(placed[2].xyz));
    let code = u32(max(coord.y, 0.0) + 0.5);
    return cone_stalk(frame, code / STALK_SIDES, code % STALK_SIDES, share);
}
