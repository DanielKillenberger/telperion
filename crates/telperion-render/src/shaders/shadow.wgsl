// The sun's own pass: depth and nothing else. One entry point per subject,
// because the wood stands where the core put it and a leaf stands where its
// placement puts it. The light also carries a fixed stride and surface scale.

struct Light {
    matrix: mat4x4<f32>,
    caster: vec4<f32>, // stride, square-root scale, wind_blend, contact posed
    centre: vec4<f32>, // surface centre, first connector vertex
    box_min: vec4<f32>,    // the box the core quantised leaf positions against
    box_extent: vec4<f32>,
    wind: vec4<f32>,
    motion_trunk: vec4<f32>,
    motion_branch: vec4<f32>,
    motion_gust: vec4<f32>,
};
@group(0) @binding(0) var<uniform> light: Light;

@group(2) @binding(0) var<storage, read> limbs: array<LimbPose>;

/// Stationary scale figure caster: never sways in wind.
@vertex
fn figure(@location(0) position: vec3<f32>) -> @builtin(position) vec4<f32> {
    return light.matrix * vec4<f32>(position, 1.0);
}

@vertex
fn wood(
    @location(0) position: vec3<f32>,
    @location(4) limb: u32,
) -> @builtin(position) vec4<f32> {
    var pos = position;
    if (light.wind.z > 0.0 || light.caster.w > 0.0) {
        let idx = min(limb, arrayLength(&limbs) - 1u);
        pos = blend_far_wind(position, eval_limb(position, limbs[idx]), light.motion_gust.yzw, light.caster.z).pos;
    }
    return light.matrix * vec4<f32>(pos, 1.0);
}

/// The crown's placements, as the core packed them. The sun's view is not the
/// camera's: instance i reads placement i * stride, regardless of selection.
/// The surface scales about its centre; trailing connector vertices stay put.
/// Wind moves each caster by the exact same rigid limb rule as the visible surface.
@group(1) @binding(0) var<storage, read> placements: array<u32>;
@group(1) @binding(4) var<storage, read> foliage_limbs: array<u32>;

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
    if (light.wind.z > 0.0 || light.caster.w > 0.0) {
        // Apply smooth hierarchical limb sway to shadow casters without high-frequency
        // per-leaf flutter, avoiding sub-texel shadow boiling across the canopy.
        let seat = placement[3].xyz;
        let f_idx = min(id, arrayLength(&foliage_limbs) - 1u);
        let l_idx = min(foliage_limbs[f_idx], arrayLength(&limbs) - 1u);
        let xform = blend_far_wind(seat, eval_limb(seat, limbs[l_idx]), light.motion_gust.yzw, light.caster.z);
        world = vec4<f32>(xform.pos + qrot(xform.rot, world.xyz - seat), 1.0);
    }
    return light.matrix * world;
}
