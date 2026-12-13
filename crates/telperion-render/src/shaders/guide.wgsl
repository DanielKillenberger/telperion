// Studio's scene guides (studio-environment-and-pruning): obstacle faces and
// edges and cut regions, blended over the finished tree and tested against
// its depth. An edge's corners are pushed across the line on the screen, so
// it keeps its width in pixels.
struct Guide {
    view_projection: mat4x4<f32>,
    // xy: one pixel in clip space; z: an edge's half-width in pixels.
    pixel: vec4<f32>,
}

@group(0) @binding(0) var<uniform> guide: Guide;

struct GuideOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) colour: vec4<f32>,
}

// The clip position of `p`, brought in front of the eye along the line to
// `q` where it stands behind it.
fn before_eye(p: vec4<f32>, q: vec4<f32>) -> vec4<f32> {
    let least = 1e-3;
    if (p.w >= least || q.w <= least) {
        return p;
    }
    return mix(q, p, (q.w - least) / (q.w - p.w));
}

@vertex
fn vertex(
    @location(0) position: vec3<f32>,
    @location(1) other: vec3<f32>,
    @location(2) side: f32,
    @location(3) colour: vec4<f32>,
) -> GuideOut {
    var out: GuideOut;
    out.colour = colour;
    let here = guide.view_projection * vec4<f32>(position, 1.0);
    if (side == 0.0) {
        out.clip = here;
        return out;
    }
    let there = guide.view_projection * vec4<f32>(other, 1.0);
    let a = before_eye(here, there);
    let b = before_eye(there, here);
    let across = (b.xy / max(b.w, 1e-6) - a.xy / max(a.w, 1e-6)) / guide.pixel.xy;
    let span = length(across);
    var push = vec2<f32>(0.0);
    if (span > 1e-6) {
        push = vec2<f32>(-across.y, across.x) / span * side * guide.pixel.z * guide.pixel.xy;
    }
    out.clip = vec4<f32>(a.xy + push * a.w, a.zw);
    return out;
}

@fragment
fn fragment(in: GuideOut) -> @location(0) vec4<f32> {
    return in.colour;
}
