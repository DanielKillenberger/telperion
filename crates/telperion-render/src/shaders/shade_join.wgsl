// Two maps of the same sun as one: what stands nearer to it keeps its depth.
@group(0) @binding(0) var trees: texture_depth_2d;
@group(0) @binding(1) var host: texture_depth_2d;

@vertex
fn join_vertex(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    let corner = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
    return vec4<f32>(corner * 2.0 - 1.0, 0.0, 1.0);
}

@fragment
fn join(@builtin(position) at: vec4<f32>) -> @builtin(frag_depth) f32 {
    let texel = vec2<i32>(at.xy);
    return min(textureLoad(trees, texel, 0), textureLoad(host, texel, 0));
}
