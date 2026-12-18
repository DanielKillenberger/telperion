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
    twig_meta: vec4<f32>, // twig slot count, thickness, form variation, reserved
    twig: array<mat3x4<f32>, 8>, // the frame's twig contact impulses (`wind.wgsl`)
};
@group(0) @binding(0) var<uniform> light: Light;

/// The twig contact impulses `eval_limb` reads, the same the frame's block
/// carries, so a cast shadow flexes with the wood and the leaves casting it.
fn twig_slot_count() -> u32 {
    return u32(light.twig_meta.x);
}
fn twig_slot(k: u32) -> mat3x4<f32> {
    return light.twig[k];
}

@group(2) @binding(0) var<storage, read> limbs: array<LimbPose>;

/// Stationary scale figure caster: never sways in wind.
@vertex
fn figure(@location(0) position: vec3<f32>) -> @builtin(position) vec4<f32> {
    return light.matrix * vec4<f32>(position, 1.0);
}

@vertex
fn wood(
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3f,
    @location(3) radius: f32,
    @location(4) limb: u32,
) -> @builtin(position) vec4<f32> {
    var pos = position;
    if (carvings.count.x > 0u) { pos += normal * carved_offset(0u,position,wood_radius(radius)); }
    if (wind_domain.z > 0.0 || light.wind.z > 0.0 || light.caster.w > 0.0) {
        let idx = min(limb & 0x00FFFFFFu, arrayLength(&limbs) - 1u);
        pos = studio_wind(blend_far_wind(pos, eval_limb(pos, limbs[idx]), light.motion_gust.yzw, light.caster.z), light.motion_trunk.x).pos;
    }
    return light.matrix * vec4<f32>(pos, 1.0);
}

/// The crown's placements, as the core packed them. The sun's view is not the
/// camera's: instance i reads placement i * stride, regardless of selection.
/// The surface scales about its centre; trailing connector vertices stay put.
/// Wind moves each caster by the exact same rigid limb rule as the visible surface.
@group(1) @binding(0) var<storage, read> placements: array<u32>;
@group(1) @binding(4) var<storage, read> foliage_limbs: array<u32>;

@group(3) @binding(7) var silhouette: texture_2d_array<f32>;
struct Caster {
    @builtin(position) @invariant clip: vec4f,
    @location(0) uv: vec2f,
    @location(1) @interpolate(flat) layer: u32,
}

@fragment
fn cutout(in: Caster) {
    let size = vec2i(textureDimensions(silhouette));
    let xy = clamp(vec2i(in.uv*vec2f(size)), vec2i(0), size-1);
    if (in.uv.x > 0.0 && textureLoad(silhouette, xy, i32(in.layer), 0).z < 0.5) {
        discard;
    }
}

@vertex
fn foliage(
    @builtin(instance_index) instance: u32,
    @builtin(vertex_index) vertex: u32,
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3f,
    @location(2) template_uv: vec2f,
    @location(3) sheet: vec4f,
) -> Caster {

    let id = instance * u32(light.caster.x);
    let coord = sheet_coord(template_uv, sheet, light.twig_meta.z);
    let p = caster_position(position, normal, coord, sheet, id, light.twig_meta.yz);
    let expanded = light.centre.xyz + (p - light.centre.xyz) * light.caster.y;
    let local = select(p, expanded, vertex < u32(light.centre.w));
    let base = id * LEAF_WORDS;
    let placement = leaf_transform(
        vec3<u32>(placements[base], placements[base + 1u], placements[base + 2u]),
        light.box_min.xyz,
        light.box_extent.xyz,
    );
    var world = placement * vec4<f32>(local, 1.0);
    if (wind_domain.z > 0.0 || light.wind.z > 0.0 || light.caster.w > 0.0) {
        // Apply smooth hierarchical limb sway to shadow casters without high-frequency
        // per-leaf flutter, avoiding sub-texel shadow boiling across the canopy.
        let seat = placement[3].xyz;
        let f_idx = min(id, arrayLength(&foliage_limbs) - 1u);
        let l_idx = min(foliage_limbs[f_idx], arrayLength(&limbs) - 1u);
        let xform = studio_wind(blend_far_wind(seat, eval_bearer(seat, limbs[l_idx]), light.motion_gust.yzw, light.caster.z), light.motion_trunk.x);
        world = vec4<f32>(xform.pos + qrot(xform.rot, world.xyz - seat), 1.0);
    }
    let uv = vec2f(coord.x,0.5 + 0.5*coord.y);
    let layer = 0u;
    return Caster(light.matrix * world, uv, layer);
}
