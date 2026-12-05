// The sun's own pass: depth and nothing else. One entry point per subject,
// because the wood stands where the core put it and a leaf stands where its
// placement puts it. The light also carries a fixed stride and surface scale.

struct Light {
    matrix: mat4x4<f32>,
    caster: vec4<f32>, // stride, square-root scale, padding
    centre: vec4<f32>, // surface centre, first connector vertex
    box_min: vec4<f32>,    // the box the core quantised leaf positions against
    box_extent: vec4<f32>,
    wind: vec4<f32>,
    motion_trunk: vec4<f32>,
    motion_branch: vec4<f32>,
    motion_gust: vec4<f32>,
};
@group(0) @binding(0) var<uniform> light: Light;

/// Stationary scale figure caster: never sways in wind.
@vertex
fn figure(@location(0) position: vec3<f32>) -> @builtin(position) vec4<f32> {
    return light.matrix * vec4<f32>(position, 1.0);
}

@vertex
fn wood(@location(0) position: vec3<f32>) -> @builtin(position) vec4<f32> {
    var pos = position;
    if (light.wind.z > 0.0) {
        pos = position + wind_offset(
            position,
            light.wind,
            light.motion_trunk,
            light.motion_branch,
            light.motion_gust,
        );
    }
    return light.matrix * vec4<f32>(pos, 1.0);
}

/// The crown's placements, as the core packed them. The sun's view is not the
/// camera's: instance i reads placement i * stride, regardless of selection.
/// The surface scales about its centre; trailing connector vertices stay put.
/// Wind moves each caster by the exact same `wind_offset` rule as the visible surface.
@group(1) @binding(0) var<storage, read> placements: array<u32>;

@vertex
fn foliage(
    @builtin(instance_index) instance: u32,
    @builtin(vertex_index) vertex: u32,
    @location(0) position: vec3<f32>,
) -> @builtin(position) vec4<f32> {
    let expanded = light.centre.xyz + (position - light.centre.xyz) * light.caster.y;
    let local = select(position, expanded, vertex < u32(light.centre.w));
    let id = instance * u32(light.caster.x);
    let base = id * LEAF_WORDS;
    let placement = leaf_transform(
        vec3<u32>(placements[base], placements[base + 1u], placements[base + 2u]),
        light.box_min.xyz,
        light.box_extent.xyz,
    );
    var world = placement * vec4<f32>(local, 1.0);
    if (light.wind.z > 0.0) {
        let seat = placement[3].xyz;
        let sway = wind_offset(
            seat,
            light.wind,
            light.motion_trunk,
            light.motion_branch,
            light.motion_gust,
        );
        let flutter = leaf_flutter(position, seat, id, light.wind, light.motion_branch);
        world = vec4<f32>(world.xyz + sway + flutter, 1.0);
    }
    return light.matrix * world;
}
