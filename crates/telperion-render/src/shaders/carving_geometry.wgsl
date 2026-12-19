// Shared cylindrical chart and displacement for camera, prepass and sun.
struct CarvingSlot { window: vec4f, style: vec4f, axis: vec4f, owner: vec4u }
struct CarvingTable { count: vec4u, slots: array<CarvingSlot, 16> }

@group(2) @binding(10) var carving_map: texture_2d_array<f32>;
@group(2) @binding(11) var<uniform> carvings: CarvingTable;

const CARVING_NONE: u32 = 0xFFFFFFFFu;

fn carving_slot(owner: u32) -> u32 {
    for (var i = 0u; i < min(carvings.count.x, 16u); i++) {
        if (carvings.slots[i].owner.x == owner) { return i; }
    }
    return CARVING_NONE;
}

fn carving_chart(s: CarvingSlot, rest: vec3f, r: f32) -> vec3f {
    let w = s.window;
    let v = (w.y - rest.y) / (w.y - w.x);
    let axis = rest.xz - mix(s.axis.zw, s.axis.xy, v);
    let error = abs(length(axis) - r) / max(r, 0.001);
    if (v <= 0.0 || v >= 1.0 || error >= 0.8 || r <= 0.0) { return vec3f(0.0); }
    let angle = atan2(axis.y, axis.x) - w.z;
    let u = 0.5 - 0.5 * atan2(sin(angle), cos(angle)) / w.w;
    let edge = min(min(u, 1.0-u), min(v, 1.0-v));
    return vec3f(u, v, smoothstep(0.0, 0.05, edge) * (1.0-smoothstep(0.45, 0.8, error)));
}

fn carving_scale(s: CarvingSlot, r: f32) -> f32 {
    return min(0.64*r, 0.22*(s.window.y-s.window.x)) * s.style.x;
}

fn carve_height(tap: vec4f) -> f32 {
    return tap.b * (tap.r - 0.30);
}

// The mesh carries broad forms. Mip 2 removes isolated high-frequency
// tool marks, which the fragment pass resolves relative to this surface.
fn carved_offset(slot: u32, rest: vec3f, r: f32) -> f32 {
    let s = carvings.slots[slot];
    if (rest.y <= s.window.x || rest.y >= s.window.y) { return 0.0; }
    let chart = carving_chart(s, rest, r);
    if (chart.z <= 0.0) { return 0.0; }
    let p = clamp(chart.xy * 128.0 - 0.5, vec2f(0.0), vec2f(127.0));
    let ij = min(vec2i(floor(p)), vec2i(126));
    let t = p - vec2f(ij);
    let layer = i32(s.owner.y);
    let a = textureLoad(carving_map, ij, layer, 2);
    let b = textureLoad(carving_map, ij+vec2i(1,0), layer, 2);
    let c = textureLoad(carving_map, ij+vec2i(0,1), layer, 2);
    let d = textureLoad(carving_map, ij+vec2i(1,1), layer, 2);
    return chart.z * carving_scale(s,r) * carve_height(mix(mix(a,b,t.x),mix(c,d,t.x),t.y));
}
