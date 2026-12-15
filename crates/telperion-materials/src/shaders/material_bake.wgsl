// A bake sees UV, footprint and continuous physical inputs only. Neither
// cache identity nor destination layer is available as a noise seed.
struct BakeInputs { x: vec4f, y: vec4f, z: vec4f }
struct SurfacePair { a: vec4f, b: vec4f }
@group(0) @binding(0) var<uniform> params: BakeInputs;
@group(0) @binding(1) var out_a: texture_storage_2d<rgba8unorm, write>;
@group(0) @binding(2) var out_b: texture_storage_2d<rgba8unorm, write>;

@compute @workgroup_size(8, 8)
fn bake(@builtin(global_invocation_id) id: vec3u) {
    let extent = textureDimensions(out_a);
    if any(id.xy >= extent) { return; }
    let footprint = 1.0 / vec2f(extent);
    let pair = evaluate((vec2f(id.xy) + 0.5) * footprint, footprint, params);
    textureStore(out_a, id.xy, pair.a);
    textureStore(out_b, id.xy, pair.b);
}
