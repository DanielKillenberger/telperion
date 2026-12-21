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
    phenology: vec4<f32>,
    twig_meta: vec4<f32>, // twig slot count, thickness, form variation, reserved
    twig: array<mat3x4<f32>, 8>, // the frame's twig contact impulses (`wind.wgsl`)
    bark_eye: vec4<f32>,      // xyz = camera eye, w > 0.5 when bark displacement active
    bark_relief: vec4<f32>,   // ridge_scale, furrow_strength, mature_furrow_strength, ridge_flow_base
    bark_maturity: vec4<f32>, // mature_radius, mature_span, upper_bark_height, upper_bark_span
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

@group(3) @binding(4) var bark_atlas_a: texture_2d_array<f32>;
@group(3) @binding(8) var bark_repeat: sampler;

fn shadow_displace_chart(pos: vec3f, nrm: vec3f, rest_y: f32, v: vec3f) -> vec3f {
    let r = v.z;
    let ridge = light.bark_relief.x;
    if (r <= max(ridge, 0.025) || ridge <= 0.004) {
        return pos;
    }
    let dist = length(light.bark_eye.xyz - pos);
    let near_hi = clamp(r * 10.0, 2.35, 9.0);
    if (dist >= near_hi || dist <= 0.08) {
        return pos;
    }
    let age = bark_age_eval(
        r, max(rest_y, 0.0),
        light.bark_maturity.x, light.bark_maturity.y,
        light.bark_maturity.z, light.bark_maturity.w,
    );
    let has_mature = light.bark_maturity.x > 0.0 || light.bark_maturity.z > 0.0;
    let furrow = select(light.bark_relief.y, mix(light.bark_relief.y, light.bark_relief.z, age), has_mature)
        * light.bark_eye.w;
    if (furrow <= 0.14) {
        return pos;
    }
    let circle = vec2f(cos(v.y), sin(v.y));
    let flow = bark_relief(r, ridge) * light.bark_relief.w;
    let uv = bark_coords_collar(circle, v.x, r, ridge, flow);
    let w = bark_blend(circle);
    let lod = mix(1.4, 2.4, smoothstep(0.5, near_hi, dist));
    var h = 0.0;
    if (w < 1.0) { h = textureSampleLevel(bark_atlas_a, bark_repeat, uv.xy, 0, lod).z; }
    if (w > 0.0) { h = mix(h, textureSampleLevel(bark_atlas_a, bark_repeat, uv.zw, 0, lod).z, w); }
    let disp = bark_displacement_offset(h - 128.0 / 255.0, r, ridge, furrow, dist);
    if (abs(disp) <= 1e-6) {
        return pos;
    }
    var moved = pos + nrm * disp;
    if (pos.y >= 0.0 && moved.y < 0.0) { moved.y = 0.0; }
    return moved;
}

@vertex
fn wood(
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3f,
    @location(2) coords: vec2<f32>,
    @location(3) radius: f32,
    @location(4) limb: u32,
) -> @builtin(position) vec4<f32> {
    let charts = bark_charts(coords, radius);
    let r = charts.child.z;
    var pos = position;
    var nrm = normal;
    if (wind_domain.z > 0.0 || light.wind.z > 0.0 || light.caster.w > 0.0) {
        let idx = min(limb & 0x00FFFFFFu, arrayLength(&limbs) - 1u);
        let xform = studio_wind(blend_far_wind(position, eval_limb(position, limbs[idx]), light.motion_gust.yzw, light.caster.z), light.motion_trunk.x);
        pos = xform.pos;
        nrm = qrot(xform.rot, normal);
    }
    let unit_nrm = normalize(nrm);
    if (light.bark_eye.w > 0.0 && max(r, charts.parent.z) > 0.025) {
        var moved = shadow_displace_chart(pos, unit_nrm, position.y, charts.child);
        if (charts.share > 0.0) {
            let parent_moved = shadow_displace_chart(pos, unit_nrm, position.y, charts.parent);
            moved = mix(moved, parent_moved, charts.share);
        }
        pos = moved;
    }
    if (carvings.count.x > 0u) { pos += nrm * carved_offset(0u, position, r); }
    return light.matrix * vec4<f32>(pos, 1.0);
}

/// The crown's placements, as the core packed them. The sun's view is not the
/// camera's: instance i reads placement i * stride, regardless of selection.
/// The surface scales about its centre; trailing connector vertices stay put.
/// Wind moves each caster by the exact same rigid limb rule as the visible surface.
@group(1) @binding(0) var<storage, read> placements: array<u32>;
@group(1) @binding(4) var<storage, read> foliage_limbs: array<u32>;
@group(1) @binding(5) var<storage, read> sky_vis_buf: array<u32>;

fn shadow_sky_vis(id: u32) -> f32 {
    let w = id >> 2u;
    if (w >= arrayLength(&sky_vis_buf)) { return 1.0; }
    return f32((sky_vis_buf[w] >> ((id & 3u) * 8u)) & 0xFFu) * (1.0 / 255.0);
}

@group(3) @binding(7) var silhouette: texture_2d_array<f32>;
struct Caster {
    @builtin(position) @invariant clip: vec4f,
    @location(0) uv: vec2f,
    @location(1) @interpolate(flat) layer: u32,
    @location(2) @interpolate(flat) edge_meta: vec4f,
}

@fragment
fn cutout(in: Caster) {
    if (in.uv.x <= 0.0) { return; }
    let coord = vec2f(in.uv.x, in.uv.y * 2.0 - 1.0);
    let wcoord = leaf_sdf_warp_coord(coord, in.edge_meta.xy, in.edge_meta.z);
    let wuv = vec2f(wcoord.x, 0.5 + 0.5 * wcoord.y);
    let size = vec2i(textureDimensions(silhouette));
    let xy = clamp(vec2i(wuv * vec2f(size)), vec2i(0), size - 1);
    let field = leaf_edge_cut(
        wcoord,
        textureLoad(silhouette, xy, i32(in.layer), 0).z,
        in.edge_meta.xy,
        in.edge_meta.z,
        in.edge_meta.w,
    );
    if (field < 0.5) {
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
    @location(4) pivot: vec4f,
) -> Caster {
    let id = instance * u32(light.caster.x);
    let base = id * LEAF_WORDS;
    let words = vec3<u32>(placements[base], placements[base + 1u], placements[base + 2u]);
    let placement = leaf_transform(words, light.box_min.xyz, light.box_extent.xyz);
    let frame = leaf_rotation(words.x);
    let spray_up = vec3f(frame[0].y, frame[1].y, frame[2].y);
    let form_var = max(light.twig_meta.z, 0.0);
    let sky = shadow_sky_vis(id);
    let tint = leaf_tint(light.phenology, sky, frame[1].x) * select(1.0, 0.0, leaf_withered(words));
    let fold = max(-tint, 0.0) + smoothstep(0.62, 1.0, tint);
    let chir = leaf_chirality(vary_ch(id, 5u).x, form_var);
    let coord = sheet_coord(template_uv, sheet, form_var);
    let p = caster_position(
        position,
        normal,
        coord,
        sheet,
        pivot,
        id,
        light.twig_meta.yz,
        vec2f(light.box_min.w, light.box_extent.w),
        sky,
        spray_up,
        fold,
        chir,
    );
    let c = vec3f(light.centre.x * chir, light.centre.yz);
    let expanded = c + (p - c) * light.caster.y;
    let local = select(p, expanded, vertex < u32(light.centre.w));
    var world = placement * vec4<f32>(local, 1.0);
    if (wind_domain.z > 0.0 || light.wind.z > 0.0 || light.caster.w > 0.0) {
        let seat = placement[3].xyz;
        let f_idx = min(id, arrayLength(&foliage_limbs) - 1u);
        let l_idx = min(foliage_limbs[f_idx], arrayLength(&limbs) - 1u);
        let xform = studio_wind(blend_far_wind(seat, eval_bearer(seat, limbs[l_idx]), light.motion_gust.yzw, light.caster.z), light.motion_trunk.x);
        world = vec4<f32>(xform.pos + qrot(xform.rot, world.xyz - seat), 1.0);
    }
    let uv = vec2f(coord.x, 0.5 + 0.5 * coord.y);
    let seed_edge = blade_seed(sheet, pivot, vary_ch(id, 4u), 4u);
    let edge_active = select(0.0, form_var, sheet.w < 1024.0);
    return Caster(light.matrix * world, uv, 0u, vec4f(seed_edge, edge_active, light.phenology.x));
}
